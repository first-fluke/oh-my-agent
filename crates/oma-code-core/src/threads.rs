//! Work on many files at once.

use std::num::NonZero;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// More threads than this cost more than they save: they wait for the same disk and memory.
const MOST: usize = 6;

/// A thread takes so many items at a time.
const STEP: usize = 16;

/// The stack of a thread, in bytes. Whoever follows a syntax tree goes one call deeper for each level, and
/// generated files have thousands of them. Only what is used of it takes memory.
const STACK: usize = 64 * 1024 * 1024;

pub(crate) fn threads() -> usize {
    thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(MOST)
}

/// Does `work` with a stack that is large enough for deep syntax trees, on every system.
pub fn with_room<R: Send>(work: impl FnOnce() -> R + Send) -> R {
    thread::scope(|scope| {
        let other = thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, work)
            .expect("the system starts a thread");
        other.join().unwrap_or_else(|panic| resume_unwind(panic))
    })
}

/// Does `work` for every item, several at once, and gives the results in the order of the items. The
/// first argument of `work` is the number of the item. Threads take the items in their order.
pub fn parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let run = || {
        let mut done = Vec::new();
        loop {
            let from = next.fetch_add(STEP, Ordering::Relaxed);
            let Some(rest) = items.get(from..).filter(|rest| !rest.is_empty()) else {
                return done;
            };
            for (number, item) in (from..).zip(rest.iter().take(STEP)) {
                done.push((number, work(number, item)));
            }
        }
    };
    let others = threads().min(items.len().div_ceil(STEP)).saturating_sub(1);
    let mut done = thread::scope(|scope| {
        let start = |_| {
            thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, run)
        };
        // With fewer threads it only takes longer.
        let others: Vec<_> = (0..others)
            .filter_map(|number| start(number).ok())
            .collect();
        let mut done = run();
        for other in others {
            done.extend(other.join().unwrap_or_else(|panic| resume_unwind(panic)));
        }
        done
    });
    done.sort_unstable_by_key(|(number, _)| *number);
    done.into_iter().map(|(_, result)| result).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_calls_have_room() {
        fn deep(levels: u32) -> u32 {
            let here = std::hint::black_box([levels; 64]);
            if levels == 0 {
                0
            } else {
                1 + deep(here[0] - 1)
            }
        }
        assert_eq!(with_room(|| deep(50_000)), 50_000);
    }

    #[test]
    fn results_keep_the_order() {
        for count in [0, 1, STEP, 1000] {
            let items: Vec<usize> = (0..count).collect();
            let doubled = parallel(&items, |number, item| number + item);
            assert!(doubled.iter().copied().eq((0..count).map(|item| item * 2)));
        }
    }
}
