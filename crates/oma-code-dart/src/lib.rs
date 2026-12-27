//! References and definitions for Dart with a resolver of our own, diagnostics with the SDK of the project.

#![forbid(unsafe_code)]

mod analyzer;
mod definition;
mod dependents;
mod diagnostics;
mod doubt;
mod kin;
mod meaning;
mod names;
mod packages;
mod paths;
mod programs;
mod project;
mod reads;
mod refs;
mod scope;
mod sdk;
mod settings;
mod state;
pub mod syntax;
#[cfg(test)]
mod testing;
mod types;
mod world;
mod yaml;

use std::time::Duration;

use oma_code_core::{
    Answer, Change, Context, Declaration, Engine, EngineStatus, Language, Limits, Look, Next,
    Operation, Place, ProjectPath, Reason, Refusal, Symbol, Use,
};

/// How much stack a question may use. Texts can nest deeply, and the main thread of Windows has 1 MB.
const STACK: usize = 256 * 1024 * 1024;

/// What `status` says when everything is there, so that nobody takes the first answer for one that never comes.
const FIRST: &str = "with a new SDK or new packages the first answer about errors can take a minute, because the \
    analyzer reads them once";

/// The engine for Dart.
#[derive(Debug, Clone, Copy, Default)]
pub struct Dart;

impl Engine for Dart {
    fn language(&self) -> Language {
        Language::Dart
    }

    fn status(&self, context: &Context) -> EngineStatus {
        let sdk = sdk::Sdk::of(context);
        let ready = sdk.as_ref().map_err(Clone::clone);
        let ready = ready.and_then(sdk::Sdk::analysis_server);
        EngineStatus {
            language: Language::Dart,
            engine: "dart".to_owned(),
            version: sdk.ok().map(|sdk| sdk.version),
            ready: ready.is_ok(),
            message: Some(ready.map_or_else(|why| why.message, |_| FIRST.to_owned())),
        }
    }

    fn limits(&self, operation: Operation) -> Limits {
        match operation {
            // The first question on a new computer, or after a new Flutter: the analyzer has to read all of Flutter and
            // of every package. With an app of 3,000 files, `dart analyze` takes 2,700 MB then.
            Operation::Diagnostics => Limits {
                memory_mb: 4000,
                time: Duration::from_secs(180),
            },
            _ => Limits::default(),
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

    fn meanings(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        let sdk = sdk::named()?;
        deep(|| definition::meanings(context, places, sdk.as_deref()))
    }

    fn dependents(&self, context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
        deep(|| dependents::dependents(context, changes))
    }

    fn diagnostics(&self, context: &Context, first: Look, next: &mut Next) -> Answer<()> {
        deep(|| diagnostics::diagnostics(context, first, next))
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
