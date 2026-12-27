//! References, definitions and diagnostics for Python, with `ty` where the text alone does not tell them.
//!
//! `ty` knows what a name means once it knows where the modules come from. `environment` finds that out for each
//! file: the packages installed for it, and the packages of the repository itself; and `around` finds the modules
//! that this one file means and `ty` would take from elsewhere. `setup` and `settings` turn it into what `ty` is
//! told, and `ty` asks it, in this process. `typeshed` keeps the files with the types of Python that it names. `tokens`
//! reads a file without types: what a name does at a place, and what is imported.
//!
//! One `ty` can not always find for each file what this file means. So `walk` looks at all imports behind an answer, and
//! `influence` at what depends on one of them. An answer that can come from another module says so.
//!
//! For the uses of a name `mentions` finds all places where it stands, and `references` finds out what it means
//! there. So a place that `ty` says nothing about is known, and can be named. `fixtures` knows what pytest does with
//! names.

mod around;
mod attributes;
mod decorators;
mod definition;
mod dependents;
mod diagnostics;
mod environment;
mod files;
mod fixtures;
mod influence;
mod kin;
mod meaning;
mod mentions;
mod missing;
mod named;
mod near;
mod origins;
mod quoted;
#[cfg(test)]
mod random;
mod references;
mod scopes;
mod search_path;
mod settings;
mod setup;
mod stubs;
mod submodules;
#[cfg(test)]
mod testing;
mod tokens;
mod ty;
mod typeshed;
mod values;
mod walk;

use oma_code_core::{
    Answer, Change, Context, Declaration, Engine, EngineStatus, Language, Look, Next, Place,
    ProjectPath, Refusal, Symbol, Use,
};

/// As in the program, because it counts how much memory lies free.
#[cfg(test)]
#[global_allocator]
static ALLOCATOR: oma_code_memory::Allocator = oma_code_memory::Allocator;

/// The engine for Python.
#[derive(Debug, Clone, Copy, Default)]
pub struct Python;

impl Engine for Python {
    fn language(&self) -> Language {
        Language::Python
    }

    fn status(&self, _: &Context) -> EngineStatus {
        EngineStatus {
            language: Language::Python,
            engine: "ty".to_owned(),
            version: Some(oma_code_ty::VERSION.to_owned()),
            ready: true,
            message: None,
        }
    }

    fn references(&self, context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
        references::references(context, symbol)
    }

    fn lists_uses_of_files(&self) -> bool {
        true
    }

    fn references_of_files(&self, context: &Context, files: &[ProjectPath]) -> Answer<Vec<Use>> {
        references::uses_of_files(context, files)
    }

    fn definition(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        definition::definition(context, places)
    }

    fn meanings(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        // A search for uses needs every package, even when it begins at a use.
        definition::declared(&files::Files::new(context), places)
    }

    fn means_file(
        &self,
        context: &Context,
        places: &[Place],
        file: &ProjectPath,
    ) -> Result<bool, Refusal> {
        definition::means_module(context, places, file)
    }

    fn dependents(&self, context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
        dependents::dependents(context, changes)
    }

    fn diagnostics(&self, context: &Context, first: Look, next: &mut Next) -> Answer<()> {
        diagnostics::diagnostics(context, first, next)
    }
}
