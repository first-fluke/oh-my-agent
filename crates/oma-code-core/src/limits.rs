//! How far a question may go.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use crate::{Reason, Refusal};

/// How much a question may use. Whoever reaches a limit gets a refusal with this reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// For this process, and for each program that the question starts, with everything that this one starts. An
    /// engine that has its compiler in this process asks for more than the usual, see
    /// [`Engine::limits`](crate::Engine::limits).
    pub memory_mb: u32,
    /// From the question to the answer, waiting for memory included.
    pub time: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            memory_mb: 1000,
            time: Duration::from_secs(60),
        }
    }
}

/// The limits of a question that is on its way. All copies mean the same question.
#[derive(Debug, Clone)]
pub(crate) struct Bounds(Arc<Shared>);

#[derive(Debug)]
struct Shared {
    limits: Mutex<Limits>,
    begin: Mutex<Instant>,
    over: OnceLock<Refusal>,
    answered: AtomicBool,
    /// See [`Context::set_lasting`](crate::Context::set_lasting).
    lasting: OnceLock<&'static str>,
}

impl Bounds {
    pub fn new(limits: Limits) -> Self {
        Self(Arc::new(Shared {
            limits: Mutex::new(limits),
            begin: Mutex::new(Instant::now()),
            over: OnceLock::new(),
            answered: AtomicBool::new(false),
            lasting: OnceLock::new(),
        }))
    }

    pub fn limits(&self) -> Limits {
        *self.0.limits.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_limits(&self, limits: Limits) {
        *self.0.limits.lock().unwrap_or_else(PoisonError::into_inner) = limits;
    }

    /// The question began earlier by so much.
    pub fn add_time(&self, before: Duration) {
        let mut begin = self.0.begin.lock().unwrap_or_else(PoisonError::into_inner);
        *begin = begin.checked_sub(before).unwrap_or(*begin);
    }

    /// How long ago the question began.
    pub fn elapsed(&self) -> Duration {
        let begin = self.0.begin.lock().unwrap_or_else(PoisonError::into_inner);
        begin.elapsed()
    }

    pub fn check(&self) -> Result<(), Refusal> {
        if let Some(refusal) = self.over() {
            return Err(refusal);
        }
        let time = self.limits().time;
        if self.elapsed() > time {
            let seconds = time.as_secs();
            return Err(Refusal::new(
                Reason::TimeLimit,
                format!("it takes longer than {seconds} s"),
            ));
        }
        Ok(())
    }

    /// There is an answer.
    pub fn set_answered(&self) {
        self.0.answered.store(true, Ordering::Relaxed);
    }

    pub fn is_answered(&self) -> bool {
        self.0.answered.load(Ordering::Relaxed)
    }

    pub fn set_lasting(&self, what: &'static str) {
        let _ = self.0.lasting.set(what);
    }

    pub fn lasting(&self) -> Option<&'static str> {
        self.0.lasting.get().copied()
    }

    /// The question ends here. The first reason counts, because the others follow from it.
    pub fn end(&self, why: Refusal) {
        let _ = self.0.over.set(why);
    }

    /// Why a program of this question was ended before it was done.
    pub fn over(&self) -> Option<Refusal> {
        self.0.over.get().cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_reason_counts() {
        let bounds = Bounds::new(Limits::default());
        assert_eq!(bounds.check(), Ok(()));
        let first = Refusal::new(Reason::MemoryLimit, "first");
        let copy = bounds.clone();
        copy.end(first.clone());
        copy.end(Refusal::new(Reason::Cancelled, "second"));
        assert_eq!(bounds.check(), Err(first));
    }

    #[test]
    fn time_goes_by() {
        let limits = Limits {
            time: Duration::ZERO,
            ..Limits::default()
        };
        let refusal = Bounds::new(limits).check().unwrap_err();
        assert_eq!(
            refusal,
            Refusal::new(Reason::TimeLimit, "it takes longer than 0 s")
        );
        // Time counts that a question has waited before.
        let bounds = Bounds::new(Limits::default());
        bounds.add_time(Duration::from_secs(61));
        assert_eq!(bounds.check().unwrap_err().reason, Reason::TimeLimit);
    }
}
