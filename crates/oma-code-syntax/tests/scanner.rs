//! In a program of its own, because all parsers of a process have the same allocator.

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use oma_code_memory::c;
use tree_sitter::{Allocator, Parser, set_allocator};

/// So many small blocks somebody has asked for. The parser itself has larger ones.
static SMALL: AtomicUsize = AtomicUsize::new(0);

fn count(size: usize) {
    if size <= 16 {
        SMALL.fetch_add(1, Ordering::Relaxed);
    }
}

extern "C" fn malloc(size: usize) -> *mut c_void {
    count(size);
    c::malloc(size)
}

/// # Safety
///
/// As for the one that it calls.
unsafe extern "C" fn realloc(block: *mut c_void, size: usize) -> *mut c_void {
    count(size);
    // SAFETY: as the caller says.
    unsafe { c::realloc(block, size) }
}

/// The scanner of Python makes a list anew before every word. It has its memory from the parser only when the grammar is
/// built with a certain setting.
#[test]
fn a_list_for_every_word() {
    let own = Allocator {
        malloc,
        calloc: c::calloc,
        realloc,
        free: c::free,
    };
    // SAFETY: they belong together and never give null, and nobody else parses in this program.
    unsafe { set_allocator(Some(own)) };
    let mut parser = Parser::new();
    let python = tree_sitter_python::LANGUAGE.into();
    parser.set_language(&python).unwrap();
    let tree = parser.parse("size = 1\n".repeat(1000), None).unwrap();
    assert_eq!(tree.root_node().child_count(), 1000);
    let small = SMALL.load(Ordering::Relaxed);
    assert!(
        small > 1000,
        "{small}: `.cargo/config.toml` has the setting"
    );
}
