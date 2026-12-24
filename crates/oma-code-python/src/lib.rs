//! References, definitions and diagnostics for Python, with `ty` started for one question.
//!
//! `ty` knows what a name means once it knows where the modules come from. `environment` finds that out for each
//! file: the packages installed for it, and the packages of the repository itself; and `around` finds the modules
//! that this one file means and `ty` would take from elsewhere. `setup` and `settings` turn it into what `ty` is
//! told, and `ty` talks to the program. `tokens` reads a file without types: what a name does at a place, and what is
//! imported.

mod around;
mod definition;
mod diagnostics;
mod environment;
mod files;
mod settings;
mod setup;
#[cfg(test)]
mod testing;
mod tokens;
mod ty;

use oma_code_core::{
    Answer, Checked, Context, Declaration, Engine, EngineStatus, Language, Place, Reason, Refusal,
    Symbol, TextToCheck, Use,
};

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
            version: None,
            ready: false,
            message: Some(not_built().message),
        }
    }

    fn references(&self, _: &Context, _: &Symbol) -> Answer<Vec<Use>> {
        Err(not_built())
    }

    fn definition(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        definition::definition(context, places)
    }

    fn diagnostics(&self, context: &Context, texts: &[TextToCheck]) -> Answer<Vec<Checked>> {
        diagnostics::diagnostics(context, texts)
    }
}

fn not_built() -> Refusal {
    let message = "references for Python are not built yet";
    Refusal::new(Reason::Unsupported, message)
}
