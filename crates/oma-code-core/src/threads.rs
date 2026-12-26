//! Work on many files at once.

use std::collections::HashMap;
use std::num::NonZero;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

/// More threads than this cost more than they save: they wait for the same disk and memory.
const MOST: usize = 6;

/// A thread takes so many items at a time.
const STEP: usize = 16;

/// The stack of a thread, in bytes. Whoever follows a syntax tree goes one call deeper for each level, and
/// generated files have thousands of them. Only what is used of it takes memory.
const STACK: usize = 64 * 1024 * 1024;

/// The same for the thread that answers a question, because a compiler can run in it. `tsrs` gives its own threads
/// this much.
const ROOM: usize = 512 * 1024 * 1024;

pub(crate) fn threads() -> usize {
    thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(MOST)
}

/// Does `work` with a stack that is large enough for deep syntax trees and for a compiler, on every system.
pub fn with_room<R: Send>(work: impl FnOnce() -> R + Send) -> R {
    thread::scope(|scope| {
        let other = thread::Builder::new()
            .stack_size(ROOM)
            .spawn_scoped(scope, work)
            .expect("the system starts a thread");
        other.join().unwrap_or_else(|panic| resume_unwind(panic))
    })
}

/// Does `work` for every item, several at once, and gives the results in the order of the items. The
/// first argument of `work` is the number of the item. Threads take the items in their order.
pub fn parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    parallel_with(items, |_: &mut (), number, item| work(number, item))
}

/// Each thread gets its own scratch space for the duration of the pass.
pub(crate) fn parallel_with<T: Sync, R: Send, S: Default>(
    items: &[T],
    work: impl Fn(&mut S, usize, &T) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let run = || {
        let mut state = S::default();
        let mut done = Vec::new();
        loop {
            let from = next.fetch_add(STEP, Ordering::Relaxed);
            let Some(rest) = items.get(from..).filter(|rest| !rest.is_empty()) else {
                return done;
            };
            for (number, item) in (from..).zip(rest.iter().take(STEP)) {
                done.push((number, work(&mut state, number, item)));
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

/// The same for somebody who can go on with the first results while the others are still worked out: `take`
/// gets each with its item, in the order of the items.
pub fn parallel_while<T: Sync, R: Send>(
    items: &[T],
    work: impl Fn(&T) -> R + Send + Sync,
    mut take: impl FnMut(&T, R),
) {
    if items.len() <= STEP {
        // So few are not worth another thread.
        items.iter().for_each(|item| take(item, work(item)));
        return;
    }
    let (tell, told) = mpsc::channel();
    thread::scope(|scope| {
        let others = thread::Builder::new().stack_size(STACK);
        let others = others.spawn_scoped(scope, move || {
            parallel(items, |number, item| tell.send((number, work(item))).ok());
        });
        others.expect("the system starts a thread");
        let (mut early, mut next) = (HashMap::new(), 0);
        // This ends with the work. When a thread panics, so does the scope.
        for (number, result) in told {
            early.insert(number, result);
            while let Some(result) = early.remove(&next) {
                take(&items[next], result);
                next += 1;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::Duration;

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
            let mut taken = Vec::new();
            parallel_while(
                &items,
                |item| item + 1,
                |item, next| taken.push(item + next),
            );
            assert!(taken.into_iter().eq((0..count).map(|item| item * 2 + 1)));
        }
    }

    #[test]
    fn nobody_waits_for_the_last_result() {
        let (tell, told) = mpsc::channel();
        let told = Mutex::new(told);
        let hears = || told.lock().unwrap().recv_timeout(Duration::from_secs(30));
        let items: Vec<usize> = (0..100).collect();
        // The last item needs to hear that somebody has the first one.
        let work = |item: &usize| *item != 99 || hears().is_ok();
        parallel_while(&items, work, |item, is_done| {
            assert!(is_done);
            if *item == 0 {
                tell.send(()).unwrap();
            }
        });
    }
}
