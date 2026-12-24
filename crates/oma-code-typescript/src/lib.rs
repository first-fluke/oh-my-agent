//! References, definitions and diagnostics for TypeScript and JavaScript, with the compiler of TypeScript 7
//! started for one question.

// These are only public until the engine uses them. Then the compiler tells what nobody needs.
pub mod api;
pub mod class;
pub mod config;
pub mod disk;
pub mod graph;
pub mod mixed;
pub mod names;
pub mod own;
pub mod pinned;
pub mod program;
pub mod role;
pub mod statements;
pub mod subject;
#[cfg(test)]
mod testing;
pub mod tree;

use oma_code_core::{
    Answer, Checked, Context, Declaration, Engine, EngineStatus, Found, Language, Open, Place,
    Reason, Refusal, Symbol, TextToCheck, Use,
};

/// The engine for TypeScript and JavaScript.
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeScript;

impl Engine for TypeScript {
    fn language(&self) -> Language {
        Language::TypeScript
    }

    fn status(&self, _: &Context) -> EngineStatus {
        EngineStatus {
            language: Language::TypeScript,
            engine: "tsc".to_owned(),
            version: None,
            ready: false,
            message: Some(not_built().message),
        }
    }

    fn references(&self, _: &Context, _: &Symbol) -> Answer<Vec<Use>> {
        Err(not_built())
    }

    fn definition(&self, _: &Context, _: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        Err(not_built())
    }

    fn diagnostics(&self, _: &Context, _: &[TextToCheck]) -> Answer<Vec<Checked>> {
        Err(not_built())
    }
}

fn not_built() -> Refusal {
    Refusal::new(Reason::Unsupported, "TypeScript is not built yet")
}

/// The items of an answer, and what is open in it.
fn parts<T>(found: Found<T>) -> (T, Vec<Open>) {
    match found {
        Found::Complete(all) => (all.into_items(), Vec::new()),
        Found::Incomplete(some) => {
            let open = some.open().to_vec();
            (some.into_items(), open)
        }
    }
}
