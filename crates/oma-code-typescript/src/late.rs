//! A program whose checker gets most files of the repository only when it asks for them.
//!
//! The compiler reads all that the files of a project import, and all that those import, before it looks at any type. Its
//! checker needs little of that. Only when a type leads through an import, it asks which file stands behind that. So at first
//! only those files are loaded that a question is about, and those that declare something for everyone. Each other one
//! comes when the checker asks for it, and then it is the same as in the whole project.
//!
//! A file that comes so late has no place among the others, and that counts where several of them declare the same. And what
//! it adds to other modules is lost. So whoever wants to know what the whole project says loads it once more, with all of these
//! files from the beginning, until no other one comes, see [`crate::demand`].
//!
//! What is wrong in a file can depend on more than that, so there somebody has gone through the whole project before, see
//! [`crate::trail`]. Then the compiler follows no import at all, and a [`Demand`] says which files there are.

mod names;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use oma_code_core::parallel;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use tsrs_ast::{
    Diagnostic, Kind, Node, NodeFactory, NodeFlags, SourceFile, SourceFileMetaData,
    SourceFileParseOptions, TokenFlags,
};
use tsrs_checker::{Program as Asked, SourceOutputAndProjectReference};
use tsrs_compiler::Program;
use tsrs_core::arena::Region;
use tsrs_core::tspath::{self, Path};
use tsrs_core::{
    CompilerOptions, ModuleKind, ModuleResolutionKind, P, ResolutionMode, ScriptKind, alloc_str,
};
use tsrs_module::packagejson::InfoCacheEntry;
use tsrs_module::{
    DiagAndArgs, INFERRED_TYPES_CONTAINING_FILE, ModeAwareCache, ModeAwareCacheKey, ResolutionData,
    ResolvedModule, ResolvedProjectReference, ResolvedTypeReferenceDirective, Resolver,
    get_resolution_diagnostic, mode_aware_cache_get, symlinks::KnownSymlinks,
};
use tsrs_modulespecifiers::ModuleSpecifierGenerationHost;
use tsrs_tsoptions::ParsedCommandLine;

use crate::engine::{Parsed, Sources};
use crate::lookups::Lookups;

/// What a program for errors has from the beginning, and what it can have at all.
#[derive(Debug, PartialEq)]
pub struct Demand {
    /// The files with which it begins, in this order, by their absolute paths.
    pub files: Vec<String>,
    /// Those of them that the question is about.
    pub asked: HashSet<String>,
    /// Without it nobody asks a checker. Then the compiler only finds out where the imports of the asked files lead.
    pub rest: Option<Arc<Rest>>,
}

/// All that the whole project has.
#[derive(Debug, Default, PartialEq)]
pub struct Rest {
    /// The names of its files. The path of a copy that the compiler leaves out leads to the one that it takes.
    pub files: HashMap<Path, Arc<str>>,
    /// The packages to which its imports lead, and whether one of them leads to a declaration file.
    pub packages: HashMap<String, bool>,
    /// The copies of these files, in the order in which the compiler finds them.
    pub copies: HashMap<Path, Vec<String>>,
    /// Paths that go over a link, and the file to which each of them leads.
    pub links: Vec<(String, String)>,
    /// The folders with a `package.json` around the files that the compiler would write.
    pub homes: Vec<String>,
    /// The same as `links` for the packages that those name. Nobody looks for them before a module needs a name.
    pub named_links: OnceLock<Vec<(String, String)>>,
}

/// Says to the compiler that the imports in files of the repository lead nowhere, so that it does not follow them. What packages
/// and the library import, it follows as always.
#[derive(Clone)]
pub struct Leads {
    pub resolver: Lookups,
    /// Files of packages whose imports it does not follow either. It has them only because a checker has asked for them.
    pub alone: Arc<HashSet<String>>,
    /// With this it follows none, also in packages.
    pub demand: Option<Arc<Demand>>,
}

impl Leads {
    /// Does the compiler load what this file imports?
    fn follows(&self, file: &str) -> bool {
        match &self.demand {
            Some(demand) => {
                demand.rest.is_none() && demand.asked.contains(file) || file.contains(FOR_LIBRARY)
            }
            None => !is_own(file) && !self.alone.contains(file),
        }
    }

    /// The same for `/// <reference types="node" />`. The option `types` asks for them in the name of a file that is not there.
    fn follows_types(&self, file: &str) -> bool {
        match &self.demand {
            Some(demand) => {
                demand.asked.contains(file) || file.ends_with(INFERRED_TYPES_CONTAINING_FILE)
            }
            None => !self.alone.contains(file),
        }
    }

    fn rest(&self) -> Option<&Rest> {
        self.demand.as_ref()?.rest.as_deref()
    }
}

/// In the name of such a file, which is not there, the compiler asks whether a package replaces a part of the library.
const FOR_LIBRARY: &str = "/__lib_node_modules_lookup_";

/// Is it a file of the repository, and no part of a package or of the library?
fn is_own(file: &str) -> bool {
    !file.contains("/node_modules/")
        && !file.starts_with("bundled:")
        && !file.contains("/oma-packages")
}

impl Resolver for Leads {
    fn resolve_module_name(
        &self,
        name: &str,
        file: &str,
        mode: ResolutionMode,
        by: Option<&dyn ResolvedProjectReference>,
    ) -> Result<(P<ResolvedModule>, Vec<DiagAndArgs>), String> {
        match self.follows(file) {
            true => self.resolver.resolve_module_name(name, file, mode, by),
            false => Ok((P::new(ResolvedModule::default()), Vec::new())),
        }
    }

    fn resolve_module_name_from_directory(
        &self,
        name: &str,
        folder: &str,
        mode: ResolutionMode,
    ) -> Result<(P<ResolvedModule>, Vec<DiagAndArgs>), String> {
        self.resolver
            .resolve_module_name_from_directory(name, folder, mode)
    }

    fn resolve_type_reference_directive(
        &self,
        name: &str,
        file: &str,
        mode: ResolutionMode,
        by: Option<&dyn ResolvedProjectReference>,
    ) -> (P<ResolvedTypeReferenceDirective>, Vec<DiagAndArgs>) {
        if !self.follows_types(file) {
            return (
                P::new(ResolvedTypeReferenceDirective::default()),
                Vec::new(),
            );
        }
        self.resolver
            .resolve_type_reference_directive(name, file, mode, by)
    }

    fn get_resolution_data(&self) -> P<ResolutionData> {
        self.resolver.get_resolution_data()
    }
}

/// A module with more imports than this can be a generated one that passes on thousands of others, and the checker asks for each.
const FEW: usize = 32;

/// A file that came later.
pub struct Came {
    pub file: P<SourceFile>,
    /// The files that have asked for it.
    pub by: Vec<Path>,
}

/// The program as its checker sees it.
pub struct Late {
    /// The program with the first files.
    program: &'static Program,
    sources: Arc<Sources>,
    leads: Leads,
    known: Mutex<Known>,
    /// What is found out here.
    region: Region,
}

#[derive(Default)]
struct Known {
    /// The files that came later by their paths. Nothing for a path without a file.
    files: HashMap<Path, Option<Arc<Parsed>>>,
    /// The same in the order in which they came.
    came: Vec<Arc<Parsed>>,
    about: HashMap<Path, Arc<About>>,
    led: HashMap<Path, ModeAwareCache<P<ResolvedModule>>>,
    wants_scripts: bool,
    is_lost: bool,
    /// See [`names`].
    links: Option<P<KnownSymlinks>>,
    named: HashSet<Path>,
}

/// What the compiler finds out about each file that it loads by itself.
struct About {
    data: SourceFileMetaData,
    /// The import that says what tags are. Nobody has written it.
    tags: Option<(String, P<Node>)>,
    /// Its imports by their paths. See [`Late::written`].
    imports: OnceLock<HashMap<&'static str, Vec<P<Node>>>>,
    /// See [`Late::read_ahead`].
    is_ahead: AtomicBool,
}

impl Late {
    pub fn new(program: &'static Program, sources: Arc<Sources>, leads: Leads) -> Self {
        Self {
            program,
            sources,
            leads,
            known: Mutex::default(),
            region: Region::new(64 << 10),
        }
    }

    fn known(&self) -> MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A file that came later, with its memory.
    pub fn parsed(&self, file: P<SourceFile>) -> Option<Arc<Parsed>> {
        let known = self.known();
        let parsed = known.files.get(file.path())?.as_ref()?;
        (parsed.file == file).then(|| parsed.clone())
    }

    /// The files that came later, in the order in which they came.
    pub fn files(&self) -> Vec<P<SourceFile>> {
        self.known().came.iter().map(|parsed| parsed.file).collect()
    }

    pub fn has_come(&self) -> bool {
        !self.known().came.is_empty()
    }

    /// Has somebody asked for JavaScript of a package that the whole project can have? It has such a file only when few others
    /// lead to it, and how many that are is not known here.
    pub fn wants_scripts(&self) -> bool {
        self.known().wants_scripts
    }

    /// Has an import led to a file that the compiler loads, and that the whole project does not have by its [`Rest`]? Then
    /// somebody has gone another way than the compiler.
    pub fn is_lost(&self) -> bool {
        self.known().is_lost
    }

    /// The modules to which a name was given.
    pub fn named(&self) -> HashSet<Path> {
        self.known().named.clone()
    }

    /// The files that came later, with those who have asked for them.
    pub fn came(&self) -> Vec<Came> {
        let files = self.files().into_iter();
        let mut came: Vec<_> = files
            .map(|file| Came {
                file,
                by: Vec::new(),
            })
            .collect();
        let numbers = came.iter().map(|one| one.file.path().clone()).zip(0..);
        let numbers: HashMap<Path, usize> = numbers.collect();
        for (by, led) in &self.known().led {
            for module in led.values().filter(|module| module.is_resolved()) {
                let to = self.source_of(module.resolved_file_name);
                if let Some(number) = numbers.get(&self.path(&to)) {
                    came[*number].by.push(by.clone());
                }
            }
        }
        came
    }

    /// The file with this path, when it is there already.
    pub fn get(&self, path: &Path) -> Option<P<SourceFile>> {
        let first = self.program.get_source_file_by_path(path);
        first.or_else(|| Some(self.known().files.get(path)?.as_ref()?.file))
    }

    /// The same for one that comes now if it is not there yet.
    fn file(&self, path: &Path, name: &str) -> Option<P<SourceFile>> {
        if let Some(file) = self.get(path) {
            return Some(file);
        }
        if self.known().files.contains_key(path) {
            return None;
        }
        let parsed = self.read(path, name);
        let mut known = self.known();
        known.came.extend(parsed.clone());
        known.files.insert(path.clone(), parsed.clone());
        parsed.map(|parsed| parsed.file)
    }

    fn read(&self, path: &Path, name: &str) -> Option<Arc<Parsed>> {
        let data = self.data(name);
        let options = SourceFileParseOptions {
            file_name: name.to_owned(),
            path: path.clone(),
            external_module_indicator_options: tsrs_ast::get_external_module_indicator_options(
                name,
                &self.options_for(path),
                &data,
            ),
        };
        self.sources.file(options)
    }

    /// The project to which this one refers and that has the file, or makes it.
    fn other_project(&self, path: &Path) -> Option<P<ParsedCommandLine>> {
        let by_source = Asked::get_project_reference_from_source(self.program, path);
        let by_output = || Asked::get_project_reference_from_output_dts(self.program, path);
        by_source.or_else(by_output).map(|one| one.resolved)
    }

    /// The options that count for a file. One of another project has those of that.
    fn options_for(&self, path: &Path) -> P<CompilerOptions> {
        let other = self.other_project(path);
        let options = other.and_then(|other| other.compiler_options());
        options.unwrap_or_else(|| self.program.options())
    }

    fn data(&self, name: &str) -> SourceFileMetaData {
        let _scope = self.region.enter();
        data(&self.leads.resolver, &self.program.options(), name)
    }

    fn about(&self, file: P<SourceFile>) -> Arc<About> {
        if let Some(known) = self.known().about.get(file.path()) {
            return known.clone();
        }
        let _scope = self.region.enter();
        let options = self.options_for(file.path());
        let can_have_tags =
            tsrs_ast::is_source_file_js(file) || file.script_kind.get() == ScriptKind::TSX;
        let from = can_have_tags.then(|| {
            let base = tsrs_ast::get_jsx_implicit_import_base(&options, Some(file));
            tsrs_ast::get_jsx_runtime_import(&base, &options)
        });
        let tags = from.filter(|from| !from.is_empty()).map(|from| {
            let factory = NodeFactory::default();
            let path = factory.new_string_literal(alloc_str(&from), TokenFlags::None);
            let import = factory.new_import_declaration(None, None, path, None);
            path.set_parent(Some(import));
            import.set_parent(Some(file.as_node()));
            (from, path)
        });
        let data = self.data(file.file_name());
        let mut known = self.known();
        let about = known.about.entry(file.path().clone());
        about
            .or_insert_with(|| {
                Arc::new(About {
                    data,
                    tags,
                    imports: OnceLock::new(),
                    is_ahead: AtomicBool::new(false),
                })
            })
            .clone()
    }

    /// The imports of this path in a file.
    fn written(&self, file: P<SourceFile>, name: &str) -> Vec<P<Node>> {
        let all = file.imports();
        if all.len() <= FEW {
            let written = all.iter().filter(|path| path.text() == name);
            return written.copied().collect();
        }
        let about = self.about(file);
        let imports = about.imports.get_or_init(|| {
            let mut imports = HashMap::<_, Vec<_>>::default();
            for path in all {
                imports.entry(path.text()).or_default().push(*path);
            }
            imports
        });
        imports.get(name).cloned().unwrap_or_default()
    }

    /// Whoever looks for one name in a module needs all that it passes on by `export * from "./cart"`, and what those pass on. The
    /// checker takes one after the other. When there are many, several threads parse them as soon as it asks for the first.
    fn read_ahead(&self, rest: &Rest, file: P<SourceFile>) {
        let is_large = file.imports().len() > FEW;
        if !is_large || self.about(file).is_ahead.swap(true, Ordering::Relaxed) {
            return;
        }
        let (mut open, mut seen) = (vec![file], HashSet::default());
        while !open.is_empty() {
            let mut next = Vec::new();
            for file in open {
                for at in file.imports().iter().filter(|at| passes_all_on(**at)) {
                    let mode = Asked::get_mode_for_usage_location(self, file, *at);
                    let led = self.lead(file, at.text(), mode);
                    let Some(name) = rest.files.get(&self.path(led.resolved_file_name)) else {
                        continue;
                    };
                    let path = self.path(name);
                    if self.get(&path).is_none() && seen.insert(path.clone()) {
                        next.push((path, name));
                    }
                }
            }
            let parsed = parallel(&next, |_, (path, name)| self.read(path, name));
            let parsed = parsed.into_iter().flatten();
            open = parsed.map(|parsed| parsed.file).collect();
        }
    }

    /// Has the compiler loaded this one itself?
    fn is_first(&self, file: P<SourceFile>) -> bool {
        self.program.get_source_file_by_path(file.path()) == Some(file)
    }

    /// Does the compiler look where such an import leads? What stands in a comment of TypeScript or in `declare global` leads
    /// nowhere for it.
    fn is_import(&self, file: P<SourceFile>, name: &str) -> bool {
        let is_tags = |(path, _): &(String, _)| path == name;
        !self.written(file, name).is_empty() || self.about(file).tags.as_ref().is_some_and(is_tags)
    }

    /// Where an import leads.
    fn lead(&self, file: P<SourceFile>, name: &str, mode: ResolutionMode) -> P<ResolvedModule> {
        if let Some(led) = self.known().led.get(file.path())
            && let Some(known) = mode_aware_cache_get(led, name, mode)
        {
            return *known;
        }
        let led = self.found(file, name, mode);
        let _scope = self.region.enter();
        let key = ModeAwareCacheKey::new(alloc_str(name), mode);
        let mut known = self.known();
        let all = known.led.entry(file.path().clone()).or_default();
        all.insert(key, led);
        led
    }

    fn found(&self, file: P<SourceFile>, name: &str, mode: ResolutionMode) -> P<ResolvedModule> {
        let _scope = self.region.enter();
        let nowhere = || P::new(ResolvedModule::default());
        if file.ambient_module_names().contains(&name) {
            return nowhere();
        }
        let other = self.other_project(file.path());
        let other = other.map(|other| other.get() as &dyn ResolvedProjectReference);
        let resolver = &self.leads.resolver;
        let found = resolver.resolve_module_name(name, file.file_name(), mode, other);
        found.map_or_else(|_| nowhere(), |(led, _)| led)
    }

    /// Is the file there to which this leads?
    fn is_there(&self, led: &ResolvedModule) -> bool {
        led.is_resolved()
            && self
                .get(&self.path(&self.source_of(led.resolved_file_name)))
                .is_some()
    }

    /// What another project makes comes from its source.
    fn source_of(&self, name: &str) -> String {
        let source = self.program.get_parse_file_redirect(name);
        if source.is_empty() {
            return name.to_owned();
        }
        source
    }

    fn path(&self, name: &str) -> Path {
        tspath::to_path(
            name,
            self.program.get_current_directory(),
            self.program.use_case_sensitive_file_names(),
        )
    }

    /// Does the compiler load the file to which this import leads?
    fn is_loaded(&self, file: P<SourceFile>, led: &ResolvedModule) -> bool {
        let is_made = self
            .other_project(&self.path(led.resolved_file_name))
            .is_some();
        let brings = brings(&self.options_for(file.path()), led, file, is_made);
        let depth = self.program.options().max_node_module_js_depth;
        if brings == Brings::Script && depth.is_some_and(|depth| depth > 0) {
            self.known().wants_scripts = true;
        }
        brings == Brings::File
    }

    /// Where an import leads in the whole project, also when it does not have the file. `rest` is all that it has.
    ///
    /// The compiler has looked for each path only in the mode of the place where it stands. For the name of a module it asks
    /// also in others, and then it knows nothing.
    fn led_by(
        &self,
        rest: &Rest,
        file: P<SourceFile>,
        name: &str,
        mode: ResolutionMode,
    ) -> Option<P<ResolvedModule>> {
        let is_asked = |path: &P<Node>| {
            !path.parent().is_some_and(tsrs_ast::is_source_phase_import)
                && Asked::get_mode_for_usage_location(self, file, *path) == mode
        };
        let is_meant = |path: &P<Node>| path.text() == name && is_asked(path);
        let is_made = || {
            let tags = self.about(file).tags.as_ref().map(|(_, path)| *path);
            let helpers = self
                .program
                .get_import_helpers_import_specifier(file.path());
            tags.iter().chain(&helpers).any(is_meant)
        };
        let is_added = || file.module_augmentations().iter().any(is_meant);
        // Has the compiler gone there, too? Not for an import in a comment of TypeScript, and not to add something.
        let goes = |path: &P<Node>| {
            !path.flags().intersects(NodeFlags::JSDoc) || tsrs_ast::is_in_js_file(*path)
        };
        let written = self.written(file, name);
        let goes = written
            .iter()
            .filter(|path| is_asked(path))
            .map(goes)
            .reduce(|one, other| one || other)
            .or_else(|| is_made().then_some(true))
            .or_else(|| is_added().then_some(false))?;
        if written.into_iter().any(passes_all_on) {
            self.read_ahead(rest, file);
        }
        let led = self.lead(file, name, mode);
        let is_known = || rest.files.contains_key(&self.path(led.resolved_file_name));
        if goes && led.is_resolved() && !is_known() && self.is_loaded(file, &led) {
            self.known().is_lost = true;
        }
        Some(led)
    }
}

impl Asked for Late {
    fn options(&self) -> P<CompilerOptions> {
        self.program.options()
    }

    fn source_files(&self) -> &'static [P<SourceFile>] {
        self.program.source_files()
    }

    fn source_files_complete(&self) -> bool {
        false
    }

    fn bind_source_files(&self) {
        self.program.bind_source_files();
    }

    fn file_exists(&self, name: &str) -> bool {
        Asked::file_exists(self.program, name)
    }

    fn get_source_file(&self, name: &str) -> Option<P<SourceFile>> {
        self.program.get_source_file(name)
    }

    fn get_source_file_for_resolved_module(&self, name: &str) -> Option<P<SourceFile>> {
        if let Some(rest) = self.leads.rest() {
            let name = rest.files.get(&self.path(name))?;
            return self.file(&self.path(name), name);
        }
        if let Some(file) = Asked::get_source_file_for_resolved_module(self.program, name) {
            return Some(file);
        }
        let name = self.source_of(name);
        self.file(&self.path(&name), &name)
    }

    fn get_emit_module_format_of_file(&self, file: P<SourceFile>) -> ModuleKind {
        if self.is_first(file) {
            return self.program.get_emit_module_format_of_file(file);
        }
        let (options, about) = (self.options_for(file.path()), self.about(file));
        tsrs_ast::get_emit_module_format_of_file_worker(file.file_name(), &options, &about.data)
    }

    fn get_emit_syntax_for_usage_location(
        &self,
        file: P<SourceFile>,
        at: P<Node>,
    ) -> ResolutionMode {
        if self.is_first(file) {
            return self.program.get_emit_syntax_for_usage_location(file, at);
        }
        let (options, about) = (self.options_for(file.path()), self.about(file));
        syntax(file.file_name(), &about.data, at, &options)
    }

    fn get_implied_node_format_for_emit(&self, file: P<SourceFile>) -> ModuleKind {
        if self.is_first(file) {
            return self.program.get_implied_node_format_for_emit(file);
        }
        let (options, about) = (self.options_for(file.path()), self.about(file));
        let kind = options.get_emit_module_kind();
        tsrs_ast::get_implied_node_format_for_emit_worker(file.file_name(), kind, &about.data)
    }

    fn get_resolved_module(
        &self,
        file: P<SourceFile>,
        name: &str,
        mode: ResolutionMode,
    ) -> Option<P<ResolvedModule>> {
        if let Some(rest) = self.leads.rest() {
            return self.led_by(rest, file, name, mode);
        }
        if self.leads.follows(file.file_name()) && self.is_first(file) {
            // All that comes with this file is there. So if one is not, the compiler does not want it.
            let led = self.program.get_resolved_module(file, name, mode);
            return led.filter(|led| self.is_there(led));
        }
        if self.is_import(file, name) {
            let led = self.lead(file, name, mode);
            // No import brings `cart.tsx` when the config has no option for tags. But it counts when something else has.
            let counts = !led.is_resolved() || self.is_there(&led) || self.is_loaded(file, &led);
            return counts.then_some(led);
        }
        // Nobody loads a package only because somebody adds something to it. But a project has all of its own files.
        let mut adds = file.module_augmentations().iter();
        let led = adds
            .any(|path| path.text() == name)
            .then(|| self.found(file, name, mode));
        led.filter(|led| {
            self.is_there(led) || is_own(led.resolved_file_name) && self.is_loaded(file, led)
        })
    }

    fn get_resolved_modules(&self) -> &HashMap<Path, ModeAwareCache<P<ResolvedModule>>> {
        self.program.get_resolved_modules()
    }

    fn get_packages_map(&self) -> &HashMap<String, bool> {
        match self.leads.rest() {
            Some(rest) => &rest.packages,
            None => Asked::get_packages_map(self.program),
        }
    }

    fn get_source_file_meta_data(&self, path: &Path) -> SourceFileMetaData {
        if self.program.get_source_file_by_path(path).is_some() {
            return self.program.get_source_file_meta_data(path).clone();
        }
        let file = self.known().files.get(path).cloned().flatten();
        file.map_or_else(SourceFileMetaData::default, |file| {
            self.about(file.file).data.clone()
        })
    }

    fn get_jsx_runtime_import_specifier(&self, path: &Path) -> (String, Option<P<Node>>) {
        if self.program.get_source_file_by_path(path).is_some() {
            return self.program.get_jsx_runtime_import_specifier(path);
        }
        let file = self.known().files.get(path).cloned().flatten();
        let tags = file.and_then(|file| self.about(file.file).tags.clone());
        tags.map_or_else(|| (String::new(), None), |(from, path)| (from, Some(path)))
    }

    fn get_import_helpers_import_specifier(&self, path: &Path) -> Option<P<Node>> {
        self.program.get_import_helpers_import_specifier(path)
    }

    fn source_file_may_be_emitted(&self, file: P<SourceFile>, force: bool) -> bool {
        self.program.source_file_may_be_emitted(file, force)
    }

    fn is_source_file_default_library(&self, path: &Path) -> bool {
        self.program.is_source_file_default_library(path)
    }

    fn get_project_reference_from_output_dts(
        &self,
        path: &Path,
    ) -> Option<P<SourceOutputAndProjectReference>> {
        Asked::get_project_reference_from_output_dts(self.program, path)
    }

    fn get_project_reference_from_source(
        &self,
        path: &Path,
    ) -> Option<P<SourceOutputAndProjectReference>> {
        Asked::get_project_reference_from_source(self.program, path)
    }

    fn get_redirect_for_resolution(&self, file: P<SourceFile>) -> Option<P<ParsedCommandLine>> {
        Asked::get_redirect_for_resolution(self.program, file)
    }

    fn common_source_directory(&self) -> String {
        Asked::common_source_directory(self.program)
    }

    fn use_case_sensitive_file_names(&self) -> bool {
        self.program.use_case_sensitive_file_names()
    }

    fn get_current_directory(&self) -> String {
        Asked::get_current_directory(self.program)
    }

    fn get_default_resolution_mode_for_file(&self, file: P<SourceFile>) -> ResolutionMode {
        if self.is_first(file) {
            return self.program.get_default_resolution_mode_for_file(file);
        }
        let (options, about) = (self.options_for(file.path()), self.about(file));
        usual_mode(file.file_name(), &about.data, &options)
    }

    fn get_mode_for_usage_location(&self, file: P<SourceFile>, at: P<Node>) -> ResolutionMode {
        if self.is_first(file) {
            return self.program.get_mode_for_usage_location(file, at);
        }
        let (options, about) = (self.options_for(file.path()), self.about(file));
        mode_at(file.file_name(), &about.data, at, &options)
    }

    fn as_module_specifier_generation_host(&self) -> &dyn ModuleSpecifierGenerationHost {
        match self.leads.rest() {
            Some(_) => self,
            None => Asked::as_module_specifier_generation_host(self.program),
        }
    }

    fn hidden_by_ts_ignore(&self, diagnostic: P<Diagnostic>) -> bool {
        Asked::hidden_by_ts_ignore(self.program, diagnostic)
    }
}

/// What the `package.json` above a file says about it.
pub fn data(resolver: &Lookups, options: &CompilerOptions, name: &str) -> SourceFileMetaData {
    let folder = tspath::get_directory_path(name);
    said_by(resolver.package_of(&folder), options, name)
}

/// What the `package.json` that counts in its folder says about a file.
fn said_by(
    package: Option<P<InfoCacheEntry>>,
    options: &CompilerOptions,
    name: &str,
) -> SourceFileMetaData {
    let kind = options.get_module_resolution_kind();
    let mut data = SourceFileMetaData::default();
    if let Some(package) = package.filter(|package| package.exists()) {
        data.package_json_directory = package.package_directory.to_string();
        let endings = [
            tspath::EXTENSION_MTS,
            tspath::EXTENSION_CTS,
            tspath::EXTENSION_MJS,
            tspath::EXTENSION_CJS,
        ];
        let counts = !tspath::file_extension_is_one_of(name, &endings)
            && ModuleResolutionKind::NODE16 <= kind
            && kind <= ModuleResolutionKind::NODE_NEXT
            || name.contains("/node_modules/");
        if let Some(contents) = package.contents
            && let Some(value) = contents.fields.type_.get_value()
            && counts
        {
            data.package_json_type.clone_from(value);
        }
    }
    data.implied_node_format =
        tsrs_ast::get_implied_node_format_for_file(name, &data.package_json_type);
    data
}

/// What an import makes the compiler load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brings {
    Nothing,
    File,
    /// JavaScript of a package. It comes only when few others lead there, and mostly not at all.
    Script,
}

/// Does the compiler load the file to which an import in the file `by` leads? It does not load every kind of file. `is_made`:
/// another project makes it.
pub fn brings(
    options: &CompilerOptions,
    led: &ResolvedModule,
    by: P<SourceFile>,
    is_made: bool,
) -> Brings {
    let to = led.resolved_file_name;
    let endings = tspath::SUPPORTED_TS_EXTENSIONS_WITH_JSON_FLAT;
    let is_js = !led.resolved_using_extra_extensions
        && !tspath::file_extension_is_one_of(to, endings)
        && !is_made;
    let is_loaded = get_resolution_diagnostic(options, led, by).is_none()
        && !options.no_resolve.is_true()
        && (!is_js || options.get_allow_js());
    let is_packed = is_js && led.is_external_library_import && to.contains("/node_modules/");
    match (is_loaded, is_packed) {
        (false, _) => Brings::Nothing,
        (true, false) => Brings::File,
        (true, true) => Brings::Script,
    }
}

/// Does this import path stand in `export * from "./cart"`?
fn passes_all_on(path: P<Node>) -> bool {
    path.parent().is_some_and(|parent| {
        parent.kind() == Kind::ExportDeclaration
            && parent.as_export_declaration().export_clause.is_none()
    })
}

/// In which way the compiler looks for the module of an import path.
pub fn mode_at(
    name: &str,
    data: &SourceFileMetaData,
    at: P<Node>,
    options: &CompilerOptions,
) -> ResolutionMode {
    said_mode(at).unwrap_or_else(|| match counts(options) {
        true => syntax(name, data, at, options),
        false => ModuleKind::NONE,
    })
}

/// The same for what stands in no import, as in `/// <reference types="node" />`.
pub fn usual_mode(
    name: &str,
    data: &SourceFileMetaData,
    options: &CompilerOptions,
) -> ResolutionMode {
    match counts(options) {
        true => tsrs_ast::get_implied_node_format_for_emit_worker(
            name,
            options.get_emit_module_kind(),
            data,
        ),
        false => ModuleKind::NONE,
    }
}

/// Does it matter in which syntax an import is written?
pub fn counts(options: &CompilerOptions) -> bool {
    let kind = options.get_module_resolution_kind();
    ModuleResolutionKind::NODE16 <= kind && kind <= ModuleResolutionKind::NODE_NEXT
        || options.get_resolve_package_json_exports()
        || options.get_resolve_package_json_imports()
}

/// What `with { "resolution-mode": "import" }` says at an import path.
fn said_mode(at: P<Node>) -> Option<ResolutionMode> {
    let parent = at.parent()?;
    if tsrs_ast::is_exclusively_type_only_import_or_export(parent) {
        let attributes = match parent.kind() {
            Kind::ImportDeclaration | Kind::JSImportDeclaration => {
                parent.as_import_declaration().attributes()
            }
            Kind::ExportDeclaration => parent.as_export_declaration().attributes,
            Kind::JSDocImportTag => parent.as_jsdoc_import_tag().attributes,
            _ => None,
        };
        if let Some(mode) = tsrs_ast::get_resolution_mode_override(attributes, None) {
            return Some(mode);
        }
    }
    let above = parent.parent()?;
    (tsrs_ast::is_literal_type_node(parent) && tsrs_ast::is_import_type_node(above))
        .then(|| {
            let attributes = above.as_import_type_node().attributes;
            tsrs_ast::get_resolution_mode_override(attributes, None)
        })
        .flatten()
}

/// In which syntax an import ends up in what the compiler writes. As the compiler has it for the files that it loads itself.
fn syntax(
    name: &str,
    data: &SourceFileMetaData,
    at: P<Node>,
    options: &CompilerOptions,
) -> ResolutionMode {
    let parent = at.parent().expect("it stands in an import");
    if tsrs_ast::is_require_call(parent, false)
        || tsrs_ast::is_external_module_reference(parent)
            && parent
                .parent()
                .is_some_and(tsrs_ast::is_import_equals_declaration)
    {
        return ModuleKind::COMMON_JS;
    }
    let format = tsrs_ast::get_emit_module_format_of_file_worker(name, options, data);
    let call = tsrs_ast::walk_up_parenthesized_expressions(parent);
    if let Some(call) = call.filter(|node| tsrs_ast::is_import_call(*node)) {
        let is_turned = !tsrs_ast::is_source_phase_import_call(call)
            && tsrs_ast::should_transform_import_call(name, options, format);
        return if is_turned {
            ModuleKind::COMMON_JS
        } else {
            ModuleKind::ES_NEXT
        };
    }
    syntax_of_statement(format)
}

/// The same for `import "./cart"` in a file with this format, and for a type like `import("./cart").Cart`.
pub fn syntax_of_statement(format: ModuleKind) -> ResolutionMode {
    if format == ModuleKind::COMMON_JS {
        ModuleKind::COMMON_JS
    } else if format.is_non_node_esm() || format == ModuleKind::PRESERVE {
        ModuleKind::ES_NEXT
    } else {
        ModuleKind::NONE
    }
}

#[cfg(test)]
mod tests;
