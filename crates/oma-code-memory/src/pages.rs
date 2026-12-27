//! Large blocks on a Mac.
//!
//! The allocator of macOS keeps large blocks that come back, and they count as memory of this process as long as it
//! lives. It hardly has a use for them: a list that grows gets longer where it is, and asks for no other block. The
//! ones of Linux (musl) and Windows give such blocks back at once. So here each of them has pages of its own.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::{self, null_mut};

use crate::LARGEST;

/// How long a block is, or a multiple of that. No Mac has longer pages.
const PAGE: usize = 16 * 1024;

/// Where a block begins, or at a multiple of that: Macs with a processor of Intel have such pages. A block that has to
/// begin elsewhere comes from the allocator of the system.
const ALIGN: usize = 4096;

/// See [the module](self).
pub struct Pages;

const fn has_own(layout: Layout) -> bool {
    layout.size() > LARGEST && layout.align() <= ALIGN
}

const fn whole(size: usize) -> usize {
    size.next_multiple_of(PAGE)
}

/// Empty pages, at this address when nobody uses it. Null when the system has none.
fn map(at: *mut u8, size: usize) -> *mut u8 {
    let (allowed, kind) = (
        libc::PROT_READ | libc::PROT_WRITE,
        libc::MAP_PRIVATE | libc::MAP_ANON,
    );
    // SAFETY: the address is only a wish, so these are pages that nobody has.
    let found = unsafe { libc::mmap(at.cast(), size, allowed, kind, -1, 0) };
    if found == libc::MAP_FAILED {
        return null_mut();
    }
    found.cast()
}

/// # Safety
///
/// They came from [`map`], and nobody uses them any more.
unsafe fn unmap(pages: *mut u8, size: usize) {
    // SAFETY: as the caller says.
    unsafe { libc::munmap(pages.cast(), size) };
}

/// Makes a block longer or shorter where it is. It does not get longer when others have what lies behind it.
///
/// # Safety
///
/// The block came from [`map`] with the first size, and both are whole pages.
unsafe fn fit(block: *mut u8, before: usize, after: usize) -> bool {
    if after <= before {
        if after < before {
            // SAFETY: the caller has given these back.
            unsafe { unmap(block.add(after), before - after) };
        }
        return true;
    }
    let (end, more) = (block.wrapping_add(before), after - before);
    let found = map(end, more);
    if found != end && !found.is_null() {
        // SAFETY: nobody else knows them.
        unsafe { unmap(found, more) };
    }
    found == end
}

// SAFETY: these are pages that nobody else has, or a block of the system. Which of the two it is only depends on the
// layout, so each goes back to where it came from. Nothing here panics.
unsafe impl GlobalAlloc for Pages {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match has_own(layout) {
            true => map(null_mut(), whole(layout.size())),
            // SAFETY: as the caller says, here and below.
            false => unsafe { System.alloc(layout) },
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        match has_own(layout) {
            true => map(null_mut(), whole(layout.size())),
            // SAFETY: see `alloc`.
            false => unsafe { System.alloc_zeroed(layout) },
        }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        match has_own(layout) {
            // SAFETY: `alloc` had the same layout, so these pages came from there.
            true => unsafe { unmap(block, whole(layout.size())) },
            // SAFETY: see `alloc`.
            false => unsafe { System.dealloc(block, layout) },
        }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller says that there can be such a layout.
        let new = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        match (has_own(layout), has_own(new)) {
            // SAFETY: see `alloc`.
            (false, false) => return unsafe { System.realloc(block, layout, size) },
            // SAFETY: they came from `map`, and the caller gives back what lies behind the new size.
            (true, true) if unsafe { fit(block, whole(layout.size()), whole(size)) } => {
                return block;
            }
            _ => {}
        }
        // SAFETY: both blocks have room for what is copied, and they are two different ones. The old one goes back with
        // the layout that it had.
        unsafe {
            let to = self.alloc(new);
            if !to.is_null() {
                ptr::copy_nonoverlapping(block, to, layout.size().min(size));
                self.dealloc(block, layout);
            }
            to
        }
    }
}
