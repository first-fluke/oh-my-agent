//! Answers the one question of this process.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use oma_code_core::{Cancel, Context, Limits, Question, Reply, Tools};

use crate::answer::{Experts, Results, answer};
use crate::project;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    /// Without it the project is the one around the current folder.
    pub project: Option<PathBuf>,
    /// Without it a question gets as much as it usually needs.
    pub time: Option<Duration>,
    /// So much of it was over before this process began.
    pub waited: Duration,
}

/// Writes one reply, in the form that `line` gives it, and leaves nothing running.
///
/// # Errors
/// The reply cannot be written.
pub fn respond(
    question: &Question,
    options: &Options,
    experts: &dyn Experts,
    line: impl Fn(&Reply<Results>) -> String + Send + Sync + 'static,
) -> Result<(), String> {
    let root = match project::root(options.project.as_deref()) {
        Ok(root) => root,
        Err(refusal) => return print(&line(&refusal.into())),
    };
    let mut context = Context::new(root, tools(), Limits::default(), Cancel::default());
    context.has_waited(options.waited);
    let first = Arc::new(First {
        line,
        done: Mutex::default(),
    });
    let guard = first.clone();
    context.guard(move |refusal| {
        // When nobody reads it there is nobody to tell.
        let _ = guard.print(&refusal.into());
        process::exit(0);
    });
    let reply = answer(question, &mut context, experts, options.time);
    context.set_answered();
    first.print(&reply)?;
    context.finish();
    Ok(())
}

/// Only the first reply is written: that of the work, or of the guard that ends the work.
struct First<F> {
    line: F,
    done: Mutex<bool>,
}

impl<F: Fn(&Reply<Results>) -> String> First<F> {
    fn print(&self, reply: &Reply<Results>) -> Result<(), String> {
        // Whoever comes second waits here until the first reply is out.
        let mut done = self.done.lock().unwrap_or_else(PoisonError::into_inner);
        if std::mem::replace(&mut *done, true) {
            return Ok(());
        }
        print(&(self.line)(reply))
    }
}

/// Where `tsc` and `ty` lie: in the folder that `OMA_CODE_TOOLS` names, or beside this program.
fn tools() -> Tools {
    let named = std::env::var_os("OMA_CODE_TOOLS").map(PathBuf::from);
    Tools::in_folder(named.unwrap_or_else(|| {
        let program = std::env::current_exe().unwrap_or_default();
        program.parent().map(Path::to_path_buf).unwrap_or_default()
    }))
}

/// Writes one line.
///
/// # Errors
/// Nobody reads it.
pub fn print(line: &str) -> Result<(), String> {
    let mut output = io::stdout().lock();
    let written = output.write_all(format!("{line}\n").as_bytes());
    let written = written.and_then(|()| output.flush());
    written.map_err(|error| format!("cannot write: {error}"))
}
