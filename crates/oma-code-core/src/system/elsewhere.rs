//! Linux and Windows. To open a file costs little on Linux, and on Windows nobody has written this yet.

use std::path::Path;

use super::There;

/// Nothing here is asked for on another disk.
pub(crate) fn apfs(_: &Path) -> Option<u32> {
    None
}

pub(crate) fn there(_: &Path) -> Option<There> {
    None
}

pub(crate) fn inside(_: &Path) -> Option<Vec<(String, There)>> {
    None
}

pub(crate) type Mapped = Vec<u8>;

pub(crate) fn map(_: &Path) -> Option<Mapped> {
    None
}

pub(crate) fn unpack(_: &[u8], _: &mut [u8]) -> bool {
    false
}
