//! References and definitions for Dart with a resolver of our own, diagnostics with the SDK of the project.

#![forbid(unsafe_code)]

mod definition;
mod doubt;
mod kin;
mod meaning;
mod names;
mod packages;
mod paths;
mod project;
mod refs;
mod scope;
mod sdk;
pub mod syntax;
#[cfg(test)]
mod testing;
mod types;
mod world;

use oma_code_core::{
    Answer, Checked, Context, Declaration, Engine, EngineStatus, Language, Place, Reason, Refusal,
    Symbol, TextToCheck, Use,
};

/// How much stack a question may use. Texts can nest deeply, and the main thread of Windows has 1 MB.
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

    fn references(&self, context: &Context, symbol: &Symbol) -> Answer<Vec<Use>> {
        let sdk = sdk::named()?;
        deep(|| refs::references(context, symbol, sdk.as_deref()))
    }

    fn definition(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        let sdk = sdk::named()?;
        deep(|| definition::definition(context, places, sdk.as_deref()))
    }

    fn diagnostics(&self, _: &Context, _: &[TextToCheck]) -> Answer<Vec<Checked>> {
        Err(not_built())
    }
}

/// Answers with enough stack. A mistake in this crate ends the question and nothing else.
fn deep<T: Send>(answer: impl FnOnce() -> Answer<T> + Send) -> Answer<T> {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, answer);
        let failed = |why: &str| {
            Err(Refusal::new(
                Reason::Internal,
                format!("the Dart part failed: {why}"),
            ))
        };
        match thread.map(|thread| thread.join()) {
            Ok(Ok(answer)) => answer,
            Ok(Err(panic)) => {
                let text = panic.downcast_ref::<String>().map(String::as_str);
                failed(
                    text.or(panic.downcast_ref::<&str>().copied())
                        .unwrap_or("no reason"),
                )
            }
            Err(error) => failed(&error.to_string()),
        }
    })
}

fn not_built() -> Refusal {
    Refusal::new(Reason::Unsupported, "Dart is not built yet")
}
