//! What Git knows about a worktree, read from its files. Git itself is not started.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{ErrorKind, Read, Seek};
use std::ops::Index;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use memchr::memmem;

use crate::attributes::ATTRIBUTES;
use crate::root::real;
use crate::system::{Mapped, State, map, read_at, reopen};
use crate::threads::parallel_while_with;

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
        self.find_between(0, self.len(), is_before)
    }

    /// The same for whoever knows that it does not stand before `from`, and as a rule not far behind it.
    pub(crate) fn find_from(&self, mut from: usize, is_before: impl Fn(&str) -> bool) -> usize {
        let mut step = 1;
        while self.get(from + step - 1).is_some_and(&is_before) {
            from += step;
            step *= 2;
        }
        self.find_between(from, self.len().min(from + step - 1), is_before)
    }

    fn find_between(
        &self,
        mut from: usize,
        mut to: usize,
        is_before: impl Fn(&str) -> bool,
    ) -> usize {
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
        let config = std::fs::read_to_string(self.common.join("config")).unwrap_or_default();
        let hash = if config.contains("sha256") { 32 } else { 20 };
        let written = about.modified().ok();
        let written = written.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        let written = written.unwrap_or_default();
        let written = [written.as_secs() as u32, written.subsec_nanos()];
        let texts = inside
            .filter(|_| hash == 20)
            .map(|inside| (inside, written));
        let size = usize::try_from(about.len()).ok()?;
        // Git can put another index in the place of this one at any time.
        let open = || {
            let index = reopen(&index).ok()?;
            Some(move |at: usize, room: &mut [u8]| read_at(&index, at as u64, room).ok())
        };
        let in_parts = (size >= 32 * PART).then(|| read_in_parts(open, size, PART, hash, texts));
        let mut tracked = match in_parts.flatten() {
            Some(tracked) => tracked,
            None => {
                let mut bytes = Vec::with_capacity(size + 1);
                index.rewind().ok()?;
                index.read_to_end(&mut bytes).ok()?;
                self.read_whole(&bytes, hash, texts)?
            }
        };
        tracked.submodules.sort_unstable();
        tracked.submodules.dedup();
        Some(tracked)
    }

    /// All that an index says, and the shared part when it is split.
    fn read_whole(&self, bytes: &[u8], hash: usize, texts: Texts) -> Option<Tracked> {
        let mut tracked = Tracked::default();
        let (shared, mut is_sorted) = read_index(bytes, hash, texts, &mut tracked)?;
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
        Some(tracked)
    }
}

/// How the paths begin for which somebody wants the texts, and when the index was written.
type Texts<'t> = Option<(&'t str, [u32; 2])>;

/// Where the first entry of an index begins.
const FIRST: usize = 12;

/// Several threads read a large index in parts of so many bytes. A thread takes 16 of them at a time.
const PART: usize = 32 * 1024;

/// The last entry of a part can end so far behind it.
const BEHIND: usize = 4 * 1024;

/// What an index says about its entries.
#[derive(Clone, Copy)]
struct Form<'t> {
    version: u32,
    count: usize,
    /// How long the name of an object is.
    hash: usize,
    texts: Texts<'t>,
}

/// Entries that somebody has read, one after another.
struct Entries {
    count: usize,
    /// Where the next one begins.
    end: usize,
    /// Do all files that are there by now have the order of their paths?
    is_sorted: bool,
}

impl Tracked {
    /// Adds what stands behind this in the same index.
    fn append(&mut self, next: Self) {
        let before = self.files.len() as u32;
        Arc::make_mut(&mut self.files).append(&next.files);
        let blobs = next.blobs.into_iter();
        self.blobs
            .extend(blobs.map(|(number, blob)| (before + number, blob)));
        self.attributes.extend(next.attributes);
        self.submodules.extend(next.submodules);
    }
}

impl<'t> Form<'t> {
    fn of(index: &[u8], hash: usize, texts: Texts<'t>) -> Option<Self> {
        let version = long(index, 4)?;
        let is_known = index.starts_with(b"DIRC") && (2..=4).contains(&version);
        is_known.then_some(Self {
            version,
            count: long(index, 8)? as usize,
            hash,
            texts,
        })
    }

    /// Lists that grow leave their smaller ones behind.
    fn make_room(&self, size: usize, tracked: &mut Tracked) {
        // No entry takes less than this, whatever stands there.
        let most = self.count.min(size / 48);
        let files = Arc::make_mut(&mut tracked.files);
        files.ends.reserve(most);
        files.text.reserve(size.saturating_sub(62 * most));
        if self.texts.is_some_and(|(inside, _)| inside.is_empty()) {
            tracked.blobs.reserve(most);
        }
    }
}

/// Reads an index of version 2, 3 or 4 as `gitformat-index` describes it. Adds the files, and their texts when `texts` says
/// for which. Gives the name of the shared part when the index is split, and whether all files that are there by now have
/// the order of their paths.
fn read_index(
    bytes: &[u8],
    hash: usize,
    texts: Texts,
    tracked: &mut Tracked,
) -> Option<(Option<String>, bool)> {
    let form = Form::of(bytes, hash, texts)?;
    form.make_room(bytes.len(), tracked);
    let goes_on = |_, count| count < form.count;
    let entries = read_entries(bytes, form, FIRST, goes_on, tracked)?;
    let read = |at: usize, room: &mut [u8]| {
        room.copy_from_slice(bytes.get(at..)?.get(..room.len())?);
        Some(())
    };
    let shared = shared_part(bytes.len(), hash, entries.end, read)?;
    Some((shared, entries.is_sorted))
}

/// The same for a large index with several threads. Where a part begins nobody has read what stands before it, so the place of
/// its first entry is a guess. It is right when the part before ends there, and all together have as many entries as the
/// index says.
///
/// Nothing when that is not so, or when a part needs another one: in version 4 an entry only has what is different from the one
/// before, a split index has a shared part, and in a conflict a file stands there up to three times.
fn read_in_parts<R: Fn(usize, &mut [u8]) -> Option<()>>(
    open: impl Fn() -> Option<R> + Send + Sync,
    size: usize,
    part: usize,
    hash: usize,
    texts: Texts,
) -> Option<Tracked> {
    let read = open()?;
    let mut head = [0; FIRST];
    read(0, &mut head)?;
    let form = Form::of(&head, hash, texts).filter(|form| form.version < 4)?;
    let look = |(own, room): &mut (Option<R>, Vec<u8>), from: &usize| {
        let read = match own {
            Some(read) => read,
            None => own.insert(open()?),
        };
        room.resize((part + BEHIND).min(size - from), 0);
        read(*from, room)?;
        let is_here = |at: usize| at < part && can_begin(room, at, hash);
        let begin = (0..part).step_by(8).find(|at| is_here(*at))?;
        let mut tracked = Tracked::default();
        let entries = read_entries(room, form, begin, |at, _| is_here(at), &mut tracked)?;
        Some((from + begin, entries, tracked))
    };
    let mut tracked = Tracked::default();
    form.make_room(size, &mut tracked);
    let (mut count, mut end, mut fits) = (0, FIRST, true);
    let begins: Vec<_> = (FIRST..size).step_by(part).collect();
    // Each part goes as soon as it has its place, because all together take as much memory as the result.
    parallel_while_with(&begins, look, |from, found| {
        // Other things follow behind the last entry.
        let found = found.filter(|_| fits && count < form.count);
        let Some((begin, entries, next)) = found else {
            return;
        };
        let last = tracked.files.iter().next_back();
        let is_after = next.files.get(0).is_none_or(|first| last < Some(first));
        fits = begin == end && entries.is_sorted && is_after;
        if fits {
            count += entries.count;
            end = from + entries.end;
            tracked.append(next);
        }
    });
    let is_all = fits && count == form.count && shared_part(size, hash, end, read)?.is_none();
    is_all.then_some(tracked)
}

/// Does this look like an entry? It has one of the few kinds, and its path is as long as it says.
fn can_begin(bytes: &[u8], at: usize, hash: usize) -> bool {
    let kind = long(bytes, at + 24);
    let path = at + 40 + hash + 2;
    let flags = short(bytes, path - 2).unwrap_or_default();
    let path = path + if flags & 0x4000 == 0 { 0 } else { 2 };
    let length = usize::from(flags & 0xFFF);
    let end = bytes.get(path + length);
    matches!(kind, Some(0o100_644 | 0o100_755 | 0o120_000 | 0o160_000))
        && length > 0
        && end.is_some_and(|end| *end == 0 || length == 0xFFF)
}

/// The name of the shared part when an index is split. Behind the entries follow extensions, each with a name and a length, and
/// at the end a hash of everything.
fn shared_part(
    size: usize,
    hash: usize,
    mut at: usize,
    read: impl Fn(usize, &mut [u8]) -> Option<()>,
) -> Option<Option<String>> {
    while at + 8 + hash <= size {
        let mut head = [0; 8];
        read(at, &mut head)?;
        at += 8;
        if head.starts_with(b"link") {
            let mut shared = vec![0; hash];
            read(at, &mut shared)?;
            let shared = shared.iter().map(|byte| format!("{byte:02x}"));
            return Some(Some(shared.collect()));
        }
        at += long(&head, 4)? as usize;
    }
    Some(None)
}

fn long(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?))
}

fn short(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(*bytes.get(at..)?.first_chunk()?))
}

/// Reads entries from this place on, as long as `goes_on` says so for the place of the next one and the number of those before.
/// Adds the files, their texts and the submodules.
fn read_entries(
    bytes: &[u8],
    form: Form,
    mut at: usize,
    goes_on: impl Fn(usize, usize) -> bool,
    tracked: &mut Tracked,
) -> Option<Entries> {
    let long = |at| long(bytes, at);
    let short = |at| short(bytes, at);
    let Form {
        version,
        hash,
        texts,
        ..
    } = form;
    let Tracked {
        files,
        blobs,
        attributes,
        submodules,
    } = tracked;
    let files = Arc::make_mut(files);
    let mut is_sorted = true;
    let mut count = 0;
    let mut path = Vec::new();
    while goes_on(at, count) {
        count += 1;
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
    Some(Entries {
        count,
        end: at,
        is_sorted,
    })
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
        for (format, hash) in [("sha1", 20), ("sha256", 32)] {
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
                let repository = Repository::at(project.root().path()).unwrap();
                let tracked = repository.tracked(None).unwrap();
                let index = File::open(repository.own.join("index")).unwrap();
                let open = || {
                    let index = reopen(&index).unwrap();
                    Some(move |at: usize, room: &mut [u8]| read_at(&index, at as u64, room).ok())
                };
                let size = repository.index_size() as usize;
                let in_parts = read_in_parts(open, size, 64, hash, None);
                // In the other forms a part needs another one.
                let is_alone = ["version 2", "version 3"].contains(&form);
                let same = is_alone.then(|| format!("{tracked:?}"));
                assert_eq!(in_parts.map(|it| format!("{it:?}")), same, "{form}");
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

    /// The kind of an entry, more flags or none, and its path.
    type Entry = (u32, u16, String);

    /// An index with these entries, and what follows behind them.
    fn index_of(version: u32, entries: &[Entry], behind: &[u8]) -> Vec<u8> {
        let mut index = b"DIRC".to_vec();
        index.extend(
            [version, entries.len() as u32]
                .map(u32::to_be_bytes)
                .concat(),
        );
        for (number, (kind, more, path)) in (1..).zip(entries) {
            let begin = index.len();
            let state = [number, 1, number, 2, 3, number, *kind, 4, 5, number];
            index.extend(state.map(u32::to_be_bytes).concat());
            index.extend([number as u8; 20]);
            let has_more = if *more == 0 { 0 } else { 0x4000 };
            index.extend((path.len().min(0xFFF) as u16 | has_more).to_be_bytes());
            index.extend(more.to_be_bytes().iter().filter(|_| *more != 0));
            index.extend(path.as_bytes());
            let length = index.len() - begin;
            index.resize(begin + (length + 1).next_multiple_of(8), 0);
        }
        index.extend(behind);
        index.extend([7; 20]);
        index
    }

    /// Paths of many lengths. Among them are links, submodules, files that a sparse checkout leaves out, and rules for files.
    fn entries() -> Vec<Entry> {
        let entry = |number: usize| {
            let kind = [0o100_644, 0o100_755, 0o120_000, 0o160_000];
            let kind = kind[(number % 13).saturating_sub(9)];
            let more = [0, 0, 0x4000, 0, 0x2000][number % 5];
            let name = [ATTRIBUTES, "a.ts"][(number % 17).min(1)];
            let path = format!("{number:03}/{}{name}", "größe/".repeat(number % 17));
            (kind, more, path)
        };
        (0..500).map(entry).collect()
    }

    /// What one thread reads when it finds all in one place and in the right order, and what is read in parts of this size.
    fn both_ways(index: &[u8], part: usize, inside: &str) -> [Option<String>; 2] {
        let texts = Some((inside, [400, 0]));
        let mut whole = Tracked::default();
        let is_whole = read_index(index, 20, texts, &mut whole) == Some((None, true));
        let open = || {
            Some(|at: usize, room: &mut [u8]| {
                room.copy_from_slice(index.get(at..)?.get(..room.len())?);
                Some(())
            })
        };
        let in_parts = read_in_parts(open, index.len(), part, 20, texts);
        [is_whole.then_some(whole), in_parts].map(|it| it.map(|it| format!("{it:?}")))
    }

    /// Parts that are smaller than an entry, some with a few and with many entries, and one with all.
    const PARTS: [usize; 5] = [8, 104, 1000, 10_000, 1 << 20];

    #[test]
    fn parts_say_the_same_as_the_whole_index() {
        let index = index_of(3, &entries(), b"TREE\0\0\0\x03abcEOIE\0\0\0\x01d");
        for part in PARTS {
            for inside in ["", "20"] {
                let [whole, in_parts] = both_ways(&index, part, inside);
                assert!(whole.is_some() && in_parts == whole, "{part} {inside}");
            }
        }
    }

    #[test]
    fn parts_that_need_another_one() {
        let changed = |change: fn(&mut Vec<Entry>)| {
            let mut entries = entries();
            change(&mut entries);
            index_of(3, &entries, b"")
        };
        let mut one_more = changed(|_| {});
        one_more[11] += 1;
        let shared = [b"link\0\0\0\x14".as_slice(), &[9; 20]].concat();
        let all = [
            ("only what is different", index_of(4, &entries(), b"")),
            ("a shared part", index_of(3, &entries(), &shared)),
            ("one more than there are", one_more),
            ("a conflict", changed(|all| all[200] = all[201].clone())),
            ("another order", changed(|all| all.swap(200, 201))),
            (
                "a long path",
                changed(|all| all[400].2 = "400/".repeat(2000)),
            ),
        ];
        for (name, index) in all {
            for part in PARTS {
                let [whole, in_parts] = both_ways(&index, part, "");
                let is_same = part > 8 && in_parts == whole;
                assert!(in_parts.is_none() || is_same, "{name} {part}");
            }
        }
    }
}
