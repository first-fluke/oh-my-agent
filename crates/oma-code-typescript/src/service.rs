//! The parts of the compiler that it has for editors: its own search, and what it proposes at a place.

use std::sync::Arc;

use tsrs_ast::{Node, SourceFile, Symbol};
use tsrs_compiler::Program;
use tsrs_core::{CheckerLifetime, Context, P, with_checker_lifetime};
use tsrs_ls::autoimport::{ProjectID, Registry};
use tsrs_ls::lsconv::{Converters, compute_lsp_line_starts, new_converters};
use tsrs_ls::lsutil::{UserPreferences, new_default_user_preferences};
use tsrs_ls::{Host, LanguageService, WorkspaceFolder, new_language_service};
use tsrs_lsproto::PositionEncodingKind;
use tsrs_sourcemap::ECMALineInfo;
use tsrs_vfs::FS;

use crate::given::Files;

/// These parts, for one program.
pub struct Service(LanguageService);

/// One of the things that a name can mean, by that search.
pub struct Meaning {
    /// One of its declarations.
    pub declared: P<Node>,
    /// Everything that names it.
    pub references: Vec<P<Node>>,
}

impl Service {
    pub fn new(program: &'static Program, files: &Arc<Files>) -> Self {
        let host = Arc::new(Editor(files.clone()));
        Self(new_language_service(
            ProjectID(String::new()),
            program,
            host,
            "",
        ))
    }

    /// Everything that the name at a node means.
    pub fn referenced(&self, node: P<Node>, position: u32) -> Vec<Meaning> {
        let files = self.0.get_program().get_source_files();
        let context = Context::background();
        let found = self
            .0
            .get_referenced_symbols_for_node_exported(&context, position, node, files);
        let found = found.iter().filter_map(|one| {
            let references = one.references().iter().filter_map(|one| one.node());
            Some(Meaning {
                declared: one.definition_node()?,
                references: references.collect(),
            })
        });
        found.collect()
    }

    /// The names that somebody could write at a place, which is given in UTF-16 units.
    ///
    /// # Errors
    /// It wants to propose names that no file has imported yet.
    pub fn proposed(&self, file: P<SourceFile>, position: u32) -> Result<Vec<P<Symbol>>, String> {
        let context = with_checker_lifetime(&Context::background(), CheckerLifetime::API);
        let position = file.get_position_map().utf16_to_utf8(position);
        let found = self
            .0
            .get_completions_at_position(&context, file, position, None, true);
        let found = found.map_err(|error| error.message)?;
        let found = found.map_or(Vec::new(), |found| found.items);
        Ok(found.into_iter().filter_map(|one| one.symbol).collect())
    }
}

/// What an editor would tell. It has nothing open.
struct Editor(Arc<Files>);

impl Host for Editor {
    fn use_case_sensitive_file_names(&self) -> bool {
        self.0.is_exact()
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.0.read_file(path)
    }

    fn converters(&self) -> Arc<Converters> {
        let files = self.0.clone();
        let lines = move |path: &str| {
            let text = files.read_file(path)?;
            Some(compute_lsp_line_starts(&text))
        };
        new_converters(PositionEncodingKind::UTF16, lines)
    }

    fn get_preferences(&self, _: &str) -> UserPreferences {
        new_default_user_preferences()
    }

    fn get_workspace_folders(&self) -> &[WorkspaceFolder] {
        &[]
    }

    fn get_ecma_line_info(&self, _: &str) -> Option<Arc<ECMALineInfo>> {
        None
    }

    fn auto_import_registry(&self) -> Option<Arc<Registry>> {
        None
    }

    fn read_directory(
        &self,
        _: &str,
        _: &str,
        _: &[String],
        _: &[String],
        _: &[String],
        _: usize,
    ) -> Vec<String> {
        Vec::new()
    }

    fn get_directories(&self, path: &str) -> Vec<String> {
        self.0.get_accessible_entries(path).directories
    }

    fn directory_exists(&self, path: &str) -> bool {
        self.0.directory_exists(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.0.file_exists(path)
    }
}
