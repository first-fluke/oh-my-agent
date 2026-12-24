//! How far a question may go.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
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

/// The limits of a question that is on its way. Every thread that works for it can have a copy.
#[derive(Debug, Clone)]
pub(crate) struct Bounds {
    pub limits: Limits,
    begin: Instant,
    cancel: Cancel,
    over: Arc<OnceLock<Refusal>>,
}

impl Bounds {
    pub fn new(limits: Limits, cancel: Cancel) -> Self {
        Self {
            limits,
            begin: Instant::now(),
            cancel,
            over: Arc::default(),
        }
    }

    pub fn check(&self) -> Result<(), Refusal> {
        if let Some(refusal) = self.over() {
            return Err(refusal);
        }
        if self.cancel.is_cancelled() {
            return Err(Refusal::new(
                Reason::Cancelled,
                "the question was cancelled",
            ));
        }
        if self.begin.elapsed() > self.limits.time {
            let seconds = self.limits.time.as_secs();
            return Err(Refusal::new(
                Reason::TimeLimit,
                format!("it takes longer than {seconds} s"),
            ));
        }
        Ok(())
    }

    /// The question ends here. The first reason counts, because the others follow from it.
    pub fn end(&self, why: Refusal) {
        let _ = self.over.set(why);
    }

    /// Why a program of this question was ended before it was done.
    pub fn over(&self) -> Option<Refusal> {
        self.over.get().cloned()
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
    }
}
