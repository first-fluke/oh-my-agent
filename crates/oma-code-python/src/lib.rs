//! References, definitions and diagnostics for Python, with `ty` started for one question.
//!
//! `ty` knows what a name means once it knows where the modules come from. `environment` finds that out for each
//! file: the packages installed for it, and the packages of the repository itself; and `around` finds the modules
//! that this one file means and `ty` would take from elsewhere. `setup` and `settings` turn it into what `ty` is
//! told, and `ty` talks to the program. `typeshed` keeps the files with the types of Python that it names. `tokens`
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
mod diagnostics;
mod environment;
mod files;
mod fixtures;
mod influence;
mod meaning;
mod mentions;
mod missing;
mod origins;
mod quoted;
mod references;
mod scopes;
mod settings;
mod setup;
mod submodules;
#[cfg(test)]
mod testing;
mod tokens;
mod ty;
mod typeshed;
mod values;
mod walk;

use oma_code_core::{
    Answer, Checked, Context, Declaration, Engine, EngineStatus, Language, Place, Symbol,
    TextToCheck, Tool, Use,
};

/// The engine for Python.
#[derive(Debug, Clone, Copy, Default)]
pub struct Python;

impl Engine for Python {
    fn language(&self) -> Language {
        Language::Python
    }

    fn status(&self, context: &Context) -> EngineStatus {
        let missing = context.tool(Tool::Ty).err();
        EngineStatus {
            language: Language::Python,
            engine: "ty".to_owned(),
            version: None,
            ready: missing.is_none(),
            message: missing.map(|missing| missing.message),
        }
    }

    fn references(&self, context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
        references::references(context, symbol)
    }

    fn definition(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        definition::definition(context, places)
    }

    fn diagnostics(&self, context: &Context, texts: &[TextToCheck]) -> Answer<Vec<Checked>> {
        diagnostics::diagnostics(context, texts)
    }
}
