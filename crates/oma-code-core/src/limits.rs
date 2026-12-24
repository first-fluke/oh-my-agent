//! How far a question may go.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use crate::{Reason, Refusal};

/// How much a question may use. Whoever reaches a limit gets a refusal with this reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// For each program that the question starts, with everything that this one starts.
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

/// Ends a question from outside. All copies mean the same question.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// The limits of a question that is on its way. All copies mean the same question.
#[derive(Debug, Clone)]
pub(crate) struct Bounds(Arc<Shared>);

#[derive(Debug)]
struct Shared {
    limits: Mutex<Limits>,
    begin: Mutex<Instant>,
    cancel: Cancel,
    over: OnceLock<Refusal>,
    answered: AtomicBool,
}

impl Bounds {
    pub fn new(limits: Limits, cancel: Cancel) -> Self {
        Self(Arc::new(Shared {
            limits: Mutex::new(limits),
            begin: Mutex::new(Instant::now()),
            cancel,
            over: OnceLock::new(),
            answered: AtomicBool::new(false),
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

    pub fn check(&self) -> Result<(), Refusal> {
        if let Some(refusal) = self.over() {
            return Err(refusal);
        }
        if self.0.cancel.is_cancelled() {
            return Err(Refusal::new(
                Reason::Cancelled,
                "the question was cancelled",
            ));
        }
        let time = self.limits().time;
        let begin = *self.0.begin.lock().unwrap_or_else(PoisonError::into_inner);
        if begin.elapsed() > time {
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
        let cancel = Cancel::default();
        let bounds = Bounds::new(Limits::default(), cancel.clone());
        assert_eq!(bounds.check(), Ok(()));
        cancel.cancel();
        let reason = |bounds: &Bounds| bounds.check().unwrap_err().reason;
        assert_eq!((reason(&bounds), bounds.over()), (Reason::Cancelled, None));
        let copy = bounds.clone();
        copy.end(Refusal::new(Reason::MemoryLimit, "first"));
        copy.end(Refusal::new(Reason::TimeLimit, "second"));
        assert_eq!(reason(&bounds), Reason::MemoryLimit);
    }

    #[test]
    fn time_goes_by() {
        let limits = Limits {
            time: Duration::ZERO,
            ..Limits::default()
        };
        let refusal = Bounds::new(limits, Cancel::default()).check().unwrap_err();
        assert_eq!(
            refusal,
            Refusal::new(Reason::TimeLimit, "it takes longer than 0 s")
        );
        // Time counts that a question has waited before.
        let bounds = Bounds::new(Limits::default(), Cancel::default());
        bounds.add_time(Duration::from_secs(61));
        assert_eq!(bounds.check().unwrap_err().reason, Reason::TimeLimit);
    }
}
