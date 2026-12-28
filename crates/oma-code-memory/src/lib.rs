//! The allocator of `oma-code`.
//!
//! The one of a system serves programs that run for days: it keeps the blocks of each size in pages of their own, so
//! that whole pages can become free again. A question has ended before that pays. It asks for some hundred thousand
//! small blocks in a tenth of a second, and there would be holes in all those pages. Here blocks of all sizes lie one
//! behind the other, as somebody asks for them. One that is given back is for the next one of its size, in whatever
//! thread somebody asks for that. It stays in the process until the end.
//!
//! Large blocks come from the system and go back to it.

pub mod c;
#[cfg(target_os = "macos")]
mod pages;

use std::alloc::{GlobalAlloc, Layout};
use std::cell::{Cell, UnsafeCell};
use std::mem;
use std::ptr::{self, null_mut};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};

/// Where large blocks come from, and the pieces for small ones.
#[cfg(target_os = "macos")]
use pages::Pages as Large;
#[cfg(not(target_os = "macos"))]
use std::alloc::System as Large;

/// Every small block begins at a multiple of this, and has room for so much at least.
const STEP: usize = 16;
/// Up to here there is a size for each step, and from here on [`PARTS`] sizes until it has doubled.
const FINE: usize = 1024;
const PARTS: usize = 8;
/// A larger block comes from the system.
const LARGEST: usize = 32 * 1024;
const SIZES: usize = FINE / STEP + (LARGEST / FINE).ilog2() as usize * PARTS;

/// The first piece of memory that a thread gets from the system, to cut small blocks from it. Each further one is twice
/// as long, up to the last of these. Pages where nobody has written yet need no memory, but Windows counts them for the
/// process all the same, and each thread has some at the end of its last piece.
const FIRST_PIECE: usize = 64 * 1024;
const LAST_PIECE: usize = 256 * 1024;

/// Room for small blocks or for a [place](Place). It never goes back. Null when the system has none.
fn piece(size: usize) -> *mut u8 {
    #[cfg(test)]
    if !tests::may_have(size) {
        return null_mut();
    }
    // SAFETY: it is neither empty nor endless.
    let piece = unsafe { Large.alloc(Layout::from_size_align_unchecked(size, STEP)) };
    // For `whole`.
    piece.expose_provenance();
    piece
}

/// A small block that comes back. The pointer to it may be good only for what somebody has asked for, and this one is
/// good for the whole block.
fn whole(block: *mut u8) -> *mut u8 {
    ptr::with_exposed_provenance_mut(block.addr())
}

/// The number of the smallest size that has room for so much.
const fn number(size: usize) -> usize {
    let last = size.saturating_sub(1);
    if last < FINE {
        return last / STEP;
    }
    let half = last.ilog2();
    let part = last >> (half - PARTS.ilog2());
    FINE / STEP + (half - FINE.ilog2()) as usize * PARTS + part - PARTS
}

const fn size(number: usize) -> usize {
    let Some(beyond) = number.checked_sub(FINE / STEP) else {
        return (number + 1) * STEP;
    };
    let step = (FINE / PARTS) << (beyond / PARTS);
    (PARTS + beyond % PARTS + 1) * step
}

/// What stands in a block while nobody uses it.
struct Free {
    /// The next block of the same chain.
    next: *mut Free,
    /// Only while the chain is [for all](Shared). In its first block this is where the next chain begins. In the second
    /// one it is no address, but says how many blocks the chain has.
    chain: *mut Free,
}

const _: () = assert!(size_of::<Free>() <= STEP && align_of::<Free>() <= STEP);

/// Free blocks of one size.
#[derive(Clone, Copy)]
struct Chain {
    /// Null when there is none.
    first: *mut Free,
    count: usize,
}

impl Chain {
    const EMPTY: Self = Self {
        first: null_mut(),
        count: 0,
    };
}

/// So many blocks of each size are a whole chain: as many as fit in 16 KB.
static WHOLE: [usize; SIZES] = {
    let mut counts = [1; SIZES];
    let mut number = 0;
    while number < SIZES {
        if size(number) < 16 * 1024 {
            counts[number] = 16 * 1024 / size(number);
        }
        number += 1;
    }
    counts
};

/// Chains with blocks of one size, for whoever comes first. This is where the first of them begins.
struct Shared(AtomicPtr<Free>);

/// For each size.
static SHARED: [Shared; SIZES] = [const { Shared(AtomicPtr::new(null_mut())) }; SIZES];

/// So many bytes are in there.
static FREE: AtomicUsize = AtomicUsize::new(0);

/// So much of the memory of this process nobody uses, in MB. It is for the small blocks that somebody asks for later.
pub fn free_mb() -> u32 {
    let bytes = FREE.load(Ordering::Relaxed);
    u32::try_from(bytes / (1024 * 1024)).unwrap_or(u32::MAX)
}

impl Shared {
    /// # Safety
    ///
    /// Nobody else has one of these blocks, and they are of this size, which is that of all blocks here.
    unsafe fn give(&self, chain: Chain, size: usize) {
        let Chain { first, count } = chain;
        if first.is_null() {
            return;
        }
        // SAFETY: as the caller says.
        unsafe {
            let second = (*first).next;
            if !second.is_null() {
                (*second).chain = ptr::without_provenance_mut(count);
            }
            // Before somebody can take them, so that it is never less than nothing.
            FREE.fetch_add(count * size, Ordering::Relaxed);
            self.put(first);
        }
    }

    /// # Safety
    ///
    /// A chain begins here, and nobody else has one of its blocks.
    unsafe fn put(&self, chain: *mut Free) {
        let mut before = self.0.load(Ordering::Relaxed);
        loop {
            // SAFETY: nobody else has this block yet.
            unsafe { (*chain).chain = before };
            let given =
                self.0
                    .compare_exchange_weak(before, chain, Ordering::Release, Ordering::Relaxed);
            match given {
                Ok(_) => return,
                Err(now) => before = now,
            }
        }
    }

    /// A chain that only the caller has from here on, or an empty one.
    fn take(&self, size: usize) -> Chain {
        if self.0.load(Ordering::Relaxed).is_null() {
            return Chain::EMPTY;
        }
        // All of them, because nobody may look into a block that another thread could have taken in the meantime.
        let first = self.0.swap(null_mut(), Ordering::Acquire);
        if first.is_null() {
            return Chain::EMPTY;
        }
        // SAFETY: since the swap only this thread has these blocks. What goes back here is read before.
        let count = unsafe {
            let mut rest = (*first).chain;
            // Mostly nobody has given anything since then.
            let back =
                self.0
                    .compare_exchange(null_mut(), rest, Ordering::Release, Ordering::Relaxed);
            while back.is_err() && !rest.is_null() {
                let next = (*rest).chain;
                self.put(rest);
                rest = next;
            }
            let second = (*first).next;
            if second.is_null() {
                1
            } else {
                (*second).chain.addr()
            }
        };
        FREE.fetch_sub(count * size, Ordering::Relaxed);
        Chain { first, count }
    }
}

/// The free blocks of one size that a thread has for itself.
#[derive(Clone, Copy)]
struct List {
    /// The one that was given back last comes first: it is still near.
    now: Chain,
    /// A whole one, or none. Otherwise a thread that takes a block and gives it back, again and again, could come to
    /// what is for all each time.
    spare: Chain,
}

/// What a thread has for itself.
struct Own {
    lists: [List; SIZES],
    /// The next block is cut from here, and so much is left of the last piece.
    at: *mut u8,
    left: usize,
    /// So long was that piece.
    piece: usize,
}

impl Own {
    const EMPTY: Self = Self {
        lists: [List {
            now: Chain::EMPTY,
            spare: Chain::EMPTY,
        }; SIZES],
        at: null_mut(),
        left: 0,
        piece: 0,
    };

    /// Null when the system has no memory.
    fn take(&mut self, number: usize) -> *mut u8 {
        let list = &mut self.lists[number];
        if list.now.first.is_null() {
            list.now = mem::replace(&mut list.spare, Chain::EMPTY);
        }
        if list.now.first.is_null() {
            list.now = SHARED[number].take(size(number));
        }
        let block = list.now.first;
        if block.is_null() {
            return self.cut(size(number));
        }
        // SAFETY: only this thread has the blocks of its lists, and each begins with this.
        list.now.first = unsafe { (*block).next };
        list.now.count -= 1;
        block.cast()
    }

    /// # Safety
    ///
    /// The block came from an allocator of this file with this size, and nobody uses it any more.
    unsafe fn give(&mut self, block: *mut u8, number: usize) {
        let list = &mut self.lists[number];
        let block = block.cast::<Free>();
        // SAFETY: every block has room for this and begins at a multiple of 16, and nobody else has this one.
        unsafe { (*block).next = list.now.first };
        list.now.first = block;
        list.now.count += 1;
        if list.now.count == WHOLE[number] {
            let now = mem::replace(&mut list.now, Chain::EMPTY);
            let before = mem::replace(&mut list.spare, now);
            // SAFETY: only this thread had them until now, and they are of this size.
            unsafe { SHARED[number].give(before, size(number)) };
        }
    }

    /// A block that nobody has had yet. Null when the system has no memory.
    fn cut(&mut self, size: usize) -> *mut u8 {
        if self.left < size {
            let long = (self.piece * 2).clamp(FIRST_PIECE, LAST_PIECE);
            let piece = piece(long);
            if piece.is_null() {
                return piece;
            }
            (self.at, self.left, self.piece) = (piece, long, long);
        }
        let block = self.at;
        // SAFETY: so much is left of the piece, or it ends there.
        self.at = unsafe { block.add(size) };
        self.left -= size;
        block
    }
}

/// Where a thread keeps what it has for itself. The next one goes on with what is left there.
struct Place {
    is_taken: AtomicBool,
    /// The one that was made before this one.
    before: *mut Place,
    own: UnsafeCell<Own>,
}

const _: () = assert!(align_of::<Place>() <= STEP);

/// The last place that was made. Every place stays until the process ends.
static PLACES: AtomicPtr<Place> = AtomicPtr::new(null_mut());

impl Place {
    /// One that no other thread has. Null when all are taken and the system has no memory.
    fn enter() -> *mut Self {
        let mut place = PLACES.load(Ordering::Acquire);
        while !place.is_null() {
            // SAFETY: a place in this list stays there, and others only look at these two parts of it.
            let (is_taken, before) = unsafe { (&(*place).is_taken, (*place).before) };
            if !is_taken.load(Ordering::Relaxed) && !is_taken.swap(true, Ordering::Acquire) {
                return place;
            }
            place = before;
        }
        let place = piece(size_of::<Self>()).cast::<Self>();
        if place.is_null() {
            return place;
        }
        let mut before = PLACES.load(Ordering::Relaxed);
        // SAFETY: it has the room for it, and nobody else knows it yet.
        unsafe {
            place.write(Self {
                is_taken: AtomicBool::new(true),
                before,
                own: UnsafeCell::new(Own::EMPTY),
            });
        }
        while let Err(now) =
            PLACES.compare_exchange_weak(before, place, Ordering::Release, Ordering::Relaxed)
        {
            before = now;
            // SAFETY: still nobody else knows it.
            unsafe { (*place).before = before };
        }
        place
    }

    /// From here on its free blocks are for all, and what is left of its piece is for the next thread.
    ///
    /// # Safety
    ///
    /// This thread has entered the place, and does not use it any more.
    unsafe fn leave(place: *mut Self) {
        // SAFETY: until the last line nobody else has it.
        let own = unsafe { &mut *(*place).own.get() };
        let lists = mem::replace(&mut own.lists, Own::EMPTY.lists);
        for (number, list) in lists.into_iter().enumerate() {
            for chain in [list.now, list.spare] {
                // SAFETY: only this thread had them until now, and they are of this size.
                unsafe { SHARED[number].give(chain, size(number)) };
            }
        }
        // SAFETY: a place stays until the process ends.
        unsafe { (*place).is_taken.store(false, Ordering::Release) };
    }
}

thread_local! {
    /// The place of this thread, as long as it has one.
    static PLACE: Cell<*mut Place> = const { Cell::new(null_mut()) };
    /// Leaves it.
    static END: End = const { End };
}

struct End;

impl Drop for End {
    fn drop(&mut self) {
        let place = PLACE.replace(null_mut());
        if !place.is_null() {
            // SAFETY: this thread has entered it, and nobody finds it there any more.
            unsafe { Place::leave(place) };
        }
    }
}

/// Does this with what the thread has for itself. Nothing when the system has no memory for a place.
fn own<T>(work: impl FnOnce(&mut Own) -> T) -> Option<T> {
    let place = PLACE.get();
    if place.is_null() {
        return own_at_first(work);
    }
    // SAFETY: this thread has entered the place, and what is done with it never asks for memory here.
    Some(work(unsafe { &mut *(*place).own.get() }))
}

/// The same for a thread that has no place yet, or none any more: values of a thread can ask for memory when it ends.
#[cold]
fn own_at_first<T>(work: impl FnOnce(&mut Own) -> T) -> Option<T> {
    let place = Place::enter();
    if place.is_null() {
        return None;
    }
    // Before anything else, because that could ask for memory.
    PLACE.set(place);
    let stays = END.try_with(|_| ()).is_ok();
    // SAFETY: as in `own`.
    let done = work(unsafe { &mut *(*place).own.get() });
    if !stays {
        PLACE.set(null_mut());
        // SAFETY: this thread has entered it above, and nobody finds it there any more.
        unsafe { Place::leave(place) };
    }
    Some(done)
}

/// See [the crate](crate).
pub struct Allocator;

const fn is_small(layout: Layout) -> bool {
    layout.size() <= LARGEST && layout.align() <= STEP
}

// These are functions of their own, and never a part of other code: the program is 1.8 MB smaller that way, and not
// slower. Besides, the compiler knows at such a place how much somebody had asked for, and may think that nobody writes
// into the rest of the block.

/// See [`GlobalAlloc::alloc`].
#[inline(never)]
unsafe fn alloc(layout: Layout) -> *mut u8 {
    if !is_small(layout) {
        // SAFETY: as the caller says.
        return unsafe { Large.alloc(layout) };
    }
    own(|own| own.take(number(layout.size()))).unwrap_or(null_mut())
}

/// See [`GlobalAlloc::alloc_zeroed`].
#[inline(never)]
unsafe fn alloc_zeroed(layout: Layout) -> *mut u8 {
    if !is_small(layout) {
        // The system knows which of its pages are empty.
        // SAFETY: as the caller says.
        return unsafe { Large.alloc_zeroed(layout) };
    }
    // SAFETY: as the caller says.
    let block = unsafe { alloc(layout) };
    if !block.is_null() {
        // SAFETY: it has room for so much.
        unsafe { block.write_bytes(0, layout.size()) };
    }
    block
}

/// See [`GlobalAlloc::dealloc`].
#[inline(never)]
unsafe fn dealloc(block: *mut u8, layout: Layout) {
    if !is_small(layout) {
        // SAFETY: as the caller says. `alloc` had the same layout, so it is one of the system.
        return unsafe { Large.dealloc(block, layout) };
    }
    let (block, number) = (whole(block), number(layout.size()));
    // SAFETY: `alloc` had the same layout, so the block has this size.
    let given = own(|own| unsafe { own.give(block, number) });
    if given.is_none() {
        let first = block.cast::<Free>();
        // SAFETY: the same, and nobody else has it.
        unsafe {
            (*first).next = null_mut();
            SHARED[number].give(Chain { first, count: 1 }, size(number));
        }
    }
}

/// See [`GlobalAlloc::realloc`].
#[inline(never)]
unsafe fn realloc(block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
    // SAFETY: the caller says that there can be such a layout.
    let new = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
    match (is_small(layout), is_small(new)) {
        // SAFETY: as the caller says, and it is one of the system.
        (false, false) => return unsafe { Large.realloc(block, layout, size) },
        (true, true) if number(layout.size()) == number(size) => return whole(block),
        _ => {}
    }
    // SAFETY: both blocks have room for what is copied, and they are two different ones. The old one goes back with
    // the layout that it had.
    unsafe {
        let to = alloc(new);
        if !to.is_null() {
            ptr::copy_nonoverlapping(block, to, layout.size().min(size));
            dealloc(block, layout);
        }
        to
    }
}

// SAFETY: a small block comes out of a list, so nobody else has it, or from the part of a piece where none was cut yet.
// It begins at a multiple of 16, and the size with its number has room for what was asked. The same number comes out of
// the same layout, so the block goes back into the list of its size. All others are blocks of the system from the
// beginning to the end. Nothing here panics.
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as the caller says, here and below.
        unsafe { alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: see `alloc`.
        unsafe { alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: see `alloc`.
        unsafe { dealloc(block, layout) };
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: see `alloc`.
        unsafe { realloc(block, layout, size) }
    }
}

#[cfg(test)]
mod tests;
