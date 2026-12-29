//! The compiler of one question. It is `tsrs`, TypeScript 7 in Rust, and a part of this program.
//!
//! Which files it finds says `given.rs`. A file is parsed once for all projects of a question that want it in the same
//! way. What limits a question holds for the compiler, too: [`Context::guard`] ends the process when it needs too much or
//! does not come to an end, and a panic of the compiler is the failure of one question to it.
//!
//! Whatever the compiler makes lies in regions of its own and is never moved, and it hands out pointers without saying
//! how long they are good for. Here a region lives as long as somebody has the [`Parsed`] or the [`Loaded`] that it
//! belongs to, and nobody gets a pointer without one of the two.

use std::any::Any;
use std::collections::VecDeque;
use std::fmt::Display;
use std::mem::{forget, take};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::{Builder, JoinHandle};

use oma_code_core::{Context, OwnWork, Reason, Refusal, with_room};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use tsrs_ast::{
    ExternalModuleIndicatorOptions, FileReference, Kind, SourceFile, SourceFileParseOptions,
};
use tsrs_compiler::{
    CheckerHandle, CheckerPool, CompilerHost, PooledChecker, Program, ProgramOptions,
    ProgramRegions, free_unshared_program, new_compiler_host, new_program,
};
use tsrs_contentmapper::{self as contentmapper, Mapper};
use tsrs_core::arena::{Region, escape_scratch};
use tsrs_core::tspath::{Path, to_path};
use tsrs_core::{
    CheckerLifetime, CompilerOptions, P, ensure_script_kind_from_file_name, get_checker_lifetime,
};
use tsrs_diagnostics::Message;
use tsrs_module::{ResolutionHost, ResolverOptions};
use tsrs_parser::{parse_source_file_embedded, parse_source_file_owned};
use tsrs_tsoptions::{
    ParseConfigHost, ParsedCommandLine, get_default_lib_file_name, get_lib_file_name,
    get_parsed_command_line_of_config_file,
};
use tsrs_vfs::{FS, bundled};

use crate::disk::{folder, join};
use crate::given::Files;
use crate::late::{Demand, Late, Leads};
use crate::lookups::Lookups;
use crate::trail::{Parts, Tools};

/// Why a step has no result.
#[derive(Debug)]
pub enum Failure {
    /// The question is over: a limit is reached, or nobody waits for the answer.
    Refused(Refusal),
    /// The compiler fails at this. It can still answer others.
    Unexpected(String),
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<Failure> for Refusal {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Refused(refusal) => refusal,
            Failure::Unexpected(message) => Self::new(Reason::EngineFailed, message),
        }
    }
}

/// A result for each of many questions. A text says why the compiler has no answer to one of them.
pub type Each<T> = Vec<Result<T, String>>;

/// What the compiler does in this function. A panic says why it cannot.
pub fn tried<T>(what: &str, work: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(work)).map_err(|panic| format!("tsrs, {what}: {}", said(&*panic)))
}

/// The first line of a panic says what it was.
fn said(panic: &(dyn Any + Send)) -> &str {
    let text = panic.downcast_ref::<String>().map(String::as_str);
    let text = text.or_else(|| panic.downcast_ref::<&str>().copied());
    let first = text.and_then(|text| text.lines().next());
    first.unwrap_or("it stopped")
}

/// How the program of a project gets its files.
pub enum Load {
    /// All from the beginning.
    Whole,
    /// The same, but there is no program when they have more text than this.
    Small(usize),
    /// The same with every option of the user, because somebody asks what is wrong in a file.
    ForErrors(usize),
    /// For the same question, but most of them come only when the checker asks for them.
    Demanded(Arc<Demand>),
    /// Most of them come only when the checker asks for them. These are files of packages for which one has asked before,
    /// see [`Leads`].
    Late(HashSet<String>),
}

/// The compiler of one question.
pub struct Engine<'q> {
    context: &'q Context,
    sources: Arc<Sources>,
    /// Nothing once it was ended before its time.
    memory: Option<OwnWork>,
}

impl<'q> Engine<'q> {
    /// It loads nothing yet. `usual_mb` is the memory that this process normally needs with what it will load.
    pub fn start(context: &'q Context, files: &Arc<Files>, usual_mb: u32) -> Result<Self, Refusal> {
        Ok(Self {
            context,
            memory: Some(context.work(usual_mb)?),
            sources: Arc::new(Sources::new(files)),
        })
    }

    /// Memory for a step that needs more than the compiler was started for. `false`: others wait for it, so
    /// this one has to end and a new one has to wait, too.
    pub fn reserve(&self, usual_mb: u32) -> bool {
        let memory = self.memory.as_ref();
        memory.is_some_and(|memory| memory.reserve(usual_mb))
    }

    /// Gives its memory back before its time.
    pub fn end(&mut self) {
        self.memory = None;
        self.clear();
    }

    /// Forgets all files.
    pub fn clear(&self) {
        self.sources.parsed().clear();
        *self.sources.last_lookups() = None;
    }

    /// From now on these files have another text.
    pub fn forget(&self, keys: &[String]) {
        let mut parsed = self.sources.parsed();
        for key in keys {
            parsed.remove(key.as_str());
        }
    }

    /// Forgets the files that nobody has any more.
    pub fn tidy(&self) {
        let is_needed = |way: &Way| match way.get() {
            Some(Some(parsed)) => Arc::strong_count(parsed) > 1,
            Some(None) => false,
            // Somebody is about to parse it.
            None => true,
        };
        self.sources.parsed().retain(|_, ways| {
            ways.retain(|(_, way)| is_needed(way));
            !ways.is_empty()
        });
    }

    /// The files that the compiler finds for a config, for tests.
    #[cfg(test)]
    pub fn listed(files: &Arc<Files>, config: &str) -> Vec<String> {
        let sources = Sources::new(files);
        let (line, _) = get_parsed_command_line_of_config_file(config, None, None, &sources, None);
        line.unwrap().file_names().to_vec()
    }

    /// Parses one file, unless it is there already for a project. `full` is its path, and `key` the same as the
    /// compiler writes it.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn parse(&self, full: &str, key: &str) -> Result<Arc<Parsed>, Failure> {
        self.context.check()?;
        let known = self.sources.parsed().get(key).and_then(|ways| {
            let mut ways = ways.iter();
            ways.find_map(|(_, way)| way.get()?.clone())
        });
        if let Some(known) = known {
            return Ok(known);
        }
        let options = SourceFileParseOptions {
            file_name: full.to_owned(),
            path: Path::new(key),
            external_module_indicator_options: ExternalModuleIndicatorOptions::default(),
        };
        let parsed = tried("parse", || self.sources.file(options)).map_err(Failure::Unexpected)?;
        parsed.ok_or_else(|| Failure::Unexpected(format!("tsrs cannot read {full}")))
    }

    /// Loads the project of a config. Nothing when that is too much, see [`Load`].
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn load(&self, config: &str, how: Load) -> Result<Option<Rc<Loaded>>, Failure> {
        self.context.check()?;
        let load = || Loaded::new(&self.sources, config, how);
        let loaded = tried("load", load).map_err(Failure::Unexpected)?;
        loaded
            .map(|loaded| loaded.map(Rc::new))
            .map_err(|why| Failure::Unexpected(format!("tsrs, {config}: {why}")))
    }

    /// Lets somebody go through files with what the compiler knows about them, see [`Trail`](crate::trail::Trail).
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn walk<T>(
        &self,
        config: &str,
        asked: &HashSet<String>,
        parts: &mut Parts,
        go: impl FnOnce(&mut Tools) -> Result<T, Refusal>,
    ) -> Result<T, Failure> {
        let mut tools = Tools {
            context: self.context,
            sources: &self.sources,
            config,
            asked,
            parts,
        };
        let gone = tried("walk", || go(&mut tools)).map_err(Failure::Unexpected)?;
        Ok(gone?)
    }

    /// Asks a question about a program that is loaded.
    pub fn ask<T>(
        &self,
        what: &str,
        work: impl FnOnce() -> T,
    ) -> Result<Result<T, String>, Refusal> {
        self.context.check()?;
        Ok(tried(what, work))
    }
}

impl Drop for Engine<'_> {
    fn drop(&mut self) {
        if self.context.ends_with_question() {
            // To give all of it back one by one takes long after a large project, and the system does not need that.
            forget(self.sources.clone());
        }
    }
}

/// A file as the compiler has parsed it.
pub struct Parsed {
    pub file: P<SourceFile>,
    /// What stands in `/// <reference path="./cart.ts" />`. The file itself has as many of them as the compiler shall follow.
    pub paths: &'static [P<FileReference>],
    /// Its text, its nodes and what they declare.
    _region: Region,
}

impl Parsed {
    /// Parses a text by itself, whatever project it belongs to. The path begins at the root in any case.
    pub fn of(path: &str, text: &str) -> Arc<Self> {
        Self::alone(path, text, true)
    }

    /// The same without a word about what the names in it mean. That is enough to see what stands at a place.
    pub fn read(path: &str, text: &str) -> Arc<Self> {
        Self::alone(path, text, false)
    }

    fn alone(path: &str, text: &str, is_bound: bool) -> Arc<Self> {
        let path = format!("/{}", path.trim_start_matches('/'));
        let kind = ensure_script_kind_from_file_name(&path);
        let options = SourceFileParseOptions {
            path: Path::new(&path),
            file_name: path,
            external_module_indicator_options: ExternalModuleIndicatorOptions::default(),
        };
        let parse = || Some(parse_source_file_owned(options, text.to_owned(), kind));
        Arc::new(Self::new(text.len(), is_bound, parse).unwrap())
    }

    /// It has room for what follows from a text of this length. The compiler counts on ten times as much, too.
    /// `is_bound`: does it have to say what the names mean?
    pub fn new(
        length: usize,
        is_bound: bool,
        parse: impl FnOnce() -> Option<P<SourceFile>> + Send,
    ) -> Option<Self> {
        let region = Region::new((10 * length + 4096).min(64 << 20));
        let scope = region.enter();
        if escape_scratch().is_some() {
            // The checker has memory for a moment, and then the parser puts all that has to stay beside what the checker has made.
            // A thread of its own knows nothing of this.
            drop(scope);
            return with_room(|| Self::new(length, is_bound, parse));
        }
        let file = parse()?;
        if is_bound {
            tsrs_binder::bind_source_file(file);
        }
        drop(scope);
        region.trim();
        Some(Self {
            file,
            paths: file.referenced_files.get(),
            _region: region,
        })
    }
}

impl Parsed {
    /// Is this a node of its tree? The compiler makes one for an editor where a word has none, which only knows the
    /// node that it stands in.
    pub fn has(&self, node: P<tsrs_ast::Node>) -> bool {
        if node.kind() as u32 >= Kind::FIRST_NODE as u32 {
            return true;
        }
        let mut found = false;
        if let Some(parent) = node.parent() {
            parent.for_each_child(&mut |child| {
                found |= child == node;
                found
            });
        }
        found
    }
}

/// A project as the compiler has it, with all that it finds out about it.
pub struct Loaded {
    pub program: &'static Program,
    /// What gives its checker the files that come later.
    pub late: Option<&'static Late>,
    /// Those that the program has itself.
    first: HashMap<P<SourceFile>, Arc<Parsed>>,
    /// So much text its files had when it was loaded, without the library.
    pub length: usize,
    /// Where its imports lead, when others ask for that, too.
    _lookups: Option<Lookups>,
    /// What this thread has made for it, and what the others have.
    _region: Region,
    _regions: Arc<ProgramRegions>,
}

/// What says where imports lead. `full`: the options when the compiler does not have all of them, see [`Sources::line`].
fn with_paths(options: ResolverOptions<'static>, full: Option<P<CompilerOptions>>) -> Lookups {
    let compiler_options = full.unwrap_or(options.compiler_options);
    Lookups::alone(ResolverOptions {
        compiler_options,
        ..options
    })
}

impl Loaded {
    fn new(sources: &Arc<Sources>, config: &str, how: Load) -> Result<Option<Self>, &'static str> {
        let is_for_errors = matches!(how, Load::ForErrors(_) | Load::Demanded(_));
        let any = usize::MAX;
        let (most, late) = match how {
            Load::Whole => (any, None),
            Load::Small(most) | Load::ForErrors(most) => (most, None),
            Load::Late(brought) => (any, Some((brought, None))),
            Load::Demanded(demand) => (any, Some((HashSet::default(), Some(demand)))),
        };
        *sources.given() = Given {
            most,
            demand: late.as_ref().and_then(|(_, demand)| demand.clone()),
            ..Given::default()
        };
        let region = Region::new(64 << 10);
        let scope = region.enter();
        let line = sources.line(config, is_for_errors);
        let (line, full) = line.ok_or("the config is not there")?;
        let lookups = is_for_errors.then(|| sources.lookups(&line)).flatten();
        let known = lookups.clone();
        let resolver = move |options| known.clone().unwrap_or_else(|| with_paths(options, full));
        let regions = Arc::<ProgramRegions>::default();
        let mut options = ProgramOptions::new(P::new(line), sources.clone());
        options.use_source_of_project_reference = true;
        options.size_load_pool = true;
        options.regions = Some(regions.clone());
        // The compiler makes its resolver first, and then the pool, once it has read all files.
        let made = Arc::<OnceLock<&'static Late>>::default();
        if let Some((alone, demand)) = late {
            let alone = Arc::new(alone);
            let leads = Arc::<OnceLock<Leads>>::default();
            let first = leads.clone();
            options.create_module_resolver = Some(Arc::new(move |options| {
                let leads = first.get_or_init(|| Leads {
                    resolver: resolver(options),
                    alone: alone.clone(),
                    demand: demand.clone(),
                });
                Box::new(leads.clone())
            }));
            let (late, sources) = (made.clone(), sources.clone());
            options.create_checker_pool = Some(Arc::new(move |program| {
                let late = late.get_or_init(|| {
                    let leads = leads.get().expect("it is there").clone();
                    Box::leak(Box::new(Late::new(program, sources.clone(), leads)))
                });
                Box::new(Checkers::new(*late))
            }));
        } else {
            options.create_module_resolver =
                Some(Arc::new(move |options| Box::new(resolver(options))));
            options.create_checker_pool =
                Some(Arc::new(|program| Box::new(Checkers::new(program))));
        }
        let program = new_program(&tsrs_core::Context::background(), options);
        let program = program.map_err(|_| "it stopped")?;
        let given = take(&mut *sources.given());
        let is_too_much = given.is_too_much();
        if !is_too_much {
            program.bind_source_files();
        }
        drop(scope);
        let files = given.files.into_iter();
        let loaded = Self {
            program,
            late: made.get().copied(),
            first: files.map(|parsed| (parsed.file, parsed)).collect(),
            length: given.length,
            _lookups: lookups,
            _region: region,
            _regions: regions,
        };
        Ok((!is_too_much).then_some(loaded))
    }

    /// A file that belongs to it, with its memory.
    pub fn parsed(&self, file: P<SourceFile>) -> Option<Arc<Parsed>> {
        let first = self.first.get(&file).cloned();
        first.or_else(|| self.late?.parsed(file))
    }

    /// The file with this path, if it is there by now.
    pub fn file(&self, path: &Path) -> Option<P<SourceFile>> {
        match self.late {
            Some(late) => late.get(path),
            None => self.program.get_source_file_by_path(path),
        }
    }

    /// All files that are there by now, in the order in which they came.
    pub fn files(&self) -> Vec<P<SourceFile>> {
        let first = self.program.get_source_files().iter().copied();
        let late = self.late.map(Late::files);
        first.chain(late.into_iter().flatten()).collect()
    }
}

impl Drop for Loaded {
    fn drop(&mut self) {
        // SAFETY: `new_program` has made it, and it shares nothing with another one. Whoever has a pointer into it has
        // this `Loaded` as well, so there is none any more.
        unsafe { free_unshared_program(self.program) };
        if let Some(late) = self.late.take() {
            // SAFETY: it comes out of a box that was made for this program alone, and only its checkers had it.
            drop(unsafe { Box::from_raw(std::ptr::from_ref(late).cast_mut()) });
        }
    }
}

/// The checkers of a project: one for questions, and another one that looks for mistakes, so that no question changes
/// what is said about them. Each is made when somebody asks for it.
struct Checkers {
    program: &'static dyn tsrs_checker::Program,
    slots: [OnceLock<Arc<Slot>>; 2],
}

struct Slot {
    checker: Mutex<PooledChecker>,
    /// Everything that the checker makes. It goes after the checker.
    region: Region,
    is_taken: AtomicBool,
}

impl Checkers {
    fn new(program: &'static dyn tsrs_checker::Program) -> Self {
        let slots = Default::default();
        Self { program, slots }
    }
}

impl CheckerPool for Checkers {
    fn get_checker(&self, context: &tsrs_core::Context, _: Option<P<SourceFile>>) -> CheckerHandle {
        let is_for_mistakes = get_checker_lifetime(context) == CheckerLifetime::Diagnostics;
        let slot = self.slots[usize::from(is_for_mistakes)].get_or_init(|| {
            let region = Region::new(1 << 20);
            let scope = region.enter();
            let checker = PooledChecker::new(tsrs_checker::new_checker(self.program));
            drop(scope);
            Arc::new(Slot {
                checker: Mutex::new(checker),
                region,
                is_taken: AtomicBool::new(false),
            })
        });
        let is_taken = slot.is_taken.swap(true, Ordering::Acquire);
        assert!(!is_taken, "somebody has the checker already");
        let mut checker = slot.checker.lock().unwrap_or_else(PoisonError::into_inner);
        let (checker, scope) = (checker.as_non_null(), slot.region.enter());
        let slot = slot.clone();
        let release = move || {
            drop(scope);
            slot.is_taken.store(false, Ordering::Release);
        };
        // SAFETY: the slot has the checker in a box and lives at least as long as `release`, and nobody else gets it
        // before that has run.
        unsafe { CheckerHandle::from_raw(checker, release) }
    }
}

/// The ways in which programs wanted to have a file parsed.
type Ways = Vec<(ExternalModuleIndicatorOptions, Way)>;

/// What came of it, or nothing for a file that is not there. Whoever comes first parses it, and all others wait for that.
type Way = Arc<OnceLock<Option<Arc<Parsed>>>>;

fn in_way(ways: &Ways, wanted: ExternalModuleIndicatorOptions) -> Option<&Way> {
    let mut ways = ways.iter().filter(|(way, _)| *way == wanted);
    ways.next().map(|(_, way)| way)
}

/// The files of a question for all its programs.
pub struct Sources {
    root: String,
    files: Arc<Files>,
    /// The compiler reads the library by itself.
    theirs: Arc<dyn CompilerHost>,
    parsed: Mutex<HashMap<Path, Ways>>,
    given: Mutex<Given>,
    /// The last ones, and what [`Files::moves`] said then.
    lookups: Mutex<Option<(Lookups, usize)>>,
}

/// The files that the program which is made now has got.
#[derive(Default)]
struct Given {
    files: Vec<Arc<Parsed>>,
    /// So much text they have together, and so much they can have. The library does not count: all projects share it.
    length: usize,
    most: usize,
    demand: Option<Arc<Demand>>,
}

impl Given {
    /// Then nobody needs this program, and it gets no other file.
    fn is_too_much(&self) -> bool {
        self.length > self.most
    }
}

impl Sources {
    fn new(files: &Arc<Files>) -> Self {
        let root = files.root().to_owned();
        let all: Arc<dyn FS> = Arc::new(bundled::wrap_fs(files.clone()));
        Self {
            files: files.clone(),
            theirs: new_compiler_host(&root, all, &bundled::lib_path(), None, None, None),
            parsed: Mutex::default(),
            given: Mutex::default(),
            lookups: Mutex::default(),
            root,
        }
    }

    fn parsed(&self) -> MutexGuard<'_, HashMap<Path, Ways>> {
        self.parsed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn given(&self) -> MutexGuard<'_, Given> {
        self.given.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn last_lookups(&self) -> MutexGuard<'_, Option<(Lookups, usize)>> {
        self.lookups.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What says where imports lead in a project with all options of the user. Everybody who comes for the same one gets the same,
    /// until somebody comes for another one. Nothing when it refers to others: the compiler tells its resolver of files that
    /// these would make.
    pub fn lookups(&self, line: &ParsedCommandLine) -> Option<Lookups> {
        let options = line.compiler_options()?;
        if !line.resolved_project_reference_paths().is_empty()
            || !line.content_mapper_extensions().is_empty()
        {
            return None;
        }
        // Each load writes a config of its own. Of its path only the folder counts here.
        let home = folder(&options.config_file_path).unwrap_or_default();
        let options = CompilerOptions {
            config_file_path: join(home, "tsconfig.json"),
            ..(*options).clone()
        };
        let moves = self.files.moves();
        let mut last = self.last_lookups();
        let known = last.take();
        let known = known.filter(|(known, then)| *then == moves && known.is_for(&options));
        let known = known.unwrap_or_else(|| (Lookups::shared(self.theirs.clone(), options), moves));
        Some(last.insert(known).0.clone())
    }

    /// A file that is parsed already.
    pub fn known(&self, options: &SourceFileParseOptions) -> Option<Arc<Parsed>> {
        let all = self.parsed();
        let ways = all.get(&options.path)?;
        in_way(ways, options.external_module_indicator_options)?
            .get()?
            .clone()
    }

    pub fn file(&self, options: SourceFileParseOptions) -> Option<Arc<Parsed>> {
        let wanted = options.external_module_indicator_options;
        let mut all = self.parsed();
        let ways = all.entry(options.path.clone()).or_default();
        let way = in_way(ways, wanted).cloned().unwrap_or_else(|| {
            let way = Way::default();
            ways.push((wanted, way.clone()));
            way
        });
        drop(all);
        way.get_or_init(|| self.parse(options).map(Arc::new))
            .clone()
    }

    /// Begins with the library for these options, because the compiler is going to need it. One of its files takes longer than all
    /// others of a small project. Nobody has to wait for this: the compiler parses by itself what is not there yet.
    pub fn read_library(self: &Arc<Self>, options: &CompilerOptions) -> Option<JoinHandle<()>> {
        let mut names: VecDeque<_> = match &options.lib {
            _ if options.no_lib.is_true() => VecDeque::new(),
            Some(names) => names
                .iter()
                .filter_map(|one| get_lib_file_name(one))
                .collect(),
            None => [get_default_lib_file_name(options).to_owned()].into(),
        };
        names.retain(|name| !self.parsed().contains_key(&self.of_library(name).path));
        if names.is_empty() {
            return None;
        }
        let sources = self.clone();
        let read = move || {
            while let Some(name) = names.pop_front() {
                let options = sources.of_library(&name);
                if sources.parsed().contains_key(&options.path) {
                    continue;
                }
                let parsed = sources.file(options);
                let others = parsed.iter();
                let others = others.flat_map(|one| one.file.lib_reference_directives.get());
                names.extend(others.filter_map(|other| get_lib_file_name(&other.file_name)));
            }
        };
        Builder::new().stack_size(64 << 20).spawn(read).ok()
    }

    fn of_library(&self, name: &str) -> SourceFileParseOptions {
        let file_name = format!("{}/{name}", bundled::lib_path());
        let is_exact = self.files.is_exact();
        SourceFileParseOptions {
            path: to_path(&file_name, &self.root, is_exact),
            file_name,
            ..SourceFileParseOptions::default()
        }
    }

    /// Does the question know this file better than the disk?
    pub fn is_told(&self, path: &str) -> bool {
        self.files.is_told(path)
    }

    /// See [`Files::expect`].
    pub fn expect(&self, files: usize) {
        self.files.expect(files);
    }

    /// See [`Files::look`].
    pub fn look<T>(&self, path: &str, room: &mut Vec<u8>, look: impl Fn(&str) -> T) -> Option<T> {
        self.files.look(path, room, look)
    }

    /// What a config says, with the `paths` that count more. Without `has_paths` they are left out, and all options come
    /// beside it, for the resolver. Nobody else needs them. The compiler goes over all of them for each project, to look for
    /// `${configDir}` and to check them, and the checker does it again for each message about something in another module,
    /// because that says how a user would import it. A large repository can have thousands.
    pub fn line(
        &self,
        config: &str,
        has_paths: bool,
    ) -> Option<(ParsedCommandLine, Option<P<CompilerOptions>>)> {
        let paths = self.files.paths(config);
        // These are absolute, so there is no `${configDir}` in them.
        let told = paths.clone().map(|paths| CompilerOptions {
            paths: Some(if has_paths { paths } else { Arc::default() }),
            paths_base_path: folder(config).unwrap_or_default().to_owned(),
            ..CompilerOptions::default()
        });
        let line = get_parsed_command_line_of_config_file(config, told.as_ref(), None, self, None);
        let mut line = line.0?;
        let options = line.parsed_config.compiler_options;
        let full = options.filter(|_| !has_paths).and_then(|options| {
            let with = |paths| {
                P::new(CompilerOptions {
                    paths,
                    ..(*options).clone()
                })
            };
            let paths = paths.or_else(|| options.paths.clone())?;
            line.parsed_config.compiler_options = Some(with(None));
            Some(with(Some(paths)))
        });
        Some((line, full))
    }

    fn parse(&self, options: SourceFileParseOptions) -> Option<Parsed> {
        let kind = ensure_script_kind_from_file_name(&options.file_name);
        if let Some(text) = bundled::embedded_file(&options.file_name) {
            return Parsed::new(text.len(), true, || {
                Some(parse_source_file_embedded(options, text, kind))
            });
        }
        let text = self.files.read_file(&options.file_name)?;
        Parsed::new(text.len(), true, || {
            Some(parse_source_file_owned(options, text, kind))
        })
    }
}

impl ParseConfigHost for Sources {
    fn fs(&self) -> &dyn FS {
        self.theirs.fs()
    }

    fn get_current_directory(&self) -> &str {
        &self.root
    }
}

impl ResolutionHost for Sources {
    fn fs(&self) -> &dyn FS {
        self.theirs.fs()
    }

    fn get_current_directory(&self) -> &str {
        &self.root
    }
}

impl CompilerHost for Sources {
    fn fs(&self) -> &dyn FS {
        self.theirs.fs()
    }

    fn default_library_path(&self) -> &str {
        self.theirs.default_library_path()
    }

    fn get_current_directory(&self) -> &str {
        &self.root
    }

    fn trace(&self, message: &'static Message, parts: &[&dyn Display]) {
        self.theirs.trace(message, parts);
    }

    fn get_source_file(&self, options: SourceFileParseOptions) -> Option<P<SourceFile>> {
        if self.given().is_too_much() {
            return None;
        }
        let parsed = self.file(options)?;
        let file = parsed.file;
        let mut given = self.given();
        // On demand each file has its place already, and in a circle it would get another one. Only in those that the question is
        // about the compiler has to say when such a path leads nowhere.
        let demand = given.demand.as_ref();
        let is_followed = demand.is_none_or(|demand| demand.asked.contains(file.file_name()));
        file.referenced_files
            .set(if is_followed { parsed.paths } else { &[] });
        if !file.file_name().starts_with("bundled:") {
            given.length += file.text().len();
        }
        given.files.push(parsed);
        Some(file)
    }

    fn get_content_mapped_source_files(
        &self,
        options: SourceFileParseOptions,
        mapper: &Mapper,
    ) -> Result<contentmapper::SourceFiles, contentmapper::Error> {
        self.theirs.get_content_mapped_source_files(options, mapper)
    }

    fn content_mapper_project(&self) -> Option<Arc<dyn contentmapper::Project>> {
        self.theirs.content_mapper_project()
    }

    fn get_resolved_project_reference(
        &self,
        config: &str,
        _: Path,
    ) -> Option<P<ParsedCommandLine>> {
        // The files of a reference take their paths from it.
        self.line(config, true).map(|(line, _)| P::new(line))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use oma_code_core::testing::Project;
    use serde_json::json;

    use super::*;
    use crate::config::Options;
    use crate::disk::{Disk, join};
    use crate::given::Written;

    #[test]
    fn a_panic_is_the_failure_of_one_question() {
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", "const total = 1;")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Arc::new(Files::new(&context, disk.folders()));
        let engine = Engine::start(&context, &files, 25).unwrap();
        let loaded = engine
            .load(&join(disk.root(), "tsconfig.json"), Load::Whole)
            .unwrap()
            .unwrap();
        let count = || {
            let work = || loaded.program.get_source_files().len();
            engine.ask("count", work).unwrap().unwrap()
        };
        assert!(count() > 1);
        let ask = |text: &'static str| {
            let context = tsrs_core::Context::background();
            let work = || {
                let _checker = loaded.program.get_type_checker(&context);
                assert!(text.is_empty(), "{text}");
            };
            engine.ask("nothing", work).unwrap()
        };
        assert_eq!(
            ask("no more\nthan this"),
            Err("tsrs, nothing: no more".to_owned())
        );
        // Whoever comes next gets the same checker.
        assert_eq!(ask(""), Ok(()));
        assert!(count() > 1);
        let gone = engine.load(&join(disk.root(), "gone.json"), Load::Whole);
        let gone = gone.map(drop);
        assert!(matches!(gone, Err(Failure::Unexpected(why)) if why.contains("gone.json")));
    }

    /// While the checker writes a declaration, it has memory only for that moment. A file that it needs then stays for longer.
    #[test]
    fn a_file_that_comes_at_such_a_moment() {
        let moment = Region::new_scratch(4096);
        let _scope = moment.enter_scratch();
        let parsed = Parsed::of("a.ts", "export const a = 1;");
        let mut chunks = parsed._region.chunks().into_iter();
        let at = parsed.file.addr();
        assert!(chunks.any(|(from, length)| (from..from + length).contains(&at)));
    }

    /// Before the compiler asks for its library, all files of it are there, and no others, in the way in which it wants them.
    #[test]
    fn the_library_comes_first() {
        for options in [
            json!({}),
            json!({ "target": "es2017" }),
            json!({ "lib": ["es2015", "dom"] }),
            json!({ "lib": [] }),
            json!({ "noLib": true }),
        ] {
            let config = json!({ "compilerOptions": options, "files": ["a.ts"] }).to_string();
            let project = Project::new(&[("tsconfig.json", &config), ("a.ts", "export {};")]);
            let context = project.context();
            let disk = Disk::new(&context);
            let files = Arc::new(Files::new(&context, disk.folders()));
            let engine = Engine::start(&context, &files, 25).unwrap();
            let sources = &engine.sources;
            let is_library = |path: &str| path.starts_with("bundled:");
            let library = || {
                let parsed = sources.parsed();
                let library = parsed.iter().filter(|(path, _)| is_library(path));
                let ways = library.map(|(path, ways)| (path.to_string(), ways.len()));
                ways.collect::<BTreeMap<_, _>>()
            };
            let config = join(disk.root(), "tsconfig.json");
            let (line, _) = sources.line(&config, true).unwrap();
            let reader = sources.read_library(&line.compiler_options().unwrap());
            if let Some(reader) = reader {
                reader.join().unwrap();
            }
            let before = library();
            let loaded = engine.load(&config, Load::Whole).unwrap().unwrap();
            assert_eq!(library(), before, "{options}");
            let all = loaded.program.get_source_files().iter();
            let of_library = all.filter(|file| is_library(file.path()));
            assert_eq!(of_library.count(), before.len(), "{options}");
            assert!(
                sources
                    .read_library(&line.compiler_options().unwrap())
                    .is_none()
            );
        }
    }

    /// Only the resolver gets the `paths` of a config, unless somebody asks what is wrong in a file. That holds for those that
    /// the config says and for those that count more.
    #[test]
    fn who_gets_the_paths_of_a_config() {
        let options =
            r#"{"compilerOptions": {"paths": {"shop/*": ["./src/*"]}}, "files": ["a.ts"]}"#;
        let project = Project::new(&[
            ("tsconfig.json", options),
            ("a.ts", "import { total } from \"shop/b\";"),
            ("src/b.ts", "export const total = 1;"),
            ("other/b.ts", "export const total = 2;"),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Arc::new(Files::new(&context, disk.folders()));
        let engine = Engine::start(&context, &files, 25).unwrap();
        let written = || {
            let mut written = Written::default();
            let of = |folder| {
                let paths = json!({ "paths": { "shop/*": [join(disk.root(), folder)] } });
                Options::from(paths.as_object().unwrap().clone())
            };
            let config = json!({ "extends": "./tsconfig.json" });
            for (name, options) in [
                ("tsconfig.same.json", Options::default()),
                ("tsconfig.other.json", of("other/*")),
                ("tsconfig.none.json", of("none/*")),
            ] {
                written.config(&join(disk.root(), name), config.clone(), options);
            }
            written
        };
        for (config, leads_to) in [
            ("tsconfig.json", Some("/src/b.ts")),
            ("tsconfig.same.json", Some("/src/b.ts")),
            ("tsconfig.other.json", Some("/other/b.ts")),
            ("tsconfig.none.json", None),
        ] {
            for (how, has_all, has_paths) in [
                (Load::Whole, true, false),
                (Load::Small(usize::MAX), true, false),
                (Load::Late(HashSet::default()), false, false),
                (Load::ForErrors(usize::MAX), true, true),
            ] {
                files.prepare(written(), false);
                let loaded = engine.load(&join(disk.root(), config), how);
                let loaded = loaded.unwrap().unwrap();
                let all = loaded.program.get_source_files().iter();
                let mut all = all.map(|file| file.file_name().trim_start_matches(disk.root()));
                let found = all.find(|name| name.ends_with("/b.ts"));
                assert_eq!(found, leads_to.filter(|_| has_all), "{config}");
                let is_told = loaded.program.options().paths.is_some();
                assert_eq!(is_told, has_paths, "{config}");
            }
        }
    }

    /// That can happen at each file, also at one of the library. The next program gets all of them again.
    #[test]
    fn a_program_with_too_much_text() {
        let project = Project::new(&[
            ("tsconfig.json", "{}"),
            ("a.ts", "import \"./b\"; import \"kit\";"),
            ("b.ts", "export const total = 1;"),
            ("node_modules/kit/index.d.ts", "export {};"),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Arc::new(Files::new(&context, disk.folders()));
        let engine = Engine::start(&context, &files, 25).unwrap();
        let count = |how| {
            let loaded = engine.load(&join(disk.root(), "tsconfig.json"), how);
            let loaded = loaded.unwrap()?;
            Some((loaded.program.get_source_files().len(), loaded.length))
        };
        let all = count(Load::Whole);
        let (files, length) = all.unwrap();
        assert!(files > 3);
        assert_eq!(
            length,
            [
                "import \"./b\"; import \"kit\";",
                "export const total = 1;",
                "export {};"
            ]
            .concat()
            .len()
        );
        for (most, is_there) in [
            (0, false),
            (length - 1, false),
            (length, true),
            (usize::MAX, true),
        ] {
            for how in [Load::Small, Load::ForErrors] {
                assert_eq!(count(how(most)), all.filter(|_| is_there), "{most}");
            }
        }
    }

    #[test]
    fn nobody_takes_a_compiler_apart_at_the_end() {
        let project = Project::new(&[("tsconfig.json", "{}"), ("a.ts", "")]);
        for ends_with_question in [false, true] {
            let context = project.context();
            if ends_with_question {
                context.guard(drop);
            }
            let disk = Disk::new(&context);
            let files = Arc::new(Files::new(&context, disk.folders()));
            let mut engine = Engine::start(&context, &files, 25).unwrap();
            let load = |engine: &Engine| {
                let loaded = engine
                    .load(&join(disk.root(), "tsconfig.json"), Load::Whole)
                    .unwrap()
                    .unwrap();
                let parsed = loaded.first.values().next().unwrap();
                Arc::downgrade(parsed)
            };
            // One that ends before its time gives its memory back in any case.
            let file = load(&engine);
            engine.end();
            assert!(file.upgrade().is_none());
            let engine = Engine::start(&context, &files, 25).unwrap();
            let file = load(&engine);
            drop(engine);
            assert_eq!(file.upgrade().is_some(), ends_with_question);
        }
    }
}
