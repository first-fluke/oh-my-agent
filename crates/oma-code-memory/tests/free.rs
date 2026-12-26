//! In a program of its own, because what others give back at the same time would count as well. For Miri see the other
//! tests.
#![cfg(not(miri))]

use std::thread;

use oma_code_memory::{Allocator, free_mb};

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

#[test]
fn memory_that_nobody_uses() {
    let blocks = || Vec::from_iter((0..10_000).map(|number| vec![1_u8; 1 + number * 7 % 32_768]));
    // Another thread gives everything back, because one that goes on keeps some.
    let drop = |blocks: Vec<Vec<u8>>| thread::spawn(|| drop(blocks)).join().unwrap();
    let small = blocks();
    let bytes: usize = small.iter().map(Vec::len).sum();
    let mb = u32::try_from(bytes >> 20).unwrap();
    assert!(mb > 100);
    assert_eq!(free_mb(), 0);
    drop(small);
    // A block is up to an eighth larger than what somebody asks for.
    let all = mb..=mb + mb / 8 + 1;
    assert!(all.contains(&free_mb()), "{} of {mb}", free_mb());
    let mut again = blocks();
    assert!(free_mb() <= 1, "{}", free_mb());
    // A block that grows leaves the small one, and large ones go back to the system.
    again.iter_mut().for_each(|block| block.resize(40_000, 1));
    drop(again);
    assert!(all.contains(&free_mb()), "{} of {mb}", free_mb());
}
