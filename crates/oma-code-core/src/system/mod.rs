//! What each system does in its own way: programs that end with us, how much memory they use, and a folder
//! for one user.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
pub(crate) use macos::{counts_entries, there};
#[cfg(unix)]
pub use unix::own_folder;
#[cfg(unix)]
pub(crate) use unix::{Group, nobody_reads, own_memory, spawn, total_memory};
#[cfg(windows)]
pub use windows::own_folder;
#[cfg(windows)]
pub(crate) use windows::{Group, nobody_reads, own_memory, spawn, total_memory};

/// What a name in a folder stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    File,
    Folder,
    /// A link, for example.
    Other,
}

/// Elsewhere nobody knows how many entries a folder has without reading all of them.
#[cfg(not(target_os = "macos"))]
pub(crate) fn counts_entries(_: &std::path::Path) -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn there(_: &std::path::Path) -> Option<(Kind, u32)> {
    None
}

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
