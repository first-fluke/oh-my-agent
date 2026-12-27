//! In a program of its own, because what others have at the same time would count as well.
#![cfg(target_os = "macos")]

use std::mem;
use std::process;

use oma_code_memory::Allocator;

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

/// What Activity Monitor shows for this process, in MB.
fn memory_mb() -> u64 {
    // SAFETY: this is plain data, for which zeros are a value.
    let mut usage: libc::rusage_info_v0 = unsafe { mem::zeroed() };
    let id = process::id().cast_signed();
    // SAFETY: the buffer has the form that belongs to this version.
    let failed =
        unsafe { libc::proc_pid_rusage(id, libc::RUSAGE_INFO_V0, (&raw mut usage).cast()) };
    assert_eq!(failed, 0);
    usage.ri_phys_footprint >> 20
}

#[test]
fn large_blocks_go_back_at_once() {
    let before = memory_mb();
    for _ in 0..4 {
        // Not with room for all of it at the beginning: it gets longer, as lists do.
        let mut list = Vec::new();
        (0..4_000_000_u64).for_each(|number| list.push(number));
        let more = memory_mb() - before;
        assert!((30..40).contains(&more), "{more} MB for {}", list.len());
        // What is left lies in a smaller one.
        list.truncate(100_000);
        list.shrink_to_fit();
        assert!(memory_mb() - before < 5, "{} MB", memory_mb() - before);
    }
    assert!(memory_mb() - before < 5, "{} MB", memory_mb() - before);
}
