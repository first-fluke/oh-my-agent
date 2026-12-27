//! Answers the one question of this process.

use std::fmt::Display;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::process;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use oma_code_core::{Context, Limits, Question, Refusal, Reply, Tools};

use crate::answer::{Experts, Results, answer, without_end};
use crate::project;

/// So many bytes are written at once. A pipe takes no more.
const PART: usize = 1 << 16;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    /// Without it the project is the one around the current folder.
    pub project: Option<PathBuf>,
    /// Without it a question gets as much as it usually needs.
    pub time: Option<Duration>,
    /// So much of it was over before this process began.
    pub waited: Duration,
    /// So long the caller waits for a reply, if that is known.
    pub patience: Option<Duration>,
}

/// Writes one reply and leaves nothing running. `form` says how the reply looks, and with which exit code the
/// process ends.
///
/// # Errors
/// The reply cannot be written.
pub fn respond<T: Display + 'static>(
    question: &Question,
    options: &Options,
    experts: &dyn Experts,
    form: impl Fn(&Reply<Results>) -> (T, u8) + Send + Sync + 'static,
) -> Result<u8, String> {
    let first = Arc::new(First {
        form,
        code: Mutex::default(),
        early: Mutex::default(),
    });
    let root = match project::root(options.project.as_deref()) {
        Ok(root) => root,
        Err(refusal) => return first.print(&refusal.into()),
    };
    // Only tests ask for a program that lies beside this one.
    let mut context = Context::new(root, Tools::in_folder(""), Limits::default());
    context.has_waited(options.waited);
    let guard = first.clone();
    context.guard(move |refusal| {
        // When nobody reads it, there is nobody for the exit code either.
        let code = guard.stop(refusal).unwrap_or_default();
        process::exit(code.into());
    });
    if let Some(patience) = options.patience {
        let guard = first.clone();
        // When nobody reads it, nobody needs it.
        context.answer_within(patience, move |refusal| drop(guard.stop(refusal)));
    }
    let early = |reply, left| First::keep(&first, reply, left);
    let reply = answer(question, &mut context, experts, options.time, &early);
    context.set_answered();
    let code = first.print(&reply)?;
    context.finish();
    Ok(code)
}

/// Only the first reply is written: that of the work, or a refusal because it takes too long.
struct First<F> {
    form: F,
    /// The exit code of the reply that was written.
    code: Mutex<Option<u8>>,
    /// The best answer so far.
    early: Mutex<Option<Reply<Results>>>,
}

impl<T: Display, F: Fn(&Reply<Results>) -> (T, u8)> First<F> {
    fn print(&self, reply: &Reply<Results>) -> Result<u8, String> {
        let printed = self.print_first(reply);
        printed.unwrap_or_else(|| Ok(lock(&self.code).unwrap_or_default()))
    }

    /// Nothing when another reply is out already.
    fn print_first(&self, reply: &Reply<Results>) -> Option<Result<u8, String>> {
        // Whoever comes second waits here until the first reply is out.
        let mut known = lock(&self.code);
        if known.is_some() {
            return None;
        }
        let (text, code) = (self.form)(reply);
        *known = Some(code);
        Some(print(text).map(|()| code))
    }

    /// The work does not come to its end.
    fn stop(&self, refusal: Refusal) -> Result<u8, String> {
        let early = lock(&self.early).clone();
        self.print(&without_end(refusal, early))
    }

    /// Keeps an answer in case that nothing better comes. After so much time it is the reply, and the process ends.
    fn keep(self: &Arc<Self>, reply: Reply<Results>, left: Duration)
    where
        T: 'static,
        F: Send + Sync + 'static,
    {
        if lock(&self.early).replace(reply).is_some() {
            return;
        }
        let first = self.clone();
        thread::spawn(move || {
            thread::sleep(left);
            let early = lock(&first.early).clone();
            // When the work has written its own reply, it can still have something to tidy up.
            if let Some(code) = early.and_then(|early| first.print_first(&early)) {
                process::exit(code.unwrap_or_default().into());
            }
        });
    }
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Writes a text, and ends its last line. JSON is only put together while it is written: a reply about a built file can
/// have hundreds of megabytes.
///
/// # Errors
/// Nobody reads it.
pub fn print(text: impl Display) -> Result<(), String> {
    let mut output = BufWriter::with_capacity(PART, io::stdout().lock());
    let written = writeln!(output, "{text}").and_then(|()| output.flush());
    written.map_err(|error| format!("cannot write: {error}"))
}
