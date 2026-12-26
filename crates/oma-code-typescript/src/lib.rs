//! References, definitions and diagnostics for TypeScript and JavaScript, with `tsrs`, the compiler of
//! TypeScript 7 in Rust, started for one question.

mod alone;
mod api;
mod class;
#[cfg(test)]
mod complete;
mod config;
mod defaults;
mod definition;
mod diagnostics;
mod disk;
mod doubt;
#[cfg(test)]
mod editor;
mod filled;
mod graph;
mod inferred;
mod judge;
mod mixed;
mod names;
mod narrow;
mod own;
mod packages;
// Public as long as there is no shortcut, which needs the names of the library.
pub mod pinned;
mod program;
mod property;
#[cfg(test)]
mod random;
mod reach;
mod references;
mod role;
mod statements;
mod subject;
mod templates;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod traps;
mod tree;
// Public until references go by it, too.
pub mod walk;
mod ways;

use oma_code_core::{
    Answer, Checked, Context, Declaration, Engine, EngineStatus, Found, Language, Open, Place,
    Symbol, TextToCheck, Tool, Use,
};

/// The engine for TypeScript and JavaScript.
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeScript;

impl Engine for TypeScript {
    fn language(&self) -> Language {
        Language::TypeScript
    }

    fn status(&self, context: &Context) -> EngineStatus {
        let missing = context.tool(Tool::Tsrs).err();
        EngineStatus {
            language: Language::TypeScript,
            engine: "tsrs".to_owned(),
            version: Some(pinned::VERSION.to_owned()),
            ready: missing.is_none(),
            message: missing.map(|refusal| refusal.message),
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
