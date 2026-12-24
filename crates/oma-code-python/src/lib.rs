//! References, definitions and diagnostics for Python, with `ty` started for one question.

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

    fn definition(&self, _: &Context, _: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        Err(not_built())
    }

    fn diagnostics(&self, _: &Context, _: &[TextToCheck]) -> Answer<Vec<Checked>> {
        Err(not_built())
    }
}

fn not_built() -> Refusal {
    Refusal::new(Reason::Unsupported, "Python is not built yet")
}
