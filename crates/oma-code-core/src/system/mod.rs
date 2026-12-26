//! What each system does in its own way: programs that end with us, how much memory they use, and a folder
//! for one user.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::own_folder;
#[cfg(unix)]
pub(crate) use unix::{Group, nobody_reads, own_memory, spawn, total_memory};
#[cfg(windows)]
pub use windows::own_folder;
#[cfg(windows)]
pub(crate) use windows::{Group, nobody_reads, own_memory, spawn, total_memory};

/// How much memory this process uses, in MB. Above its limit [`guard`](crate::Context::guard) ends the question, and
/// work that can do with less looks here in time.
#[must_use]
pub fn own_memory_mb() -> u32 {
    u32::try_from(own_memory() / 1024 / 1024).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use super::*;

    #[test]
    fn memory_that_is_in_use() {
        let much = black_box(vec![1_u8; 200 * 1024 * 1024]);
        let used = own_memory_mb();
        assert!(
            (200..10_000).contains(&used),
            "{used} MB for {}",
            much.len()
        );
    }
}
