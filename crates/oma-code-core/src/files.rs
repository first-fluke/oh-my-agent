//! Which files a project has.

use std::io::ErrorKind;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use crate::attributes::ATTRIBUTES;
use crate::git::{Id, Paths, Repository, Tracked};
use crate::gitignore::Gitignore;
use crate::packs::Packs;
use crate::system::{COUNTS_ENTRIES, Kind, State, There, exact_disk, inside, there};
use crate::threads::{both, parallel_from, parallel_with};
use crate::{Context, Found, Language, Open, ProjectPath, Refusal, Why};

/// Where version control keeps its own data: no files of the project.
const STORES: [&str; 4] = [".git", ".hg", ".jj", ".svn"];

/// To ask for so many files one by one costs as much as to open their folder.
const FEW: usize = 10;

/// It takes longer to read so many bytes of Git's index than to start a thread for it.
const LONG: u64 = 256 * 1024;

/// Python leaves this in every folder of a project that has run.
const PYCACHE: &str = "__pycache__";

/// The files of a project, in the order of their paths.
#[derive(Debug, Default)]
pub(crate) struct Listed {
    /// What Git tracks, and what it would add.
    pub(crate) files: Vec<ProjectPath>,
    /// What Git ignores in the same folders and a compiler reads all the same, see [`speaks_for_the_project`].
    ignored: Vec<ProjectPath>,
    /// The folders that Git ignores, into which nobody has looked yet. Their paths begin at the top.
    closed: Vec<String>,
    /// Where somebody has asked for files.
    places: Places,
    /// What the walk can tell a compiler about the folders it has already listed.
    contents: Vec<Contents>,
    /// Folders and files that could not be looked at.
    pub(crate) open: Vec<Open>,
    /// What texts Git has for them, where it costs much to open a file.
    pub(crate) packs: Option<Packs>,
}

/// The files themselves already stand in the list. Keep just the other names and how many entries there were.
#[derive(Debug)]
struct Contents {
    path: ProjectPath,
    folders: Vec<String>,
    count: usize,
}

/// Where somebody asks for files: at the path of one, or in a folder, whose path has a slash at the end. The paths begin at the
/// top and have their order, and none of them lies in another one.
#[derive(Debug, Default)]
struct Places(Vec<String>);

impl Places {
    fn new(mut all: Vec<String>) -> Self {
        all.sort_unstable();
        // Everything in a folder stands right behind it.
        all.dedup_by(|next, last| is_at(next, last));
        Self(all)
    }

    /// Does this file or folder lie at one of them?
    fn have(&self, path: &str) -> bool {
        let next = self.0.partition_point(|place| **place <= *path);
        next > 0 && is_at(path, &self.0[next - 1])
    }

    /// Does this folder lie at one of them, or does it lead to one? Here its path has no slash at the end.
    fn lead_into(&self, folder: &str) -> bool {
        self.have(folder) || {
            let inside = format!("{folder}/");
            let next = self.0.partition_point(|place| *place < inside);
            let next = self.0.get(next);
            next.is_some_and(|place| folder.is_empty() || place.starts_with(&inside))
        }
    }

    /// The numbers of those of these files that lie there.
    fn among(&self, files: &Paths) -> Vec<Range<usize>> {
        let numbers = |place: &String| {
            let first = files.find(|file| file < place.as_str());
            first..files.find_from(first, |file| is_at(file, place))
        };
        self.0.iter().map(numbers).collect()
    }
}

/// Is it this one of the [`Places`], or does it lie in it?
fn is_at(path: &str, place: &str) -> bool {
    let is_folder = place.is_empty() || place.ends_with('/');
    path == place || is_folder && path.starts_with(place)
}

impl Listed {
    pub(crate) fn names_in(&self, folder: &ProjectPath) -> Option<Vec<(String, bool)>> {
        let at = self
            .contents
            .binary_search_by(|known| known.path.cmp(folder))
            .ok()?;
        let known = &self.contents[at];
        let mut names = Vec::with_capacity(known.count);
        names.extend(known.folders.iter().map(|name| (name.clone(), true)));
        let begin = match folder.as_str() {
            "" => String::new(),
            path => format!("{path}/"),
        };
        let first = self
            .files
            .partition_point(|file| file.as_str() < begin.as_str());
        let mut rest = &self.files[first..];
        while let Some(file) = rest.first()
            && let Some(name) = file.as_str().strip_prefix(&begin)
        {
            if let Some(end) = name.find('/') {
                // All files below this child stand together.
                let child = &file.as_str()[..begin.len() + end + 1];
                rest = &rest[rest.partition_point(|file| file.as_str().starts_with(child))..];
            } else {
                names.push((name.to_owned(), false));
                rest = &rest[1..];
            }
        }
        if names.len() != known.count {
            return None;
        }
        names.sort_unstable();
        Some(names)
    }
}

/// Lists these files and folders, or the whole project when none is given; with `everything` also what Git
/// ignores.
///
/// Links are not followed. Left out are packages in `node_modules` that Git does not track, and other
/// worktrees of the same repository, which have the same files once more.
///
/// Whoever wants the list to read all files of a language says so in `next`.
pub(crate) fn list(
    context: &Context,
    within: &[ProjectPath],
    everything: bool,
    next: Option<Language>,
) -> Result<Listed, Refusal> {
    let is_file = |path: &ProjectPath| context.root().absolute(path).is_file();
    if !within.is_empty() && within.iter().all(is_file) {
        // Nobody has to look for what has a name already.
        let mut files = within.to_vec();
        sort(&mut files);
        return Ok(Listed {
            files,
            ..Listed::default()
        });
    }
    let (files, mut folders): (Vec<_>, Vec<_>) = within.iter().cloned().partition(is_file);
    if within.is_empty() {
        folders.push(ProjectPath::root());
    }
    let walk = Walk::new(context, everything);
    let places = folders.iter().map(|folder| walk.begin(folder)).collect();
    walk.list(&folders, Places::new(places), files, next)
}

/// What the list of the whole project has at these places, which are files or folders. Nobody goes into another folder for that,
/// unless it leads there, so the list has a few more files that lie beside the way.
///
/// To begin in a folder itself is not the same: what lies above it can say that nothing in there counts, like a rule of Git
/// or another worktree.
///
/// Nothing when most files that Git tracks lie there. The list of all costs little more then, and whoever needs that later does
/// not look into the same folders twice.
pub(crate) fn list_at(
    context: &Context,
    places: &[ProjectPath],
) -> Result<Option<Listed>, Refusal> {
    let walk = Walk::new(context, false);
    let place = |place: &ProjectPath| match context.root().absolute(place).is_file() {
        true => format!("{}{}", walk.prefix, place.as_str()),
        false => walk.begin(place),
    };
    let places = Places::new(places.iter().map(place).collect());
    let count = |places: &Places| {
        let numbers = walk.index().map(|tracked| places.among(&tracked.files));
        let numbers = numbers.unwrap_or_default().into_iter();
        numbers.map(|some| some.len()).sum::<usize>()
    };
    if 2 * count(&places) > count(&Places::new(vec![walk.prefix.clone()])) {
        return Ok(None);
    }
    let listed = walk.list(&[ProjectPath::root()], places, Vec::new(), None);
    listed.map(Some)
}

/// What Git ignores there and a compiler reads all the same, see [`speaks_for_the_project`].
///
/// What was built can have more folders than all the rest. So nobody looks into them before somebody asks for this.
pub(crate) fn ignored(context: &Context, listed: &Listed) -> Result<Vec<ProjectPath>, Refusal> {
    let goes_into = |folder: &str| listed.places.lead_into(folder);
    let folders = listed.closed.iter().filter(|path| goes_into(path));
    let folders = folders.map(|path| Folder {
        path: path.clone(),
        rules: None,
        ignored: true,
        entries: None,
    });
    let seen = Walk::new(context, false).walk(folders.collect(), goes_into)?;
    let mut all = [listed.ignored.as_slice(), &seen.listed.ignored].concat();
    // Git tracks some of them all the same.
    all.retain(|path| listed.files.binary_search(path).is_err());
    sort(&mut all);
    Ok(all)
}

fn sort<T: Ord>(files: &mut Vec<T>) {
    files.sort_unstable();
    files.dedup();
}

/// Puts a few more files where they belong in a sorted list. To sort a long one again would compare all of its paths.
pub(crate) fn add<T: Ord>(files: &mut Vec<T>, mut more: Vec<T>) {
    sort(&mut more);
    more.retain(|path| files.binary_search(path).is_err());
    if more.is_empty() {
        return;
    }
    let mut all = Vec::with_capacity(files.len() + more.len());
    let mut rest = std::mem::take(files).into_iter();
    for path in more {
        let before = rest.as_slice().partition_point(|file| *file < path);
        all.extend(rest.by_ref().take(before));
        all.push(path);
    }
    all.extend(rest);
    *files = all;
}

/// Is this a file that the compiler of TypeScript reads for the whole project, although it was generated and Git
/// ignores it? Declarations can speak for everyone, and configs say which files belong together.
fn speaks_for_the_project(path: &str) -> bool {
    [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|end| path.ends_with(end))
        || is_config(path.rsplit('/').next().unwrap_or(path))
}

/// TypeScript looks for these in each folder.
fn is_config(name: &str) -> bool {
    ["tsconfig.json", "jsconfig.json"]
        .iter()
        .any(|config| name.eq_ignore_ascii_case(config))
}

/// The rules for ignored files in one folder, and those around it. The nearest one that fits decides.
struct Rules {
    list: Gitignore,
    /// How long the path of its folder is, with the slash behind it.
    at: usize,
    above: Option<Arc<Self>>,
}

impl Rules {
    /// Those that a user has for all repositories.
    fn of_user(at: usize) -> Arc<Self> {
        Arc::new(Self {
            list: Gitignore::of_user(),
            at,
            above: None,
        })
    }

    /// Adds the rules in a file, if there are any.
    fn read(self: Arc<Self>, file: &Path, at: usize) -> Arc<Self> {
        let list = Gitignore::read(file);
        if list.is_empty() {
            return self;
        }
        Arc::new(Self {
            list,
            at,
            above: Some(self),
        })
    }

    fn ignore(&self, path: &str, is_folder: bool) -> bool {
        let mut all = std::iter::successors(Some(self), |rules| rules.above.as_deref());
        all.find_map(|here| here.list.ignore(&path[here.at..], is_folder))
            .unwrap_or(false)
    }
}

/// A folder on the way.
struct Folder {
    /// From the top, without a slash at the end.
    path: String,
    /// None when everything is listed, or all of it is ignored.
    rules: Option<Arc<Rules>>,
    ignored: bool,
    /// How many entries it has, if somebody has asked.
    entries: Option<u32>,
}

/// A folder that the walk has come by.
struct Passed {
    /// From the top, with a slash at the end.
    path: String,
    /// Those for the files in it. None when all of them count.
    rules: Option<Arc<Rules>>,
    /// The numbers of its files, see [`Way`].
    files: Range<usize>,
}

impl Passed {
    /// Does a rule ignore this file, which lies in the folder? For one that Git tracks that says nothing.
    fn ignores(&self, path: &str) -> bool {
        let rules = self.rules.as_ref();
        rules.is_some_and(|rules| rules.ignore(path, false))
    }
}

/// All folders that the walk has come by. A file takes little room here, because there are as many as in the whole project.
#[derive(Default)]
struct Way {
    folders: Vec<Passed>,
    /// The names of the files. Those in one folder stand together, in their order.
    names: Paths,
    /// The state in which each file was, and nothing where only the file itself says that.
    states: Vec<Option<State>>,
}

impl Way {
    /// With room for all of these. A list that grows keeps up to twice as much as it needs.
    fn for_all<'w>(ways: impl Iterator<Item = &'w Self> + Clone) -> Self {
        let sum = |of: fn(&Self) -> usize| ways.clone().map(of).sum();
        Self {
            folders: Vec::with_capacity(sum(|way| way.folders.len())),
            names: Paths::with_capacity(sum(|way| way.names.len()), sum(|way| way.names.size())),
            states: Vec::with_capacity(sum(|way| way.states.len())),
        }
    }

    fn add(
        &mut self,
        path: String,
        rules: Option<Arc<Rules>>,
        mut files: Vec<(String, Option<State>)>,
    ) {
        files.sort_unstable_by(|(one, _), (other, _)| one.cmp(other));
        let first = self.names.len();
        for (name, state) in &files {
            self.names.push(name);
            self.states.push(*state);
        }
        let files = first..self.names.len();
        self.folders.push(Passed { path, rules, files });
    }

    fn append(&mut self, mut other: Self) {
        let before = self.names.len();
        self.names.append(&other.names);
        self.states.append(&mut other.states);
        for Passed { files, .. } in &mut other.folders {
            *files = before + files.start..before + files.end;
        }
        self.folders.append(&mut other.folders);
    }

    /// Goes through the files of all folders in the order of their paths. To sort the folders takes a tenth of the time that
    /// it takes to sort the files.
    fn in_order(mut self, mut take: impl FnMut(&[Passed], &str, Option<State>)) {
        let sorted = &mut self.folders;
        sorted.sort_unstable_by(|one, other| one.path.cmp(&other.path));
        // When the question names a folder and one in it, both sets of rules count.
        let visits = sorted.chunk_by(|one, other| one.path == other.path);
        // Those around the one at hand, each with the files that still come.
        let mut around: Vec<(&[Passed], Range<usize>)> = Vec::new();
        for next in visits.map(Some).chain([None]) {
            while let Some((folder, files)) = around.last_mut() {
                let inside = next.and_then(|next| next[0].path.strip_prefix(&folder[0].path));
                let is_before = |name: &str| inside.is_none_or(|inside| name < inside);
                while files.start < files.end && is_before(&self.names[files.start]) {
                    take(folder, &self.names[files.start], self.states[files.start]);
                    files.start += 1;
                }
                if inside.is_some() {
                    break;
                }
                around.pop();
            }
            around.extend(next.map(|folder| (folder, folder[0].files.clone())));
        }
    }
}

/// What a thread has seen on its way.
#[derive(Default)]
struct Seen {
    way: Way,
    /// Without [`files`](Listed::files).
    listed: Listed,
    repositories: Vec<(String, Repository)>,
    /// The folders with [`ATTRIBUTES`], with a slash behind.
    attributes: Vec<String>,
}

struct Walk<'a> {
    context: &'a Context,
    /// The top of the repository that the project belongs to, or the root of the project outside of one.
    /// Paths in this module begin there, because the rules above the root count as well.
    top: &'a Path,
    /// What leads from there to the root: nothing, or like `packages/app/`.
    prefix: String,
    /// The repository that it begins with.
    repository: Option<Repository>,
    /// What Git tracks in it. Nothing when nobody needs it or can read it.
    tracked: Option<&'a Tracked>,
    /// The number of the disk on which it begins. Only of one that says without opening them what lies in folders and
    /// what state the files have, see [`exact_disk`].
    disk: Option<u32>,
    everything: bool,
}

impl<'a> Walk<'a> {
    fn new(context: &'a Context, everything: bool) -> Self {
        let root = context.root().path();
        let (repository, top, prefix) = match Repository::around(root) {
            Some((repository, top, prefix)) => (Some(repository), top, prefix),
            None => (None, root, String::new()),
        };
        Self {
            context,
            top,
            prefix,
            repository,
            tracked: None,
            disk: exact_disk(top),
            everything,
        }
    }

    fn read_index(&mut self) {
        self.tracked = self.index();
    }

    fn index(&self) -> Option<&'a Tracked> {
        let is_asked = self.repository.is_some() && !self.everything;
        is_asked.then(|| self.context.tracked())?.map(Arc::as_ref)
    }

    /// Goes from these folders on to the `places`. `more`: files that somebody has named.
    fn list(
        mut self,
        from: &[ProjectPath],
        places: Places,
        mut more: Vec<ProjectPath>,
        next: Option<Language>,
    ) -> Result<Listed, Refusal> {
        let folders = from.iter().map(|folder| self.start(folder)).collect();
        let goes_into = |folder: &str| places.lead_into(folder);
        let has_much = |repository: &Repository| repository.index_size() > LONG;
        let seen = if !self.everything
            && !COUNTS_ENTRIES
            && self.repository.as_ref().is_some_and(has_much)
        {
            let (index, seen) = both(|| self.index(), || self.walk(folders, goes_into));
            self.tracked = index;
            seen
        } else {
            self.read_index();
            self.walk(folders, goes_into)
        };
        let Seen {
            way,
            listed: mut all,
            repositories,
            mut attributes,
        } = seen?;
        let is_tracked = self.repository.is_some() && !self.everything;
        if is_tracked && self.tracked.is_none() {
            all.open.push(self.without_index(""));
        }
        let nothing = Tracked::default();
        let tracked = self.tracked.unwrap_or(&nothing);
        let repository = self.repository.take().filter(|_| !tracked.blobs.is_empty());
        let packs = repository
            .filter(|_| self.finds_attributes(tracked, &places, &all.closed, &mut attributes))
            .map(|repository| {
                let (top, prefix) = (self.top.to_owned(), self.prefix.clone());
                Packs::new(repository, top, prefix, attributes)
            });
        let mut texts = Vec::new();
        let put = || texts = self.put_together(way, tracked, &places, &mut all, &mut more);
        if let (Some(packs), Some(next)) = (&packs, next) {
            // Nobody has to wait for them then.
            let is_next = |file: &&str| {
                let ending = file.rsplit_once('.').map(|(_, ending)| ending);
                ending.is_some_and(|ending| next.extensions().contains(&ending))
            };
            let count = || tracked.files.iter().filter(is_next).count();
            both(|| packs.open_for(count()), put);
        } else {
            put();
        }
        all.packs = packs.map(|packs| packs.with(texts));
        for (at, repository) in repositories.iter().filter(|_| !self.everything) {
            match repository.tracked(None) {
                Some(tracked) => {
                    self.add_missing(at, &tracked.files, &places, &all.files, &mut more);
                }
                None => all.open.push(self.without_index(at)),
            }
        }
        let more = parallel_with(&more, |(): &mut (), _, path| {
            // It can be deleted. And where the system does not care about upper and lower case, the disk
            // can have another spelling than Git: then the walk has found the file under that one.
            let root = self.context.root();
            let path = root.locate(path.as_str()).ok()?;
            root.absolute(&path).is_file().then_some(path)
        });
        add(&mut all.files, more);
        all.contents.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        all.open.sort_by(|one, other| one.path.cmp(&other.path));
        all.places = places;
        Ok(all)
    }

    /// How the paths of everything in a folder of the project begin, seen from the top.
    fn begin(&self, folder: &ProjectPath) -> String {
        match folder.as_str() {
            "" => self.prefix.clone(),
            path => format!("{}{path}/", self.prefix),
        }
    }

    /// Puts together what lies in the folders: what Git `tracked`, and of the others what no rule ignores. `missing` gets what
    /// Git tracks at one of these `places` and the walk has not come by.
    ///
    /// For files that are still in the state that Git knows this gives back which texts they have, and their size.
    fn put_together(
        &self,
        way: Way,
        Tracked { files, blobs, .. }: &Tracked,
        places: &Places,
        all: &mut Listed,
        missing: &mut Vec<ProjectPath>,
    ) -> Vec<(ProjectPath, Id, u32)> {
        let asked = places.among(files);
        let mut has_passed = |from: usize, to: usize| {
            let numbers = |some: &Range<usize>| some.start.max(from)..some.end.min(to);
            let numbers = asked.iter().flat_map(numbers);
            missing.extend(numbers.map(|number| self.project_path(&files[number])));
        };
        let mut next = files.find(|file| *file < *self.prefix);
        // The number that an unchanged file has among all, and that of its text. They get a list of their own when what the walk
        // has seen is gone, because this is where most memory is needed.
        let (mut next_blob, mut unchanged) = (0, Vec::with_capacity(blobs.len()));
        let mut path = String::new();
        all.files.reserve(way.names.len());
        way.in_order(|visits, name, state| {
            path.clear();
            path.extend([&visits[0].path, name]);
            let here = files.find_from(next, |file| *file < *path);
            if here > next {
                has_passed(next, here);
                next = here;
            }
            if files.get(next) == Some(&path) {
                while blobs
                    .get(next_blob)
                    .is_some_and(|(of, _)| (*of as usize) < next)
                {
                    next_blob += 1;
                }
                if let Some(&(of, blob)) = blobs.get(next_blob)
                    && of as usize == next
                    && Some(blob.state) == state
                {
                    unchanged.push((all.files.len() as u32, next_blob as u32));
                }
                all.files.push(self.project_path(&path));
                next += 1;
            } else if visits.iter().any(|folder| !folder.ignores(&path)) {
                all.files.push(self.project_path(&path));
            } else if speaks_for_the_project(&path) {
                all.ignored.push(self.project_path(&path));
            }
        });
        has_passed(next, files.len());
        let texts = unchanged.iter().map(|&(file, blob)| {
            let (_, blob) = blobs[blob as usize];
            (all.files[file as usize].clone(), blob.id, blob.state.size)
        });
        texts.collect()
    }

    /// Says what cannot be known without the index of the repository in this folder.
    fn without_index(&self, folder: &str) -> Open {
        let message = "Git's index cannot be read: files that it tracks although a rule ignores them \
            can be missing";
        let path = self.project_path(folder.trim_end_matches('/'));
        Open::file(path, Why::Unread, message)
    }

    /// Looks into these folders, and into those that lie in them, as far as `goes_into` takes them. It gets their paths.
    fn walk(
        &self,
        folders: Vec<Folder>,
        goes_into: impl Fn(&str) -> bool + Sync,
    ) -> Result<Seen, Refusal> {
        let look = |folder: Folder, seen: &mut Seen| match self.context.check() {
            Ok(()) => {
                let mut inner = self.look(&folder, seen);
                inner.retain(|inner| goes_into(&inner.path));
                inner
            }
            Err(_) => Vec::new(),
        };
        let parts = parallel_from(folders, look);
        let mut all = Seen {
            way: Way::for_all(parts.iter().map(|seen| &seen.way)),
            ..Seen::default()
        };
        for seen in parts {
            all.way.append(seen.way);
            all.listed.ignored.extend(seen.listed.ignored);
            all.listed.closed.extend(seen.listed.closed);
            all.listed.contents.extend(seen.listed.contents);
            all.listed.open.extend(seen.listed.open);
            all.repositories.extend(seen.repositories);
            all.attributes.extend(seen.attributes);
        }
        self.context.check()?;
        Ok(all)
    }

    /// The folder in which a walk begins, with the rules of all folders above it.
    fn start(&self, folder: &ProjectPath) -> Folder {
        let path = format!("{}{}", self.prefix, folder.as_str());
        let path = path.trim_end_matches('/').to_owned();
        let rules = (!self.everything).then(|| self.rules_above(&path));
        Folder {
            path,
            rules,
            ignored: false,
            entries: None,
        }
    }

    fn rules_above(&self, path: &str) -> Arc<Rules> {
        let mut rules = Rules::of_user(0);
        if let Some(repository) = &self.repository {
            rules = rules.read(&repository.exclude(), 0);
        }
        let mut at = 0;
        for name in path.split('/').filter(|name| !name.is_empty()) {
            rules = rules.read(&self.top.join(&path[..at]).join(".gitignore"), at);
            let end = at + name.len();
            if rules.ignore(&path[..end], true) {
                // Somebody asks about a folder that is ignored, like a project below a home folder that is
                // a repository itself. The rules that ignore it say nothing about what is in it.
                return Rules::of_user(0);
            }
            at = end + 1;
        }
        rules
    }

    /// Lists one folder, and gives those inside of it.
    fn look(&self, folder: &Folder, seen: &mut Seen) -> Vec<Folder> {
        let mut inner = Vec::new();
        let full = self.top.join(&folder.path);
        let begin = if folder.path.is_empty() {
            String::new()
        } else {
            format!("{}/", folder.path)
        };
        let known = if folder.ignored {
            None
        } else {
            self.only_tracked(folder, &full, &begin)
        };
        let entries = match known.map_or_else(|| self.all_in(&full, &folder.path), Ok) {
            Ok(entries) => entries,
            // What was there a moment ago and is gone now belongs to nobody.
            Err(error) if error.kind() == ErrorKind::NotFound => return inner,
            Err(error) => {
                if !folder.ignored {
                    let path = self.project_path(&folder.path);
                    let message = format!("cannot list {path}: {error}");
                    seen.listed
                        .open
                        .push(Open::file(path, Why::Unread, message));
                }
                return inner;
            }
        };
        let has = |name: &str| entries.iter().any(|entry| entry.name == name);
        if folder.ignored && (has("CACHEDIR.TAG") || has("pyvenv.cfg")) {
            // A cache, or the packages of Python.
            return inner;
        }
        let mut rules = folder.rules.clone();
        if has(".git")
            && !folder.path.is_empty()
            && let Some(other) = Repository::at(&full)
        {
            if let Some(own) = &self.repository
                && other.is_other_worktree_of(own)
            {
                return inner;
            }
            // A submodule or another repository has rules of its own, and those around it end here.
            rules = rules.map(|_| Rules::of_user(begin.len()).read(&other.exclude(), begin.len()));
            if !folder.ignored {
                seen.repositories.push((begin.clone(), other));
            }
        }
        if has(".gitignore") {
            rules = rules.map(|rules| rules.read(&full.join(".gitignore"), begin.len()));
        }
        // Nobody knows by the rest which files are missing in one that Git ignores.
        let is_kept = !self.everything && !folder.ignored;
        if is_kept
            && entries
                .iter()
                .all(|entry| entry.exact && entry.kind != Kind::Other)
        {
            let folders = entries.iter().filter(|entry| entry.kind == Kind::Folder);
            seen.listed.contents.push(Contents {
                path: self.project_path(&folder.path),
                folders: folders.map(|entry| entry.name.clone()).collect(),
                count: entries.len(),
            });
        }
        let mut files = Vec::new();
        for Entry {
            name,
            kind,
            exact,
            entries,
            state,
        } in entries
        {
            // On Windows and on most Macs the disk gives it out under any spelling.
            if name.eq_ignore_ascii_case(ATTRIBUTES) {
                seen.attributes.push(begin.clone());
            }
            let (is_folder, is_file) = (kind == Kind::Folder, kind == Kind::File);
            let is_skipped = name == "node_modules" && !self.everything;
            if STORES.contains(&name.as_str()) || (is_folder && is_skipped) {
                continue;
            }
            if is_file && exact && !folder.ignored {
                // Nobody has to ask the rules about a file that Git tracks.
                files.push((name, state));
                continue;
            }
            let path = format!("{begin}{name}");
            let ignored = folder.ignored
                || rules
                    .as_ref()
                    .is_some_and(|all| all.ignore(&path, is_folder));
            if is_folder && exact && ignored && !folder.ignored {
                seen.listed.closed.push(path);
            } else if is_folder && exact {
                inner.push(Folder {
                    path,
                    rules: rules.clone(),
                    ignored,
                    entries,
                });
            } else if !exact && !ignored && (is_folder || is_file) {
                let path = self.project_path(&path);
                let message = format!("the name of {path} is not Unicode");
                seen.listed
                    .open
                    .push(Open::file(path, Why::Unread, message));
            } else if exact
                && speaks_for_the_project(&path)
                && (is_file || is_config(&name) && full.join(&name).is_file())
            {
                // A link to a config counts like one.
                seen.listed.ignored.push(self.project_path(&path));
            }
        }
        if !files.is_empty() {
            seen.way.add(begin, rules, files);
        }
        inner
    }

    /// Adds what Git tracks in the repository in this folder and is not among the files, because a rule ignores it.
    fn add_missing(
        &self,
        folder: &str,
        tracked: &Paths,
        places: &Places,
        files: &[ProjectPath],
        missing: &mut Vec<ProjectPath>,
    ) {
        let first = self.project_path(folder);
        let first = files.partition_point(|file| *file < first);
        let mut files = files[first..].iter().peekable();
        for file in tracked.iter() {
            let file = format!("{folder}{file}");
            if places.have(&file) {
                let path = self.project_path(&file);
                while files.next_if(|found| **found < path).is_some() {}
                if files.peek() != Some(&&path) {
                    missing.push(path);
                }
            }
        }
    }

    /// Adds the folders above those of the walk to the ones with [`ATTRIBUTES`]. Is every such file there that Git tracks?
    /// For one that is not on the disk, Git takes what it has itself. Those in `closed` folders count only for files that
    /// lie there too, and none of these gets its text from Git.
    fn finds_attributes(
        &self,
        tracked: &Tracked,
        places: &Places,
        closed: &[String],
        folders: &mut Vec<String>,
    ) -> bool {
        let mut above = vec![""];
        for place in &places.0 {
            above.extend(place.match_indices('/').map(|(at, _)| &place[..=at]));
        }
        sort(&mut above);
        above.retain(|folder| self.top.join(folder).join(ATTRIBUTES).exists());
        folders.extend(above.into_iter().map(str::to_owned));
        sort(folders);
        let mut counting = tracked.attributes.iter().filter(|folder| {
            let is_closed = |closed: &String| {
                let inside = folder.strip_prefix(closed.as_str());
                inside.is_some_and(|inside| inside.starts_with('/'))
            };
            places.lead_into(folder.trim_end_matches('/')) && !closed.iter().any(is_closed)
        });
        counting.all(|folder| folders.binary_search(folder).is_ok())
    }

    /// What lies in a folder, when that is only what Git tracks. To open a folder costs more than to ask how many
    /// entries it has, and whether these few are there.
    fn only_tracked(&self, folder: &Folder, full: &Path, begin: &str) -> Option<Vec<Entry>> {
        let is_exact = |_: &&Tracked| COUNTS_ENTRIES && self.disk.is_some();
        let tracked = self.tracked.filter(is_exact)?;
        let mut entries = tracked_in(&tracked.files, begin)?;
        let count = match folder.entries {
            Some(count) => count,
            None => there(full)?.entries,
        };
        match usize::try_from(count).ok()?.checked_sub(entries.len())? {
            0 => {}
            1 if entries.iter().all(|entry| entry.name != PYCACHE) => {
                entries.insert(0, Entry::of(PYCACHE.to_owned(), Kind::Folder));
            }
            _ => return None,
        }
        for entry in &mut entries {
            let there = there(&full.join(&entry.name))?;
            if there.kind != entry.kind {
                return None;
            }
            entry.entries = Some(there.entries);
            entry.state = self.state(&there);
        }
        Some(entries)
    }

    /// Everything that lies in a folder, which has this path from the top on.
    fn all_in(&self, folder: &Path, path: &str) -> std::io::Result<Vec<Entry>> {
        let seen = || self.context.seen_in(path);
        let all = self.disk.and_then(|_| seen().or_else(|| inside(folder)));
        all.map_or_else(
            || read_folder(folder),
            |all| {
                // Where another disk begins, this says how many entries the folder has below that one.
                let entry = |(name, there): (String, There)| Entry {
                    state: self.state(&there),
                    ..Entry::of(name, there.kind)
                };
                Ok(all.into_iter().map(entry).collect())
            },
        )
    }

    /// The state of a file on this disk. Another one can have times that are not as exact.
    fn state(&self, there: &There) -> Option<State> {
        there.state.filter(|_| Some(there.disk) == self.disk)
    }

    fn project_path(&self, path: &str) -> ProjectPath {
        ProjectPath::of_disk(path.strip_prefix(&self.prefix).unwrap_or_default())
    }
}

/// What lies in a folder of these files, when these are few. The files have the order of their paths, and the folder has a
/// slash at the end.
fn tracked_in(files: &Paths, folder: &str) -> Option<Vec<Entry>> {
    let mut next = files.find(|file| file < folder);
    let mut entries = Vec::new();
    while let Some(path) = files.get(next).and_then(|file| file.strip_prefix(folder)) {
        if entries.len() == FEW {
            return None;
        }
        let (name, kind) = match path.split_once('/') {
            Some((name, _)) => (name, Kind::Folder),
            None => (path, Kind::File),
        };
        next = match kind {
            Kind::Folder => {
                let begin = &files[next][..folder.len() + name.len() + 1];
                files.find(|file| file < begin || file.starts_with(begin))
            }
            _ => next + 1,
        };
        entries.push(Entry::of(name.to_owned(), kind));
    }
    (!entries.is_empty()).then_some(entries)
}

struct Entry {
    name: String,
    kind: Kind,
    /// Is the name written like this on the disk? Not when it is no Unicode.
    exact: bool,
    /// See [`Folder::entries`].
    entries: Option<u32>,
    /// See [`Way::states`].
    state: Option<State>,
}

impl Entry {
    fn of(name: String, kind: Kind) -> Self {
        Self {
            name,
            kind,
            exact: true,
            entries: None,
            state: None,
        }
    }
}

fn read_folder(folder: &Path) -> std::io::Result<Vec<Entry>> {
    let entry = |entry: std::io::Result<std::fs::DirEntry>| {
        let entry = entry?;
        let (name, exact) = match entry.file_name().into_string() {
            Ok(name) => (name, true),
            Err(name) => (name.to_string_lossy().into_owned(), false),
        };
        let kind = entry.file_type()?;
        let kind = if kind.is_dir() {
            Kind::Folder
        } else if kind.is_file() {
            Kind::File
        } else {
            Kind::Other
        };
        Ok(Entry {
            exact,
            ..Entry::of(name, kind)
        })
    };
    std::fs::read_dir(folder)?.map(entry).collect()
}

/// A walk for whoever does not need all files: it goes only into some folders.
pub(crate) struct ShortWalk<'a>(Walk<'a>);

/// What it comes by: files, and the repositories inside with their paths and a slash behind them.
type Short = (Found<Vec<ProjectPath>>, Vec<(String, Repository)>);

impl<'a> ShortWalk<'a> {
    pub(crate) fn new(context: &'a Context) -> Self {
        Self(Walk::new(context, false))
    }

    /// The repository that the project belongs to, the folder in which it begins, and what leads from there to the root of
    /// the project: nothing, or like `packages/app/`.
    pub(crate) fn repository(&self) -> Option<(&Repository, &Path, &str)> {
        let Self(walk) = self;
        Some((walk.repository.as_ref()?, walk.top, &walk.prefix))
    }

    /// The files that Git would add in the root of the project and in the folders that `goes_into` takes. It gets the path of
    /// each folder that this comes by, from the top of the repository on.
    pub(crate) fn files(&self, goes_into: impl Fn(&str) -> bool + Sync) -> Result<Short, Refusal> {
        let Self(walk) = self;
        let seen = walk.walk(vec![walk.start(&ProjectPath::root())], goes_into)?;
        let mut files = Vec::new();
        seen.way.in_order(|visits, name, _| {
            let path = format!("{}{name}", visits[0].path);
            if !visits[0].ignores(&path) {
                files.push(walk.project_path(&path));
            }
        });
        Ok((Found::new(files, seen.listed.open), seen.repositories))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Root;
    use crate::git::Blob;
    use crate::testing::{Project, dice, git};

    /// What Git says about the files of a worktree.
    fn known_to_git(project: &Project, folder: &str) -> Vec<String> {
        let arguments = "ls-files -z --cached --others --exclude-standard";
        let text = git(project, folder, arguments);
        let mut files: Vec<_> = text.split_terminator('\0').map(str::to_owned).collect();
        files.sort();
        files.dedup();
        files
    }

    /// The same without what is gone, and in the spelling of the disk.
    fn known_to_git_and_there(project: &Project) -> Vec<String> {
        let files = known_to_git(project, "");
        let there = files
            .iter()
            .filter_map(|file| project.root().locate(file).ok());
        let mut files: Vec<_> = there
            .filter(|file| project.root().absolute(file).is_file())
            .map(|file| file.to_string())
            .collect();
        files.sort();
        files.dedup();
        files
    }

    fn list_in(context: &Context) -> Vec<String> {
        let listed = list(context, &[], false, None).unwrap();
        assert_eq!(listed.open, []);
        names(&listed.files)
    }

    fn names(files: &[ProjectPath]) -> Vec<String> {
        files.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_rules_count_without_git_too() {
        let project = Project::new(&[
            (".gitignore", "*.out\n/gen/\n!keep.out\n"),
            ("a.ts", ""),
            ("a.out", ""),
            ("keep.out", ""),
            ("gen/b.ts", ""),
            ("src/gen/c.ts", ""),
            ("src/.gitignore", "*.tmp\n!d.out\n"),
            ("src/d.out", ""),
            ("src/d.tmp", ""),
            ("node_modules/e/index.js", ""),
            (".github/f.yml", ""),
        ]);
        let expected = [
            ".github/f.yml",
            ".gitignore",
            "a.ts",
            "keep.out",
            "src/.gitignore",
            "src/d.out",
            "src/gen/c.ts",
        ];
        assert_eq!(list_in(&project.context()), expected);
    }

    #[test]
    fn the_files_are_those_that_git_knows() {
        let project = Project::new(&[
            (".gitignore", "*.out\ngen/\nnode_modules/\n"),
            ("a.ts", ""),
            ("tracked.out", ""),
            ("other.out", ""),
            ("gen/tracked.ts", ""),
            ("gen/other.ts", ""),
            ("gen/deleted.ts", ""),
            ("node_modules/tracked/index.js", ""),
            ("node_modules/other/index.js", ""),
            ("private.txt", ""),
            ("new/größe.ts", ""),
        ]);
        git(&project, "", "init -q");
        project.write(".git/info/exclude", "private.txt\n");
        git(&project, "", "add .");
        let tracked = "tracked.out gen/tracked.ts gen/deleted.ts node_modules/tracked/index.js";
        git(&project, "", &format!("add -f {tracked}"));
        let gone = project.root().path().join("gen/deleted.ts");
        std::fs::remove_file(gone).unwrap();
        project.write("untracked.ts", "");

        let mut expected = known_to_git(&project, "");
        assert!(expected.contains(&"tracked.out".to_owned()));
        assert!(!expected.contains(&"private.txt".to_owned()));
        expected.retain(|file| file != "gen/deleted.ts");
        assert_eq!(list_in(&project.context()), expected);

        // The other forms that an index can have: version 3, version 4, and in two parts.
        for form in [
            "add -N -f other.out",
            "update-index --index-version 4",
            "update-index --split-index",
        ] {
            git(&project, "", form);
            let mut expected = known_to_git(&project, "");
            expected.retain(|file| file != "gen/deleted.ts");
            assert_eq!(list_in(&project.context()), expected, "{form}");
        }
    }

    /// Lines that nobody would write, in a hundred folders, and what Git makes of them.
    #[test]
    fn rules_mean_what_git_says() {
        const PIECES: &str =
            r"a|b|a|b|.|-|*|*|**|**/|/**|?|/|/|[a-b]|[!a]|[]a]|\|[[:alpha:]-]|{a,b}| ";
        let pieces: Vec<_> = PIECES.split('|').collect();
        let mut pick = dice(1);
        let project = Project::new(&[]);
        for number in 0..100 {
            let mut line = || {
                let not = if pick(4) == 0 { "!" } else { "" };
                let line: String = (0..=pick(5)).map(|_| pieces[pick(pieces.len())]).collect();
                // Before 2.52 Git says that `a**/b` fits `ab`.
                let plain = line.split(['*', '?', '[', '\\']).next().unwrap_or_default();
                let is_clear = plain.is_empty() || plain.ends_with('/');
                let is_clear = is_clear || !line[plain.len()..].starts_with("**");
                is_clear.then(|| format!("{not}{line}\n"))
            };
            let lines: String = std::iter::repeat_with(&mut line)
                .flatten()
                .take(4)
                .collect();
            project.write(&format!("{number}/.gitignore"), &lines);
            for folder in ["", "a/", "b/", "a.b/", "a/a/", "a/b/", "b/a/b/"] {
                for name in ["ab", "a-", "-b", ".a", "ba.b"] {
                    project.write(&format!("{number}/{folder}{name}"), "");
                }
            }
        }
        git(&project, "", "init -q");
        let (ours, theirs) = (list_in(&project.context()), known_to_git(&project, ""));
        let differs = |path: &&String| !(ours.contains(path) && theirs.contains(path));
        let first = ours.iter().chain(&theirs).find(differs);
        let rules = first.map(|path| {
            let folder = path.split('/').next().unwrap_or_default();
            let file = project.root().path().join(folder).join(".gitignore");
            (path, std::fs::read_to_string(file).unwrap())
        });
        assert_eq!(rules, None);
        assert!(ours.is_sorted());
        // Neither all nor nothing.
        assert!((1000..3000).contains(&ours.len()), "{}", ours.len());
    }

    /// What happens in a worktree, and Git has not been told.
    #[test]
    fn folders_with_nothing_but_what_git_tracks() {
        let folders = [
            "same", "more", "ignored", "less", "other", "empty", "inside", "outside", "case",
            "run", "twice",
        ];
        let project = Project::new(&[(".gitignore", "*.out\n")]);
        let path = |path: &str| project.root().path().join(path);
        for folder in folders {
            for file in ["a.ts", "b/c.ts", "b/d/e.ts"] {
                project.write(&format!("{folder}/{file}"), "");
            }
        }
        for number in 0..=FEW {
            project.write(&format!("many/{number}.ts"), "");
        }
        project.write("twice/__pycache__/a.py", "");
        git(&project, "", "init -q");
        git(&project, "", "add .");
        project.write("more/new.ts", "");
        project.write("ignored/new.out", "");
        std::fs::remove_file(path("less/a.ts")).unwrap();
        std::fs::rename(path("other/a.ts"), path("other/new.ts")).unwrap();
        std::fs::create_dir(path("empty/new")).unwrap();
        std::fs::remove_file(path("inside/a.ts")).unwrap();
        project.write("inside/a.ts/new.ts", "");
        std::fs::remove_dir_all(path("outside/b")).unwrap();
        project.write("outside/b", "");
        std::fs::rename(path("case/a.ts"), path("case/A.ts")).unwrap();
        project.write("run/__pycache__/a.pyc", "");
        project.write("twice/new.ts", "");

        let context = project.context();
        assert_eq!(list_in(&context), known_to_git_and_there(&project));
        if COUNTS_ENTRIES {
            let mut walk = Walk::new(&context, false);
            walk.read_index();
            let is_known = |folder: &str| {
                let start = walk.start(&ProjectPath::of_disk(folder));
                let known = walk.only_tracked(&start, &path(folder), &format!("{folder}/"));
                known.is_some()
            };
            let all = folders.into_iter().chain(["many", "", "less/b", "gone"]);
            assert_eq!(
                all.filter(|folder| is_known(folder)).collect::<Vec<_>>(),
                ["same", "run", "less/b"]
            );
        }
    }

    /// The same by chance: who does not open every folder has to find what the others find.
    #[test]
    fn a_worktree_in_which_much_happens() {
        const FILES: [&str; 12] = [
            "a.ts",
            "b.ts",
            "c.out",
            "d",
            "e/a.ts",
            "e/f/a.ts",
            "g/a.out",
            "g/h/i/a.ts",
            "j/a.ts",
            "k.d.ts",
            "l",
            "node_modules/m/a.ts",
        ];
        let mut pick = dice(1);
        let project = Project::new(&[(".gitignore", "*.out\n/5/\n")]);
        for folder in 0..150 {
            for file in FILES {
                if pick(3) > 0 {
                    project.write(&format!("{folder}/{file}"), "");
                }
            }
            if pick(6) == 0 {
                project.write(&format!("{folder}/.gitignore"), "k.d.ts\n!g/\n/e\n");
            }
        }
        git(&project, "", "init -q");
        git(&project, "", "add .");
        git(&project, "", "add -f 5 7");
        for folder in 0..150 {
            for _ in 0..pick(4) {
                let file = format!("{folder}/{}", FILES[pick(FILES.len())]);
                let path = project.root().path().join(&file);
                let below = path.parent().unwrap();
                // What is new in there we do not list.
                match pick(if file.contains("node_modules") { 4 } else { 6 }) {
                    0 | 1 => drop(std::fs::remove_file(&path)),
                    2 => drop(std::fs::remove_dir_all(below)),
                    3 => drop(std::fs::create_dir_all(&path)),
                    4 => drop(std::fs::rename(
                        &path,
                        below.join(["A.ts", "z.ts"][pick(2)]),
                    )),
                    _ if below.is_file() || path.is_dir() => {}
                    _ => project.write(&file, "new"),
                }
            }
        }
        let context = project.context();
        let mut slow = Walk::new(&context, false);
        slow.disk = None;
        let whole = Places::new(vec![String::new()]);
        let (slow, quick) = (
            slow.list(&[ProjectPath::root()], whole, Vec::new(), None)
                .unwrap(),
            list(&context, &[], false, None).unwrap(),
        );
        assert_eq!(names(&quick.files), names(&slow.files));
        let ignored = |listed: &Listed| names(&ignored(&context, listed).unwrap());
        assert_eq!(ignored(&quick), ignored(&slow));
        // Whoever asks for some places gets the same there.
        for count in 1..20 {
            let mut places = Vec::new();
            for _ in 0..count {
                let place = ["", "/e", "/g/h", "/a.ts", "/node_modules"][pick(5)];
                places.push(ProjectPath::of_disk(&format!("{}{place}", pick(150))));
            }
            let there = |files: Vec<String>| {
                let is_there = |file: &String| {
                    let file = ProjectPath::of_disk(file);
                    places.iter().any(|place| file.is_within(place))
                };
                files.into_iter().filter(is_there).collect::<Vec<_>>()
            };
            let part = list_at(&context, &places).unwrap().unwrap();
            assert_eq!(there(names(&part.files)), there(names(&quick.files)));
            assert_eq!(there(ignored(&part)), there(ignored(&quick)));
        }
        assert_eq!(quick.open, slow.open);
        assert_eq!(names(&quick.files), known_to_git_and_there(&project));
        assert!(all_known_folders(&project, &quick).len() > 100);
    }

    /// The folders of which the list says everything. It has to be what lies there.
    fn all_known_folders(project: &Project, listed: &Listed) -> Vec<String> {
        let (mut known, mut waiting) = (Vec::new(), vec![String::new()]);
        while let Some(folder) = waiting.pop() {
            let mut names = Vec::new();
            for entry in std::fs::read_dir(project.root().path().join(&folder)).unwrap() {
                let entry = entry.unwrap();
                let name = entry.file_name().into_string().unwrap();
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    waiting.push(
                        format!("{folder}/{name}")
                            .trim_start_matches('/')
                            .to_owned(),
                    );
                }
                names.push((name, kind.is_dir()));
            }
            names.sort_unstable();
            if let Some(said) = listed.names_in(&ProjectPath::new(&folder).unwrap()) {
                assert_eq!(said, names, "{folder}");
                known.push(folder);
            }
        }
        known.sort_unstable();
        known
    }

    #[test]
    fn folders_of_which_the_list_says_everything() {
        let project = Project::new(&[
            (".gitignore", "*.out\n/closed/\n/env/\n"),
            ("all/a.ts", ""),
            ("all/inner/b.ts", ""),
            ("all.ts", ""),
            ("closed/tracked/c.ts", ""),
            ("closed/tracked/new.ts", ""),
            ("env/d.ts", ""),
            ("half/e.out", ""),
            ("half/f.ts", ""),
            ("half/inner/g.ts", ""),
            ("nothing/h.out", ""),
            ("packages/i.ts", ""),
            ("packages/node_modules/j/index.js", ""),
        ]);
        std::fs::create_dir(project.root().path().join("empty")).unwrap();
        git(&project, "", "init -q");
        git(&project, "", "add -f closed/tracked/c.ts");
        let context = project.context();
        let reader = context.reader();
        assert_eq!(reader.names_in(&ProjectPath::root()), None);
        let known = all_known_folders(&project, context.listed().unwrap());
        assert_eq!(
            known,
            ["", "all", "all/inner", "empty", "half/inner", "packages"]
        );
        for (folder, names) in [
            ("all", Some(vec![("a.ts", false), ("inner", true)])),
            (
                "packages",
                Some(vec![("i.ts", false), ("node_modules", true)]),
            ),
            ("empty", Some(vec![])),
            ("all/a.ts", None),
            ("gone", None),
        ] {
            let folder = ProjectPath::new(folder).unwrap();
            let owned = |(name, is_folder): (&str, bool)| (name.to_owned(), is_folder);
            let names = names.map(|names| names.into_iter().map(owned).collect());
            assert_eq!(reader.names_in(&folder), names, "{folder}");
        }
    }

    /// Whoever looks at each place says the same about files, and about folders that lead there.
    #[test]
    fn places_in_a_project() {
        const NAMES: [&str; 5] = ["a", "a-", "a.b", "ab", "b"];
        let mut pick = dice(1);
        for _ in 0..500 {
            let mut path = |end: &str| {
                let names = (0..=pick(3)).map(|_| NAMES[pick(NAMES.len())]);
                names.collect::<Vec<_>>().join("/") + end
            };
            let mut asked: Vec<_> = (0..3).map(|_| path("/")).collect();
            asked.push(path("/f.ts"));
            let mut files: Vec<_> = (0..12).map(|_| path("/f.ts")).collect();
            sort(&mut files);
            let places = Places::new(asked.clone());
            let is_asked = |path: &str| asked.iter().any(|place| is_at(path, place));
            for file in &files {
                assert_eq!(places.have(file), is_asked(file), "{asked:?} {file}");
                for (at, _) in file.match_indices('/') {
                    let folder = &file[..=at];
                    let leads = asked.iter().any(|place| place.starts_with(folder));
                    let expected = leads || is_asked(folder);
                    assert_eq!(
                        places.lead_into(&file[..at]),
                        expected,
                        "{asked:?} {folder}"
                    );
                }
            }
            assert!(places.lead_into(""));
            let paths: Paths = files.iter().map(String::as_str).collect();
            let among = places.among(&paths).into_iter().flatten();
            let among: Vec<_> = among.map(|number| files[number].clone()).collect();
            files.retain(|file| is_asked(file));
            assert_eq!(among, files, "{asked:?}");
        }
        assert!(Places::new(vec![String::new()]).have("a/f.ts"));
    }

    #[test]
    fn places_that_somebody_asks_for() {
        let project = Project::new(&[
            (".gitignore", "/gen/\n"),
            ("a.ts", ""),
            ("gen/types/b.d.ts", ""),
            ("gen/types/c.ts", ""),
            ("gen/other/d.d.ts", ""),
            ("lib/e.ts", ""),
            ("lib/in/f.ts", ""),
            ("lib/other/g.ts", ""),
            ("other/h.ts", ""),
        ]);
        git(&project, "", "init -q");
        let at = |places: &[&str]| {
            let context = project.context();
            let places = places.iter().map(|place| ProjectPath::new(place).unwrap());
            let found = context.files_at(&places.collect::<Vec<_>>()).unwrap();
            assert!(!context.is_listed());
            let Found::Complete(files) = found? else {
                panic!("everything can be read");
            };
            Some(names(files.items()))
        };
        let top = [".gitignore", "a.ts"].map(str::to_owned).to_vec();
        let with = |more: &[&str]| {
            let mut all = [
                &top[..],
                &more.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ];
            all.sort_unstable();
            Some(all.concat())
        };
        // What lies beside the way comes along, and nobody has looked into `other`.
        assert_eq!(at(&["a.ts"]), with(&[]));
        assert_eq!(at(&["lib/in", "gone"]), with(&["lib/e.ts", "lib/in/f.ts"]));
        assert_eq!(at(&["lib/e.ts"]), with(&["lib/e.ts"]));
        assert_eq!(at(&["gen/types"]), with(&["gen/types/b.d.ts"]));
        assert_eq!(at(&["gone", "gone/too"]), Some(Vec::new()));
        // Somebody should list everything then.
        assert_eq!(at(&["lib", ""]), None);
        let many: Vec<_> = (0..=100).map(|number| format!("{number}")).collect();
        let many: Vec<_> = many.iter().map(String::as_str).collect();
        assert_eq!(at(&many), None);
        // Of six files that Git tracks three lie in `lib`, and one in `other`.
        git(&project, "", "add -A");
        assert!(at(&["lib"]).is_some());
        assert_eq!(at(&["lib", "other"]), None);
    }

    #[test]
    fn folders_of_a_part_that_is_listed() {
        let project = Project::new(&[
            ("part/in/a.ts", ""),
            ("part/b.d.ts", ""),
            ("other/c.ts", ""),
        ]);
        project.write(".gitignore", "*.d.ts\n");
        git(&project, "", "init -q");
        let context = project.context();
        let reader = context.reader();
        let folder = |path| ProjectPath::new(path).unwrap();
        let files = context.files_at(&[folder("part")]).unwrap().unwrap();
        assert_eq!(files.map(|files| files.len()), Found::new(3, vec![]));
        assert_eq!(
            reader.names_in(&folder("part/in")),
            Some(vec![("a.ts".to_owned(), false)])
        );
        // The way there begins at the root.
        let top = reader.names_in(&folder("")).unwrap().into_iter();
        let top: Vec<_> = top.map(|(name, _)| name).collect();
        assert_eq!(top, [".git", ".gitignore", "other", "part"]);
        // Git ignores a file in the first one, and nobody has looked into the other.
        for path in ["part", "other"] {
            assert_eq!(reader.names_in(&folder(path)), None, "{path}");
        }
        assert!(!context.is_listed());
    }

    /// `a-b/c` stands before `a/b`, and `a.ts` between them: a sign can come before the one that ends the name of a folder.
    #[test]
    fn folders_and_files_have_one_order() {
        const NAMES: [&str; 7] = ["a", "a-", "a.b", "a b", "ab", "b", "\u{e4}"];
        let mut pick = dice(1);
        for _ in 0..500 {
            let mut path = || {
                let names = (0..=pick(3)).map(|_| NAMES[pick(NAMES.len())]);
                names.collect::<Vec<_>>().join("/")
            };
            let mut files: Vec<_> = std::iter::repeat_with(&mut path).take(12).collect();
            sort(&mut files);
            // Nothing is a file and a folder.
            let all = files.clone();
            files.retain(|file| {
                !all.iter()
                    .any(|other| other.starts_with(&format!("{file}/")))
            });
            let mut folders: Vec<(String, Vec<_>)> = Vec::new();
            for (number, file) in files.iter().enumerate() {
                let (path, name) = file.split_at(file.rfind('/').map_or(0, |at| at + 1));
                let state = State {
                    changed: [0; 2],
                    written: [0; 2],
                    number: number as u32,
                    size: 0,
                };
                let file = (name.to_owned(), Some(state));
                match folders.iter_mut().find(|(folder, _)| folder == path) {
                    Some((_, files)) => files.insert(0, file),
                    None => folders.push((path.to_owned(), vec![file])),
                }
            }
            for from in 0..folders.len() {
                let to = pick(folders.len());
                folders.swap(from, to);
            }
            // Somebody has asked for a folder and for the one around it.
            folders.push(folders[pick(folders.len())].clone());
            // Two threads have come by them.
            let mut ways = [Way::default(), Way::default()];
            for (path, files) in folders {
                ways[pick(2)].add(path, None, files);
            }
            let [mut way, other] = ways;
            way.append(other);
            let mut found = Vec::new();
            way.in_order(|folder, name, state| {
                assert_eq!(state.unwrap().number as usize, found.len());
                found.push(format!("{}{name}", folder[0].path));
            });
            assert_eq!(found, files);
        }
    }

    #[test]
    fn an_untracked_file_moves_the_numbers_of_unchanged_files() {
        let project = Project::new(&[]);
        let context = project.context();
        let walk = Walk::new(&context, false);
        let state = State {
            changed: [1; 2],
            written: [1; 2],
            number: 0,
            size: 4,
        };
        let tracked = Tracked {
            files: Arc::new(["b", "c"].into_iter().collect()),
            blobs: vec![
                (0, Blob { id: [1; 20], state }),
                (1, Blob { id: [2; 20], state }),
            ],
            ..Tracked::default()
        };
        let mut way = Way::default();
        let files = ["a", "b", "c"].map(|name| (name.to_owned(), Some(state)));
        way.add(String::new(), None, files.into());
        let texts = walk.put_together(
            way,
            &tracked,
            &Places::new(vec![String::new()]),
            &mut Listed::default(),
            &mut Vec::new(),
        );
        assert_eq!(
            texts,
            [
                (ProjectPath::of_disk("b"), [1; 20], 4),
                (ProjectPath::of_disk("c"), [2; 20], 4),
            ]
        );
    }

    #[test]
    fn an_index_that_nobody_can_read() {
        let project = Project::new(&[("a.ts", ""), (".git/HEAD", ""), (".git/index", "DIRC")]);
        let listed = list(&project.context(), &[], false, None).unwrap();
        assert_eq!(names(&listed.files), ["a.ts"]);
        assert_eq!(listed.open.len(), 1);
    }

    #[test]
    fn a_project_below_the_top_of_its_repository() {
        let project = Project::new(&[
            (".gitignore", "*.out\n/app/gen\n"),
            ("app/a.ts", ""),
            ("app/a.out", ""),
            ("app/tracked.out", ""),
            ("app/gen/b.ts", ""),
            ("app/.gitignore", "*.tmp\n"),
            ("app/b.tmp", ""),
            ("lib/tracked.out", ""),
        ]);
        git(&project, "", "init -q");
        git(&project, "", "add -f app/tracked.out lib/tracked.out");
        let root = Root::open(&project.root().path().join("app")).unwrap();
        let expected = known_to_git(&project, "app");
        assert_eq!(expected, [".gitignore", "a.ts", "tracked.out"]);
        assert_eq!(list_in(&project.context_in(root)), expected);
    }

    #[test]
    fn a_project_that_the_repository_around_it_ignores() {
        let project = Project::new(&[
            (".gitignore", "*\n"),
            ("work/app/.gitignore", "*.out\n"),
            ("work/app/a.ts", ""),
            ("work/app/a.out", ""),
        ]);
        git(&project, "", "init -q");
        let root = Root::open(&project.root().path().join("work/app")).unwrap();
        assert_eq!(list_in(&project.context_in(root)), [".gitignore", "a.ts"]);
    }

    #[test]
    fn other_repositories_inside() {
        let project = Project::new(&[
            (".gitignore", "*.out\n"),
            ("a.ts", ""),
            ("sub/.gitignore", "*.tmp\n"),
            ("sub/b.ts", ""),
            ("sub/b.out", ""),
            ("sub/b.tmp", ""),
            ("sub/src/a.out", ""),
            ("sub/tracked.tmp", ""),
        ]);
        git(&project, "", "init -q");
        git(&project, "sub", "init -q");
        git(&project, "sub", "add -f tracked.tmp");
        git(&project, "", "add a.ts");
        git(&project, "", "commit -q -m a --no-verify --no-gpg-sign");
        // Another worktree has the same files again.
        git(&project, "", "worktree add -q trees/one");
        let expected = [
            ".gitignore",
            "a.ts",
            "sub/.gitignore",
            "sub/b.out",
            "sub/b.ts",
            "sub/src/a.out",
            "sub/tracked.tmp",
        ];
        assert_eq!(list_in(&project.context()), expected);
        // Entering sub through its parent starts new rules. Starting in sub/src also sees the outer *.out rule.
        let mut within = [ProjectPath::root(), ProjectPath::of_disk("sub/src")];
        for _ in 0..2 {
            let listed = list(&project.context(), &within, false, None).unwrap();
            assert_eq!(names(&listed.files), expected);
            within.reverse();
        }
        // And seen from there, it is a project like every other.
        let root = Root::open(&project.root().path().join("trees/one")).unwrap();
        assert_eq!(list_in(&project.context_in(root)), ["a.ts"]);
    }

    #[test]
    fn what_a_compiler_reads_although_git_ignores_it() {
        let project = Project::new(&[
            (".gitignore", ".nuxt/\n*.gen.d.ts\nnode_modules/\n.venv/\n"),
            ("a.d.ts", ""),
            ("b.gen.d.ts", ""),
            (".nuxt/types/c.d.mts", ""),
            (".nuxt/c.ts", ""),
            (".nuxt/tsconfig.json", ""),
            (".nuxt/tsconfig.app.json", ""),
            (".nuxt/types/tracked.d.ts", ""),
            ("node_modules/d/index.d.ts", ""),
            (".venv/pyvenv.cfg", ""),
            (".venv/lib/e.d.ts", ""),
        ]);
        git(&project, "", "init -q");
        git(&project, "", "add -f .nuxt/types/tracked.d.ts");
        let context = project.context();
        // Nobody has to look into these for the rest.
        let own = [".gitignore", ".nuxt/types/tracked.d.ts", "a.d.ts"];
        assert_eq!(list_in(&context), own);
        let mut closed = list(&context, &[], false, None).unwrap().closed;
        closed.sort();
        assert_eq!(closed, [".nuxt", ".venv"]);
        let Ok(Found::Complete(files)) = context.files() else {
            panic!("everything can be read");
        };
        let ignored = |path: &&ProjectPath| context.is_ignored(path);
        let ignored: Vec<_> = files.items().iter().filter(ignored).cloned().collect();
        let expected = [".nuxt/tsconfig.json", ".nuxt/types/c.d.mts", "b.gen.d.ts"];
        assert_eq!(names(&ignored), expected);
        assert_eq!(files.items().len(), expected.len() + own.len());
        assert!(files.items().is_sorted());
    }

    #[test]
    fn only_some_places() {
        let project = Project::new(&[
            (".gitignore", "gen/\n*.out\n"),
            ("src/a.ts", ""),
            ("src/a.out", ""),
            ("src/deep/b.ts", ""),
            ("gen/c.ts", ""),
            ("gen/c.out", ""),
        ]);
        let context = project.context();
        let within = |paths: &[&str], everything| {
            let paths: Vec<_> = paths
                .iter()
                .map(|path| ProjectPath::of_disk(path))
                .collect();
            names(&list(&context, &paths, everything, None).unwrap().files)
        };
        assert_eq!(within(&["src"], false), ["src/a.ts", "src/deep/b.ts"]);
        assert_eq!(within(&["src/deep", "src/a.out", "src"], false).len(), 3);
        let files = ["src/a.ts", "gen/c.out", "src/a.ts"];
        assert_eq!(within(&files, false), ["gen/c.out", "src/a.ts"]);
        // Who names an ignored folder wants to see it.
        assert_eq!(within(&["gen"], false), ["gen/c.out", "gen/c.ts"]);
        assert_eq!(within(&[], true).len(), 6);
    }

    #[cfg(unix)]
    #[test]
    fn links_and_closed_folders() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let project = Project::new(&[("a.ts", ""), ("closed/b.ts", "")]);
        let root = project.root().path();
        symlink("a.ts", root.join("link.ts")).unwrap();
        symlink("a.ts", root.join("tsconfig.json")).unwrap();
        symlink("gone", root.join("jsconfig.json")).unwrap();
        symlink(".", root.join("again")).unwrap();
        let allow = |mode| std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(root.join("closed"), allow(0)).unwrap();
        let listed = list(&project.context(), &[], false, None).unwrap();
        std::fs::set_permissions(root.join("closed"), allow(0o700)).unwrap();
        // Only the disk knows where the links lead to.
        assert_eq!(listed.names_in(&ProjectPath::root()), None);
        // Whoever is allowed everything, like root in a container, can list it all the same.
        if names(&listed.files) != ["a.ts", "closed/b.ts"] {
            assert_eq!(names(&listed.files), ["a.ts"]);
            assert_eq!(listed.open[0].path.as_str(), "closed");
        }
        assert_eq!(names(&listed.ignored), ["tsconfig.json"]);
    }
}
