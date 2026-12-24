//! References and definitions for Dart with a resolver of our own, diagnostics with the SDK of the project.

use oma_code_core::{
    Answer, Context, Declaration, Diagnostic, Engine, Language, Place, Reason, Refusal, Symbol,
    TextToCheck, Use,
};

/// The engine for Dart.
#[derive(Debug, Clone, Copy, Default)]
pub struct Dart;

impl Engine for Dart {
    fn language(&self) -> Language {
        Language::Dart
    }

    fn references(&self, _: &Context, _: &Symbol) -> Answer<Vec<Use>> {
        Err(not_built())
    }

    fn definition(&self, _: &Context, _: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        Err(not_built())
    }

    fn diagnostics(&self, _: &Context, _: &[TextToCheck]) -> Answer<Vec<Vec<Diagnostic>>> {
        Err(not_built())
    }
}

fn not_built() -> Refusal {
    Refusal::new(Reason::Unsupported, "Dart is not built yet")
}
