//! The same memory for C code. That does not say how large a block is when it gives it back, so the size stands in
//! front of each block.

use std::alloc::{GlobalAlloc as _, Layout, handle_alloc_error};
use std::ffi::c_void;

use crate::{Allocator, STEP};

/// For so many bytes, and the size in front of them.
fn layout(size: usize) -> Layout {
    let layout = size
        .checked_add(STEP)
        .and_then(|size| Layout::from_size_align(size, STEP).ok());
    layout.expect("no block can be so large")
}

/// Writes the size into a new block, and gives what lies behind it.
///
/// # Safety
///
/// The block is null or has the [layout] for this size.
unsafe fn sized(block: *mut u8, size: usize) -> *mut c_void {
    if block.is_null() {
        handle_alloc_error(layout(size));
    }
    // SAFETY: there is room for the size, and for that many bytes behind it.
    unsafe {
        block.cast::<usize>().write(size);
        block.add(STEP).cast()
    }
}

/// The whole block, and its layout.
///
/// # Safety
///
/// It came from here and nobody has given it back.
unsafe fn whole(block: *mut c_void) -> (*mut u8, Layout) {
    // SAFETY: then its size stands in front of it.
    unsafe {
        let block = block.cast::<u8>().sub(STEP);
        (block, layout(block.cast::<usize>().read()))
    }
}

/// Never null: without memory the program ends.
pub extern "C" fn malloc(size: usize) -> *mut c_void {
    // SAFETY: with the size in front it is not empty.
    unsafe { sized(Allocator.alloc(layout(size)), size) }
}

/// Never null, like [`malloc`].
pub extern "C" fn calloc(count: usize, size: usize) -> *mut c_void {
    let size = count.saturating_mul(size);
    // SAFETY: as in `malloc`.
    unsafe { sized(Allocator.alloc_zeroed(layout(size)), size) }
}

/// Never null, like [`malloc`].
///
/// # Safety
///
/// The block is null, or it came from here and nobody has given it back.
pub unsafe extern "C" fn realloc(block: *mut c_void, size: usize) -> *mut c_void {
    if block.is_null() {
        return malloc(size);
    }
    // SAFETY: as the caller says, and there is a layout for the new size as well.
    unsafe {
        let (block, before) = whole(block);
        sized(Allocator.realloc(block, before, layout(size).size()), size)
    }
}

/// # Safety
///
/// As for [`realloc`]. Nobody uses the block after this.
pub unsafe extern "C" fn free(block: *mut c_void) {
    if !block.is_null() {
        // SAFETY: as the caller says.
        unsafe {
            let (block, layout) = whole(block);
            Allocator.dealloc(block, layout);
        }
    }
}
