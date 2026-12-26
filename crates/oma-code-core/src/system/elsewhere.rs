//! Linux and Windows. To open a file costs little on Linux, and on Windows nobody has written this yet.

use std::path::Path;

use super::{Kind, State};

/// Nothing here is asked for on another disk.
pub(crate) fn is_apfs(_: &Path) -> bool {
    false
}

pub(crate) fn there(_: &Path) -> Option<(Kind, u32)> {
    None
}

pub(crate) fn disk(_: &Path) -> Option<u64> {
    None
}

pub(crate) fn state(_: &Path, _: u64) -> Option<State> {
    None
}

pub(crate) type Mapped = Vec<u8>;

pub(crate) fn map(_: &Path) -> Option<Mapped> {
    None
}

pub(crate) fn unpack(_: &[u8], _: &mut [u8]) -> bool {
    false
}
