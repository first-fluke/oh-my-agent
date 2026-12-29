//! What Git knows about a worktree, read from its files. Git itself is not started.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::ops::Index;
use std::path::{Path, PathBuf};
use std::sync::Arc;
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

/// Many paths. One text for all of them takes less time and memory than a text for each.
#[derive(Debug, Default, Clone)]
pub(crate) struct Paths {
    text: String,
    /// Where each of them ends.
    ends: Vec<usize>,
}

impl Paths {
    pub(crate) fn with_capacity(count: usize, size: usize) -> Self {
        Self {
            text: String::with_capacity(size),
            ends: Vec::with_capacity(count),
        }
    }

    pub(crate) fn push(&mut self, path: &str) {
        self.text.push_str(path);
        self.ends.push(self.text.len());
    }

    pub(crate) fn append(&mut self, others: &Self) {
        let before = self.text.len();
        self.text.push_str(&others.text);
        self.ends.extend(others.ends.iter().map(|end| before + end));
    }

    pub(crate) fn len(&self) -> usize {
        self.ends.len()
    }

    /// How many bytes all of them have.
    pub(crate) fn size(&self) -> usize {
        self.text.len()
    }

    pub(crate) fn get(&self, number: usize) -> Option<&str> {
        let end = *self.ends.get(number)?;
        let begin = number.checked_sub(1).map_or(0, |before| self.ends[before]);
        Some(&self.text[begin..end])
    }

    pub(crate) fn iter(&self) -> impl DoubleEndedIterator<Item = &str> + ExactSizeIterator {
        (0..self.len()).map(|number| &self[number])
    }

    /// The number of the first one for which this is not true. They have the order of their paths.
    pub(crate) fn find(&self, is_before: impl Fn(&str) -> bool) -> usize {
        let (mut from, mut to) = (0, self.len());
        while from < to {
            let middle = usize::midpoint(from, to);
            if is_before(&self[middle]) {
                from = middle + 1;
            } else {
                to = middle;
            }
        }
        from
    }
}

impl Index<usize> for Paths {
    type Output = str;

    fn index(&self, number: usize) -> &str {
        self.get(number).expect("there are as many")
    }
}

impl<'p> FromIterator<&'p str> for Paths {
    fn from_iter<T: IntoIterator<Item = &'p str>>(paths: T) -> Self {
        let mut all = Self::default();
        paths.into_iter().for_each(|path| all.push(path));
        all
    }
}

/// What Git tracks in a worktree.
#[derive(Debug, Default)]
pub(crate) struct Tracked {
    /// The files in the order of their paths, which begin at the top of the worktree.
    pub(crate) files: Arc<Paths>,
    /// What texts some of them have, with the number of the file, in the same order.
    pub(crate) blobs: Vec<(u32, Blob)>,
    /// The folders with [`ATTRIBUTES`], with a slash behind.
    pub(crate) attributes: Vec<String>,
    /// The paths of the submodules.
    pub(crate) submodules: Vec<String>,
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

    /// The repository in whose worktree a folder lies, the top of that, and what leads from there to the folder: nothing, or like
    /// `packages/app/`.
    pub(crate) fn around(folder: &Path) -> Option<(Self, &Path, String)> {
        let mut above = folder.ancestors();
        let (repository, top) = above.find_map(|top| Some((Self::at(top)?, top)))?;
        let inside = folder.strip_prefix(top).ok()?.iter();
        let inside = inside.flat_map(|name| [name.to_string_lossy(), "/".into()]);
        Some((repository, top, inside.collect()))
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

    /// How many bytes the index has.
    pub(crate) fn index_size(&self) -> u64 {
        let index = self.own.join("index").metadata();
        index.map_or(0, |index| index.len())
    }

    /// The files that Git tracks, without links and those that a sparse checkout leaves out, and the submodules. Nothing
    /// when the index has a form that is not known here.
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
        let (shared, mut is_sorted) = read_index(&bytes, hash, texts, &mut tracked)?;
        if let Some(shared) = shared {
            let bytes = std::fs::read(self.own.join(format!("sharedindex.{shared}"))).ok()?;
            is_sorted &= read_index(&bytes, hash, None, &mut tracked)?.1;
        }
        if !is_sorted {
            // Two parts are mixed here, and the numbers of the files are others now.
            tracked.blobs.clear();
            let all: BTreeSet<_> = tracked.files.iter().collect();
            tracked.files = Arc::new(all.into_iter().collect());
        }
        tracked.submodules.sort_unstable();
        tracked.submodules.dedup();
        Some(tracked)
    }
}

/// Reads an index of version 2, 3 or 4 as `gitformat-index` describes it. Adds the files, and their texts when `texts` says
/// how the paths begin for which somebody wants them, and when the index was written. Gives the name of the shared part when
/// the index is split, and whether all files that are there by now have the order of their paths.
fn read_index(
    bytes: &[u8],
    hash: usize,
    texts: Option<(&str, [u32; 2])>,
    tracked: &mut Tracked,
) -> Option<(Option<String>, bool)> {
    let long = |at: usize| Some(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let short = |at: usize| Some(u16::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
    let version = long(4)?;
    if !bytes.starts_with(b"DIRC") || !(2..=4).contains(&version) {
        return None;
    }
    let count = long(8)?;
    let Tracked {
        files,
        blobs,
        attributes,
        submodules,
    } = tracked;
    let files = Arc::make_mut(files);
    // Lists that grow leave their smaller ones behind. No entry takes less than this, whatever stands there.
    let most = (count as usize).min(bytes.len() / 48);
    files.ends.reserve(most);
    files.text.reserve(bytes.len().saturating_sub(62 * most));
    if texts.is_some_and(|(inside, _)| inside.is_empty()) {
        blobs.reserve(most);
    }
    let mut is_sorted = true;
    let mut at = 12;
    let mut path = Vec::new();
    for _ in 0..count {
        let begin = at;
        let kind = long(begin + 24)? >> 12;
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
        let folder = path.strip_suffix(ATTRIBUTES.as_bytes());
        let folder = folder.filter(|folder| folder.last().is_none_or(|end| *end == b'/'));
        // Git reads this one also when it is not on the disk.
        left_out &= folder.is_none();
        let (0o10 | 0o16, false, Ok(file)) = (kind, left_out, str::from_utf8(&path)) else {
            continue;
        };
        if kind == 0o16 {
            submodules.push(file.to_owned());
            continue;
        }
        // It only says something else about one of the shared part, which has the path.
        if file.is_empty() {
            continue;
        }
        let last = files.len().checked_sub(1);
        match last.map(|last| files[last].cmp(file)) {
            None | Some(Ordering::Less) => {}
            // In a conflict it stands there up to three times.
            Some(Ordering::Equal) => continue,
            Some(Ordering::Greater) => is_sorted = false,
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
                let number = u32::try_from(files.len()).ok()?;
                blobs.push((number, Blob { id, state }));
            }
        }
        files.push(file);
        let folder = folder.and_then(|_| file.strip_suffix(ATTRIBUTES));
        attributes.extend(folder.map(str::to_owned));
    }
    // Extensions follow, each with a name and a length, and at the end a hash of everything.
    while at + 8 + hash <= bytes.len() {
        if bytes[at..].starts_with(b"link") {
            let shared = bytes.get(at + 8..at + 8 + hash)?.iter();
            let shared = shared.map(|byte| format!("{byte:02x}")).collect();
            return Some((Some(shared), is_sorted));
        }
        at += 8 + long(at + 4)? as usize;
    }
    Some((None, is_sorted))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Project, git};

    /// The files that Git tracks and a sparse checkout does not leave out, and the submodules.
    fn known_to_git(project: &Project) -> (Vec<String>, Vec<String>) {
        let (mut files, mut submodules) = (Vec::new(), Vec::new());
        for entry in git(project, "", "ls-files -z -s -t").split_terminator('\0') {
            let (about, path) = entry.split_once('\t').unwrap();
            if about.contains(" 160000 ") {
                submodules.push(path.to_owned());
            } else if !about.starts_with("S ") {
                files.push(path.to_owned());
            }
        }
        // In a conflict one comes several times.
        files.dedup();
        (files, submodules)
    }

    #[test]
    fn every_form_of_an_index() {
        for format in ["sha1", "sha256"] {
            let project = Project::new(&[
                ("a.ts", "1"),
                ("b/c.ts", ""),
                ("b/größe/d.ts", ""),
                ("b/größe/e.ts", ""),
                ("new.ts", ""),
                ("sub/f.ts", ""),
                ("vendor/deep/sub/g.ts", ""),
            ]);
            let commit = "commit -q -a -m a --no-verify --no-gpg-sign";
            for folder in ["sub", "vendor/deep/sub", ""] {
                git(
                    &project,
                    folder,
                    &format!("init -q --object-format={format}"),
                );
                git(
                    &project,
                    folder,
                    if folder.is_empty() {
                        "add a.ts b sub vendor"
                    } else {
                        "add ."
                    },
                );
                git(&project, folder, commit);
            }
            let check = |form: &str, count| {
                let tracked = Repository::at(project.root().path()).unwrap();
                let tracked = tracked.tracked(None).unwrap();
                let (files, submodules) = known_to_git(&project);
                assert_eq!(tracked.files.iter().collect::<Vec<_>>(), files, "{form}");
                assert_eq!(files.len(), count, "{form}");
                assert_eq!(tracked.submodules, submodules, "{form}");
                assert_eq!(submodules, ["sub", "vendor/deep/sub"], "{form}");
            };
            check("version 2", 4);
            git(&project, "", "add -N new.ts");
            check("version 3", 5);
            git(&project, "", "update-index --index-version 4");
            check("version 4", 5);
            git(&project, "", "update-index --skip-worktree b/c.ts");
            check("one that a sparse checkout leaves out", 4);
            git(&project, "", "update-index --split-index");
            project.write("b/new.ts", "");
            git(&project, "", "add b/new.ts");
            check("in two parts", 5);

            // All three sides of a conflict stand there.
            git(&project, "", "update-index --no-split-index");
            git(&project, "", "update-index --no-skip-worktree b/c.ts");
            for (branch, text) in [("other", "2"), ("main", "3")] {
                git(&project, "", &format!("checkout -q -B {branch} main"));
                project.write("a.ts", text);
                git(&project, "", commit);
                git(&project, "", &format!("tag {branch}-tip"));
                git(&project, "", "reset -q --hard HEAD~1");
            }
            git(&project, "", "reset -q --hard main-tip");
            git(&project, "", "read-tree -m main-tip~1 main-tip other-tip");
            let conflict = git(&project, "", "ls-files --unmerged");
            assert_eq!(conflict.lines().count(), 3);
            check("a conflict", 6);
        }
    }
}
