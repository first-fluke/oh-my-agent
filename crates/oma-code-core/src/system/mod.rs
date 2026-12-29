//! What each system does in its own way: programs that end with us, how much memory they use, a folder for one
//! user, and files that need not be opened.

#[cfg(not(target_os = "macos"))]
use std::{io, path::Path};

#[cfg(not(any(target_os = "macos", windows)))]
mod elsewhere;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod ntfs;
#[cfg(any(target_os = "macos", windows))]
mod packed;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(not(any(target_os = "macos", windows)))]
pub(crate) use elsewhere::{Mapped, exact_disk, inside, map, there, unpack};
#[cfg(target_os = "macos")]
pub use macos::clone_file;
#[cfg(target_os = "macos")]
pub(crate) use macos::{Mapped, exact_disk, inside, map, there};
#[cfg(windows)]
pub(crate) use ntfs::{Mapped, exact_disk, inside, leave, map, there};
#[cfg(any(target_os = "macos", windows))]
pub(crate) use packed::unpack;
#[cfg(unix)]
pub use unix::own_folder;
#[cfg(unix)]
pub(crate) use unix::{Group, nobody_reads, own_memory, read_at, reopen, spawn, total_memory};
#[cfg(windows)]
pub use windows::own_folder;
#[cfg(windows)]
pub(crate) use windows::{Group, nobody_reads, own_memory, read_at, reopen, spawn, total_memory};

/// Only a disk of a Mac can do this for certain without a copy of the whole content.
///
/// # Errors
/// Always.
#[cfg(not(target_os = "macos"))]
pub fn clone_file(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

/// Only Windows needs long for this at the end of a process.
#[cfg(not(windows))]
pub(crate) fn leave(_: &Mapped) {}

/// Does the system say how many entries a folder has, see [`There::entries`]?
pub(crate) const COUNTS_ENTRIES: bool = cfg!(target_os = "macos");

/// What a name in a folder stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    File,
    Folder,
    /// A link, for example.
    Other,
}

/// What is not the same any more when somebody has written to a file or has put another one in its place. Git's index has
/// all of this too, with 32 bits for each number. On Windows Git writes down when a file was made where others write down
/// when it was changed, and there it has no number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct State {
    /// When somebody has done anything with it, in seconds and nanoseconds. No program sets this back.
    pub(crate) changed: [u32; 2],
    /// When somebody has written to it.
    pub(crate) written: [u32; 2],
    /// The number that it has on the disk.
    pub(crate) number: u32,
    pub(crate) size: u32,
}

/// What the system says about something without opening it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct There {
    pub(crate) kind: Kind,
    /// How many entries a folder has.
    pub(crate) entries: u32,
    /// The number of the disk on which it lies, see [`exact_disk`].
    pub(crate) disk: u32,
    /// The state of a file. Nothing when it does not show for sure whether somebody has changed the file.
    pub(crate) state: Option<State>,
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
