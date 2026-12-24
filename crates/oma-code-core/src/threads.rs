//! Work on many files at once.

use std::num::NonZero;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// More threads than this cost more than they save: they wait for the same disk and memory.
const MOST: usize = 6;

/// A thread takes so many items at a time.
const STEP: usize = 16;

pub(crate) fn threads() -> usize {
    thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(MOST)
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
        let others: Vec<_> = (0..others).map(|_| scope.spawn(run)).collect();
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
    fn results_keep_the_order() {
        for count in [0, 1, STEP, 1000] {
            let items: Vec<usize> = (0..count).collect();
            let doubled = parallel(&items, |number, item| number + item);
            assert!(doubled.iter().copied().eq((0..count).map(|item| item * 2)));
        }
    }
}
