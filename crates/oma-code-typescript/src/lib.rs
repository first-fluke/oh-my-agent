//! References, definitions and diagnostics for TypeScript and JavaScript, with `tsrs`, the compiler of
//! TypeScript 7 in Rust. It is a part of this program, and works in the process of the question.

mod alone;
mod built_in;
mod class;
#[cfg(test)]
mod complete;
mod config;
mod defaults;
mod definition;
mod demand;
mod dependents;
mod diagnostics;
mod disk;
mod doubt;
#[cfg(test)]
mod editor;
mod engine;
mod expected;
mod filled;
mod folders;
mod given;
mod graph;
mod inferred;
mod judge;
mod kin;
mod kind;
mod known;
mod late;
mod lookups;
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
mod service;
mod statements;
mod subject;
mod templates;
#[cfg(test)]
mod testing;
mod trail;
#[cfg(test)]
mod traps;
mod tree;
// Public until references go by it, too.
pub mod walk;
mod ways;

use std::slice;

use oma_code_core::{
    Answer, Change, Context, Declaration, Engine, EngineStatus, Found, Language, Limits, Look,
    Next, Open, Operation, Place, ProjectPath, Symbol, Use,
};

/// As in the program, because it counts how much memory lies free.
#[cfg(test)]
#[global_allocator]
static ALLOCATOR: oma_code_memory::Allocator = oma_code_memory::Allocator;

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
            engine: "tsrs".to_owned(),
            version: Some(pinned::VERSION.to_owned()),
            ready: true,
            message: None,
        }
    }

    fn limits(&self, _: Operation) -> Limits {
        // The compiler is a part of this process. As a program of its own it had as much as this process beside it, so
        // 1,000 MB for both would refuse questions about large projects that had an answer before.
        Limits {
            memory_mb: 1250,
            ..Limits::default()
        }
    }

    fn references(&self, context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
        references::references(context, slice::from_ref(symbol))
    }

    fn references_of_all(&self, context: &Context, symbols: &[Symbol]) -> Answer<Vec<Use>> {
        references::references(context, symbols)
    }

    fn definition(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        definition::definition(context, places)
    }

    fn meanings(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        definition::meanings(context, places)
    }

    fn dependents(&self, context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
        dependents::dependents(context, changes)
    }

    fn searches_beside(&self) -> bool {
        true
    }

    fn diagnostics(&self, context: &Context, first: Look, next: &mut Next) -> Answer<()> {
        diagnostics::diagnostics(context, first, next)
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
