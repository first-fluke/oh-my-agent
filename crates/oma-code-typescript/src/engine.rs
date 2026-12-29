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
use std::collections::hash_map::Entry;
use std::fmt::Display;
use std::hash::BuildHasher as _;
use std::mem::{forget, take};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use oma_code_core::{Context, OwnWork, Reason, Refusal, with_room};
use rustc_hash::{FxBuildHasher, FxHashMap as HashMap, FxHashSet as HashSet};
use tsrs_ast::{
    ExternalModuleIndicatorOptions, FileReference, Kind, SourceFile, SourceFileParseOptions,
};
use tsrs_compiler::{
    CheckerHandle, CheckerPool, CompilerHost, PooledChecker, Program, ProgramOptions,
    ProgramRegions, free_unshared_program, new_compiler_host, new_program,
};
use tsrs_contentmapper::{self as contentmapper, Mapper};
use tsrs_core::arena::{Region, escape_scratch};
use tsrs_core::tspath::Path;
use tsrs_core::{
    CheckerLifetime, CompilerOptions, P, ResolutionMode, ensure_script_kind_from_file_name,
    get_checker_lifetime,
};
use tsrs_diagnostics::Message;
use tsrs_module::{
    DefaultResolver, DiagAndArgs, ResolutionData, ResolutionHost, ResolvedModule,
    ResolvedProjectReference, ResolvedTypeReferenceDirective, Resolver, ResolverOptions,
    new_resolver,
};
use tsrs_parser::{parse_source_file_embedded, parse_source_file_owned};
use tsrs_tsoptions::{ParseConfigHost, ParsedCommandLine, get_parsed_command_line_of_config_file};
use tsrs_vfs::{FS, bundled};

use crate::disk::folder;
use crate::given::Files;
use crate::graph::{has_code, is_script};
use crate::late::{Demand, Late, Leads};
use crate::trail::{Parts, Trail};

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
    /// All of them with every option of the user, because somebody asks what is wrong in a file.
    ForErrors(Most),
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
        self.sources.parsed().retain(|_, ways| {
            ways.retain(|(_, parsed)| Arc::strong_count(parsed) > 1);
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
        let known = self
            .sources
            .parsed()
            .get(key)
            .and_then(|ways| ways.first())
            .cloned();
        if let Some((_, known)) = known {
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

    /// Loads the project of a config. Nothing when that is too much, see [`Load::Small`].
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

    /// Goes from the files of a config to all others, see [`Trail::follow`].
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn follow(
        &self,
        config: &str,
        asked: &HashSet<String>,
        trail: &mut Trail,
        parts: &mut Parts,
    ) -> Result<bool, Failure> {
        let follow = || trail.follow(self.context, &self.sources, config, asked, parts);
        let is_known = tried("follow", follow).map_err(Failure::Unexpected)?;
        Ok(is_known?)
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
    /// What this thread has made for it, and what the others have.
    _region: Region,
    _regions: Arc<ProgramRegions>,
}

/// What says where imports lead. `full`: the options when the compiler does not have all of them, see [`Sources::line`].
fn with_paths(
    options: ResolverOptions<'static>,
    full: Option<P<CompilerOptions>>,
) -> DefaultResolver<'static> {
    let compiler_options = full.unwrap_or(options.compiler_options);
    new_resolver(ResolverOptions {
        compiler_options,
        ..options
    })
    .with_shared_paths()
}

impl Loaded {
    fn new(sources: &Arc<Sources>, config: &str, how: Load) -> Result<Option<Self>, &'static str> {
        let is_for_errors = matches!(how, Load::ForErrors(_) | Load::Demanded(_));
        let any = Most::ANY;
        let (most, late) = match how {
            Load::Whole => (any, None),
            Load::Small(text) => (Most { text, ..any }, None),
            Load::ForErrors(most) => (most, None),
            Load::Late(brought) => (any, Some((brought, None))),
            Load::Demanded(demand) => (any, Some((HashSet::default(), Some(demand)))),
        };
        let mut known = take(&mut sources.given().known);
        // Those that the last program has not read come next again.
        known.retain(|_, is_ahead| !*is_ahead);
        *sources.given() = Given {
            most,
            known,
            demand: late.as_ref().and_then(|(_, demand)| demand.clone()),
            ..Given::default()
        };
        let region = Region::new(64 << 10);
        let scope = region.enter();
        let line = sources.line(config, is_for_errors);
        let (line, full) = line.ok_or("the config is not there")?;
        if most.ahead < usize::MAX {
            let mut given = sources.given();
            for name in line.file_names().iter().filter(|name| has_code(name)) {
                given.expect(name, config);
            }
        }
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
            let known = leads.clone();
            options.create_module_resolver = Some(Arc::new(move |options| {
                let leads = known.get_or_init(|| Leads {
                    resolver: Arc::new(with_paths(options, full)),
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
            let sources = sources.clone();
            options.create_module_resolver = Some(Arc::new(move |options| {
                let has_scripts = options.compiler_options.get_allow_js();
                let resolver = with_paths(options, full);
                if most.ahead == usize::MAX {
                    return Box::new(resolver);
                }
                Box::new(Ahead {
                    resolver,
                    sources: sources.clone(),
                    has_scripts,
                    is_over: AtomicBool::new(false),
                })
            }));
            options.create_checker_pool =
                Some(Arc::new(|program| Box::new(Checkers::new(program))));
        }
        let program = new_program(&tsrs_core::Context::background(), options);
        let program = program.map_err(|_| "it stopped")?;
        let mut given = take(&mut *sources.given());
        if !given.is_too_much {
            program.bind_source_files();
            sources.given().known = take(&mut given.known);
        }
        drop(scope);
        let files = given.files.into_iter();
        let loaded = Self {
            program,
            late: made.get().copied(),
            first: files.map(|parsed| (parsed.file, parsed)).collect(),
            length: given.length,
            _region: region,
            _regions: regions,
        };
        Ok((!given.is_too_much).then_some(loaded))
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

/// Of all files to which a single one leads, so many count at most as those that [come next](Most::ahead). A generated module can
/// pass on thousands. They are small and lead nowhere else, and whoever looks for one name in that module needs all of them.
const MOST_OF_ONE: usize = 10;

/// How much a program can have. It needs all of its files, so there is none when they are more than that.
#[derive(Debug, Clone, Copy, Default)]
pub struct Most {
    /// So much text.
    pub text: usize,
    /// So many files with code can come next: the compiler knows of them, and has not read them yet.
    pub ahead: usize,
}

impl Most {
    pub const ANY: Self = Self {
        text: usize::MAX,
        ahead: usize::MAX,
    };
}

/// The ways in which programs wanted to have a file parsed, and what came of it.
type Ways = Vec<(ExternalModuleIndicatorOptions, Arc<Parsed>)>;

fn in_way(ways: &Ways, wanted: ExternalModuleIndicatorOptions) -> Option<Arc<Parsed>> {
    let mut ways = ways.iter().filter(|(way, _)| *way == wanted);
    ways.next().map(|(_, parsed)| parsed.clone())
}

/// The files of a question for all its programs.
pub struct Sources {
    root: String,
    files: Arc<Files>,
    /// The compiler reads the library by itself.
    theirs: Arc<dyn CompilerHost>,
    parsed: Mutex<HashMap<Path, Ways>>,
    given: Mutex<Given>,
}

/// The files that the program which is made now has got.
#[derive(Default)]
struct Given {
    files: Vec<Arc<Parsed>>,
    /// So much text they have together. The library does not count: all projects share it.
    length: usize,
    most: Most,
    /// The files with code that the compiler knows by now, and whether they are among those `ahead`. Only when these have a limit.
    /// A program that gets all of its files leaves those that it has read to the next one. Each has the hash of its name here: it
    /// is only about how many there are, and there can be thousands.
    known: HashMap<u64, bool>,
    /// To so many of them each file was the first to lead.
    by: HashMap<u64, usize>,
    /// So many of them it has not begun to read. For most of one file see [`MOST_OF_ONE`].
    ahead: usize,
    /// Then nobody needs this program, and it gets no other file.
    is_too_much: bool,
    demand: Option<Arc<Demand>>,
}

impl Given {
    /// This file with code comes next because of that one, unless the compiler knows it already. Is it too much now?
    fn expect(&mut self, name: &str, by: &str) -> bool {
        if let Entry::Vacant(known) = self.known.entry(FxBuildHasher.hash_one(name)) {
            let of_one = self.by.entry(FxBuildHasher.hash_one(by)).or_default();
            *of_one += 1;
            let is_ahead = *of_one <= MOST_OF_ONE;
            known.insert(is_ahead);
            self.ahead += usize::from(is_ahead);
            self.is_too_much |= self.ahead > self.most.ahead;
        }
        self.is_too_much
    }

    /// The compiler begins to read this one.
    fn begin(&mut self, name: &str) {
        if self.most.ahead < usize::MAX
            && has_code(name)
            && self.known.insert(FxBuildHasher.hash_one(name), false) == Some(true)
        {
            self.ahead -= 1;
        }
    }

    fn add(&mut self, parsed: Arc<Parsed>) {
        let file = parsed.file;
        if !file.file_name().starts_with("bundled:") {
            self.length += file.text().len();
            self.is_too_much |= self.length > self.most.text;
        }
        self.files.push(parsed);
    }
}

/// The resolver of a program that gets all of its files at once. It says which ones come next.
struct Ahead {
    resolver: DefaultResolver<'static>,
    sources: Arc<Sources>,
    /// Does the compiler read JavaScript?
    has_scripts: bool,
    /// Then nobody needs the program any more.
    is_over: AtomicBool,
}

impl Resolver for Ahead {
    fn resolve_module_name(
        &self,
        name: &str,
        file: &str,
        mode: ResolutionMode,
        by: Option<&dyn ResolvedProjectReference>,
    ) -> Result<(P<ResolvedModule>, Vec<DiagAndArgs>), String> {
        if self.is_over.load(Ordering::Relaxed) {
            return Ok((P::new(ResolvedModule::default()), Vec::new()));
        }
        let found = self.resolver.resolve_module_name(name, file, mode, by)?;
        let led = &found.0;
        let to = led.resolved_file_name;
        // The compiler reads hardly any JavaScript of packages.
        let is_ours = self.has_scripts && !led.is_external_library_import;
        let is_read = led.is_resolved() && (is_ours || !is_script(to));
        if is_read && has_code(to) && self.sources.given().expect(to, file) {
            self.is_over.store(true, Ordering::Relaxed);
        }
        Ok(found)
    }

    fn resolve_module_name_from_directory(
        &self,
        name: &str,
        folder: &str,
        mode: ResolutionMode,
    ) -> Result<(P<ResolvedModule>, Vec<DiagAndArgs>), String> {
        Resolver::resolve_module_name_from_directory(&self.resolver, name, folder, mode)
    }

    fn resolve_type_reference_directive(
        &self,
        name: &str,
        file: &str,
        mode: ResolutionMode,
        by: Option<&dyn ResolvedProjectReference>,
    ) -> (P<ResolvedTypeReferenceDirective>, Vec<DiagAndArgs>) {
        Resolver::resolve_type_reference_directive(&self.resolver, name, file, mode, by)
    }

    fn get_resolution_data(&self) -> P<ResolutionData> {
        self.resolver.get_resolution_data()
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
            root,
        }
    }

    fn parsed(&self) -> MutexGuard<'_, HashMap<Path, Ways>> {
        self.parsed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn given(&self) -> MutexGuard<'_, Given> {
        self.given.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A file that is parsed already.
    pub fn known(&self, options: &SourceFileParseOptions) -> Option<Arc<Parsed>> {
        let all = self.parsed();
        let ways = all.get(&options.path)?;
        in_way(ways, options.external_module_indicator_options)
    }

    pub fn file(&self, options: SourceFileParseOptions) -> Option<Arc<Parsed>> {
        if let Some(known) = self.known(&options) {
            return Some(known);
        }
        let (path, wanted) = (
            options.path.clone(),
            options.external_module_indicator_options,
        );
        // Others can parse it in the meantime. Then theirs counts for everybody.
        let parsed = Arc::new(self.parse(options)?);
        let mut all = self.parsed();
        let ways = all.entry(path).or_default();
        Some(in_way(ways, wanted).unwrap_or_else(|| {
            ways.push((wanted, parsed.clone()));
            parsed
        }))
    }

    /// Does the question know this file better than the disk?
    pub fn is_told(&self, path: &str) -> bool {
        self.files.is_told(path)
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
        let mut given = self.given();
        if given.is_too_much {
            return None;
        }
        given.begin(&options.file_name);
        drop(given);
        let parsed = self.file(options)?;
        let file = parsed.file;
        let mut given = self.given();
        // On demand each file has its place already, and in a circle it would get another one. Only in those that the question is
        // about the compiler has to say when such a path leads nowhere.
        let demand = given.demand.as_ref();
        let is_followed = demand.is_none_or(|demand| demand.asked.contains(file.file_name()));
        file.referenced_files
            .set(if is_followed { parsed.paths } else { &[] });
        given.add(parsed);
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
                (Load::ForErrors(Most::ANY), true, true),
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
            ("tsconfig.json", r#"{"files": ["a.ts"]}"#),
            (
                "a.ts",
                "import \"./b\"; import \"./c\"; import \"kit\"; import \"old\";",
            ),
            ("b.ts", "export const total = 1;"),
            ("c.ts", "export {};"),
            ("node_modules/kit/index.d.ts", "export {};"),
            ("node_modules/old/index.js", "exports.total = 1;"),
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
                "import \"./b\"; import \"./c\"; import \"kit\"; import \"old\";",
                "export const total = 1;",
                "export {};",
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
            let expected = all.filter(|_| is_there);
            assert_eq!(count(Load::Small(most)), expected, "{most}");
        }
        // The file of the config comes next, and then two of the four that it imports. The compiler has soon read the third one,
        // which only declares something, and does not read the last one. Once all of them are read, none comes next any more.
        for (text, ahead, is_there) in [
            (length, 0, false),
            (length, 1, false),
            (length, 2, true),
            (length, 0, true),
            (length - 1, 2, false),
        ] {
            let most = Most { text, ahead };
            let expected = all.filter(|_| is_there);
            assert_eq!(count(Load::ForErrors(most)), expected, "{most:?}");
        }
    }

    /// Then not all of them count, whether a config or a module leads to them.
    #[test]
    fn one_file_that_leads_to_many() {
        let numbers = 0..=MOST_OF_ONE;
        let many: Vec<_> = numbers.clone().map(|n| format!("{n}.ts")).collect();
        let listed: Vec<_> = many.iter().map(|name| format!("\"{name}\"")).collect();
        let listed = format!("{{\"files\": [{}]}}", listed.join(","));
        let passed: String = numbers
            .map(|n| format!("export * from \"./{n}\";\n"))
            .collect();
        for (config, module) in [
            (listed.as_str(), ""),
            (r#"{"files": ["all.ts"]}"#, passed.as_str()),
        ] {
            let mut files = vec![("tsconfig.json", config), ("all.ts", module)];
            files.extend(many.iter().map(|name| (name.as_str(), "export {};")));
            let project = Project::new(&files);
            let context = project.context();
            let disk = Disk::new(&context);
            let files = Arc::new(Files::new(&context, disk.folders()));
            let engine = Engine::start(&context, &files, 25).unwrap();
            for (ahead, is_there) in [(MOST_OF_ONE - 1, false), (MOST_OF_ONE, true)] {
                let text = usize::MAX;
                let how = Load::ForErrors(Most { text, ahead });
                let loaded = engine.load(&join(disk.root(), "tsconfig.json"), how);
                assert_eq!(loaded.unwrap().is_some(), is_there, "{config} {ahead}");
            }
        }
    }

    /// The compiler asks where `declare module "./b"` leads, and does not read that file because of it. When the next program has
    /// it, it still comes next there.
    #[test]
    fn a_file_that_the_last_program_has_not_read() {
        let project = Project::new(&[
            ("tsconfig.json", r#"{"files": ["a.ts"]}"#),
            ("tsconfig.both.json", r#"{"files": ["a.ts", "b.ts"]}"#),
            ("a.ts", "export {};\ndeclare module \"./b\" {}"),
            ("b.ts", "export {};"),
        ]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Arc::new(Files::new(&context, disk.folders()));
        let engine = Engine::start(&context, &files, 25).unwrap();
        let has_b = |config, ahead| {
            let text = usize::MAX;
            let how = Load::ForErrors(Most { text, ahead });
            let loaded = engine.load(&join(disk.root(), config), how).unwrap()?;
            let mut all = loaded.program.get_source_files().iter();
            Some(all.any(|file| file.file_name().ends_with("/b.ts")))
        };
        for (ahead, expected) in [(0, None), (1, Some(true))] {
            assert_eq!(has_b("tsconfig.json", 1), Some(false));
            assert_eq!(has_b("tsconfig.both.json", ahead), expected);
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
