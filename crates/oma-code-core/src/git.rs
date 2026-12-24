//! What Git knows about a worktree, read from its files. Git itself is not started.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::root::real;

/// A worktree of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Repository {
    /// What belongs to this worktree alone, like the index.
    own: PathBuf,
    /// What all worktrees of the repository share.
    common: PathBuf,
}

impl Repository {
    /// The repository whose worktree begins in this folder.
    pub(crate) fn at(folder: &Path) -> Option<Self> {
        let git = folder.join(".git");
        let own = if git.is_dir() {
            git
        } else {
            // A file in other worktrees and in submodules: `gitdir: <repository>/.git/worktrees/<name>`.
            let link = std::fs::read_to_string(&git).ok()?;
            folder.join(link.trim_end().strip_prefix("gitdir: ")?)
        };
        let common = match std::fs::read_to_string(own.join("commondir")) {
            Ok(common) => own.join(common.trim_end()),
            Err(_) => own.clone(),
        };
        let (own, common) = (real(&own).ok()?, real(&common).ok()?);
        Some(Self { own, common })
    }

    /// Is this another worktree of the same repository?
    pub(crate) fn is_other_worktree_of(&self, other: &Self) -> bool {
        self.common == other.common && self.own != other.own
    }

    /// The file with rules for ignored files that are not shared with others.
    pub(crate) fn exclude(&self) -> PathBuf {
        self.common.join("info/exclude")
    }

    /// The files that Git tracks, relative to the top of the worktree. Without those that a sparse
    /// checkout leaves out, links and submodules. Nothing when the index has a form that is not known here.
    pub(crate) fn tracked(&self) -> Option<Vec<String>> {
        let bytes = match std::fs::read(self.own.join("index")) {
            Ok(bytes) => bytes,
            // A new repository has none.
            Err(error) if error.kind() == ErrorKind::NotFound => return Some(Vec::new()),
            Err(_) => return None,
        };
        let config = std::fs::read_to_string(self.common.join("config")).unwrap_or_default();
        let hash = if config.contains("sha256") { 32 } else { 20 };
        let mut files = Vec::new();
        if let Some(shared) = read_index(&bytes, hash, &mut files)? {
            let bytes = std::fs::read(self.own.join(format!("sharedindex.{shared}"))).ok()?;
            read_index(&bytes, hash, &mut files)?;
        }
        Some(files)
    }
}

/// Reads an index of version 2, 3 or 4 as `gitformat-index` describes it. Adds the files, and gives the
/// name of the shared part when the index is split.
fn read_index(bytes: &[u8], hash: usize, files: &mut Vec<String>) -> Option<Option<String>> {
    let long = |at: usize| Some(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let short = |at: usize| Some(u16::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let version = long(4)?;
    if !bytes.starts_with(b"DIRC") || !(2..=4).contains(&version) {
        return None;
    }
    let mut at = 12;
    let mut path = Vec::new();
    for _ in 0..long(8)? {
        let begin = at;
        let is_file = long(begin + 24)? >> 12 == 0o10;
        at += 40 + hash + 2;
        let mut left_out = false;
        if short(at - 2)? & 0x4000 != 0 {
            left_out = short(at)? & 0x4000 != 0;
            at += 2;
        }
        if version == 4 {
            // Only what differs from the path before, behind the number of bytes to take away.
            let (less, next) = varint(bytes, at)?;
            path.truncate(path.len().checked_sub(less)?);
            at = next;
        } else {
            path.clear();
        }
        let rest = bytes.get(at..)?;
        let length = memchr::memchr(0, rest)?;
        path.extend_from_slice(&rest[..length]);
        at += length + 1;
        if version < 4 {
            at = begin + (at - begin).next_multiple_of(8);
        }
        if let (true, false, Ok(file)) = (is_file, left_out, str::from_utf8(&path)) {
            files.push(file.to_owned());
        }
    }
    // Extensions follow, each with a name and a length, and at the end a hash of everything.
    while at + 8 + hash <= bytes.len() {
        if bytes[at..].starts_with(b"link") {
            let shared = bytes.get(at + 8..at + 8 + hash)?;
            return Some(Some(
                shared.iter().map(|byte| format!("{byte:02x}")).collect(),
            ));
        }
        at += 8 + long(at + 4)? as usize;
    }
    Some(None)
}

/// A number in the form of Git's packs, and where it ends.
fn varint(bytes: &[u8], mut at: usize) -> Option<(usize, usize)> {
    let mut byte = *bytes.get(at)?;
    let mut value = usize::from(byte & 0x7F);
    while byte & 0x80 != 0 {
        at += 1;
        byte = *bytes.get(at)?;
        value = value.checked_add(1)?.checked_mul(128)? + usize::from(byte & 0x7F);
    }
    Some((value, at + 1))
}
