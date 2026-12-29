//! How the checker calls a module, as in `import("./cart").Cart`.
//!
//! It takes the path of an import that leads there from the file where the name shall stand. When there is none, the compiler
//! makes one up. It prefers the way that others take to a package, so it looks at all links that lead somewhere in the project,
//! and at all copies. Here these come from [`Rest`]. And among all modules that export the same it takes the one with the
//! shortest name. For each module that got a name here, [`Walk::passing`](crate::trail::Walk::passing) says which ones these
//! can be.

use tsrs_ast::{Node, SourceFile};
use tsrs_checker::{Program as Asked, SourceOutputAndProjectReference};
use tsrs_core::tspath::{ExtensionRewrite, Path, combine_paths};
use tsrs_core::{CompilerOptions, ModuleKind, P, ResolutionMode};
use tsrs_module::symlinks::{KnownSymlinks, new_known_symlink};
use tsrs_module::{ResolvedModule, get_types_package_name, packagejson::InfoCacheEntry};
use tsrs_modulespecifiers::{ExportsModuleNameCache, ModuleSpecifierGenerationHost};
use tsrs_tsoptions::outputpaths::OutputPathsHost;

use super::{Late, Rest};

impl Late {
    fn theirs(&self) -> &'static dyn ModuleSpecifierGenerationHost {
        Asked::as_module_specifier_generation_host(self.program)
    }

    /// All links that lead somewhere in the whole project.
    fn links(&self, rest: &Rest) -> P<KnownSymlinks> {
        if let Some(links) = self.known().links {
            return links;
        }
        let _scope = self.region.enter();
        let program = self.program;
        let is_exact = program.use_case_sensitive_file_names();
        let links = new_known_symlink(program.get_current_directory(), is_exact);
        for (by, file) in &rest.links {
            links.process_resolution(by, file);
        }
        let more = rest
            .named_links
            .get_or_init(|| self.named_links(rest, &links));
        for (by, file) in more {
            links.process_resolution(by, file);
        }
        *self.known().links.insert(P::new(links))
    }

    /// Those to the packages that somebody names in a `package.json`. `known` has the others.
    fn named_links(&self, rest: &Rest, known: &KnownSymlinks) -> Vec<(String, String)> {
        let mut found = Vec::new();
        let has = |home: &str, name: &str| {
            known.has_directory(&self.path(&combine_paths(home, &["node_modules", name])))
        };
        for home in &rest.homes {
            let package = combine_paths(home, &["package.json"]);
            let about = self.theirs().get_package_json_info(&package);
            let Some(about) = about.and_then(|about| about.get().get_contents()) else {
                continue;
            };
            for name in about.get_runtime_dependency_names().keys() {
                let has_types =
                    || !name.starts_with("@types") && has(home, &get_types_package_name(name));
                if has(home, name) || has_types() {
                    continue;
                }
                let resolver = &self.leads.resolver;
                let led =
                    resolver.resolve_package_directory(name, &package, ModuleKind::COMMON_JS, None);
                if let Some(led) = led.filter(|led| led.is_resolved())
                    && !led.original_path.is_empty()
                {
                    let file = |folder| combine_paths(folder, &["package.json"]);
                    found.push((file(led.original_path), file(led.resolved_file_name)));
                }
            }
        }
        found
    }
}

impl OutputPathsHost for Late {
    fn common_source_directory(&self) -> String {
        self.theirs().common_source_directory()
    }

    fn content_mapper_extension_for_file_name(&self, name: &str) -> String {
        self.theirs().content_mapper_extension_for_file_name(name)
    }

    fn content_mapper_extension_rewrites(&self) -> Vec<ExtensionRewrite> {
        self.theirs().content_mapper_extension_rewrites()
    }

    fn get_current_directory(&self) -> &str {
        self.program.get_current_directory()
    }

    fn use_case_sensitive_file_names(&self) -> bool {
        self.program.use_case_sensitive_file_names()
    }
}

impl ModuleSpecifierGenerationHost for Late {
    fn get_symlink_cache(&self) -> P<KnownSymlinks> {
        match self.leads.rest() {
            Some(rest) => self.links(rest),
            None => self.theirs().get_symlink_cache(),
        }
    }

    fn get_global_typings_cache_location(&self) -> String {
        self.theirs().get_global_typings_cache_location()
    }

    fn get_project_reference_from_source(
        &self,
        path: &Path,
    ) -> Option<P<SourceOutputAndProjectReference>> {
        self.theirs().get_project_reference_from_source(path)
    }

    /// The compiler asks this once for each module that it names.
    fn get_redirect_targets(&self, path: &Path) -> Vec<String> {
        self.known().named.insert(path.clone());
        let copies = self.leads.rest().and_then(|rest| rest.copies.get(path));
        copies.cloned().unwrap_or_default()
    }

    fn get_source_of_project_reference_if_output_included(&self, file: P<SourceFile>) -> String {
        self.theirs()
            .get_source_of_project_reference_if_output_included(file)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.theirs().file_exists(path)
    }

    fn get_nearest_ancestor_directory_with_package_json(&self, folder: &str) -> String {
        self.theirs()
            .get_nearest_ancestor_directory_with_package_json(folder)
    }

    fn get_package_json_info(&self, path: &str) -> Option<P<InfoCacheEntry>> {
        self.theirs().get_package_json_info(path)
    }

    fn get_default_resolution_mode_for_file(&self, file: P<SourceFile>) -> ResolutionMode {
        Asked::get_default_resolution_mode_for_file(self, file)
    }

    fn get_resolved_module_from_module_specifier(
        &self,
        file: P<SourceFile>,
        at: P<Node>,
    ) -> Option<P<ResolvedModule>> {
        let mode = Asked::get_mode_for_usage_location(self, file, at);
        Asked::get_resolved_module(self, file, at.text(), mode)
    }

    fn get_mode_for_usage_location(&self, file: P<SourceFile>, at: P<Node>) -> ResolutionMode {
        Asked::get_mode_for_usage_location(self, file, at)
    }

    fn exports_module_name_cache(
        &self,
        options: &CompilerOptions,
    ) -> Option<&ExportsModuleNameCache> {
        self.theirs().exports_module_name_cache(options)
    }
}
