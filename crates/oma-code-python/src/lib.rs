//! References, definitions and diagnostics for Python, with `ty` started for one question.

use oma_code_core::{
    Answer, Context, Declaration, Diagnostic, Engine, Language, Place, Reason, Refusal, Symbol,
    TextToCheck, Use,
};

/// The engine for Python.
#[derive(Debug, Clone, Copy, Default)]
pub struct Python;

impl Engine for Python {
    fn language(&self) -> Language {
        Language::Python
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
    Refusal::new(Reason::Unsupported, "Python is not built yet")
}
