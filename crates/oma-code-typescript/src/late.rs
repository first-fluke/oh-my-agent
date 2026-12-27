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

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use tsrs_ast::{
    Diagnostic, Kind, Node, NodeFactory, SourceFile, SourceFileMetaData, SourceFileParseOptions,
    TokenFlags,
};
use tsrs_checker::{Program as Asked, SourceOutputAndProjectReference};
use tsrs_compiler::Program;
use tsrs_core::arena::Region;
use tsrs_core::tspath::{self, Path};
use tsrs_core::{
    CompilerOptions, ModuleKind, ModuleResolutionKind, P, ResolutionMode, ScriptKind, alloc_str,
};
use tsrs_module::{
    DefaultResolver, DiagAndArgs, ModeAwareCache, ModeAwareCacheKey, ResolutionData,
    ResolvedModule, ResolvedProjectReference, ResolvedTypeReferenceDirective, Resolver,
    get_resolution_diagnostic, mode_aware_cache_get,
};
use tsrs_modulespecifiers::ModuleSpecifierGenerationHost;
use tsrs_tsoptions::ParsedCommandLine;

use crate::engine::{Parsed, Sources};

/// Says to the compiler that the imports in files of the repository lead nowhere, so that it does not follow them. What packages
/// and the library import, it follows as always.
#[derive(Clone)]
pub struct Leads {
    pub resolver: Arc<DefaultResolver<'static>>,
    /// Files of packages whose imports it does not follow either. It has them only because a checker has asked for them.
    pub alone: Arc<HashSet<String>>,
}

impl Leads {
    /// Does the compiler load what this file imports?
    fn follows(&self, file: &str) -> bool {
        !is_own(file) && !self.alone.contains(file)
    }
}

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
        Resolver::resolve_module_name_from_directory(&*self.resolver, name, folder, mode)
    }

    fn resolve_type_reference_directive(
        &self,
        name: &str,
        file: &str,
        mode: ResolutionMode,
        by: Option<&dyn ResolvedProjectReference>,
    ) -> (P<ResolvedTypeReferenceDirective>, Vec<DiagAndArgs>) {
        if self.alone.contains(file) {
            return (
                P::new(ResolvedTypeReferenceDirective::default()),
                Vec::new(),
            );
        }
        Resolver::resolve_type_reference_directive(&*self.resolver, name, file, mode, by)
    }

    fn get_resolution_data(&self) -> P<ResolutionData> {
        self.resolver.get_resolution_data()
    }
}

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
}

/// What the compiler finds out about each file that it loads by itself.
struct About {
    data: SourceFileMetaData,
    /// The import that says what tags are. Nobody has written it.
    tags: Option<(String, P<Node>)>,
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

    /// The same with those who have asked for them.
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

    /// What the `package.json` above a file says about it.
    fn data(&self, name: &str) -> SourceFileMetaData {
        let _scope = self.region.enter();
        let folder = tspath::get_directory_path(name);
        let kind = self.program.options().get_module_resolution_kind();
        let mut data = SourceFileMetaData::default();
        let package = self.leads.resolver.get_package_scope_for_path(&folder);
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
            .or_insert_with(|| Arc::new(About { data, tags }))
            .clone()
    }

    /// Has the compiler loaded this one itself?
    fn is_first(&self, file: P<SourceFile>) -> bool {
        self.program.get_source_file_by_path(file.path()) == Some(file)
    }

    /// Does the compiler look where such an import leads? What stands in a comment of TypeScript or in `declare global` leads
    /// nowhere for it.
    fn is_import(&self, file: P<SourceFile>, name: &str) -> bool {
        let is_tags = |(path, _): &(String, _)| path == name;
        file.imports().iter().any(|path| path.text() == name)
            || self.about(file).tags.as_ref().is_some_and(is_tags)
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

    /// Does the compiler load the file to which this import leads? It does not load every kind of file.
    fn is_loaded(&self, file: P<SourceFile>, led: &ResolvedModule) -> bool {
        let options = self.options_for(file.path());
        let to = led.resolved_file_name;
        let endings = tspath::SUPPORTED_TS_EXTENSIONS_WITH_JSON_FLAT;
        let is_js = !led.resolved_using_extra_extensions
            && !tspath::file_extension_is_one_of(to, endings)
            && self.other_project(&self.path(to)).is_none();
        let is_packed = is_js && led.is_external_library_import && to.contains("/node_modules/");
        let is_loaded = get_resolution_diagnostic(&options, led, file).is_none()
            && !options.no_resolve.is_true()
            && (!is_js || options.get_allow_js());
        let depth = self.program.options().max_node_module_js_depth;
        if is_loaded && is_packed && depth.is_some_and(|depth| depth > 0) {
            self.known().wants_scripts = true;
        }
        is_loaded && !is_packed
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
        Asked::get_packages_map(self.program)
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
        match counts(&options) {
            true => tsrs_ast::get_implied_node_format_for_emit_worker(
                file.file_name(),
                options.get_emit_module_kind(),
                &about.data,
            ),
            false => ModuleKind::NONE,
        }
    }

    fn get_mode_for_usage_location(&self, file: P<SourceFile>, at: P<Node>) -> ResolutionMode {
        if self.is_first(file) {
            return self.program.get_mode_for_usage_location(file, at);
        }
        let (options, about) = (self.options_for(file.path()), self.about(file));
        said_mode(at).unwrap_or_else(|| match counts(&options) {
            true => syntax(file.file_name(), &about.data, at, &options),
            false => ModuleKind::NONE,
        })
    }

    fn as_module_specifier_generation_host(&self) -> &dyn ModuleSpecifierGenerationHost {
        Asked::as_module_specifier_generation_host(self.program)
    }

    fn hidden_by_ts_ignore(&self, diagnostic: P<Diagnostic>) -> bool {
        Asked::hidden_by_ts_ignore(self.program, diagnostic)
    }
}

/// Does it matter in which syntax an import is written?
fn counts(options: &CompilerOptions) -> bool {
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
    if format == ModuleKind::COMMON_JS {
        ModuleKind::COMMON_JS
    } else if format.is_non_node_esm() || format == ModuleKind::PRESERVE {
        ModuleKind::ES_NEXT
    } else {
        ModuleKind::NONE
    }
}
