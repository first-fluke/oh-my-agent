//! Decides with few files what a name means that depends on types, like that of a member.
//!
//! Most of a project has nothing to do with a question. So the compiler gets only the files with the name at
//! first, and [`Walk`] says which others the types there go through. With those it is asked again, then with
//! the packages on the way and the real library, and at last with the browser's part of that. What is certain
//! by then needs nothing else. The rest is left to the whole project, and so is everything as soon as too much is on
//! the way, or something that the walk does not follow.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use oma_code_core::{Language, ProjectPath, Refusal, Why, Word};
use rustc_hash::FxHashSet as HashSet;

use crate::doubt::MOVED;
use crate::engine::Failure;
use crate::judge::{Judge, Places, Verdict, members};
use crate::names::Names;
use crate::program::{Checker, Compiler, Handle, Level, Project};
use crate::references::{Around, Asked, Known, Search};
use crate::subject::Subject;
use crate::walk::{Behind, Lack, Walk};
use crate::ways::Followed;
use crate::{packages, pinned};

/// When more files than these have the name, or the way is longer, the whole project costs less.
const MOST_FILES: usize = 200;
const MOST_STEPS: usize = 700;
/// The same for steps inside of packages.
const MOST_OUTSIDE: usize = 350;
/// Another file on the way costs as much as so many steps.
const STEPS_OF_FILE: usize = 10;

/// A program needs as much memory as so much text, whatever its files are.
const TEXT_OF_PROGRAM: usize = 1 << 20;

/// A question about such names.
struct Narrow<'n, 'q> {
    search: &'n Search<'q>,
    around: Around<'q>,
    subject: &'n Subject,
    names: &'n Names,
    /// The places that the question is about.
    wanted: &'n Places,
    /// In which projects each file is looked at, by their configs. At first it is only the nearest one.
    asked: RefCell<HashSet<(Rc<str>, ProjectPath)>>,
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
    /// The files that add to something on the way, when somebody has looked last whether other projects have the same.
    compared: BTreeSet<ProjectPath>,
    /// Files of packages that declare something for everyone in the project, once somebody has looked for them.
    packages: Option<Vec<String>>,
    /// Can a package that nobody imports at these places help?
    needs_packages: bool,
    needs_browser: bool,
    /// Does something here depend on the order in which the compiler reads the files? That is rare, and it takes time
    /// to find out the right one. So at first they come by their names.
    needs_order: bool,
}

impl Part {
    /// Begins with what holds around the files with the places.
    fn surround(&mut self) {
        let files = &self.project.files;
        let others = self.around.iter().filter(|file| !files.contains(*file));
        self.project.others = others.cloned().collect();
    }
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

/// What few files say about them.
#[derive(Default)]
pub(crate) struct Narrowed {
    pub known: Known,
    /// Places for which only the whole project is enough, or costs less.
    pub open: Places,
    /// The same in projects that are not the nearest ones of the files, by their configs.
    pub elsewhere: BTreeMap<Rc<str>, Places>,
    /// Parts of such projects at which nobody has looked yet.
    begun: Vec<Part>,
}

impl Narrowed {
    fn leave(&mut self, project: &Project, places: Places) {
        let open = match project.elsewhere() {
            Some(config) => self.elsewhere.entry(config.clone()).or_default(),
            None => &mut self.open,
        };
        for (file, places) in places {
            open.entry(file).or_default().extend(places);
        }
    }

    /// Adds what is certain to what is known, and gives back what is left to the whole projects.
    pub fn settle(self, known: &mut Known) -> Asked {
        known.join(self.known);
        let elsewhere = self.elsewhere.into_iter();
        let mut left: Asked = elsewhere
            .map(|(config, places)| (Some(config), places))
            .collect();
        left.insert(None, self.open);
        left
    }
}

impl<'q> Search<'q> {
    /// Decides these places as far as few files are enough.
    pub(crate) fn narrowly(
        &self,
        compiler: &mut Compiler,
        around: Around<'q>,
        subject: &Subject,
        names: &Names,
        wanted: &Places,
    ) -> Result<Narrowed, Failure> {
        let nearest = |file: &ProjectPath| Some((around.configs.of(file)?, file.clone()));
        let narrow = Narrow {
            search: self,
            around,
            subject,
            names,
            wanted,
            asked: RefCell::new(wanted.keys().filter_map(nearest).collect()),
        };
        let mut all = Narrowed::default();
        let parts = narrow.apart(wanted)?.into_iter();
        let is_large = |part: &Part| part.places.len() > MOST_FILES;
        let (large, mut parts): (Vec<_>, Vec<_>) = parts.partition(is_large);
        for part in large {
            all.leave(&part.project, part.places);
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
                (false, false) => all.leave(&part.project, part.places),
            }
        }
        for (level, parts) in groups {
            let left = narrow.step(compiler, level, true, parts, &mut all)?;
            for part in left {
                all.leave(&part.project, part.places);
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
                Walk::new(self.around.ways)
                    .with_kin(self.names.kin.clone())
                    .at_most(MOST_STEPS, MOST_OUTSIDE),
            )
        };
        let mut waiting: Vec<_> = parts.into_iter().map(new).collect();
        let mut left = Vec::new();
        while !waiting.is_empty() {
            let rest = waiting.split_off(self.how_many(&waiting, compiler.at_a_time));
            let mut loaded = std::mem::replace(&mut waiting, rest);
            for (part, _) in loaded.iter_mut().filter(|(part, _)| part.needs_order) {
                let project = &part.project;
                let (files, others) = (&project.files, &project.others);
                let order = self
                    .around
                    .graph
                    .arrange(project.elsewhere(), files, others, false)?;
                part.project.order = order;
            }
            let projects = loaded.iter().map(|(part, _)| {
                let project = part.project.clone();
                let guests = self.around.ways.guests(&project, Followed::default());
                Project { guests, ..project }
            });
            compiler.load(level, projects.collect())?;
            // What these need comes first, because a walk keeps its files until it ends.
            let mut next = Vec::new();
            for (number, (mut part, mut walk)) in loaded.into_iter().enumerate() {
                let checker = Checker::new(compiler, &compiler.programs()[number]);
                match self.walked(checker, for_everyone, &mut part, &mut walk, all)? {
                    Next::More => next.push((part, walk)),
                    Next::Again(parts) => next.extend(parts.into_iter().map(new)),
                    Next::Leave => all.leave(&part.project, part.places),
                    Next::Judge => {
                        let has_order = part.needs_order;
                        self.judged(checker, &mut part, &mut walk, all)?;
                        if part.places.is_empty() {
                            continue;
                        }
                        match part.needs_order && !has_order {
                            true => next.push(new(part)),
                            false => left.push(part),
                        }
                    }
                }
            }
            next.append(&mut waiting);
            next.extend(all.begun.drain(..).map(new));
            waiting = next;
        }
        Ok(left)
    }

    /// How many of these parts can be loaded at a time, when that is to be no more text than this? One in any case.
    fn how_many(&self, parts: &[(Part, Walk)], most: usize) -> usize {
        let (mut length, mut known) = (0, HashSet::default());
        let is_too_much = |(part, _): &(Part, Walk)| {
            let files = part.project.files.iter().chain(&part.project.others);
            let files = files.filter(|file| known.insert((*file).clone()));
            let own = files.map(|file| self.around.graph.length(file));
            length += TEXT_OF_PROGRAM + own.sum::<usize>();
            length > most
        };
        let many = parts.iter().position(is_too_much);
        many.unwrap_or(parts.len()).max(1)
    }

    /// Where the walk has to begin for each of these places.
    fn members(&self, checker: Checker, places: &Places) -> Result<Vec<Option<Handle>>, Refusal> {
        let kin = self.names.kin.as_ref();
        members(checker, places, kin.map(|_| self.around.graph))
    }

    /// Finds out what is on the way to the places of a part, and adds what can be loaded of it.
    fn walked(
        &self,
        checker: Checker,
        for_everyone: bool,
        part: &mut Part,
        walk: &mut Walk,
        all: &mut Narrowed,
    ) -> Result<Next, Refusal> {
        let members = self.members(checker, &part.places)?;
        let members = members.into_iter().flatten();
        let members: Vec<_> = members.chain(part.keys.iter().cloned()).collect();
        walk.go(checker, &members)?;
        if let Some(parts) = self.grown(part, walk, all)? {
            return Ok(Next::Again(parts));
        }
        let mut has_more = walk.extend(&mut part.project, checker.has_library());
        if for_everyone {
            let names: BTreeSet<_> = walk.asked_by_packages().collect();
            has_more |= self.tell(part, &names);
        }
        let project = &part.project;
        let added = project.others.len() + project.outside.len();
        let added = added.saturating_sub(part.around.len());
        Ok(match (is_long(walk, added), has_more) {
            (true, _) => Next::Leave,
            (false, true) => Next::More,
            (false, false) => Next::Judge,
        })
    }

    /// The same places with the files that add to something on the way, if some of these are new. Nothing has to import
    /// them, but `Cart extends { total: number } ? Full : Empty` depends on what they say.
    fn grown(
        &self,
        part: &mut Part,
        walk: &Walk,
        all: &mut Narrowed,
    ) -> Result<Option<Vec<Part>>, Refusal> {
        let Around { graph, ways, .. } = self.around;
        let mut adding: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for name in walk.declares() {
            for file in graph.adding_to(name) {
                adding.entry(file).or_default().insert(name);
            }
        }
        if adding.is_empty() {
            return Ok(None);
        }
        // The files with the places can be in several projects, and not each of these has the same ones.
        let mut groups: BTreeMap<BTreeSet<_>, Places> = BTreeMap::new();
        for (file, places) in &part.places {
            let around = match part.project.elsewhere() {
                Some(config) => graph.around_in(Some(config), file)?,
                None => graph.around(file)?,
            };
            let own = adding
                .keys()
                .filter(|file| around.speaking.contains(**file));
            let group = groups.entry(own.copied().collect()).or_default();
            group.insert(file.clone(), places.clone());
        }
        // And one file can be in several. But what somebody adds to a window changes nothing for the others.
        let counting: BTreeSet<_> = walk.declares_itself().collect();
        let adds = adding
            .iter()
            .filter(|(_, names)| !names.is_disjoint(&counting));
        let adds: BTreeSet<_> = adds.map(|(file, _)| *file).collect();
        if !adds.iter().copied().eq(&part.compared) {
            part.compared = adds.iter().copied().cloned().collect();
            let parts = self.elsewhere(&adds, &groups)?;
            all.begun.extend(parts);
        }
        let Project { files, others, .. } = &part.project;
        let is_new = |file: &&&ProjectPath| !files.contains(**file) && !others.contains(**file);
        if !groups.keys().flatten().any(|file| is_new(&file)) {
            return Ok(None);
        }
        let mut parts = Vec::new();
        for (own, places) in groups {
            let new: Vec<_> = own.iter().filter(is_new).collect();
            if is_long(walk, new.len()) {
                all.leave(&part.project, places);
                continue;
            }
            let mut grown = part.project.clone();
            grown.files = places.keys().cloned().collect();
            for file in new {
                ways.grow(&mut grown, file, adding[file].iter().copied());
            }
            let mut part = part.clone();
            let new = grown.others.difference(&part.project.others);
            part.around.extend(new.cloned());
            part.project = grown;
            part.places = places;
            parts.push(part);
        }
        Ok(Some(parts))
    }

    /// The same files in other projects that certainly have them, too, but not the same ones of those that are `adding`
    /// something. For each such choice one project is enough. `groups`: which ones the files are together with so far.
    fn elsewhere(
        &self,
        adding: &BTreeSet<&ProjectPath>,
        groups: &BTreeMap<BTreeSet<&ProjectPath>, Places>,
    ) -> Result<Vec<Part>, Refusal> {
        let graph = self.around.graph;
        let home = &self.subject.file;
        let files: Vec<_> = groups.values().flat_map(Places::keys).cloned().collect();
        let leading = graph.loading(files.iter().cloned())?;
        let mut asked = self.asked.borrow_mut();
        let (mut parts, mut seen) = (Vec::new(), HashSet::default());
        for config in graph.projects(&files, &leading, false)? {
            let has = |file: &ProjectPath| graph.surely_has(Some(&config), true, file);
            if !has(home)? {
                continue;
            }
            let ambient = graph.around_in(Some(&config), home)?;
            let there = adding
                .iter()
                .filter(|file| ambient.speaking.contains(**file));
            let there: BTreeSet<_> = there.copied().collect();
            let mut places = Places::new();
            let others = groups
                .iter()
                .filter(|(own, _)| !own.intersection(adding).eq(&there));
            for file in others.flat_map(|(_, places)| places.keys()) {
                if has(file)?
                    && seen.insert((file, there.clone()))
                    && asked.insert((config.clone(), file.clone()))
                {
                    places.insert(file.clone(), self.wanted[file].clone());
                }
            }
            if places.is_empty() {
                continue;
            }
            let mut around = BTreeSet::from([home.clone()]);
            if !ambient.speaking.is_disjoint(&self.names.speaking) {
                around.extend(ambient.speaking.iter().cloned());
            }
            let mut part = self.part(Some(config), around);
            part.project.is_elsewhere = true;
            part.project.files = places.keys().cloned().collect();
            part.places = places;
            part.surround();
            parts.push(part);
        }
        Ok(parts)
    }

    /// A part of the project with this config that has no files yet.
    fn part(&self, config: Option<Rc<str>>, around: BTreeSet<ProjectPath>) -> Part {
        Part {
            project: Project {
                options: self.around.ways.options(config.as_deref()),
                config,
                ..Project::default()
            },
            places: Places::new(),
            keys: Vec::new(),
            around,
            compared: BTreeSet::new(),
            packages: None,
            needs_packages: false,
            needs_browser: false,
            needs_order: false,
        }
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
        let members = self.members(checker, &part.places)?;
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
                verdict.unless_missing(behind.has_more(checker, false));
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
        all.leave(&part.project, beyond);
        let places = std::mem::replace(&mut part.places, open);
        let mut found = Known::default();
        let unsettled = judge.unsettled(&places, &verdicts, Some(walk))?;
        found.unsettled.extend(unsettled);
        found.collect(places, verdicts);
        // Those that are open get asked again.
        found
            .doubts
            .retain(|doubt| doubt.is_final || has_order && doubt.is_moved());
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
        let Around { graph, configs, .. } = self.around;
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
                .or_insert_with(|| self.part(config, around));
            part.project.files.insert(file.clone());
            part.places.insert(file.clone(), places.clone());
        }
        let mut parts: Vec<_> = parts.into_values().collect();
        parts.iter_mut().for_each(Part::surround);
        Ok(parts)
    }
}

/// Does the whole project cost less than this walk with so many other files?
fn is_long(walk: &Walk, added: usize) -> bool {
    !walk.is_whole() || walk.length() + added * STEPS_OF_FILE > MOST_STEPS
}

/// Leaves a verdict only when nothing is missing that can change it.
fn settle(verdict: &mut Verdict, behind: &Behind, walk: &Walk) {
    let is_certain = match verdict {
        Verdict::Use | Verdict::Named(_) | Verdict::Undecided(_) | Verdict::Itself(_) => {
            behind.is_certain()
        }
        Verdict::Other | Verdict::Undeclared(_) => {
            let mut keys = verdict.keys().iter();
            behind.is_certain() && keys.all(|key| walk.behind(key).is_undeclared())
        }
        Verdict::Unsaid(_) | Verdict::Open(..) | Verdict::Failed(_) => true,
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
