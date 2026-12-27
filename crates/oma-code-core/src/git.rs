//! What Git knows about a worktree, read from its files. Git itself is not started.

use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use memchr::memmem;

use crate::attributes::ATTRIBUTES;
use crate::root::real;
use crate::system::{Mapped, State, map};

/// A worktree of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Repository {
    /// What belongs to this worktree alone, like the index.
    own: PathBuf,
    /// What all worktrees of the repository share.
    common: PathBuf,
}

/// What Git tracks in a worktree.
#[derive(Debug, Default)]
pub(crate) struct Tracked {
    /// The files in the order of their paths, which begin at the top of the worktree.
    pub(crate) files: Vec<String>,
    /// What texts some of them have, with the number of the file, in the same order.
    pub(crate) blobs: Vec<(u32, Blob)>,
}

/// A text that Git keeps, and the state that a file was in when it had this text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Blob {
    pub(crate) id: Id,
    pub(crate) state: State,
}

/// The name of an object, which is the SHA-1 of what is in it.
pub(crate) type Id = [u8; 20];

/// To unpack a larger file costs as much as to open it. On Windows that is only so for one that was opened before: the first
/// time a virus scanner reads it, which takes far longer than to unpack it, and most questions come soon after a checkout.
pub(crate) const LARGEST: u32 = if cfg!(windows) { 512 } else { 32 } * 1024;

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

    /// Rules for what happens to files at checkout that are not shared with others.
    pub(crate) fn attributes(&self) -> PathBuf {
        self.common.join("info/attributes")
    }

    /// The files with settings for this repository, and for this worktree alone.
    pub(crate) fn settings(&self) -> [PathBuf; 2] {
        [self.common.join("config"), self.own.join("config.worktree")]
    }

    /// The folder with the packs, in which Git keeps nearly all of its objects.
    pub(crate) fn packs(&self) -> PathBuf {
        self.common.join("objects/pack")
    }

    /// Can Git give out another object than the one that somebody asks for (`git replace`)?
    pub(crate) fn may_replace(&self) -> bool {
        let packed = map(&self.common.join("packed-refs"));
        let has = |packed: Mapped| memmem::find(&packed, b" refs/replace/").is_some();
        // The names can lie in tables, too, and those nobody here can read.
        let others = ["refs/replace", "reftable"].map(|path| self.common.join(path));
        packed.is_some_and(has) || others.iter().any(|other| other.exists())
    }

    /// The files that Git tracks, without those that a sparse checkout leaves out, links and submodules. Nothing when
    /// the index has a form that is not known here.
    ///
    /// For the small files whose path begins with `inside` also their texts, where the state of a file says for sure
    /// whether it still has this one.
    pub(crate) fn tracked(&self, inside: Option<&str>) -> Option<Tracked> {
        let mut index = match File::open(self.own.join("index")) {
            Ok(index) => index,
            // A new repository has none.
            Err(error) if error.kind() == ErrorKind::NotFound => return Some(Tracked::default()),
            Err(_) => return None,
        };
        let about = index.metadata().ok()?;
        let mut bytes = Vec::with_capacity(usize::try_from(about.len()).ok()? + 1);
        index.read_to_end(&mut bytes).ok()?;
        let config = std::fs::read_to_string(self.common.join("config")).unwrap_or_default();
        let hash = if config.contains("sha256") { 32 } else { 20 };
        let written = about.modified().ok();
        let written = written.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        let written = written.unwrap_or_default();
        let written = [written.as_secs() as u32, written.subsec_nanos()];
        let texts = inside
            .filter(|_| hash == 20)
            .map(|inside| (inside, written));
        let mut tracked = Tracked::default();
        if let Some(shared) = read_index(&bytes, hash, texts, &mut tracked)? {
            let bytes = std::fs::read(self.own.join(format!("sharedindex.{shared}"))).ok()?;
            read_index(&bytes, hash, None, &mut tracked)?;
        }
        if !tracked.files.is_sorted() {
            // Two parts are mixed here, and the numbers of the files are others now.
            tracked.blobs.clear();
            tracked.files.sort_unstable();
            tracked.files.dedup();
        }
        Some(tracked)
    }
}

/// Reads an index of version 2, 3 or 4 as `gitformat-index` describes it. Adds the files, and their texts when `texts` says
/// how the paths begin for which somebody wants them, and when the index was written. Gives the name of the shared part when
/// the index is split.
fn read_index(
    bytes: &[u8],
    hash: usize,
    texts: Option<(&str, [u32; 2])>,
    tracked: &mut Tracked,
) -> Option<Option<String>> {
    let long = |at: usize| Some(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let short = |at: usize| Some(u16::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let version = long(4)?;
    if !bytes.starts_with(b"DIRC") || !(2..=4).contains(&version) {
        return None;
    }
    let count = long(8)?;
    // Lists that grow leave their smaller ones behind. No entry takes less than this, whatever stands there.
    let most = (count as usize).min(bytes.len() / 48);
    tracked.files.reserve(most);
    if texts.is_some_and(|(inside, _)| inside.is_empty()) {
        tracked.blobs.reserve(most);
    }
    let mut at = 12;
    let mut path = Vec::new();
    for _ in 0..count {
        let begin = at;
        let is_file = long(begin + 24)? >> 12 == 0o10;
        at += 40 + hash + 2;
        let flags = short(at - 2)?;
        let mut left_out = false;
        if flags & 0x4000 != 0 {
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
        // Git reads this one also when it is not on the disk.
        left_out &= !path.ends_with(ATTRIBUTES.as_bytes());
        let (true, false, Ok(file)) = (is_file, left_out, str::from_utf8(&path)) else {
            continue;
        };
        // In a conflict it stands there up to three times.
        if tracked.files.last().is_some_and(|last| last == file) {
            continue;
        }
        if let Some((_, index)) = texts.filter(|(inside, _)| file.starts_with(inside)) {
            let state = State {
                changed: [long(begin)?, long(begin + 4)?],
                written: [long(begin + 8)?, long(begin + 12)?],
                number: long(begin + 20)?,
                size: long(begin + 36)?,
            };
            // Who writes to a file in the moment in which the index is written can leave no trace, and Git looks into
            // such a file as well.
            let is_sure = state.changed < index && state.written < index;
            if is_sure && state.size < LARGEST && flags & 0x3000 == 0 {
                let id = *bytes.get(begin + 40..)?.first_chunk()?;
                let number = u32::try_from(tracked.files.len()).ok()?;
                tracked.blobs.push((number, Blob { id, state }));
            }
        }
        tracked.files.push(file.to_owned());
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
pub(crate) fn varint(bytes: &[u8], mut at: usize) -> Option<(usize, usize)> {
    let mut byte = *bytes.get(at)?;
    let mut value = usize::from(byte & 0x7F);
    while byte & 0x80 != 0 {
        at += 1;
        byte = *bytes.get(at)?;
        value = value.checked_add(1)?.checked_mul(128)? + usize::from(byte & 0x7F);
    }
    Some((value, at + 1))
}

impl Repository {
    /// Hands each path that Git tracks here to `each`, and says whether it is a submodule. The files are those of
    /// [`tracked`](Self::tracked), but nobody makes a text for each of them: a question about one file needs few. Nothing when
    /// the index has a form that is not known here.
    ///
    /// They come in their order. In a conflict one comes several times, and behind an index that is split its shared part.
    pub(crate) fn each_path(&self, mut each: impl FnMut(&str, bool)) -> Option<()> {
        let index = match std::fs::read(self.own.join("index")) {
            Ok(index) => index,
            // A new repository has none.
            Err(error) if error.kind() == ErrorKind::NotFound => return Some(()),
            Err(_) => return None,
        };
        let config = std::fs::read_to_string(self.common.join("config")).unwrap_or_default();
        let hash = if config.contains("sha256") { 32 } else { 20 };
        if let Some(shared) = paths_in(&index, hash, &mut each)? {
            let index = std::fs::read(self.own.join(format!("sharedindex.{shared}"))).ok()?;
            paths_in(&index, hash, &mut each)?;
        }
        Some(())
    }
}

/// The paths in an index, see [`read_index`], and the name of its shared part when it is split.
fn paths_in(
    bytes: &[u8],
    hash: usize,
    each: &mut impl FnMut(&str, bool),
) -> Option<Option<String>> {
    let long = |at: usize| Some(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let short = |at: usize| Some(u16::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let version = long(4)?;
    if !bytes.starts_with(b"DIRC") || !(2..=4).contains(&version) {
        return None;
    }
    let mut at = 12;
    let mut whole = Vec::new();
    for _ in 0..long(8)? {
        let begin = at;
        at += 40 + hash + 2;
        let has_more = short(at - 2)? & 0x4000 != 0;
        let is_left_out = has_more && short(at)? & 0x4000 != 0;
        at += 2 * usize::from(has_more);
        if version == 4 {
            let (less, next) = varint(bytes, at)?;
            whole.truncate(whole.len().checked_sub(less)?);
            at = next;
        }
        let rest = bytes.get(at..)?;
        let mut path = &rest[..memchr::memchr(0, rest)?];
        at += path.len() + 1;
        if version == 4 {
            whole.extend_from_slice(path);
            path = &whole;
        } else {
            at = begin + (at - begin).next_multiple_of(8);
        }
        let is_there = !is_left_out || path.ends_with(ATTRIBUTES.as_bytes());
        // Links count as little as the folders of a sparse index.
        let kind = long(begin + 24)? >> 12;
        if let (0o10 | 0o16, true, Ok(path)) = (kind, is_there, str::from_utf8(path)) {
            each(path, kind == 0o16);
        }
    }
    while at + 8 + hash <= bytes.len() {
        if bytes[at..].starts_with(b"link") {
            let shared = bytes.get(at + 8..at + 8 + hash)?.iter();
            return Some(Some(shared.map(|byte| format!("{byte:02x}")).collect()));
        }
        at += 8 + long(at + 4)? as usize;
    }
    Some(None)
}
