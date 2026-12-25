//! Decides what a member's name means with few files.
//!
//! Most of a project has nothing to do with a question. So the compiler gets only the files with the name at
//! first, and [`Walk`] says which others the types there go through. With those it is asked again, then with
//! the packages on the way and the real library, and at last with the browser's part of that. What is certain
//! by then needs nothing else. The rest is left to the whole project, and so is everything as soon as too much is on
//! the way, or something that the walk does not follow.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use oma_code_core::{Language, ProjectPath, Refusal, Why, Word};

use crate::api::Failure;
use crate::cost;
use crate::doubt::MOVED;
use crate::judge::{Judge, Places, Verdict, members};
use crate::names::Names;
use crate::program::{Checker, Compiler, Handle, Level, Project};
use crate::references::{Around, Known, Search};
use crate::subject::Subject;
use crate::walk::{Behind, Lack, Walk};
use crate::{packages, pinned};

/// When more files than these have the name, or more others are on the way, or the way is longer, the whole
/// project costs less.
const MOST_FILES: usize = 200;
const MOST_ADDED: usize = 20;
const MOST_STEPS: usize = 2500;
/// The same for steps inside of packages.
const MOST_OUTSIDE: usize = 600;

/// A question about a member.
struct Narrow<'n, 'q> {
    search: &'n Search<'q>,
    around: Around<'q>,
    subject: &'n Subject,
    names: &'n Names,
}

/// Some files of one project with places that are open.
#[derive(Clone)]
struct Part {
    project: Project,
    places: Places,
    /// Keys of objects that say what some of these places mean.
    keys: Vec<Handle>,
    /// The files that hold there without an import: that of the declaration, those that declare something for
    /// everyone when one of them knows the symbol, and those that add to something on the way.
    around: BTreeSet<ProjectPath>,
    /// Files of packages that declare something for everyone in the project, once somebody has looked for them.
    packages: Option<Vec<String>>,
    /// Can a package that nobody imports at these places help?
    needs_packages: bool,
    needs_browser: bool,
    /// Does something here depend on the order in which the compiler reads the files? That is rare, and it takes time
    /// to find out the right one. So at first they come by their names.
    needs_order: bool,
}

/// What to do with a part after the walk went through it.
enum Next {
    /// Something on the way is missing, and there is more to load.
    More,
    /// Other files add to something on the way. With them it can lead elsewhere, so everything is looked at again.
    Again(Vec<Part>),
    /// So much is on the way that the whole project costs less.
    Leave,
    Judge,
}

/// What few files say about a member.
#[derive(Default)]
pub(crate) struct Narrowed {
    pub known: Known,
    /// Places for which only the whole project is enough, or costs less.
    pub open: Places,
}

impl Narrowed {
    fn leave(&mut self, places: Places) {
        for (file, places) in places {
            self.open.entry(file).or_default().extend(places);
        }
    }
}

impl<'q> Search<'q> {
    /// Decides the places of a member as far as few files are enough.
    pub(crate) fn narrowly(
        &self,
        compiler: &mut Compiler,
        around: Around<'q>,
        subject: &Subject,
        names: &Names,
        wanted: &Places,
    ) -> Result<Narrowed, Failure> {
        let narrow = Narrow {
            search: self,
            around,
            subject,
            names,
        };
        let mut all = Narrowed::default();
        let parts = narrow.apart(wanted)?.into_iter();
        let farther = cost::tries().farther;
        let is_large = |part: &Part| part.places.len() > MOST_FILES * farther;
        let (large, mut parts): (Vec<_>, Vec<_>) = parts.partition(is_large);
        for part in large {
            cost::left("many files", &part.project, &part.places);
            all.leave(part.places);
        }
        for level in [Level::Files, Level::Library] {
            parts = narrow.step(compiler, level, false, parts, &mut all)?;
        }
        // At last with what holds for everyone, where that can help.
        let mut groups = [Level::Library, Level::Browser].map(|level| (level, Vec::new()));
        for part in parts {
            match (part.needs_browser, part.needs_packages) {
                (true, _) => groups[1].1.push(part),
                (false, true) => groups[0].1.push(part),
                (false, false) => {
                    cost::left("nothing helps", &part.project, &part.places);
                    all.leave(part.places);
                }
            }
        }
        for (level, parts) in groups {
            let left = narrow.step(compiler, level, true, parts, &mut all)?;
            for part in left {
                cost::left("open at last", &part.project, &part.places);
                all.leave(part.places);
            }
        }
        Ok(all)
    }
}

impl<'q> Narrow<'_, 'q> {
    /// Looks at the places with this library, and gives back the parts with places that are still open.
    /// `for_everyone`: also with what packages on the way ask for, and other packages declare for everyone.
    fn step(
        &self,
        compiler: &mut Compiler,
        level: Level,
        for_everyone: bool,
        parts: Vec<Part>,
        all: &mut Narrowed,
    ) -> Result<Vec<Part>, Failure> {
        let new = |part| {
            (
                part,
                Walk::new(self.around.ways).at_most(
                    MOST_STEPS * cost::tries().farther,
                    MOST_OUTSIDE * cost::tries().farther,
                ),
            )
        };
        let mut loaded: Vec<_> = parts.into_iter().map(new).collect();
        let mut left = Vec::new();
        while !loaded.is_empty() {
            for (part, _) in loaded.iter_mut().filter(|(part, _)| part.needs_order) {
                let Project { files, others, .. } = &part.project;
                part.project.order = self.around.graph.arrange(files, others, false)?;
            }
            let projects = loaded.iter().map(|(part, _)| part.project.clone());
            compiler.load(level, projects.collect())?;
            for (number, (mut part, mut walk)) in
                std::mem::take(&mut loaded).into_iter().enumerate()
            {
                let checker = Checker::new(compiler, &compiler.programs()[number]);
                match self.walked(checker, for_everyone, &mut part, &mut walk)? {
                    Next::More => loaded.push((part, walk)),
                    Next::Again(parts) => loaded.extend(parts.into_iter().map(new)),
                    Next::Leave => all.leave(part.places),
                    Next::Judge => {
                        let has_order = part.needs_order;
                        self.judged(checker, &mut part, &mut walk, all)?;
                        if part.places.is_empty() {
                            continue;
                        }
                        match part.needs_order && !has_order {
                            true => loaded.push(new(part)),
                            false => left.push(part),
                        }
                    }
                }
            }
        }
        Ok(left)
    }

    /// Finds out what is on the way to the places of a part, and adds what can be loaded of it.
    fn walked(
        &self,
        checker: Checker,
        for_everyone: bool,
        part: &mut Part,
        walk: &mut Walk,
    ) -> Result<Next, Refusal> {
        let members = members(checker, &part.places)?.into_iter().flatten();
        let members: Vec<_> = members.chain(part.keys.iter().cloned()).collect();
        walk.go(checker, &members)?;
        if let Some(next) = self.grown(part, walk)? {
            return Ok(next);
        }
        let mut has_more = walk.extend(&mut part.project, checker.has_library());
        if for_everyone {
            let names: BTreeSet<_> = walk.asked_by_packages().collect();
            has_more |= self.tell(part, &names);
        }
        let project = &part.project;
        let added = project.others.len() + project.outside.len();
        let most = MOST_ADDED * cost::tries().farther;
        let is_large = !walk.is_whole() || added > most + part.around.len();
        if is_large {
            let around = part.around.len();
            let why = format!(
                "walk is whole: {}, added {added}, around {around}",
                walk.is_whole()
            );
            cost::left(&why, project, &part.places);
        }
        Ok(match (is_large, has_more) {
            (true, _) => Next::Leave,
            (false, true) => Next::More,
            (false, false) => Next::Judge,
        })
    }

    /// What to do when other files add to something on the way. Nothing has to import them, but
    /// `Cart extends { total: number } ? Full : Empty` depends on what they say.
    fn grown(&self, part: &Part, walk: &Walk) -> Result<Option<Next>, Refusal> {
        let Around { graph, ways, .. } = self.around;
        let Project { files, others, .. } = &part.project;
        let is_new = |file: &&ProjectPath| !files.contains(*file) && !others.contains(*file);
        let mut adding: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for name in walk.declares() {
            for file in graph.adding_to(name).iter().filter(is_new) {
                adding.entry(file).or_default().insert(name);
            }
        }
        if adding.is_empty() {
            return Ok(None);
        }
        // The files with the places can be in several projects, and not each of these has the same ones.
        let mut groups: BTreeMap<Vec<_>, Places> = BTreeMap::new();
        for (file, places) in &part.places {
            let around = graph.around(file)?;
            let own = adding
                .keys()
                .filter(|file| around.speaking.contains(**file));
            let group = groups.entry(own.copied().collect()).or_default();
            group.insert(file.clone(), places.clone());
        }
        match groups.keys().map(Vec::len).max() {
            None | Some(0) => return Ok(None),
            Some(1..=MOST_ADDED) => {}
            Some(_) => {
                cost::left("many files add to it", &part.project, &part.places);
                return Ok(Some(Next::Leave));
            }
        }
        let parts = groups.into_iter().map(|(own, places)| {
            let mut part = part.clone();
            part.project.files = places.keys().cloned().collect();
            let mut grown = part.project.clone();
            for file in own {
                ways.grow(&mut grown, file, adding[file].iter().copied());
            }
            let new = grown.others.difference(&part.project.others);
            part.around.extend(new.cloned());
            part.project = grown;
            part.places = places;
            part
        });
        Ok(Some(Next::Again(parts.collect())))
    }

    /// Says what is certain about the places of a part, and leaves only what can help the others in its project.
    fn judged(
        &self,
        checker: Checker,
        part: &mut Part,
        walk: &mut Walk,
        all: &mut Narrowed,
    ) -> Result<(), Refusal> {
        let Around { graph, ways, .. } = self.around;
        let around = Some(self.around);
        let Some(judge) = Judge::new(checker, self.subject, self.names, around, false)? else {
            // The compiler does not see the symbol.
            return Ok(());
        };
        let mut verdicts = judge.verdicts(&part.places)?;
        let members = members(checker, &part.places)?;
        let keys: Vec<_> = verdicts.iter().map(Verdict::keys).collect();
        let keys: Vec<Vec<_>> = keys.into_iter().map(<[_]>::to_vec).collect();
        // Most of them are places themselves.
        let places: HashSet<_> = members.iter().flatten().collect();
        let new = keys.iter().flatten().filter(|key| !places.contains(key));
        let new: Vec<_> = new.cloned().collect();
        if !new.is_empty() {
            walk.go(checker, &new)?;
        }

        let has_order = part.needs_order;
        let mut moved = Vec::new();
        for (member, verdict) in members.iter().zip(&mut verdicts) {
            let mut is_moved = false;
            if let Some(member) = member {
                let behind = walk.behind(member);
                settle(verdict, &behind, walk);
                is_moved = judge.is_moved(graph, member, &behind)?;
            }
            if is_moved {
                *verdict = Verdict::Open(Why::Undecided, MOVED);
            }
            moved.push(is_moved);
        }
        let has_browser = match part.project.config.as_deref() {
            Some(config) => self.around.configs.read(config).has_browser(),
            None => true,
        };
        let (mut open, mut beyond) = (Places::new(), Places::new());
        let (mut left, mut left_keys) = (Vec::new(), Vec::new());
        let spots = part.places.iter();
        let spots = spots.flat_map(|(file, places)| places.iter().map(move |place| (file, place)));
        let spots = spots.zip(&members).zip(moved);
        for ((((file, place), member), is_moved), (keys, verdict)) in
            spots.zip(keys.into_iter().zip(&verdicts))
        {
            if !verdict.is_open() {
                continue;
            }
            let behind = walk.behind_all(member.iter().chain(&keys));
            // Also the small library can be the reason, or the small part of the browser.
            let is_small = !checker.has_library() || has_browser && is_of_browser(checker, &behind);
            // No type decides what a name is that does not belong to a value.
            let is_beyond =
                member.is_none() || is_moved && has_order || !is_small && behind.is_beyond();
            part.needs_order |= is_moved;
            let places = if is_beyond { &mut beyond } else { &mut open };
            let places = places.entry(file.clone()).or_default();
            places.push(place.clone());
            if !is_beyond {
                left.extend(member);
                left_keys.extend(keys);
            }
        }
        cost::left("beyond the packages", &part.project, &beyond);
        all.leave(beyond);
        let places = std::mem::replace(&mut part.places, open);
        let mut found = Known::default();
        found.collect(places, verdicts);
        // Those that are open get asked again.
        found.doubts.retain(|doubt| has_order && doubt.is_moved());
        all.known.join(found);
        part.keys = left_keys;

        // What is on the way to those that are left?
        let left = walk.behind_all(left.into_iter().chain(&part.keys));
        let project = &mut part.project;
        project.files = part.places.keys().cloned().collect();
        let files: Vec<_> = left.files().collect();
        let files = checker.decide(&files, |file| checker.file_by(file))?;
        let files = files.into_iter().filter_map(|file| file.ok()?.path.clone());
        let others = files.filter(|file| !file.as_str().contains("node_modules/"));
        let others = others.chain(part.around.iter().cloned());
        project.others = others
            .filter(|file| !project.files.contains(file))
            .collect();
        ways.extend(project, left.imports());
        part.needs_browser = has_browser && is_of_browser(checker, &left);
        if checker.has_library() {
            let names = left.lacks().filter_map(|lack| match lack {
                Lack::Absent(name) => Some(name.as_str()),
                Lack::Global(name) if !pinned::in_library(name) => Some(name.as_str()),
                _ => None,
            });
            part.needs_packages = self.tell(part, &names.collect());
        }
        Ok(())
    }

    /// Adds the packages that declare one of these names for everyone in the project. Is there anything new?
    fn tell(&self, part: &mut Part, names: &BTreeSet<&str>) -> bool {
        if names.is_empty() {
            return false;
        }
        let Around {
            configs,
            graph,
            ways,
            ..
        } = self.around;
        let Part {
            project, packages, ..
        } = part;
        let packages = packages.get_or_insert_with(|| {
            let config = project.config.as_deref();
            let found = packages::imported(self.search.disk, configs, graph, config).into_iter();
            let files = found.filter_map(|(path, file)| ways.module(&self.search.full(file), path));
            let mut files: BTreeSet<_> = files.collect();
            if let Some(config) = config {
                let named = configs.read(config);
                files.extend(named.types().filter_map(|path| ways.module(config, path)));
            }
            files.into_iter().collect()
        });
        let words = names
            .iter()
            .map(|name| Word::new(name, Language::TypeScript));
        let words: Vec<_> = words.collect();
        let old = project.outside.len();
        for file in packages.iter() {
            let text = self.search.disk.text(file);
            if text.is_ok_and(|text| words.iter().any(|word| word.is_in(text.as_str()))) {
                project.outside.insert(file.clone());
            }
        }
        project.outside.len() > old
    }

    /// The files with these places, by what the imports in their projects mean, and by what holds there for
    /// everyone.
    fn apart(&self, wanted: &Places) -> Result<Vec<Part>, Refusal> {
        let Around {
            graph,
            configs,
            ways,
            ..
        } = self.around;
        let mut parts = BTreeMap::new();
        for (file, places) in wanted {
            let config = configs.of(file);
            let mut around = BTreeSet::new();
            if !self.names.speaking.is_empty() {
                let ambient = graph.around(file)?;
                // One of them that knows the symbol can declare something that the others name.
                if !ambient.speaking.is_disjoint(&self.names.speaking) {
                    around.clone_from(&ambient.speaking);
                }
            }
            let home = &self.subject.file;
            if !self.names.is_apart(file, home) {
                around.insert(home.clone());
            }
            let meaning = config.as_ref();
            let meaning = meaning.map(|config| configs.read(config).meaning().to_owned());
            let is_stray = graph.is_stray(config.as_deref(), file)?;
            let part = parts
                .entry((meaning, around.clone(), is_stray))
                .or_insert_with(|| Part {
                    project: Project {
                        options: ways.options(config.as_deref()),
                        config,
                        ..Project::default()
                    },
                    places: Places::new(),
                    keys: Vec::new(),
                    around,
                    packages: None,
                    needs_packages: false,
                    needs_browser: false,
                    needs_order: false,
                });
            part.project.files.insert(file.clone());
            part.places.insert(file.clone(), places.clone());
        }
        let mut parts: Vec<_> = parts.into_values().collect();
        for Part {
            project, around, ..
        } in &mut parts
        {
            let others = around.iter().filter(|file| !project.files.contains(*file));
            project.others = others.cloned().collect();
        }
        Ok(parts)
    }
}

/// Leaves a verdict only when nothing is missing that can change it.
fn settle(verdict: &mut Verdict, behind: &Behind, walk: &Walk) {
    let is_certain = match verdict {
        Verdict::Use => behind.is_certain(),
        Verdict::Other | Verdict::Undeclared(_) => {
            let mut keys = verdict.keys().iter();
            behind.is_certain() && keys.all(|key| walk.behind(key).is_undeclared())
        }
        Verdict::Open(..) | Verdict::Failed(_) => true,
    };
    if !is_certain {
        *verdict = Verdict::Open(Why::Missing, "what decides the type here is not loaded");
    }
}

/// Does something of the browser stand behind a place? The small library has only the names of it.
fn is_of_browser(checker: Checker, behind: &Behind) -> bool {
    let mut names = behind.lacks().filter_map(|lack| match lack {
        Lack::Global(name) | Lack::Plain(name) => Some(name),
        _ => None,
    });
    let mut files = behind.files();
    names.any(|name| pinned::in_library(name)) || files.any(|file| checker.is_small_library(file))
}
