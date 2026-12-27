//! Every test here runs in a program that has this allocator itself, but not in Miri. There a `Box` that a function was
//! called with is out of bounds for all others until that function ends, also when it came back here long before. So
//! nobody can write an allocator that Miri lets a whole program use, and the tests ask this one themselves.

use std::cell::RefCell;
use std::env;
use std::process::Command;
use std::sync::atomic::AtomicUsize;
use std::sync::{Barrier, mpsc};
use std::thread;

use super::*;

#[cfg_attr(not(miri), global_allocator)]
static ALLOCATOR: Allocator = Allocator;

thread_local! {
    /// For this thread the system has no memory left.
    static IS_POOR: Cell<bool> = const { Cell::new(false) };
}

/// So much came from the system for small blocks and places.
static PIECES: AtomicUsize = AtomicUsize::new(0);

pub fn may_have(size: usize) -> bool {
    PIECES.fetch_add(size, Ordering::Relaxed);
    !IS_POOR.get()
}

/// Does this in a process where no other test runs. A thread that ends leaves its place and its blocks to the others, and
/// the thread of a test ends some time after the test. So a lock would not keep them apart. In Miri, where a program can
/// start no other one, they run one after the other.
fn alone(test: &str, work: impl FnOnce()) {
    const ALONE: &str = "OMA_CODE_TEST_ALONE";
    if cfg!(miri) || env::var_os(ALONE).is_some() {
        return work();
    }
    let mut again = Command::new(env::current_exe().unwrap());
    let again = again
        .args(["--exact", test])
        .env(ALONE, "")
        .output()
        .unwrap();
    let said = [again.stdout, again.stderr].concat();
    let said = String::from_utf8_lossy(&said);
    assert!(said.contains("test result: ok. 1 passed"), "{said}");
}

/// Miri takes a thousand times as long.
const fn times(count: usize) -> usize {
    if cfg!(miri) { count / 50 + 1 } else { count }
}

/// Does it have this byte and no other? Miri compares many bytes as fast as one, so not one after the other.
fn is_all(content: &[u8], byte: u8) -> bool {
    let same = [byte; 1024];
    let mut parts = content.chunks(same.len());
    parts.all(|part| *part == same[..part.len()])
}

/// A block with a content that says which one it is.
struct Block {
    at: *mut u8,
    layout: Layout,
    mark: u8,
}

// SAFETY: nobody else has it.
unsafe impl Send for Block {}

impl Block {
    fn new(size: usize, align: usize, mark: u8) -> Self {
        let layout = Layout::from_size_align(size, align).unwrap();
        // SAFETY: an empty layout is no mistake for this allocator.
        let at = unsafe { ALLOCATOR.alloc(layout) };
        assert!(!at.is_null());
        assert_eq!(at.addr() % align, 0, "{size} {align}");
        // SAFETY: it is so large.
        unsafe { at.write_bytes(mark, size) };
        Self { at, layout, mark }
    }

    fn content(&self) -> &[u8] {
        // SAFETY: all of it was written.
        unsafe { std::slice::from_raw_parts(self.at, self.layout.size()) }
    }

    fn resize(&mut self, size: usize) {
        let before = self.layout.size();
        // SAFETY: the block has this layout, and such a size is possible.
        self.at = unsafe { ALLOCATOR.realloc(self.at, self.layout, size) };
        assert!(!self.at.is_null());
        assert_eq!(self.at.addr() % self.layout.align(), 0);
        self.layout = Layout::from_size_align(size, self.layout.align()).unwrap();
        // SAFETY: it is so large now.
        let kept = unsafe { std::slice::from_raw_parts(self.at, size.min(before)) };
        assert!(is_all(kept, self.mark), "{before} {size}");
        // SAFETY: the same.
        unsafe { self.at.write_bytes(self.mark, size) };
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        let is_mine = is_all(self.content(), self.mark);
        // SAFETY: nobody uses it after this, and it has this layout.
        unsafe { ALLOCATOR.dealloc(self.at, self.layout) };
        assert!(is_mine, "somebody else has written into it");
    }
}

/// Always the same numbers, in no order that anybody would see.
struct Chance(u64);

impl Chance {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(1);
        (self.0 >> 33) as usize % end
    }

    /// Mostly a small one, as in a program.
    fn size(&mut self) -> usize {
        let most = 1 << self.below(17);
        self.below(most)
    }
}

#[test]
fn every_size_has_its_number() {
    let mut last = 0;
    for one in 0..=LARGEST {
        let number = number(one);
        assert!(number == last || number == last + 1, "{one}");
        last = number;
        assert!(size(number) >= one, "{one}");
        assert!(number == 0 || size(number - 1) < one, "{one}");
        assert_eq!(size(number) % STEP, 0);
    }
    assert_eq!((last + 1, size(last)), (SIZES, LARGEST));
}

#[test]
fn blocks_of_all_sizes_side_by_side() {
    let small = (0..5000).step_by(if cfg!(miri) { 97 } else { 1 });
    let near = [LARGEST - 1, LARGEST, LARGEST + 1, LAST_PIECE, 5 << 20];
    let sizes = small.chain(near.into_iter().take(if cfg!(miri) { 3 } else { 5 }));
    let mut blocks = Vec::new();
    for (number, size) in sizes.enumerate() {
        blocks.push(Block::new(size, 1 << (number % 5), number as u8));
    }
    // Every second one goes, and others take its place while the rest is still there.
    let mut number = 0;
    blocks.retain(|_| {
        number += 1;
        number % 2 == 0
    });
    let again = blocks
        .iter()
        .map(|block| Block::new(block.layout.size() + 1, 8, 0xAA));
    let again = Vec::from_iter(again);
    drop(blocks);
    drop(again);
}

#[test]
fn an_alignment_up_to_a_page() {
    let mut blocks = Vec::new();
    for align in (0..=14).map(|power| 1 << power) {
        for size in [1, 24, align, align + 1, 3 * align, 40_000] {
            blocks.push(Block::new(size, align, size as u8));
        }
    }
    for block in &mut blocks {
        block.resize(block.layout.size() * 2 + 1);
    }
}

#[test]
fn a_block_that_grows_and_shrinks() {
    let mut block = Block::new(1, 1, 7);
    let up = [
        2,
        16,
        17,
        1000,
        1025,
        30_000,
        LARGEST,
        LARGEST + 1,
        200_000,
        3 << 20,
    ];
    let up = &up[..if cfg!(miri) { 8 } else { up.len() }];
    for size in up.iter().chain(up.iter().rev()) {
        block.resize(*size);
    }
}

/// Others lie next to each of them, so not all can get longer where they are.
#[test]
fn large_blocks_side_by_side() {
    let count = if cfg!(miri) { 3 } else { 40 };
    let mut blocks = Vec::from_iter((0..count).map(|number| Block::new(LARGEST + 1, 8, number)));
    for size in [
        50_000,
        100_000,
        300_000,
        70_000,
        200_000,
        LARGEST + 1,
        100,
        60_000,
    ] {
        blocks.iter_mut().for_each(|block| block.resize(size));
        // Every third one makes room.
        blocks.iter_mut().step_by(3).for_each(|block| {
            *block = Block::new(size, 8, block.mark);
        });
    }
}

#[test]
fn empty_memory_that_was_used_before() {
    for size in [1, 15, 16, 100, 1024, 5000, LARGEST, LARGEST + 1, 100_000] {
        let layout = Layout::from_size_align(size, 8).unwrap();
        let used = Vec::from_iter((0..4).map(|_| Block::new(size, 8, 0xFF)));
        drop(used);
        for _ in 0..4 {
            // SAFETY: the layout is not empty, and the block goes back with the same one.
            unsafe {
                let block = ALLOCATOR.alloc_zeroed(layout);
                let content = std::slice::from_raw_parts(block, size);
                assert!(is_all(content, 0), "{size}");
                block.write_bytes(0xFF, size);
                ALLOCATOR.dealloc(block, layout);
            }
        }
    }
}

/// A `Box` gives its pointer back as one to its content, and that can be smaller than what stands in a free block.
#[test]
fn a_pointer_to_less_than_the_block() {
    let layout = Layout::new::<[u8; 3]>();
    for larger in [16, 17, LARGEST] {
        // SAFETY: the layout is not empty, there is room for the content, and the block goes back with the layout that
        // it had last.
        unsafe {
            let block = ALLOCATOR.alloc(layout).cast::<[u8; 3]>();
            block.write([1, 2, 3]);
            let block = ptr::from_mut(&mut *block).cast::<u8>();
            let grown = ALLOCATOR.realloc(block, layout, larger);
            assert_eq!(grown.cast::<[u8; 3]>().read(), [1, 2, 3]);
            grown.write_bytes(4, larger);
            let grown = ptr::from_mut(&mut *grown);
            ALLOCATOR.dealloc(grown, Layout::from_size_align(larger, 1).unwrap());
        }
    }
}

#[test]
fn blocks_for_c_code() {
    // SAFETY: each block came from here, is as large as is read or written, and goes back once.
    unsafe {
        c::free(null_mut());
        let mut block = c::realloc(null_mut(), 0).cast::<u8>();
        let mut before = 0;
        for size in [1, 16, 100, LARGEST - STEP, LARGEST, 100_000, 5000, 3, 0] {
            block = c::realloc(block.cast(), size).cast();
            assert_eq!(block.addr() % 16, 0);
            let kept = std::slice::from_raw_parts(block, before.min(size));
            assert!(is_all(kept, 7), "{before} {size}");
            block.write_bytes(7, size);
            before = size;
        }
        c::free(block.cast());
        for (count, size) in [(1, 100), (100, 1), (7, 300), (3, LARGEST)] {
            let used = c::malloc(count * size).cast::<u8>();
            used.write_bytes(7, count * size);
            c::free(used.cast());
            let block = c::calloc(count, size).cast::<u8>();
            let content = std::slice::from_raw_parts(block, count * size);
            assert!(is_all(content, 0), "{count} {size}");
            c::free(block.cast());
        }
    }
}

/// Everything at once: blocks go from thread to thread, grow there, and are given back by another one, while threads
/// begin and end.
#[test]
fn many_threads_with_the_blocks_of_others() {
    let threads = if cfg!(miri) { 4 } else { 40 };
    let (senders, receivers): (Vec<_>, Vec<_>) = (0..threads).map(|_| mpsc::channel()).unzip();
    thread::scope(|scope| {
        for (number, receiver) in receivers.into_iter().enumerate() {
            let senders = senders.clone();
            scope.spawn(move || {
                let mut chance = Chance(number as u64);
                let mut mine = Vec::<Block>::new();
                for _ in 0..times(3000) {
                    mine.push(Block::new(chance.size(), 8, number as u8));
                    mine.extend(receiver.try_iter());
                    let one = chance.below(mine.len());
                    let mut one = mine.swap_remove(one);
                    match chance.below(4) {
                        0 => mine.push(one),
                        1 => {
                            one.resize(chance.size());
                            mine.push(one);
                        }
                        // It can have ended already, and then the block goes back here.
                        2 => drop(senders[chance.below(threads)].send(one)),
                        _ => {}
                    }
                }
            });
        }
        drop(senders);
    });
}

/// What a thread has given back is there for the others, also when it goes on, and when it has ended.
#[test]
fn memory_goes_round() {
    let much = times(4 << 20);
    // The first round takes what it needs from the system.
    let round = |from: usize| {
        let blocks = Vec::from_iter((from..from + much / 1000).map(|number| {
            let size = 200 + number % 1600;
            Block::new(size, 8, number as u8)
        }));
        thread::spawn(move || drop(blocks)).join().unwrap();
    };
    (0..5).for_each(|_| round(0));
    let before = PIECES.load(Ordering::Relaxed);
    let rounds = times(300);
    (0..rounds).for_each(|_| round(0));
    let more = PIECES.load(Ordering::Relaxed) - before;
    // Other tests run at the same time and take some as well.
    assert!(more < rounds * much / 4, "{more}");
}

/// The values of a thread are taken apart in an order that nobody knows, and this one can come last.
#[test]
fn a_thread_that_asks_for_memory_when_it_ends() {
    struct Last(Block);
    impl Drop for Last {
        fn drop(&mut self) {
            let more = self.0.content().iter();
            drop(Vec::from_iter(more.map(|byte| Block::new(100, 8, *byte))));
        }
    }
    thread_local! {
        static EARLY: RefCell<Option<Last>> = const { RefCell::new(None) };
        static LATE: RefCell<Option<Last>> = const { RefCell::new(None) };
    }
    let threads = (0..times(200)).map(|_| {
        thread::spawn(|| {
            EARLY.set(Some(Last(Block::new(50, 1, 3))));
            drop(Block::new(1000, 8, 1));
            LATE.set(Some(Last(Block::new(100, 1, 3))));
        })
    });
    for thread in Vec::from_iter(threads) {
        thread.join().unwrap();
    }
}

#[test]
fn many_threads_at_the_same_time() {
    let threads = if cfg!(miri) { 8 } else { 300 };
    let barrier = Barrier::new(threads);
    thread::scope(|scope| {
        for number in 0..threads {
            let barrier = &barrier;
            scope.spawn(move || {
                let block = Block::new(100, 8, number as u8);
                barrier.wait();
                drop(block);
            });
        }
    });
}

#[test]
fn a_system_without_memory() {
    alone("tests::a_system_without_memory", || {
        // What there is free of this size goes first.
        let layout = Layout::from_size_align(LARGEST, 8).unwrap();
        let small = Layout::from_size_align(8, 8).unwrap();
        let mut blocks = Vec::with_capacity(times(100_000));
        let mut kept = Block::new(8, 8, 9);
        // While there is none, a failing `assert!` would ask for memory as well.
        IS_POOR.set(true);
        // SAFETY: the layouts are not empty, and every block goes back with its own.
        let (empty, grown, again) = unsafe {
            while blocks.len() < blocks.capacity() {
                let block = ALLOCATOR.alloc(layout);
                if block.is_null() {
                    break;
                }
                blocks.push(block);
            }
            let empty = ALLOCATOR.alloc_zeroed(layout);
            let grown = ALLOCATOR.realloc(kept.at, small, LARGEST);
            let count = blocks.len();
            for block in blocks.drain(..) {
                ALLOCATOR.dealloc(block, layout);
            }
            (empty, grown, (count, ALLOCATOR.alloc(layout)))
        };
        IS_POOR.set(false);
        assert!(again.0 < blocks.capacity());
        assert!(empty.is_null() && grown.is_null());
        // One that came back is there again, and what could not grow is as it was.
        assert_eq!(again.1.is_null(), again.0 == 0);
        kept.resize(LARGEST);
    });
}

/// A thread that has no place of its own, and can get none, still gives back what it has.
#[test]
fn a_thread_without_a_place() {
    alone("tests::a_thread_without_a_place", || {
        let block = Block::new(3000, 8, 1);
        let layout = block.layout;
        let place = PLACE.replace(null_mut());
        IS_POOR.set(true);
        // SAFETY: each is entered here and left again.
        unsafe {
            let mut left = [null_mut::<Place>(); 512];
            let mut count = 0;
            loop {
                let one = Place::enter();
                if one.is_null() {
                    break;
                }
                left[count] = one;
                count += 1;
            }
            assert!(ALLOCATOR.alloc(layout).is_null());
            drop(block);
            for one in &left[..count] {
                Place::leave(*one);
            }
        }
        IS_POOR.set(false);
        PLACE.set(place);
    });
}
