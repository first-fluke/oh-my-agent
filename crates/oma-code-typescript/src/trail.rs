//! The way of the compiler through the files of a project, without their syntax trees.
//!
//! Before it looks at any type, the compiler reads all that the files of a project import, and all that those import. What it
//! says about one of them needs little of that, see [`crate::late`]. But any of them can declare something for everyone, and
//! where two declare the same, the one counts that was read first. So somebody has to go the whole way once. The text of a
//! file says what it asks for, see [`Part`], and the resolver of the compiler says where that leads. Only where a text leaves
//! a doubt the compiler parses the file for it, and nobody keeps the tree. It also parses the files that the question is about,
//! those that declare something for everyone, and those with a text that is not on the disk. It needs the trees of the first
//! two anyway, and somebody may be in the middle of writing the others.

use std::borrow::Cow;
use std::collections::VecDeque;
use std::mem::{replace, take};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use oma_code_core::{Context, Refusal, parallel, parallel_from};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use tsrs_ast::{Kind, SourceFile, SourceFileMetaData, SourceFileParseOptions};
use tsrs_compiler::CompilerHost;
use tsrs_core::arena::Region;
use tsrs_core::tspath::{self, Path};
use tsrs_core::{
    CompilerOptions, ModuleKind, P, ResolutionMode, ScriptKind, ensure_script_kind_from_file_name,
};
use tsrs_module::{
    INFERRED_TYPES_CONTAINING_FILE, PackageId, Resolver, get_automatic_type_directive_names,
};
use tsrs_parser::parse_source_file_owned;
use tsrs_tsoptions::{
    ParsedCommandLine, get_supported_extensions,
    get_supported_extensions_with_json_if_resolve_json_module,
};

use crate::engine::{Parsed, Sources};
use crate::graph::{Part, has_code, has_only_declarations};
use crate::late::{Brings, Rest, brings, counts, data, mode_at, syntax_of_statement, usual_mode};
use crate::lookups::Lookups;

/// What files mean for a project that has them, by their absolute paths.
pub type Parts = HashMap<String, Arc<Part>>;

/// A generated module can pass on thousands of others. They are small and lead nowhere else, and whoever looks for one name in that
/// module needs all of them. So the compiler reads them sooner than its checker could ask for each.
const MOST_OF_ONE: usize = 10;

/// All files to which the compiler comes from those of a project.
#[derive(Default)]
pub struct Trail {
    numbers: Numbers,
    files: Vec<File>,
    /// The config, as if it was a file: it leads to those with which the compiler begins, in this order, and then to those that
    /// come for the option `types`.
    config: File,
    /// Does it take every copy of a package for itself?
    has_copies: bool,
    /// The last question was about these files, and its checker needed those.
    last: (HashSet<String>, HashSet<String>),
    /// Was it a [large](Self::is_larger) project?
    pub is_large: bool,
}

/// All files have a number, and so have the packages and the notes.
#[derive(Default)]
struct Numbers {
    /// By the paths as the compiler compares them.
    files: HashMap<Path, u32>,
    names: Vec<Arc<str>>,
    /// For each of the files the package that it belongs to. Two with the same one are copies.
    packages: Vec<Option<u32>>,
    /// Is it a file of the repository, and no part of a package?
    is_own: Vec<bool>,
    /// How much of it has somebody seen who has begun to look? One step into a package says nothing about where that leads.
    begun: Vec<Option<Far>>,
    ids: HashMap<String, u32>,
    notes: HashMap<Note, u32>,
    /// Where imports lead. Most files are imported by many others, and packages by even more.
    led: HashMap<Key, Led>,
    /// Does somebody write a path in another way than others?
    is_mixed: bool,
    /// Do upper and lower case make a difference?
    is_exact: bool,
}

impl Numbers {
    fn of(&mut self, found: Found) -> u32 {
        let next = number(self.names.len());
        let file = *self.files.entry(found.path).or_insert(next);
        if file == next {
            self.names.push(found.name.as_str().into());
            self.packages.push(None);
            self.is_own.push(found.is_own);
            self.begun.push(None);
        } else {
            self.is_mixed |= *self.names[file as usize] != *found.name;
        }
        if let Some(package) = found.package {
            let next = number(self.ids.len());
            let package = *self.ids.entry(package).or_insert(next);
            self.packages[file as usize].get_or_insert(package);
        }
        file
    }

    /// The number of a file with this absolute path, when somebody has come there.
    fn known(&self, name: &str) -> Option<u32> {
        let path = tspath::to_path(name, "/", self.is_exact);
        self.files.get(&path).copied()
    }

    /// Does somebody who goes so far also go where this file leads?
    fn leads_on(&self, file: u32, far: Far) -> bool {
        far == Far::End || self.is_own[file as usize]
    }

    /// Somebody who goes so far begins to look at a file. Nothing when somebody has seen as much of it before.
    fn begin(&mut self, file: u32, far: Far, asked: &HashSet<String>) -> Option<Begun> {
        let at = file as usize;
        if self.begun[at] == Some(Far::End) {
            return None;
        }
        let (name, leads_on) = (&self.names[at], self.leads_on(file, far));
        // Where an asked one leads counts also when nobody goes there.
        let is_asked = asked.contains(&**name);
        let seen = Some(if leads_on || is_asked { Far::End } else { far });
        (self.begun[at] < seen).then(|| {
            self.begun[at] = seen;
            Begun {
                file,
                name: name.clone(),
                is_asked,
                leads_on,
            }
        })
    }

    fn of_note(&mut self, note: Note) -> u32 {
        let next = number(self.notes.len());
        *self.notes.entry(note).or_insert(next)
    }

    /// Where something leads, by numbers.
    fn of_led(&mut self, found: Option<Found>, notes: Vec<Note>) -> Led {
        let notes = notes.into_iter().map(|note| self.of_note(note));
        let notes = notes.collect();
        let is_packed = found.as_ref().is_some_and(|found| found.is_packed);
        Led {
            to: found.map(|found| (self.of(found), is_packed)),
            notes,
        }
    }
}

/// A file at which somebody begins to look.
struct Begun {
    file: u32,
    name: Arc<str>,
    is_asked: bool,
    /// Does somebody go where it leads?
    leads_on: bool,
}

fn number(count: usize) -> u32 {
    u32::try_from(count).expect("a project has less files")
}

/// What decides where an import leads.
#[derive(PartialEq, Eq, Hash)]
struct Key {
    /// See [`Lookups::way`].
    from: Arc<str>,
    name: String,
    mode: ResolutionMode,
    /// Does the file only declare something? Then the compiler does not go everywhere.
    is_declared: bool,
}

/// Where something leads, and what the compiler remembers because of it.
#[derive(Clone)]
struct Led {
    /// The file, and whether the way goes into a package.
    to: Option<(u32, bool)>,
    notes: Vec<u32>,
}

/// What the compiler remembers of a file for the whole project.
#[derive(PartialEq, Eq, Hash)]
enum Note {
    /// An import leads to a package with this name, and maybe to a declaration file in it.
    Package(String, bool),
    /// An import goes over a link by this path, and leads to this file.
    Link(String, String),
    /// The nearest folder with a `package.json`.
    Home(String),
}

#[derive(Default)]
struct File {
    is_there: bool,
    /// The files to which it leads, in the order in which the compiler goes there.
    leads: Vec<Lead>,
    /// The modules to which it adds something. The compiler does not go there for it.
    adds_to: Vec<u32>,
    notes: Vec<u32>,
    /// It declares something for files that do not import it.
    for_everyone: bool,
    /// It can export what it has from another file.
    passes_on: bool,
    length: usize,
}

impl File {
    /// It leads to all of these, in this order.
    fn leads_to(&mut self, all: impl IntoIterator<Item = (By, Led)>) {
        for (by, Led { to, notes }) in all {
            self.notes.extend(notes);
            match to {
                Some((to, _)) if by == By::Adds => self.adds_to.push(to),
                Some((to, is_packed)) => self.leads.push(Lead {
                    to,
                    is_written: by != By::Made,
                    is_packed,
                }),
                None => {}
            }
        }
    }
}

struct Lead {
    to: u32,
    /// Has somebody written it? The compiler imports by itself what tags need.
    is_written: bool,
    /// It leads into a package. Of what only such ones lead to, the compiler writes nothing.
    is_packed: bool,
}

/// How a file asks for another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum By {
    /// `/// <reference path="./cart.ts" />`
    Path,
    /// `/// <reference types="node" />`
    Types,
    /// `import "./cart"`
    Import,
    /// Nobody has written it, see [`Lead::is_written`].
    Made,
    /// The compiler looks where it leads, but does not go there: `declare module "./cart"` in a module.
    Adds,
}

struct Wish<'t> {
    by: By,
    name: Cow<'t, str>,
    mode: ResolutionMode,
}

impl<'t> Wish<'t> {
    fn new(by: By, name: impl Into<Cow<'t, str>>, mode: ResolutionMode) -> Self {
        let name = name.into();
        Self { by, name, mode }
    }
}

/// A file to which something leads.
struct Found {
    name: String,
    path: Path,
    is_own: bool,
    package: Option<String>,
    is_packed: bool,
}

/// What a thread has done.
struct Done {
    /// For what the compiler makes on the way.
    region: Region,
    files: Vec<(u32, File)>,
    parts: Vec<(String, Arc<Part>)>,
    /// Memory for one text after the other.
    room: Vec<u8>,
}

impl Default for Done {
    fn default() -> Self {
        Self {
            region: Region::new(64 << 10),
            files: Vec::new(),
            parts: Vec::new(),
            room: Vec::new(),
        }
    }
}

/// How far somebody goes into packages.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Far {
    /// Only to the files that those of the repository import. Behind them lie many more, and hardly ever one says something that is
    /// missing elsewhere.
    #[default]
    Step,
    /// To their ends, as the compiler does.
    End,
}

/// What a project has for everyone because of some of its files.
#[derive(Debug, Default)]
pub struct Everyone {
    /// The files that declare something for those that do not import them.
    pub speaking: Vec<String>,
    /// The modules to which these add something, as far as the project has them. The compiler loads a module only for somebody who
    /// imports it. Without it, it says that nobody can find the module, and what is added is lost.
    pub added_to: Vec<String>,
    /// Do they also add something to one to which nobody has come yet?
    pub is_any_missing: bool,
}

/// What somebody needs who goes from file to file.
pub struct Tools<'q> {
    pub context: &'q Context,
    pub sources: &'q Arc<Sources>,
    /// One with the options of the project.
    pub config: &'q str,
    /// The files that the question is about.
    pub asked: &'q HashSet<String>,
    /// What is known of the files by their texts.
    pub parts: &'q mut Parts,
}

impl Trail {
    /// Goes from the files of a config to all others, as the compiler does. What somebody has seen before stays as it is. `false`:
    /// the compiler finds some in a way that nobody goes here.
    ///
    /// # Errors
    /// The question is over.
    pub fn follow(&mut self, tools: &mut Tools) -> Result<bool, Refusal> {
        let is_known = self.go(tools, Far::End, |trail, guide| {
            let numbers = Mutex::new(take(&mut trail.numbers));
            trail.config = guide.begin(&numbers);
            trail.numbers = unlocked(numbers);
            trail.config.leads.iter().map(|lead| lead.to).collect()
        })?;
        Ok(is_known && !self.numbers.is_mixed)
    }

    /// Goes from these files to those that a project has because of them. `false` as above.
    ///
    /// # Errors
    /// The question is over.
    pub fn reach(&mut self, tools: &mut Tools, from: &[u32], far: Far) -> Result<bool, Refusal> {
        self.go(tools, far, |_, _| from.to_vec())
    }

    /// The numbers that these files have here.
    pub fn numbers(&mut self, sources: &Sources, files: &[String]) -> Vec<u32> {
        let alone = PackageId::default();
        let found = parallel(files, |_, name| found(sources, name, &alone, false));
        let numbers = found.into_iter().map(|found| self.numbers.of(found));
        let numbers = numbers.collect();
        self.files.resize_with(self.count(), File::default);
        numbers
    }

    fn go(
        &mut self,
        tools: &mut Tools,
        far: Far,
        begin: impl FnOnce(&mut Self, &Guide) -> Vec<u32>,
    ) -> Result<bool, Refusal> {
        let region = Region::new(64 << 10);
        let _scope = region.enter();
        let Some(guide) = Guide::new(tools.sources, tools.config) else {
            return Ok(false);
        };
        let _ = tools.sources.read_library(&guide.options);
        self.has_copies = guide.options.deduplicate_packages.is_false();
        self.numbers.is_exact = tools.sources.fs().use_case_sensitive_file_names();
        let (from, asked) = (begin(self, &guide), tools.asked);
        loop {
            let new = self.behind(&from, far).into_iter();
            let new = new.filter_map(|file| self.numbers.begin(file, far, asked));
            let new: Vec<_> = new.collect();
            if new.is_empty() {
                return Ok(true);
            }
            tools.sources.expect(new.len());
            let (context, known) = (tools.context, &*tools.parts);
            let numbers = Mutex::new(take(&mut self.numbers));
            let look = |begun: Begun, done: &mut Done| {
                if context.check().is_err() {
                    return Vec::new();
                }
                let _scope = done.region.enter();
                let known = known.get(&*begun.name);
                let seen = guide.look(&numbers, &begun, known, &mut done.room);
                let Some((seen, part)) = seen else {
                    done.files.push((begun.file, File::default()));
                    return Vec::new();
                };
                let part = part.map(|part| (begun.name.to_string(), part));
                done.parts.extend(part);
                let mut numbers = lock(&numbers);
                let leads = seen.leads.iter().filter(|_| begun.leads_on);
                let next = leads.filter_map(|lead| numbers.begin(lead.to, far, asked));
                let next = next.collect();
                done.files.push((begun.file, seen));
                next
            };
            let done = parallel_from(new, look);
            self.numbers = unlocked(numbers);
            let count = self.numbers.names.len();
            self.files.resize_with(count, File::default);
            for done in done {
                for (number, file) in done.files {
                    self.files[number as usize] = file;
                }
                tools.parts.extend(done.parts);
            }
            tools.context.check()?;
        }
    }

    /// These files and those to which they lead, as far as somebody has looked.
    fn behind(&self, from: &[u32], far: Far) -> Vec<u32> {
        let mut is_seen = vec![false; self.numbers.names.len()];
        let (mut all, mut open) = (Vec::new(), from.to_vec());
        while let Some(file) = open.pop() {
            if replace(&mut is_seen[file as usize], true) {
                continue;
            }
            all.push(file);
            let about = self.files.get(file as usize);
            let about = about.filter(|_| self.numbers.leads_on(file, far));
            open.extend(
                about
                    .into_iter()
                    .flat_map(|about| &about.leads)
                    .map(|lead| lead.to),
            );
        }
        all
    }

    /// So many files are known.
    pub fn count(&self) -> usize {
        self.numbers.names.len()
    }

    /// Has somebody looked at all of these files?
    pub fn knows(&self, files: &[u32]) -> bool {
        files
            .iter()
            .all(|file| self.numbers.begun[*file as usize].is_some())
    }

    /// These files have another text now.
    pub fn forget(&mut self, files: &[String]) {
        for file in self.numbers_of(files) {
            self.numbers.begun[file as usize] = None;
        }
    }

    fn numbers_of<'n>(&self, names: impl IntoIterator<Item = &'n String>) -> Vec<u32> {
        let names = names.into_iter();
        names.filter_map(|name| self.numbers.known(name)).collect()
    }

    /// What a project has for everyone because of these files, when somebody has gone so [`far`](Self::reach) from them. The `asked`
    /// ones can add something to a module, too.
    pub fn everyone(&self, from: &[u32], asked: &HashSet<String>, far: Far) -> Everyone {
        let all = self.behind(from, far);
        let has: HashSet<_> = all.iter().copied().collect();
        let name = |file: u32| self.numbers.names[file as usize].to_string();
        let speaking = all
            .into_iter()
            .filter(|file| self.files[*file as usize].for_everyone);
        let speaking: Vec<_> = speaking.collect();
        let adding = self.numbers_of(asked);
        let adding = adding.iter().chain(&speaking);
        let modules = adding.flat_map(|file| &self.files[*file as usize].adds_to);
        let modules: HashSet<_> = modules.copied().collect();
        let count = modules.len();
        let added_to = modules.into_iter().filter(|file| has.contains(file));
        let added_to: Vec<_> = added_to.map(name).collect();
        Everyone {
            is_any_missing: added_to.len() < count,
            speaking: speaking.into_iter().map(name).collect(),
            added_to,
        }
    }

    /// Does a project with these files have more others with code than this? Only those of the repository count, and of all to which
    /// a single one leads [`MOST_OF_ONE`].
    pub fn is_larger(&self, files: &[u32], most: usize) -> bool {
        let mut is_seen = vec![false; self.count()];
        let mut count = 0;
        for file in self.behind(files, Far::Step) {
            let leads = self
                .files
                .get(file as usize)
                .into_iter()
                .flat_map(|about| &about.leads);
            let new = leads.filter(|lead| {
                let to = lead.to as usize;
                self.numbers.is_own[to]
                    && !replace(&mut is_seen[to], true)
                    && has_code(&self.numbers.names[to])
            });
            count += new.count().min(MOST_OF_ONE);
            if count > most {
                return true;
            }
        }
        false
    }

    /// What a checker needed for these files, when the last question was about the same ones.
    pub fn needed(&self, asked: &HashSet<String>) -> HashSet<String> {
        let (last, needed) = &self.last;
        match last == asked {
            true => needed.clone(),
            false => HashSet::default(),
        }
    }

    /// For the next question.
    pub fn remember(&mut self, asked: HashSet<String>, needed: HashSet<String>) {
        self.last = (asked, needed);
    }

    /// The files to which this one leads.
    pub fn leads(&self, name: &str) -> impl Iterator<Item = &str> {
        let file = self.numbers.known(name);
        let leads = file.map(|file| self.files[file as usize].leads.iter());
        let leads = leads.into_iter().flatten();
        leads.map(|lead| &*self.numbers.names[lead.to as usize])
    }

    /// The order in which the compiler takes these files.
    pub fn walk(&self) -> Walk<'_> {
        let count = self.files.len();
        let mut walk = Walk {
            trail: self,
            order: Vec::with_capacity(count),
            counts: vec![None; count],
            copies: Vec::new(),
            importers: vec![None; count],
        };
        let mut taken = HashMap::default();
        let mut open = Vec::new();
        for root in &self.config.leads {
            open.extend(walk.enter(root.to, &mut taken));
            while let Some((file, next)) = open.last_mut() {
                let file = *file;
                let Some(lead) = self.files[file as usize].leads.get(*next) else {
                    // Before a file come all to which it leads.
                    walk.order.push(file);
                    open.pop();
                    continue;
                };
                *next += 1;
                if lead.is_written {
                    walk.importers[lead.to as usize].get_or_insert(file);
                }
                open.extend(walk.enter(lead.to, &mut taken));
            }
        }
        walk
    }
}

fn lock<T>(of_all: &Mutex<T>) -> MutexGuard<'_, T> {
    of_all.lock().unwrap_or_else(PoisonError::into_inner)
}

fn unlocked<T>(of_all: Mutex<T>) -> T {
    of_all.into_inner().unwrap_or_else(PoisonError::into_inner)
}

/// The files of a project in the order in which the compiler takes them.
pub struct Walk<'t> {
    trail: &'t Trail,
    order: Vec<u32>,
    /// For each file the one that counts, which is another copy of it or itself. Nothing for one that is not there.
    counts: Vec<Option<u32>>,
    /// Each file that has copies, and one of them.
    copies: Vec<(u32, u32)>,
    /// For each the file with the first import of it.
    importers: Vec<Option<u32>>,
}

impl<'t> Walk<'t> {
    /// The file, when the compiler goes on from there: nobody has come there before, nor to a copy of it.
    fn enter(&mut self, file: u32, taken: &mut HashMap<u32, u32>) -> Option<(u32, usize)> {
        let at = file as usize;
        if self.counts[at].is_some() || !self.trail.files[at].is_there {
            return None;
        }
        let package = self.trail.numbers.packages[at].filter(|_| !self.trail.has_copies);
        let first = package.map_or(file, |package| *taken.entry(package).or_insert(file));
        self.counts[at] = Some(first);
        if first != file {
            self.copies.push((first, file));
            return None;
        }
        Some((file, 0))
    }

    fn name(&self, file: u32) -> &'t Arc<str> {
        &self.trail.numbers.names[file as usize]
    }

    fn file(&self, file: u32) -> &'t File {
        &self.trail.files[file as usize]
    }

    /// With which files a checker begins that is asked about `asked`, in the order of all: they and what they import, the ones with
    /// which the project begins, all that declare something for everyone, and `more`.
    pub fn first(&self, asked: &HashSet<String>, more: &HashSet<String>) -> Vec<String> {
        let roots = self.trail.config.leads.iter();
        let mut first: Vec<_> = roots.map(|lead| lead.to).collect();
        for file in &self.order {
            let (name, about) = (&**self.name(*file), self.file(*file));
            let is_asked = asked.contains(name);
            if is_asked {
                first.extend(about.leads.iter().map(|lead| lead.to));
            }
            if is_asked || about.for_everyone || more.contains(name) {
                first.push(*file);
            }
        }
        let first = first.into_iter();
        let mut is_wanted = vec![false; self.counts.len()];
        for file in first.filter_map(|file| self.counts[file as usize]) {
            is_wanted[file as usize] = true;
        }
        let wanted = self.order.iter().filter(|file| is_wanted[**file as usize]);
        wanted.map(|file| self.name(*file).to_string()).collect()
    }

    /// Of what lies nearest behind the imports of these files, with no more text than this together, all that only declares
    /// something. A checker needs most of that, but little of the code.
    pub fn near(&self, asked: &HashSet<String>, most: usize) -> HashSet<String> {
        let (mut near, mut room) = (HashSet::default(), most);
        let is_asked = |file: &&u32| asked.contains(&**self.name(**file));
        let mut next: VecDeque<_> = self.order.iter().filter(is_asked).copied().collect();
        let mut is_seen = vec![false; self.counts.len()];
        for file in &next {
            is_seen[*file as usize] = true;
        }
        while let Some(file) = next.pop_front() {
            for lead in &self.file(file).leads {
                let Some(to) = self.counts[lead.to as usize] else {
                    continue;
                };
                let is_new = !replace(&mut is_seen[to as usize], true);
                let left = room.checked_sub(self.file(to).length);
                if let Some(left) = left.filter(|_| is_new) {
                    room = left;
                    next.push_back(to);
                    let name = &**self.name(to);
                    near.extend(has_only_declarations(name).then(|| name.to_owned()));
                }
            }
        }
        near
    }

    /// The files that can export something of these, however far away it comes from.
    pub fn passing(&self, files: &HashSet<Path>) -> Vec<String> {
        let mut by = HashMap::<_, Vec<_>>::default();
        for file in &self.order {
            let about = self.file(*file);
            for lead in about.leads.iter().filter(|_| about.passes_on) {
                by.entry(self.counts[lead.to as usize])
                    .or_default()
                    .push(*file);
            }
        }
        let numbers = &self.trail.numbers.files;
        let known = files.iter().filter_map(|path| numbers.get(path));
        let mut open: Vec<_> = known.copied().collect();
        let mut passing = HashSet::default();
        while let Some(file) = open.pop() {
            let new = by.remove(&Some(file)).unwrap_or_default();
            open.extend(new.into_iter().filter(|file| passing.insert(*file)));
        }
        let names = passing.into_iter();
        names.map(|file| self.name(file).to_string()).collect()
    }

    /// Would the compiler write each of these files, if it is no declaration file? Not when only packages have it.
    fn is_written(&self) -> Vec<bool> {
        let mut is_written = vec![false; self.counts.len()];
        let mut open: Vec<_> = self.trail.config.leads.iter().collect();
        while let Some(lead) = open.pop() {
            if !lead.is_packed && !replace(&mut is_written[lead.to as usize], true) {
                open.extend(&self.file(lead.to).leads);
            }
        }
        is_written
    }

    /// All of them for a checker that has only some.
    pub fn rest(&self) -> Rest {
        let numbers = &self.trail.numbers;
        let mut rest = Rest::default();
        let mut copies = HashMap::<_, Vec<_>>::default();
        for (file, copy) in &self.copies {
            let copy = self.name(*copy).to_string();
            copies.entry(file).or_default().push(copy);
        }
        for (path, file) in &numbers.files {
            if let Some(counts) = self.counts[*file as usize] {
                rest.files.insert(path.clone(), self.name(counts).clone());
            }
            if let Some(copies) = copies.remove(file) {
                rest.copies.insert(path.clone(), copies);
            }
        }
        let is_written = self.is_written();
        let mut has = vec![(false, false); numbers.notes.len()];
        for note in &self.trail.config.notes {
            has[*note as usize].0 = true;
        }
        for file in &self.order {
            for note in &self.file(*file).notes {
                let (is_there, is_ours) = &mut has[*note as usize];
                (*is_there, *is_ours) = (true, *is_ours || is_written[*file as usize]);
            }
        }
        for (note, number) in &numbers.notes {
            let (is_there, is_ours) = has[*number as usize];
            match note {
                Note::Package(name, is_declared) if is_there => {
                    *rest.packages.entry(name.clone()).or_default() |= *is_declared;
                }
                Note::Link(by, file) if is_there => rest.links.push((by.clone(), file.clone())),
                Note::Home(folder) if is_ours => rest.homes.push(folder.clone()),
                _ => {}
            }
        }
        rest
    }

    /// The file with the first import of the one with this key.
    pub fn importer(&self, key: &str) -> Option<&'t str> {
        let file = *self.trail.numbers.files.get(&Path::new(key))?;
        let importer = self.importers[file as usize]?;
        Some(self.name(importer))
    }
}

fn path(sources: &Sources, name: &str) -> Path {
    let is_exact = sources.fs().use_case_sensitive_file_names();
    tspath::to_path(name, sources.get_current_directory(), is_exact)
}

fn found(sources: &Sources, name: &str, package: &PackageId, is_packed: bool) -> Found {
    let name = tspath::normalize_path(name);
    let inside = name.strip_prefix(sources.get_current_directory());
    Found {
        path: path(sources, &name),
        is_own: inside
            .is_some_and(|inside| inside.starts_with('/') && !inside.contains("/node_modules/")),
        name,
        is_packed,
        package: (!package.name.is_empty()).then(|| {
            let PackageId {
                name,
                sub_module_name,
                version,
                peer_dependencies,
            } = package;
            format!("{name}\n{sub_module_name}\n{version}\n{peer_dependencies}")
        }),
    }
}

/// Says where the imports of a project lead.
struct Guide<'q> {
    sources: &'q Sources,
    line: ParsedCommandLine,
    options: P<CompilerOptions>,
    resolver: Lookups,
    /// The endings of the files that the compiler reads, and the same with data.
    endings: Vec<Vec<String>>,
    all_endings: Vec<String>,
    /// A file without a text, and one that only declares something. What an import brings can depend on this.
    blank: [P<SourceFile>; 2],
}

impl<'q> Guide<'q> {
    /// Nothing for a config with which the compiler finds files in another way.
    fn new(sources: &'q Sources, config: &str) -> Option<Self> {
        let (line, _) = sources.line(config, true)?;
        let options = line.compiler_options()?;
        let depth = options.max_node_module_js_depth;
        let is_special = options.no_resolve.is_true()
            || options.rewrite_relative_import_extensions.is_true()
            || depth.is_some_and(|depth| depth > 0);
        if is_special {
            return None;
        }
        let resolver = sources.lookups(&line)?;
        let endings = get_supported_extensions(Some(&options), &[]);
        let all =
            get_supported_extensions_with_json_if_resolve_json_module(Some(&options), &endings);
        let blank = ["/blank.ts", "/blank.d.ts"].map(|name| {
            let options = SourceFileParseOptions {
                file_name: name.to_owned(),
                path: Path::new(name),
                ..SourceFileParseOptions::default()
            };
            parse_source_file_owned(options, String::new(), ScriptKind::TS)
        });
        Some(Self {
            sources,
            line,
            options,
            resolver,
            endings,
            all_endings: all.concat(),
            blank,
        })
    }

    /// The files that the config names, and those that the option `types` brings.
    fn begin(&self, numbers: &Mutex<Numbers>) -> File {
        let current = self.sources.get_current_directory();
        let named = parallel(self.line.file_names(), |_, name| {
            self.by_path(&tspath::get_normalized_absolute_path(name, current))
        });
        let mut all = lock(numbers);
        let named = named.into_iter();
        let named = named.map(|found| (By::Path, all.of_led(found, Vec::new())));
        let mut seen = File::default();
        seen.leads_to(named);
        drop(all);
        let config = &self.options.config_file_path;
        let home = match config.is_empty() {
            true => current.to_owned(),
            false => tspath::get_directory_path(config),
        };
        let from = tspath::combine_paths(&home, &[INFERRED_TYPES_CONTAINING_FILE]);
        let names = get_automatic_type_directive_names(&self.options, current, self.sources.fs());
        let types = names.iter();
        let types = types.map(|name| Wish::new(By::Types, name.as_str(), ModuleKind::NONE));
        seen.leads_to(self.fulfil(numbers, &from, types));
        seen
    }

    fn path(&self, name: &str) -> Path {
        path(self.sources, name)
    }

    fn found(&self, name: &str, package: &PackageId, is_packed: bool) -> Found {
        found(self.sources, name, package, is_packed)
    }

    /// The file that a path means which somebody has written in a config, or in `/// <reference path="./cart.ts" />`.
    fn by_path(&self, path: &str) -> Option<Found> {
        if tspath::is_network_path(path) {
            return None;
        }
        let fs = self.sources.fs();
        let name = if tspath::has_extension(path) {
            let key = tspath::get_canonical_file_name(path, fs.use_case_sensitive_file_names());
            let mut endings = self.all_endings.iter();
            let is_read = endings.any(|ending| tspath::file_extension_is_one_of(&key, &[ending]));
            (is_read && fs.file_exists(path)).then(|| path.to_owned())
        } else {
            let endings = self.endings.first()?.iter();
            let mut names = endings.map(|ending| format!("{path}{ending}"));
            names.find(|name| fs.file_exists(name))
        };
        Some(self.found(&name?, &PackageId::default(), false))
    }

    /// Looks into a file that is there. `known`: what its text says when somebody has read it on the disk. Else that comes with it.
    fn look(
        &self,
        numbers: &Mutex<Numbers>,
        begun: &Begun,
        known: Option<&Arc<Part>>,
        room: &mut Vec<u8>,
    ) -> Option<(File, Option<Arc<Part>>)> {
        let (name, options) = (&*begun.name, &*self.options);
        let data = data(&self.resolver, options, name);
        let is_json = name.ends_with(tspath::EXTENSION_JSON);
        let is_script = matches!(
            ensure_script_kind_from_file_name(name),
            ScriptKind::JS | ScriptKind::JSX
        );
        let is_never_written = tspath::is_declaration_file_name(name)
            || is_json && options.out_dir.is_empty()
            || is_script && options.no_emit_for_js_files.is_true();
        let home = (!is_never_written).then(|| data.package_json_directory.clone());
        let home = home.filter(|home| !home.is_empty()).map(Note::Home);
        let home = home.map(|home| lock(numbers).of_note(home));
        let mut seen = File {
            is_there: true,
            notes: home.into_iter().collect(),
            ..File::default()
        };
        if is_json {
            return Some((seen, None));
        }
        let is_told = self.sources.is_told(name);
        let mut text = None;
        let known = known.filter(|part| part.exact.is_some() && !is_told);
        let part = match known {
            Some(known) => known.clone(),
            None => {
                let look = |of: &str| {
                    let part = Part::exact(name, of);
                    // Then the compiler has to say what comes with it.
                    let is_sure = part
                        .exact
                        .as_ref()
                        .is_some_and(|exact| exact.sure.is_some());
                    let text = (!is_sure).then(|| of.to_owned());
                    (part, text)
                };
                let part;
                (part, text) = self.sources.look(name, room, look)?;
                Arc::new(part)
            }
        };
        let exact = part.exact.as_ref().expect("no other one is taken");
        seen.for_everyone = part.for_everyone;
        (seen.passes_on, seen.length) = (exact.passes_on, exact.length);
        let stays = part.for_everyone || is_told || begun.is_asked;
        let parsed;
        let wishes = if let Some(count) = exact.sure.filter(|_| !stays) {
            let mode = self.mode(name, &data);
            let made = self.made(name, true, None, mode).into_iter();
            let leads = part.leads[..count].iter();
            let leads = leads.map(|path| Wish::new(By::Import, path, mode));
            made.chain(leads).collect()
        } else {
            parsed = self.parse(name, &data, text, stays)?;
            seen.for_everyone |= speaks_for_everyone(parsed.file);
            self.wishes(name, &data, &parsed)
        };
        // Some files of packages have thousands of imports, and nobody goes there.
        let counts = |wish: &Wish| begun.leads_on || begun.is_asked || wish.by == By::Adds;
        let wishes = wishes.into_iter().filter(counts);
        seen.leads_to(self.fulfil(numbers, name, wishes));
        Some((seen, (known.is_none() && !is_told).then_some(part)))
    }

    /// Finds out where all of these lead from a file.
    fn fulfil<'t>(
        &self,
        numbers: &Mutex<Numbers>,
        file: &str,
        wishes: impl IntoIterator<Item = Wish<'t>>,
    ) -> Vec<(By, Led)> {
        let wishes = wishes.into_iter();
        let wishes: Vec<_> = wishes.map(|wish| (self.key(file, &wish), wish)).collect();
        let all = lock(numbers);
        let known = |key: &Option<Key>| all.led.get(key.as_ref()?).cloned();
        let known: Vec<_> = wishes.iter().map(|(key, _)| known(key)).collect();
        drop(all);
        let led = wishes.into_iter().zip(known).map(|((key, wish), known)| {
            let led = known.unwrap_or_else(|| {
                let (found, notes) = self.lead(file, &wish);
                let mut all = lock(numbers);
                let led = all.of_led(found, notes);
                all.led.extend(key.map(|key| (key, led.clone())));
                led
            });
            (wish.by, led)
        });
        led.collect()
    }

    /// Nothing for what hardly anybody asks for twice.
    fn key(&self, file: &str, Wish { by, name, mode }: &Wish) -> Option<Key> {
        if matches!(by, By::Path | By::Types) {
            return None;
        }
        let folder = tspath::get_directory_path(file);
        let (from, name) = self.resolver.way(&folder, name);
        Some(Key {
            from,
            name: name.into_owned(),
            mode: *mode,
            is_declared: tspath::is_declaration_file_name(file),
        })
    }

    /// Where this leads from a file, and what the compiler remembers because of it.
    fn lead(&self, file: &str, Wish { by, name, mode }: &Wish) -> (Option<Found>, Vec<Note>) {
        let mut notes = Vec::new();
        // `by`: the path when the way goes over a link.
        let link =
            |by: &str, to: &str| (!by.is_empty()).then(|| Note::Link(by.to_owned(), to.to_owned()));
        let found = match by {
            By::Path => {
                let path = tspath::resolve_file(&tspath::get_directory_path(file), name);
                // A file can name itself.
                self.by_path(&path)
                    .filter(|found| found.path != self.path(file))
            }
            By::Types => {
                let resolver = &self.resolver;
                let led = resolver.resolve_type_reference_directive(name, file, *mode, None);
                Some(led.0).filter(|led| led.is_resolved()).map(|led| {
                    let (to, is_packed) = (led.resolved_file_name, led.is_external_library_import);
                    notes.extend(link(led.original_path, to));
                    self.found(to, &led.package_id, is_packed)
                })
            }
            By::Import | By::Made | By::Adds => {
                let led = self.resolver.resolve_module_name(name, file, *mode, None);
                let led = led.ok().map(|(led, _)| led);
                led.filter(|led| led.is_resolved()).and_then(|led| {
                    let (to, is_packed) = (led.resolved_file_name, led.is_external_library_import);
                    notes.extend(link(led.original_path, to));
                    if !led.package_id.name.is_empty() {
                        let is_declared = led.extension() == tspath::EXTENSION_DTS;
                        let name = led.package_id.name.to_owned();
                        notes.push(Note::Package(name, is_declared));
                    }
                    let blank = self.blank[usize::from(tspath::is_declaration_file_name(file))];
                    let brings = brings(&self.options, &led, blank, false);
                    (brings == Brings::File).then(|| self.found(to, &led.package_id, is_packed))
                })
            }
        };
        (found, notes)
    }

    /// How the compiler looks for what a statement of this file imports.
    fn mode(&self, name: &str, data: &SourceFileMetaData) -> ResolutionMode {
        let options = &*self.options;
        let format = tsrs_ast::get_emit_module_format_of_file_worker(name, options, data);
        match counts(options) {
            true => syntax_of_statement(format),
            false => ModuleKind::NONE,
        }
    }

    /// What the compiler imports into a file by itself: its helpers, and what tags need.
    fn made(
        &self,
        name: &str,
        is_module: bool,
        file: Option<P<SourceFile>>,
        mode: ResolutionMode,
    ) -> Vec<Wish<'static>> {
        let options = &*self.options;
        let kind = ensure_script_kind_from_file_name(name);
        let is_js = matches!(kind, ScriptKind::JS | ScriptKind::JSX);
        let mut made = Vec::new();
        let has_helpers = is_js
            || !tspath::is_declaration_file_name(name)
                && (options.get_isolated_modules() || is_module);
        if options.import_helpers.is_true() && has_helpers {
            made.push(Wish::new(By::Made, "tslib", mode));
        }
        if is_js || kind == ScriptKind::TSX {
            let base = tsrs_ast::get_jsx_implicit_import_base(options, file);
            let path = tsrs_ast::get_jsx_runtime_import(&base, options);
            made.extend((!path.is_empty()).then(|| Wish::new(By::Made, path, mode)));
        }
        made
    }

    /// The syntax tree of a file. When it `stays`, the compiler gets the same one afterwards.
    fn parse(
        &self,
        name: &str,
        data: &SourceFileMetaData,
        text: Option<String>,
        stays: bool,
    ) -> Option<Arc<Parsed>> {
        let how = SourceFileParseOptions {
            file_name: name.to_owned(),
            path: self.path(name),
            external_module_indicator_options: tsrs_ast::get_external_module_indicator_options(
                name,
                &self.options,
                data,
            ),
        };
        if stays {
            return self.sources.file(how);
        }
        if let Some(known) = self.sources.known(&how) {
            return Some(known);
        }
        let text = text.or_else(|| self.sources.fs().read_file(name))?;
        let (length, kind) = (text.len(), ensure_script_kind_from_file_name(name));
        let parse = || Some(parse_source_file_owned(how, text, kind));
        Parsed::new(length, false, parse).map(Arc::new)
    }

    /// What a file asks for by its syntax tree, in the order in which the compiler goes there. The names lie in the memory of that.
    fn wishes<'t>(
        &self,
        name: &str,
        data: &SourceFileMetaData,
        parsed: &'t Parsed,
    ) -> Vec<Wish<'t>> {
        let file = parsed.file;
        let tree = file.get();
        let options = &*self.options;
        let named = parsed.paths.iter();
        let named = named.map(|one| Wish::new(By::Path, one.file_name.as_str(), ModuleKind::NONE));
        let types = tree.type_reference_directives().iter().map(|one| {
            let mode = match one.resolution_mode {
                ModuleKind::NONE => usual_mode(name, data, options),
                mode => mode,
            };
            Wish::new(By::Types, one.file_name.as_str(), mode)
        });
        let is_module = tsrs_ast::is_external_module(file);
        let made = self.made(name, is_module, Some(file), self.mode(name, data));
        let imports = tree.imports().iter().map(|path| (By::Import, *path));
        let adds_to = tree.module_augmentations().iter();
        let adds_to = adds_to.filter(|path| path.kind() == Kind::StringLiteral);
        let imports = imports.chain(adds_to.map(|path| (By::Adds, *path)));
        let imports = imports.filter(|(_, path)| {
            let is_source = path.parent().is_some_and(tsrs_ast::is_source_phase_import);
            !path.text().is_empty()
                && !is_source
                && !tree.ambient_module_names().contains(&path.text())
        });
        let imports = imports
            .map(|(by, path)| Wish::new(by, path.text(), mode_at(name, data, path, options)));
        named.chain(types).chain(made).chain(imports).collect()
    }
}

/// Does this file declare something that others see without importing it?
fn speaks_for_everyone(file: P<SourceFile>) -> bool {
    let mut statements = file.statements().nodes().iter();
    !tsrs_ast::is_external_or_common_js_module(file)
        || !file.module_augmentations().is_empty()
        // `export as namespace Shop`
        || file.is_declaration_file()
            && statements.any(|one| one.kind() == Kind::NamespaceExportDeclaration)
}

#[cfg(test)]
mod tests;
