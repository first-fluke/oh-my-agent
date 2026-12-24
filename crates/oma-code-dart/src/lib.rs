//! References and definitions for Dart with a resolver of our own, diagnostics with the SDK of the project.

#![forbid(unsafe_code)]

pub mod syntax;

use oma_code_core::{
    Answer, Checked, Context, Declaration, Engine, EngineStatus, Language, Place, Reason, Refusal,
    Symbol, TextToCheck, Use,
};

/// How much stack a question may use. Texts can nest deeply, and the main thread of Windows has 1 MB.
#[cfg_attr(not(test), expect(dead_code, reason = "the questions come next"))]
const STACK: usize = 256 * 1024 * 1024;

/// The engine for Dart.
#[derive(Debug, Clone, Copy, Default)]
pub struct Dart;

impl Engine for Dart {
    fn language(&self) -> Language {
        Language::Dart
    }

    fn status(&self, _: &Context) -> EngineStatus {
        EngineStatus {
            language: Language::Dart,
            engine: "dart".to_owned(),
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
    Refusal::new(Reason::Unsupported, "Dart is not built yet")
}
