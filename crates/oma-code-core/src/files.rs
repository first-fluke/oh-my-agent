//! Which files a project has.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use crate::attributes::ATTRIBUTES;
use crate::git::{Blob, Repository, Tracked};
use crate::gitignore::Gitignore;
use crate::packs::Packs;
use crate::system::{COUNTS_ENTRIES, Kind, State, There, exact_disk, inside, there};
use crate::threads::parallel_from;
use crate::{Context, Found, Open, ProjectPath, Refusal, Why};

/// Where version control keeps its own data: no files of the project.
const STORES: [&str; 4] = [".git", ".hg", ".jj", ".svn"];

/// To ask for so many files one by one costs as much as to open their folder.
const FEW: usize = 10;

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
    /// Folders and files that could not be looked at.
    pub(crate) open: Vec<Open>,
    /// What texts Git has for them, where it costs much to open a file.
    pub(crate) packs: Option<Packs>,
}

/// Lists these files and folders, or the whole project when none is given; with `everything` also what Git
/// ignores.
///
/// Links are not followed. Left out are packages in `node_modules` that Git does not track, and other
/// worktrees of the same repository, which have the same files once more.
pub(crate) fn list(
    context: &Context,
    within: &[ProjectPath],
    everything: bool,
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
    Walk::new(context, everything).list(within)
}

/// What Git ignores in the whole project and a compiler reads all the same, see [`speaks_for_the_project`].
///
/// What was built can have more folders than all the rest. So nobody looks into them before somebody asks for this.
pub(crate) fn ignored(context: &Context, listed: &Listed) -> Result<Vec<ProjectPath>, Refusal> {
    let folders = listed.closed.iter().map(|path| Folder {
        path: path.clone(),
        rules: None,
        ignored: true,
        entries: None,
    });
    let seen = Walk::new(context, false).walk(folders.collect())?;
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

/// A file, and the state in which it was when the walk came by. Nothing where only the file itself says that.
type Passed = (ProjectPath, Option<State>);

/// What a thread has seen on its way.
#[derive(Default)]
struct Seen {
    files: Vec<Passed>,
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
    tracked: Option<Tracked>,
    /// The number of the disk on which it begins. Only of one that says without opening them what lies in folders and
    /// what state the files have, see [`exact_disk`].
    disk: Option<u32>,
    everything: bool,
}

impl<'a> Walk<'a> {
    fn new(context: &'a Context, everything: bool) -> Self {
        let root = context.root().path();
        let found = root
            .ancestors()
            .find_map(|folder| Some((folder, Repository::at(folder)?)));
        let top = found.as_ref().map_or(root, |(top, _)| top);
        let inside = root.strip_prefix(top).unwrap_or(Path::new(""));
        let prefix: String = inside
            .iter()
            .flat_map(|name| [name.to_string_lossy(), "/".into()])
            .collect();
        let repository = found.map(|(_, repository)| repository);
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
        let repository = self.repository.as_ref().filter(|_| !self.everything);
        let inside = self.disk.map(|_| self.prefix.as_str());
        self.tracked = repository.and_then(|repository| repository.tracked(inside));
    }

    fn list(mut self, within: &[ProjectPath]) -> Result<Listed, Refusal> {
        self.read_index();
        let whole = [ProjectPath::root()];
        let within = if within.is_empty() { &whole } else { within };
        let is_file = |path: &&ProjectPath| self.context.root().absolute(path).is_file();
        let (files, folders): (Vec<_>, Vec<_>) = within.iter().partition(is_file);
        let folders = folders.into_iter().map(|folder| self.start(folder));
        let Seen {
            files: mut passed,
            listed: mut all,
            repositories,
            mut attributes,
        } = self.walk(folders.collect())?;
        passed.extend(files.into_iter().map(|path| (path.clone(), None)));
        passed.sort_unstable_by(|(one, _), (other, _)| one.cmp(other));
        passed.dedup_by(|(one, _), (other, _)| one == other);
        all.open.sort_by(|one, other| one.path.cmp(&other.path));
        if !self.everything {
            if let Some(repository) = self.repository.take() {
                let tracked = self.tracked.take();
                let is_sure = tracked.as_ref().filter(|tracked| !tracked.blobs.is_empty());
                let is_sure = is_sure.is_some_and(|tracked| {
                    self.finds_attributes(tracked, within, &all.closed, &mut attributes)
                });
                let texts = self.add_tracked("", tracked, within, &mut passed, &mut all.open);
                all.packs = is_sure.then(|| {
                    let (top, prefix) = (self.top.to_owned(), self.prefix.clone());
                    Packs::new(repository, top, prefix, texts, attributes)
                });
            }
            for (at, repository) in &repositories {
                let tracked = repository.tracked(None);
                self.add_tracked(at, tracked, within, &mut passed, &mut all.open);
            }
        }
        all.files = passed.into_iter().map(|(path, _)| path).collect();
        Ok(all)
    }

    /// Looks into these folders, and into those that lie in them.
    fn walk(&self, folders: Vec<Folder>) -> Result<Seen, Refusal> {
        let look = |folder: Folder, seen: &mut Seen| match self.context.check() {
            Ok(()) => self.look(&folder, seen),
            Err(_) => Vec::new(),
        };
        let mut all = Seen::default();
        for seen in parallel_from(folders, look) {
            all.files.extend(seen.files);
            all.listed.ignored.extend(seen.listed.ignored);
            all.listed.closed.extend(seen.listed.closed);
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
        let entries = match known.map_or_else(|| self.all_in(&full), Ok) {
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
            let path = format!("{begin}{name}");
            let (is_folder, is_file) = (kind == Kind::Folder, kind == Kind::File);
            let is_skipped = name == "node_modules" && !self.everything;
            if STORES.contains(&name.as_str()) || (is_folder && is_skipped) {
                continue;
            }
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
            } else if is_file && !ignored {
                seen.files.push((self.project_path(&path), state));
            } else if exact
                && speaks_for_the_project(&path)
                && (is_file || is_config(&name) && full.join(&name).is_file())
            {
                // A link to a config counts like one.
                seen.listed.ignored.push(self.project_path(&path));
            }
        }
        inner
    }

    /// Adds the files that Git tracks although a rule ignores them. The walk has found all others. For those of them that
    /// are still in the state that Git knows this gives back which texts they have.
    fn add_tracked(
        &self,
        folder: &str,
        tracked: Option<Tracked>,
        within: &[ProjectPath],
        files: &mut Vec<Passed>,
        open: &mut Vec<Open>,
    ) -> Vec<(ProjectPath, Blob)> {
        let Some(tracked) = tracked else {
            let message = "Git's index cannot be read: files that it tracks although a rule ignores \
                them can be missing";
            let path = self.project_path(folder.trim_end_matches('/'));
            open.push(Open::file(path, Why::Unread, message));
            return Vec::new();
        };
        let mut texts = Vec::with_capacity(tracked.blobs.len());
        let mut more = Vec::new();
        // All of these have the order of the paths.
        let mut found = files.iter().peekable();
        let mut blobs = tracked.blobs.into_iter().peekable();
        for (number, file) in (0..).zip(tracked.files) {
            let blob = blobs.next_if(|(of, _)| *of == number);
            let Some(path) = self.inside(folder, file) else {
                continue;
            };
            while found
                .next_if(|(found, _)| found.as_str() < path.as_str())
                .is_some()
            {}
            if let Some((found, state)) = found.next_if(|(found, _)| found.as_str() == path) {
                let blob = blob.filter(|(_, blob)| *state == Some(blob.state));
                texts.extend(blob.map(|(_, blob)| (found.clone(), blob)));
            } else {
                more.push(ProjectPath::of_disk(&path));
            }
        }
        let more: Vec<_> = more
            .into_iter()
            .filter(|path| within.iter().any(|folder| path.is_within(folder)))
            // It can be deleted. And where the system does not care about upper and lower case, the disk
            // can have another spelling than Git: then the walk has found the file under that one.
            .filter_map(|path| self.context.root().locate(path.as_str()).ok())
            .filter(|path| self.context.root().absolute(path).is_file())
            .collect();
        if !more.is_empty() {
            files.extend(more.into_iter().map(|path| (path, None)));
            files.sort_unstable_by(|(one, _), (other, _)| one.cmp(other));
            files.dedup_by(|(one, _), (other, _)| one == other);
        }
        texts
    }

    /// The path in the project of a file in this folder, which begins at the top. Nothing for one outside of the project.
    fn inside(&self, folder: &str, file: String) -> Option<String> {
        match (folder, self.prefix.as_str()) {
            ("", "") => Some(file),
            ("", prefix) => file.strip_prefix(prefix).map(str::to_owned),
            (folder, prefix) => Some(format!("{}{file}", folder.strip_prefix(prefix)?)),
        }
    }

    /// Adds the folders above those of the walk to the ones with [`ATTRIBUTES`]. Is every such file there that Git tracks?
    /// For one that is not on the disk, Git takes what it has itself. Those in `closed` folders count only for files that
    /// lie there too, and none of these gets its text from Git.
    fn finds_attributes(
        &self,
        tracked: &Tracked,
        within: &[ProjectPath],
        closed: &[String],
        folders: &mut Vec<String>,
    ) -> bool {
        let start = |path: &ProjectPath| match path.as_str() {
            "" => self.prefix.clone(),
            path => format!("{}{path}/", self.prefix),
        };
        let starts: Vec<_> = within.iter().map(start).collect();
        for start in &starts {
            let above = start.match_indices('/').map(|(at, _)| &start[..=at]);
            let above = std::iter::once("").chain(above);
            let has = |folder: &&str| self.top.join(folder).join(ATTRIBUTES).exists();
            folders.extend(above.filter(has).map(str::to_owned));
        }
        sort(folders);
        let names = tracked
            .files
            .iter()
            .filter_map(|file| file.strip_suffix(ATTRIBUTES));
        let mut counting = names.filter(|folder| {
            let is_there = |start: &String| folder.starts_with(start) || start.starts_with(folder);
            let is_closed = |closed: &String| {
                let inside = folder.strip_prefix(closed.as_str());
                inside.is_some_and(|inside| inside.starts_with('/'))
            };
            (folder.is_empty() || folder.ends_with('/'))
                && starts.iter().any(is_there)
                && !closed.iter().any(is_closed)
        });
        counting.all(|folder| {
            folders
                .binary_search_by(|known| known.as_str().cmp(folder))
                .is_ok()
        })
    }

    /// What lies in a folder, when that is only what Git tracks. To open a folder costs more than to ask how many
    /// entries it has, and whether these few are there.
    fn only_tracked(&self, folder: &Folder, full: &Path, begin: &str) -> Option<Vec<Entry>> {
        let tracked = self.tracked.as_ref();
        let tracked = tracked.filter(|_| COUNTS_ENTRIES && self.disk.is_some())?;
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

    /// Everything that lies in a folder.
    fn all_in(&self, folder: &Path) -> std::io::Result<Vec<Entry>> {
        let all = self.disk.and_then(|_| inside(folder));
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
fn tracked_in(files: &[String], folder: &str) -> Option<Vec<Entry>> {
    let mut rest = &files[files.partition_point(|file| file.as_str() < folder)..];
    let mut entries = Vec::new();
    while let Some(path) = rest.first().and_then(|file| file.strip_prefix(folder)) {
        if entries.len() == FEW {
            return None;
        }
        let (name, kind) = match path.split_once('/') {
            Some((name, _)) => (name, Kind::Folder),
            None => (path, Kind::File),
        };
        rest = &rest[match kind {
            Kind::Folder => {
                let begin = &rest[0][..folder.len() + name.len() + 1];
                rest.partition_point(|file| file.starts_with(begin))
            }
            _ => 1,
        }..];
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
    /// See [`Passed`].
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
        let look = |folder: Folder, seen: &mut Seen| match walk.context.check() {
            Ok(()) => {
                let mut inner = walk.look(&folder, seen);
                inner.retain(|inner| goes_into(&inner.path));
                inner
            }
            Err(_) => Vec::new(),
        };
        let (mut files, mut open, mut repositories) = (Vec::new(), Vec::new(), Vec::new());
        for seen in parallel_from(vec![walk.start(&ProjectPath::root())], look) {
            files.extend(seen.files.into_iter().map(|(path, _)| path));
            open.extend(seen.listed.open);
            repositories.extend(seen.repositories);
        }
        walk.context.check()?;
        Ok((Found::new(files, open), repositories))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Root;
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
        let listed = list(context, &[], false).unwrap();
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
        let (slow, quick) = (slow.list(&[]).unwrap(), list(&context, &[], false).unwrap());
        assert_eq!(names(&quick.files), names(&slow.files));
        let ignored = |listed: &Listed| names(&ignored(&context, listed).unwrap());
        assert_eq!(ignored(&quick), ignored(&slow));
        assert_eq!(quick.open, slow.open);
        assert_eq!(names(&quick.files), known_to_git_and_there(&project));
    }

    #[test]
    fn an_index_that_nobody_can_read() {
        let project = Project::new(&[("a.ts", ""), (".git/HEAD", ""), (".git/index", "DIRC")]);
        let listed = list(&project.context(), &[], false).unwrap();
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
            "sub/tracked.tmp",
        ];
        assert_eq!(list_in(&project.context()), expected);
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
        let mut closed = list(&context, &[], false).unwrap().closed;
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
            names(&list(&context, &paths, everything).unwrap().files)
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
        let listed = list(&project.context(), &[], false).unwrap();
        std::fs::set_permissions(root.join("closed"), allow(0o700)).unwrap();
        // Whoever is allowed everything, like root in a container, can list it all the same.
        if names(&listed.files) != ["a.ts", "closed/b.ts"] {
            assert_eq!(names(&listed.files), ["a.ts"]);
            assert_eq!(listed.open[0].path.as_str(), "closed");
        }
        assert_eq!(names(&listed.ignored), ["tsconfig.json"]);
    }
}
