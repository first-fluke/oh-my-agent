//! How far a question may go.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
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

/// The limits of a question that is on its way. All copies mean the same question, and the same work on it: does nobody
/// need that any more?
#[derive(Debug, Clone)]
pub(crate) struct Bounds(Arc<Shared>, Arc<AtomicBool>);

/// All threads ask for each file whether the question may go on. So nobody waits for a lock here.
#[derive(Debug)]
struct Shared {
    memory_mb: AtomicU32,
    /// In nanoseconds, like `before`.
    time: AtomicU64,
    since: Instant,
    /// So much earlier the question began.
    before: AtomicU64,
    over: OnceLock<Refusal>,
    answered: AtomicBool,
    /// See [`Context::set_lasting`](crate::Context::set_lasting).
    lasting: OnceLock<&'static str>,
}

impl Bounds {
    pub fn new(limits: Limits) -> Self {
        let shared = Shared {
            memory_mb: AtomicU32::new(limits.memory_mb),
            time: AtomicU64::new(nanos(limits.time)),
            since: Instant::now(),
            before: AtomicU64::new(0),
            over: OnceLock::new(),
            answered: AtomicBool::new(false),
            lasting: OnceLock::new(),
        };
        Self(Arc::new(shared), Arc::default())
    }

    /// The same limits for other work on the question.
    pub fn beside(&self) -> Self {
        Self(self.0.clone(), Arc::default())
    }

    /// This work ends, and the question goes on.
    pub fn leave(&self) {
        self.1.store(true, Ordering::Relaxed);
    }

    pub fn limits(&self) -> Limits {
        Limits {
            memory_mb: self.0.memory_mb.load(Ordering::Relaxed),
            time: Duration::from_nanos(self.0.time.load(Ordering::Relaxed)),
        }
    }

    pub fn set_limits(&self, limits: Limits) {
        self.0.memory_mb.store(limits.memory_mb, Ordering::Relaxed);
        self.0.time.store(nanos(limits.time), Ordering::Relaxed);
    }

    /// The question began earlier by so much.
    pub fn add_time(&self, before: Duration) {
        self.0.before.fetch_add(nanos(before), Ordering::Relaxed);
    }

    /// How long ago the question began.
    pub fn elapsed(&self) -> Duration {
        let before = Duration::from_nanos(self.0.before.load(Ordering::Relaxed));
        self.0.since.elapsed() + before
    }

    pub fn check(&self) -> Result<(), Refusal> {
        if let Some(refusal) = self.over() {
            return Err(refusal);
        }
        if self.1.load(Ordering::Relaxed) {
            let message = "nobody needs the answer any more";
            return Err(Refusal::new(Reason::Cancelled, message));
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

/// They are enough for some hundred years.
fn nanos(time: Duration) -> u64 {
    u64::try_from(time.as_nanos()).unwrap_or(u64::MAX)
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
    fn work_that_nobody_needs() {
        let bounds = Bounds::new(Limits::default());
        let beside = bounds.beside();
        beside.leave();
        assert_eq!(beside.check().unwrap_err().reason, Reason::Cancelled);
        assert_eq!(bounds.check(), Ok(()));
        let over = Refusal::new(Reason::MemoryLimit, "over");
        bounds.end(over.clone());
        assert_eq!(beside.check(), Err(over));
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
