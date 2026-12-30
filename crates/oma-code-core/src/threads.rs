//! Work on many files at once.

use std::collections::{HashMap, VecDeque};
use std::iter;
use std::num::NonZero;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError, mpsc};
use std::thread;

/// More threads than this cost more than they save: they wait for the same disk and memory.
const MOST: usize = 6;

/// So many threads list folders and read files at most. On Windows each of these takes the system so long that more threads
/// are done earlier, without more work for all of them together.
const READERS: usize = if cfg!(windows) { 12 } else { MOST };

/// A thread takes so many items at a time.
const STEP: usize = 16;

/// The same where the work for one item is next to nothing, and what a thread finds in all of them is put together.
const PART: usize = 256;

/// The stack of a thread, in bytes. Whoever follows a syntax tree goes one call deeper for each level, and
/// generated files have thousands of them. Only what is used of it takes memory.
const STACK: usize = 64 * 1024 * 1024;

/// The same for the thread that answers a question and for those that follow files, because a compiler can run in them. `tsrs`
/// gives its own threads no more than this.
const ROOM: usize = 512 * 1024 * 1024;

/// How many threads can work at the same time. The system is asked only once: its answer takes about as long as to read a
/// file.
fn threads() -> usize {
    static THREADS: OnceLock<usize> = OnceLock::new();
    *THREADS.get_or_init(|| thread::available_parallelism().map_or(1, NonZero::get))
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
    let work = |_: &mut (), number, item: &T| Some(work(number, item));
    in_order(MOST, STEP, items, work)
}

/// The same where the work for one item is next to nothing, and there are very many of them.
pub fn parallel_quick<T: Sync, R: Send>(
    items: &[T],
    work: impl Fn(usize, &T) -> R + Sync,
) -> Vec<R> {
    let work = |_: &mut (), number, item: &T| Some(work(number, item));
    in_order(READERS, part_of(items.len()), items, work)
}

/// The same for a pass over files, in which `work` can also have nothing for an item. Each thread gets its own scratch space
/// for as long as it takes.
pub(crate) fn parallel_with<T: Sync, R: Send, S: Default>(
    items: &[T],
    work: impl Fn(&mut S, usize, &T) -> Option<R> + Sync,
) -> Vec<R> {
    in_order(READERS, STEP, items, work)
}

/// A thread takes `step` items at a time.
fn in_order<T: Sync, R: Send, S: Default>(
    most: usize,
    step: usize,
    items: &[T],
    work: impl Fn(&mut S, usize, &T) -> Option<R> + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let run = || {
        let mut state = S::default();
        let mut done = Vec::new();
        loop {
            let from = next.fetch_add(step, Ordering::Relaxed);
            let Some(rest) = items.get(from..).filter(|rest| !rest.is_empty()) else {
                return done;
            };
            let rest = (from..).zip(rest.iter().take(step));
            let rest = rest.filter_map(|(number, item)| work(&mut state, number, item));
            done.push((from, rest.collect::<Vec<_>>()));
        }
    };
    let most = most.min(items.len().div_ceil(step));
    let done = on_threads(threads().min(most), STACK, run);
    let mut done: Vec<_> = done.into_iter().flatten().collect();
    done.sort_unstable_by_key(|(from, _)| *from);
    let mut results = Vec::with_capacity(done.iter().map(|(_, step)| step.len()).sum());
    done.into_iter().for_each(|(_, step)| results.extend(step));
    results
}

/// So many of so many items are one part.
fn part_of(count: usize) -> usize {
    // Some parts take longer than others, so there are more of them than threads.
    count.div_ceil(4 * threads().min(READERS)).max(PART)
}

/// Does `work` for all items, several parts of them at once, and gives the results in the order of the parts. The items of a
/// part stand together. The first argument of `work` is the number of the first one. As many items always make the same
/// parts.
pub fn in_parts<T: Send, R: Send>(
    items: &mut [T],
    work: impl Fn(usize, &mut [T]) -> R + Sync,
) -> Vec<R> {
    let size = part_of(items.len());
    let most = threads().min(READERS).min(items.len().div_ceil(size));
    let parts = Mutex::new(items.chunks_mut(size).enumerate());
    let next = || {
        let mut parts = parts.lock().unwrap_or_else(PoisonError::into_inner);
        parts.next()
    };
    let done = on_threads(most, STACK, || {
        let done = iter::from_fn(next).map(|(number, part)| (number, work(number * size, part)));
        done.collect::<Vec<_>>()
    });
    let mut done: Vec<_> = done.into_iter().flatten().collect();
    done.sort_unstable_by_key(|(number, _)| *number);
    done.into_iter().map(|(_, result)| result).collect()
}

/// Does two things at once, the first one on another thread.
pub fn both<A: Send, B>(one: impl Fn() -> A + Sync, other: impl FnOnce() -> B) -> (A, B) {
    thread::scope(|scope| {
        let Ok(one) = thread::Builder::new().spawn_scoped(scope, &one) else {
            return (one(), other());
        };
        let other = other();
        (
            one.join().unwrap_or_else(|panic| resume_unwind(panic)),
            other,
        )
    })
}

/// Does the same on this thread and on others beside it with this stack, and gives what each of them has.
fn on_threads<R: Send>(threads: usize, stack: usize, run: impl Fn() -> R + Sync) -> Vec<R> {
    thread::scope(|scope| {
        let start = |_| {
            thread::Builder::new()
                .stack_size(stack)
                .spawn_scoped(scope, &run)
        };
        // With fewer threads it only takes longer.
        let others: Vec<_> = (1..threads)
            .filter_map(|number| start(number).ok())
            .collect();
        let mut all = vec![run()];
        for other in others {
            all.push(other.join().unwrap_or_else(|panic| resume_unwind(panic)));
        }
        all
    })
}

/// Does `work` for these items, and for those that it gives back, until there are no more, several at once.
/// What they have in common is put together by each thread for itself, in no order.
pub fn parallel_from<T: Send, R: Default + Send>(
    items: Vec<T>,
    work: impl Fn(T, &mut R) -> Vec<T> + Sync,
) -> Vec<R> {
    let mut done = R::default();
    let mut items = VecDeque::from(items);
    // So few are not worth another thread.
    while items.len() < STEP {
        let Some(item) = items.pop_front() else {
            return vec![done];
        };
        items.extend(work(item, &mut done));
    }
    let queue = Queue {
        waiting: Mutex::new((items.into(), 0)),
        news: Condvar::new(),
    };
    let mut all = on_threads(threads().min(READERS), ROOM, || {
        let mut done = R::default();
        while let Some(item) = queue.next() {
            let mut busy = Busy {
                queue: &queue,
                found: Vec::new(),
            };
            busy.found = work(item, &mut done);
        }
        done
    });
    all.push(done);
    all
}

/// What is still to do, and how many threads work on something that can bring more.
struct Queue<T> {
    waiting: Mutex<(Vec<T>, usize)>,
    news: Condvar,
}

impl<T> Queue<T> {
    fn lock(&self) -> MutexGuard<'_, (Vec<T>, usize)> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Nothing: all is done, and nobody can bring more.
    fn next(&self) -> Option<T> {
        let can_come = |(items, busy): &mut (Vec<T>, usize)| items.is_empty() && *busy > 0;
        let now = self.news.wait_while(self.lock(), can_come);
        let mut now = now.unwrap_or_else(PoisonError::into_inner);
        let item = now.0.pop()?;
        now.1 += 1;
        Some(item)
    }
}

/// A thread that works on an item. It is done with that also when it panics; otherwise the others would wait for ever.
struct Busy<'q, T> {
    queue: &'q Queue<T>,
    found: Vec<T>,
}

impl<T> Drop for Busy<'_, T> {
    fn drop(&mut self) {
        let mut now = self.queue.lock();
        now.0.append(&mut self.found);
        now.1 -= 1;
        self.queue.news.notify_all();
    }
}

/// The same for somebody who can go on with the first results while the others are still worked out: `take`
/// gets each with its item, in the order of the items.
pub fn parallel_while<T: Sync, R: Send>(
    items: &[T],
    work: impl Fn(&T) -> R + Send + Sync,
    take: impl FnMut(&T, R),
) {
    parallel_while_with(items, |(): &mut (), item| work(item), take);
}

/// The same with scratch space for each thread, see [`parallel_with`].
pub(crate) fn parallel_while_with<T: Sync, R: Send, S: Default>(
    items: &[T],
    work: impl Fn(&mut S, &T) -> R + Send + Sync,
    mut take: impl FnMut(&T, R),
) {
    if items.len() <= STEP {
        // So few are not worth another thread.
        let mut state = S::default();
        items
            .iter()
            .for_each(|item| take(item, work(&mut state, item)));
        return;
    }
    let (tell, told) = mpsc::channel();
    thread::scope(|scope| {
        let others = thread::Builder::new().stack_size(STACK);
        let others = others.spawn_scoped(scope, move || {
            in_order(MOST, STEP, items, |state, number, item| {
                tell.send((number, work(state, item))).ok()
            });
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
            let quickly = parallel_quick(&items, |number, item| number + item);
            assert_eq!(quickly, doubled);
            let mut taken = Vec::new();
            parallel_while(
                &items,
                |item| item + 1,
                |item, next| taken.push(item + next),
            );
            assert!(taken.into_iter().eq((0..count).map(|item| item * 2 + 1)));
            let third = |_: &mut (), number: usize, item: &usize| {
                assert_eq!(number, *item);
                item.is_multiple_of(3).then_some(*item)
            };
            assert!(
                parallel_with(&items, third)
                    .into_iter()
                    .eq((0..count).step_by(3))
            );
        }
    }

    #[test]
    fn parts_keep_the_order() {
        for count in [0, 1, PART, 100 * PART + 1] {
            let mut items: Vec<usize> = (0..count).collect();
            let parts = in_parts(&mut items, |first, items| {
                assert_eq!(items[0], first);
                items.iter_mut().for_each(|item| *item += 1);
                items.to_vec()
            });
            assert!(parts.iter().all(|part| !part.is_empty()));
            assert_eq!(parts.concat(), items);
            assert!(items.into_iter().eq(1..=count));
        }
    }

    #[test]
    fn items_that_bring_more() {
        // Each number brings those that are twice as large, and one more: together all of them.
        let bring = |most: usize| {
            move |item: usize, sum: &mut Vec<usize>| {
                sum.push(item);
                let more = [2 * item, 2 * item + 1];
                more.into_iter().filter(|more| *more <= most).collect()
            }
        };
        for most in [1, STEP, 10_000] {
            let mut all = parallel_from(vec![1], bring(most)).concat();
            all.sort_unstable();
            assert!(all.into_iter().eq(1..=most));
        }
        assert!(parallel_from(Vec::new(), bring(1)).concat().is_empty());
    }

    #[test]
    fn a_panic_ends_the_others_as_well() {
        let done = std::panic::catch_unwind(|| {
            parallel_from((0..100).collect(), |item, _: &mut ()| {
                assert_ne!(item, 50, "as expected");
                Vec::new()
            })
        });
        assert!(done.is_err());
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
