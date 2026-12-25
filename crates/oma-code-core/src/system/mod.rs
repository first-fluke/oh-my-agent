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
