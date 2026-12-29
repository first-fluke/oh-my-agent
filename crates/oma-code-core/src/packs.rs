//! Texts out of Git's packs, for files that nobody has changed.
//!
//! On a Mac and on Windows it takes much longer to open a small file than to unpack its text. When Git looks at a file, it
//! notes the state of it on the disk. As long as that is still the same, the file has the text that Git keeps, and nobody
//! has to open it.
//!
//! This is never the only way. Whatever is unusual gives nothing here, and then the file is opened as always.
//! [`exact_disk`](crate::system::exact_disk) switches all of it on.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use memchr::{memchr, memchr_iter, memmem, memrchr};

use crate::ProjectPath;
use crate::attributes::Attributes;
use crate::git::{Id, LARGEST, Repository, Tracked, varint};
use crate::states::States;
use crate::system::{Mapped, exact_disk, leave, map, unpack};
use crate::threads::parallel;

/// To find out what can be taken from the packs takes as long as to open so many files.
const FEW: usize = 64;

/// Git can leave behind more than a hundred packs, the last ones with a few objects each. One more of them is worth its
/// time when somebody reads so many files.
const WORTH: usize = 8;

/// When somebody reads so many files, several threads do it, and each would wait for one pack after the other.
const MANY: usize = 1024;

/// So many bytes are unpacked for a file at most, with everything that its text is put together from. More takes as long
/// as to open it.
const MOST: usize = 3 * LARGEST as usize;

/// What Git keeps of the files of a project.
#[derive(Debug)]
pub(crate) struct Packs {
    repository: Repository,
    top: PathBuf,
    /// What leads from the top of the worktree to the project.
    prefix: String,
    files: Unchanged,
    /// The folders with attributes that can count for them, from the top on.
    attributes: Vec<String>,
    asked: AtomicUsize,
    is_opening: AtomicBool,
    opened: OnceLock<Option<Opened>>,
}

/// The files of the project that nobody has changed, each with its text and its size.
#[derive(Debug)]
enum Unchanged {
    /// In the order of their paths.
    Listed(Vec<(ProjectPath, Id, u32)>),
    /// Nobody has a list of them.
    Tracked(Box<States>),
}

impl Unchanged {
    fn text_of(&self, path: &ProjectPath) -> Option<(Id, u32)> {
        match self {
            Self::Listed(files) => {
                let known = files.binary_search_by(|(known, ..)| known.cmp(path));
                let (_, id, size) = files[known.ok()?];
                Some((id, size))
            }
            Self::Tracked(states) => states.text_of(path),
        }
    }
}

#[derive(Debug)]
struct Opened {
    attributes: Attributes,
    /// The largest one first. Each is opened when somebody looks for a text that those before it do not have, or
    /// [expects](Packs::expect) many. One that cannot be read here, or that `git gc` has just removed, is no pack for us.
    packs: Vec<(PathBuf, OnceLock<Option<Pack>>)>,
}

impl Packs {
    pub(crate) fn new(
        repository: Repository,
        top: PathBuf,
        prefix: String,
        attributes: Vec<String>,
    ) -> Self {
        Self {
            repository,
            top,
            prefix,
            files: Unchanged::Listed(Vec::new()),
            attributes,
            asked: AtomicUsize::new(0),
            is_opening: AtomicBool::new(false),
            opened: OnceLock::new(),
        }
    }

    /// The same with the files that nobody has changed, in the order of their paths, each with its text and its size.
    pub(crate) fn with(self, files: Vec<(ProjectPath, Id, u32)>) -> Self {
        let files = Unchanged::Listed(files);
        Self { files, ..self }
    }

    /// When nobody has listed the project: how much longer than usual somebody has to wait for files before it is worth it
    /// to look for the others in the packs. That is about as long as it takes to read Git's index. Nothing when there are no
    /// packs, or when nobody can use them here.
    pub(crate) fn worth(root: &Path) -> Option<Duration> {
        const BYTES_IN_A_MICROSECOND: u64 = 400;
        let (repository, top, _) = Repository::around(root)?;
        exact_disk(top)?;
        let mut packs = std::fs::read_dir(repository.packs()).ok()?.flatten();
        packs.find(|entry| is_index(&entry.path()))?;
        let time = repository.index_size() / BYTES_IN_A_MICROSECOND;
        Some(Duration::from_micros(time))
    }

    /// For whoever has no list of the project, goes from file to file, and needs many of them.
    pub(crate) fn unlisted(root: &Path, tracked: Arc<Tracked>) -> Option<Self> {
        let (repository, top, prefix) = Repository::around(root)?;
        let (states, attributes) = States::new(top, &prefix, tracked)?;
        let packs = Self {
            files: Unchanged::Tracked(Box::new(states)),
            ..Self::new(repository, top.to_owned(), prefix, attributes)
        };
        packs.expect(MANY);
        Some(packs)
    }

    /// The folders that somebody has come by, when nobody has listed the project.
    pub(crate) fn states(&self) -> Option<&States> {
        match &self.files {
            Unchanged::Listed(_) => None,
            Unchanged::Tracked(states) => Some(states),
        }
    }

    /// Somebody is going to read so many files.
    pub(crate) fn expect(&self, files: usize) {
        let asked = files + self.asked.fetch_add(files, Ordering::Relaxed);
        if files >= MANY {
            self.open_for(asked);
        }
    }

    /// Opens all packs that are worth it for so many files, when these are [`MANY`].
    pub(crate) fn open_for(&self, files: usize) {
        if files >= MANY
            && let Some(opened) = self.opened.get_or_init(|| self.open())
        {
            let worth = opened.packs.iter().take(files / WORTH);
            let closed: Vec<_> = worth.filter(|(_, pack)| pack.get().is_none()).collect();
            parallel(&closed, |_, (index, pack)| {
                pack.get_or_init(|| Pack::open(index));
            });
        }
    }

    /// Has somebody read so many files that several threads opened the packs?
    pub(crate) fn had_many(&self) -> bool {
        self.asked.load(Ordering::Relaxed) >= MANY
    }

    /// Gives back what somebody has looked at. All of it can still be read.
    pub(crate) fn leave(&self) {
        let opened = self.opened.get().and_then(Option::as_ref);
        let packs = opened.into_iter().flat_map(|opened| &opened.packs);
        for pack in packs.filter_map(|(_, pack)| pack.get()?.as_ref()) {
            leave(&pack.index);
            leave(&pack.objects);
        }
    }

    /// Puts the text that a file has on the disk into `text`. Nothing when only the file itself says for sure what it
    /// has.
    pub(crate) fn read(&self, path: &ProjectPath, text: &mut Vec<u8>) -> Option<()> {
        let opened = self.opened()?;
        let (id, size) = self.files.text_of(path)?;
        if opened.attributes.can_differ(&self.prefix, path) {
            return None;
        }
        let worth = self.asked.load(Ordering::Relaxed) / WORTH;
        let (pack, at) = opened.packs.iter().take(worth).find_map(|(index, pack)| {
            let pack = pack.get_or_init(|| Pack::open(index)).as_ref()?;
            Some((pack, pack.find(&id)?))
        })?;
        pack.unpack(at, size as usize, text)?;
        // Git can have put something else in the place of this one.
        memmem::find(text, b"$Id").is_none().then_some(())
    }

    fn opened(&self) -> Option<&Opened> {
        let asked = self.asked.fetch_add(1, Ordering::Relaxed);
        if let Some(opened) = self.opened.get() {
            return opened.as_ref();
        }
        // One opens them, and the others go on with files.
        if asked < FEW || self.is_opening.swap(true, Ordering::Relaxed) {
            return None;
        }
        self.opened.get_or_init(|| self.open()).as_ref()
    }

    fn open(&self) -> Option<Opened> {
        if self.repository.may_replace() {
            return None;
        }
        let attributes = Attributes::read(&self.top, &self.attributes, &self.repository)?;
        let folder = self.repository.packs();
        // Whoever reads a file that lies in memory ends with an error when its disk goes away.
        exact_disk(&folder)?;
        let mut packs = Vec::new();
        for entry in std::fs::read_dir(folder).ok()? {
            let (entry, path) = (entry.as_ref().ok()?, entry.as_ref().ok()?.path());
            if is_index(&path) {
                packs.push((entry.metadata().ok()?.len(), path));
            }
        }
        packs.sort_unstable_by(|one, other| other.cmp(one));
        let packs = packs.into_iter().map(|(_, path)| (path, OnceLock::new()));
        let packs: Vec<_> = packs.collect();
        (!packs.is_empty()).then_some(Opened { attributes, packs })
    }
}

/// Each pack has one, and it says what is in the pack.
fn is_index(file: &Path) -> bool {
    file.extension().is_some_and(|end| end == "idx")
}

/// Many objects in one file, packed, and another file that says where each of them begins, as `gitformat-pack` describes
/// them.
#[derive(Debug)]
struct Pack {
    index: Mapped,
    objects: Mapped,
    count: usize,
}

/// In front of the names in an index: what it is, and how many names begin with each byte or a smaller one.
const NAMES: usize = 8 + 256 * 4;

impl Pack {
    fn open(index: &Path) -> Option<Self> {
        let (objects, index) = (map(&index.with_extension("pack"))?, map(index)?);
        let is_known = index.starts_with(b"\xFFtOc\0\0\0\x02") && objects.starts_with(b"PACK");
        let count = long(&index, NAMES - 4).filter(|_| is_known)?;
        Some(Self {
            index,
            objects,
            count,
        })
    }

    /// Where an object begins.
    fn find(&self, id: &Id) -> Option<usize> {
        let first = usize::from(id[0]);
        let until = |byte: usize| long(&self.index, 8 + 4 * byte);
        let from = first.checked_sub(1).map_or(Some(0), until)?;
        let (names, _) = self.index.get(NAMES..)?.as_chunks::<20>();
        let found = names.get(from..until(first)?)?.binary_search(id).ok()?;
        // Behind the names stand a sum of 4 bytes for each object, its place, and at last the places behind 2 GB.
        let places = NAMES + 24 * self.count;
        let at = long(&self.index, places + 4 * (from + found))?;
        if at < 1 << 31 {
            return Some(at);
        }
        let far = places + 4 * self.count + 8 * (at - (1 << 31));
        Some(long(&self.index, far)? << 32 | long(&self.index, far + 4)?)
    }

    /// Unpacks the text of a file that has this size. Many a text is only described by what is different in it from another
    /// one, which can be described in this way as well.
    fn unpack(&self, mut at: usize, whole: usize, text: &mut Vec<u8>) -> Option<()> {
        const TEXT: u8 = 3;
        const CHANGES_AT: u8 = 6;
        const CHANGES_OF: u8 = 7;
        let (mut changes, mut new) = (Vec::new(), Vec::new());
        let mut ends = Vec::new();
        let mut left = MOST;
        loop {
            let (kind, size, mut begin) = self.header(at)?;
            // Even nothing counts a little, so that this comes to an end.
            left = left.checked_sub(size)?.checked_sub(64)?;
            let base = match kind {
                TEXT if ends.is_empty() && !(size..=2 * size).contains(&whole) => return None,
                TEXT => None,
                CHANGES_AT => {
                    let (less, next) = varint(&self.objects, begin)?;
                    begin = next;
                    Some(at.checked_sub(less)?)
                }
                CHANGES_OF => {
                    let id = self.objects.get(begin..)?.first_chunk()?;
                    begin += id.len();
                    Some(self.find(id)?)
                }
                _ => return None,
            };
            let packed = self.objects.get(begin..)?;
            // What cannot be packed gets a little larger.
            let packed = &packed[..packed.len().min(2 * size + 64)];
            let Some(base) = base else {
                text.clear();
                make_room(text, size);
                text.resize(size, 0);
                unpack(packed, text).then_some(())?;
                break;
            };
            let end = changes.len();
            make_room(&mut changes, size);
            changes.resize(end + size, 0);
            unpack(packed, &mut changes[end..]).then_some(())?;
            ends.push(end);
            at = base;
        }
        while let Some(end) = ends.pop() {
            changed(text, &changes[end..], &mut new)?;
            changes.truncate(end);
            std::mem::swap(text, &mut new);
        }
        as_on_disk(text, whole)
    }

    /// What an object is, how large it is, and where the rest of it begins.
    fn header(&self, mut at: usize) -> Option<(u8, usize, usize)> {
        let mut byte = *self.objects.get(at)?;
        let kind = byte >> 4 & 7;
        let mut size = usize::from(byte & 15);
        let mut shift = 4;
        while byte & 0x80 != 0 {
            at += 1;
            byte = *self.objects.get(at)?;
            size |= usize::from(byte & 0x7F).checked_shl(shift)?;
            shift += 7;
        }
        Some((kind, size, at + 1))
    }
}

fn long(bytes: &[u8], at: usize) -> Option<usize> {
    let bytes = bytes.get(at..)?.first_chunk()?;
    usize::try_from(u32::from_be_bytes(*bytes)).ok()
}

/// Up to here a block that somebody gives back stays in the process for the next one of its size.
const KEPT: usize = 32 * 1024;

/// Makes room for so many more bytes, in a block of one of a few sizes. The texts have every length there is, and otherwise
/// each thread would soon have a block of nearly every size.
fn make_room(bytes: &mut Vec<u8>, more: usize) {
    let size = bytes.len() + more;
    let size = if size <= KEPT {
        size.next_power_of_two()
    } else {
        size
    };
    bytes.reserve(size - bytes.len());
}

/// Puts a text together: some parts are copied out of another one, and the others stand in the changes themselves.
fn changed(text: &[u8], mut changes: &[u8], new: &mut Vec<u8>) -> Option<()> {
    if size(&mut changes)? != text.len() {
        return None;
    }
    let size = size(&mut changes).filter(|size| *size <= MOST)?;
    new.clear();
    make_room(new, size);
    while let Some(&sign) = changes.split_off_first() {
        let part = if sign & 0x80 == 0 {
            changes.split_off(..usize::from(sign))?
        } else {
            // Each of the other bits says whether a byte follows: four for the place in the other text, three for the length.
            let (mut from, mut length) = (0, 0);
            for bit in (0..7).filter(|bit| sign & 1 << bit != 0) {
                let byte = usize::from(*changes.split_off_first()?);
                if bit < 4 {
                    from |= byte << (8 * bit);
                } else {
                    length |= byte << (8 * (bit - 4));
                }
            }
            let length = if length == 0 { 0x10000 } else { length };
            text.get(from..)?.get(..length)?
        };
        if new.len() + part.len() > size {
            return None;
        }
        new.extend_from_slice(part);
    }
    (new.len() == size).then_some(())
}

/// Makes the text of a file out of the one that Git keeps for it. Nothing when it is not sure from the size what the file
/// has.
///
/// At a checkout Git can write `\r\n` at the end of each line, and on Windows it mostly does. Rules and settings say for which
/// files, but these can have changed since then. The size cannot: when each line has made the file longer by one, all of them
/// end like this. Any other size can mean that only some do, or that something else is different.
fn as_on_disk(text: &mut Vec<u8>, whole: usize) -> Option<()> {
    let more = whole.checked_sub(text.len())?;
    if more == 0 {
        return Some(());
    }
    if memchr_iter(b'\n', text).count() != more || memchr(b'\r', text).is_some() {
        return None;
    }
    // From the end on, so that each part moves only once.
    let (mut from, mut to) = (text.len(), whole);
    text.resize(whole, 0);
    while from < to {
        let line = memrchr(b'\n', &text[..from])?;
        text.copy_within(line..from, to - (from - line));
        to -= from - line + 1;
        text[to] = b'\r';
        from = line;
    }
    Some(())
}

/// Takes the size of a text from the front.
fn size(changes: &mut &[u8]) -> Option<usize> {
    let mut size = 0;
    for shift in (0..usize::BITS).step_by(7) {
        let byte = *changes.split_off_first()?;
        size |= usize::from(byte & 0x7F) << shift;
        if byte & 0x80 == 0 {
            return Some(size);
        }
    }
    None
}

#[cfg(all(test, any(target_os = "macos", windows)))]
mod tests {
    use std::fs::{self, File};
    use std::time::SystemTime;

    use super::*;
    use crate::testing::{Project, dice, git};
    use crate::{Context, files};

    const COMMIT: &str = "commit -q --allow-empty --no-verify --no-gpg-sign -m a";

    /// The files whose texts come out of a pack. Each has to be the one on the disk. It makes no difference whether somebody
    /// has a list of them.
    fn packed(project: &Project) -> Vec<String> {
        packed_in(&project.context())
    }

    fn packed_in(context: &Context) -> Vec<String> {
        let [listed, unlisted] = packed_twice(context);
        assert_eq!(listed, unlisted);
        listed
    }

    /// With a list of the project, and without one.
    fn packed_twice(context: &Context) -> [Vec<String>; 2] {
        let listed = files::list(context, &[], false, None).unwrap();
        let unlisted = || Packs::unlisted(context.root().path(), context.tracked()?.clone());
        let ways = [listed.packs, unlisted()];
        ways.map(|packs| {
            let Some(packs) = packs else {
                return Vec::new();
            };
            packs.expect(FEW);
            let mut text = Vec::new();
            let is_packed = |path: &ProjectPath| {
                let file = context.root().absolute(path);
                let found = packs.read(path, &mut text).is_some();
                assert!(!found || text == fs::read(&file).unwrap(), "{path}");
                found.then(|| path.to_string())
            };
            listed.files.iter().filter_map(is_packed).collect()
        })
    }

    /// Everything that is there goes into one pack.
    fn pack(project: &Project, how: &str) {
        git(project, "", "add .");
        git(project, "", COMMIT);
        git(project, "", how);
    }

    const ONE_PACK: &str = "repack -adfq";

    /// Sixty files that have most of their lines in common.
    fn alike(project: &Project) {
        let mut pick = dice(1);
        let mut line = || format!("line {} {}\n", pick(9999), pick(9999));
        let mut lines: Vec<String> = std::iter::repeat_with(&mut line).take(300).collect();
        for number in 0..60 {
            lines[number * 5] = line();
            project.write(
                &format!("{}/{number}.ts", number % 7),
                &lines[number..].concat(),
            );
        }
    }

    #[test]
    fn texts_that_are_described_by_others() {
        let project = Project::new(&[("empty.ts", ""), ("a.ts", "a"), ("ü.ts", "ü")]);
        alike(&project);
        let small = LARGEST as usize - 1;
        project.write("small.ts", &"a".repeat(small));
        project.write("large.ts", &"a".repeat(small + 1));
        git(&project, "", "init -q");
        // Those upon which a text rests stand there with their place, or with their name.
        let by_name = "-c repack.useDeltaBaseOffset=false repack -adfq";
        for how in [ONE_PACK, by_name] {
            pack(&project, how);
            let bases = "cat-file --batch-all-objects --batch-check=%(deltabase)";
            let rest = |base: &&str| base.bytes().any(|byte| byte != b'0');
            assert!(git(&project, "", bases).lines().filter(rest).count() > 40);
            let found = packed(&project);
            assert_eq!(found.len(), 64);
            assert!(!found.contains(&"large.ts".to_owned()));
        }
        // All places as if they were behind 2 GB.
        let folder = project.root().path().join(".git/objects/pack");
        let names = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name());
        let name = names.filter_map(|name| {
            name.into_string()
                .ok()?
                .strip_suffix(".pack")
                .map(str::to_owned)
        });
        let name = name.last().unwrap();
        let again = format!("index-pack --index-version=2,0x10 -o new.idx {name}.pack");
        git(&project, ".git/objects/pack", &again);
        let place = |end: &str| {
            project
                .root()
                .path()
                .join(format!(".git/objects/pack/{end}"))
        };
        let old = place(&format!("{name}.idx"));
        fs::remove_file(&old).unwrap();
        fs::rename(place("new.idx"), old).unwrap();
        assert_eq!(packed(&project).len(), 64);
    }

    /// A project with two files, `a.ts` and `a.odd`, and what else is given.
    fn odd(others: &[(&str, &str)]) -> Project {
        let project = Project::new(others);
        project.write("sub/a.ts", "text");
        project.write("sub/a.odd", "text");
        git(&project, "", "init -q");
        project
    }

    #[test]
    fn rules_for_other_texts_can_stand_in_many_places() {
        const RULE: &str = "*.ODD -text filter=no\n";
        let place = |path: &str| {
            let project = odd(&[(path, RULE)]);
            pack(&project, ONE_PACK);
            project
        };
        let has = |project: &Project, file: &str| packed(project).contains(&file.to_owned());
        let only_odd = |project: &Project| has(project, "sub/a.ts") && !has(project, "sub/a.odd");
        assert!(only_odd(&place(".gitattributes")));
        assert!(only_odd(&place("sub/.gitattributes")));
        let project = place("other/.gitattributes");
        assert!(has(&project, "sub/a.ts") && has(&project, "sub/a.odd"));
        // Most disks of Macs do not care about upper and lower case, and there Git does not either.
        let project = place(".GitAttributes");
        let is_it = project.root().path().join(".gitattributes").exists();
        let [listed, unlisted] = packed_twice(&project.context());
        assert_eq!(!listed.contains(&"sub/a.odd".to_owned()), is_it);
        assert_eq!(
            (listed.contains(&"sub/a.ts".to_owned()), unlisted.len()),
            (true, 0)
        );
        // Seen from the folder in it, the rule stands above the project.
        let project = place(".gitattributes");
        let inside = crate::Root::open(&project.root().path().join("sub")).unwrap();
        assert_eq!(packed_in(&project.context_in(inside)), ["a.ts"]);
        // Git tracks it and it is gone: then that one counts which Git has.
        fs::remove_file(project.root().path().join(".gitattributes")).unwrap();
        assert_eq!(packed(&project), [""; 0]);
        // It lies in a folder that is ignored. Then it says nothing about others, and those there are always opened.
        let project = place("sub/.gitattributes");
        project.write(".gitignore", "sub\n");
        project.write("a.odd", "text");
        pack(&project, ONE_PACK);
        let [listed, unlisted] = packed_twice(&project.context());
        assert_eq!(listed, [".gitignore", "a.odd"]);
        assert_eq!(
            unlisted,
            [".gitignore", "a.odd", "sub/.gitattributes", "sub/a.ts"]
        );
        // Nobody tracks this one, and Git reads it all the same. Without a list everything around it is opened.
        let project = place("a.ts");
        project.write(".gitignore", ".gitattributes");
        project.write("sub/.gitattributes", RULE);
        let [listed, unlisted] = packed_twice(&project.context());
        assert_eq!(listed, ["a.ts", "sub/a.ts"]);
        assert_eq!(unlisted, ["a.ts"]);
        let project = place("a.ts");
        project.write(".git/info/attributes", RULE);
        assert!(only_odd(&project));
        // The settings can name a file, and other settings.
        let project = place("a.ts");
        let name = |file: &str| {
            let file = project.root().path().join(file).display().to_string();
            file.replace('\\', "/")
        };
        let nothing = format!("[Core]attributesFile = \"{}\"", name("no/file"));
        project.write(".git/more", &nothing);
        project.write(".git/info/rules", RULE);
        let more = "[includeIf \"gitdir:/no/\"]\n\tpath = more\n";
        let config = fs::read_to_string(project.root().path().join(".git/config")).unwrap();
        project.write(".git/config", &(config.clone() + more));
        assert!(has(&project, "sub/a.odd"));
        let rules = format!("[core]\nattributesFile = {}", name(".git/info/rules"));
        project.write(".git/more", &rules);
        assert!(only_odd(&project));
        for unsure in [
            "[core]\nattributesFile = ~you/rules",
            "[attr]\ntree = HEAD",
            "[include]\npath = more",
            "[",
        ] {
            project.write(".git/more", unsure);
            assert_eq!(packed(&project), [""; 0], "{unsure}");
        }
    }

    #[test]
    fn what_git_writes_at_a_checkout() {
        let rules = "*.crlf text eol=crlf\n*.id ident\n*.turn filter=turn\n*.utf working-tree-encoding=UTF-16LE\n";
        let files = [
            (".gitattributes", rules),
            ("a.ts", "a\r\n$ Id$\n"),
            ("a.crlf", "a\r\nb\r\n"),
            ("a.id", "$Id$\n"),
            ("a.turn", "hello\n"),
            ("a.utf", "a\0b\0"),
        ];
        let project = Project::new(&files);
        git(&project, "", "init -q");
        let config = fs::read_to_string(project.root().path().join(".git/config")).unwrap();
        let turn = "[filter \"turn\"]\n\tclean = tr a-z n-za-m\n\tsmudge = tr a-z n-za-m\n";
        project.write(".git/config", &(config + turn));
        pack(&project, ONE_PACK);
        for (name, _) in &files[1..] {
            fs::remove_file(project.root().path().join(name)).unwrap();
        }
        git(&project, "", "checkout -q -- .");
        assert!(git(&project, "", "show HEAD:a.turn").starts_with("uryyb"));
        assert_eq!(packed(&project), [".gitattributes", "a.crlf", "a.ts"]);
        // Without the rules it is still seen that Git has something else, except for a program that keeps the size.
        project.write(".gitattributes", "*.turn filter\n");
        assert_eq!(packed(&project), ["a.crlf", "a.ts"]);
    }

    #[test]
    fn room_for_texts_of_every_length() {
        let mut sizes = std::collections::BTreeSet::new();
        for size in 1..=KEPT {
            let mut bytes = Vec::new();
            make_room(&mut bytes, size);
            assert!(bytes.capacity() >= size);
            sizes.insert(bytes.capacity());
        }
        assert!(sizes.len() <= 16, "{sizes:?}");
        // For a larger one, and for more behind what is there.
        let mut bytes = vec![7; 3];
        make_room(&mut bytes, KEPT);
        assert!(bytes.capacity() >= KEPT + 3 && bytes == [7; 3]);
    }

    /// On Windows Git mostly writes another end of a line than it keeps, and people write what they want.
    #[test]
    fn ends_of_lines() {
        let project = Project::new(&[]);
        git(&project, "", "init -q");
        git(&project, "", "config core.autocrlf true");
        git(&project, "", "config core.safecrlf false");
        let texts = ["", "a", "a\n", "\n\n", "a\n\nb", "ü\nb\n", "a\rb"];
        for (number, text) in texts.iter().enumerate() {
            project.write(&format!("{number}.ts"), text);
        }
        project.write("long.ts", &"some words\n".repeat(2000));
        pack(&project, ONE_PACK);
        for file in packed(&project) {
            fs::remove_file(project.root().path().join(file)).unwrap();
        }
        git(&project, "", "checkout -q -- .");
        // The clock of Windows makes steps, and Git writes the index in the same one as the last files.
        git(&project, "", "status");
        let disk = |file: &str| fs::read_to_string(project.root().path().join(file)).unwrap();
        assert_eq!(
            (disk("4.ts"), disk("6.ts")),
            ("a\r\n\r\nb".into(), "a\rb".into())
        );
        assert_eq!(disk("long.ts").len(), 24_000);
        assert_eq!(packed(&project).len(), texts.len() + 1);
        // For Git all of these are the same text, and the size says that only the first one has no other ends.
        for (name, text) in [
            ("one", "a\nb\n"),
            ("some", "a\r\nb\n"),
            ("all", "a\r\nb\r\n"),
        ] {
            project.write(name, text);
        }
        pack(&project, ONE_PACK);
        let ids = git(&project, "", "rev-parse HEAD:one HEAD:some HEAD:all");
        assert_eq!(
            ids.lines().collect::<std::collections::BTreeSet<_>>().len(),
            1
        );
        let found = packed(&project);
        let has = |name: &str| found.contains(&name.to_owned());
        assert!(has("one") && !has("some") && has("all"));
    }

    #[test]
    fn a_text_with_longer_ends_of_lines() {
        let mut pick = dice(1);
        for _ in 0..2000 {
            let text: Vec<u8> = (0..pick(40)).map(|_| b"\nab"[pick(3)]).collect();
            let long = String::from_utf8(text.clone())
                .unwrap()
                .replace('\n', "\r\n");
            for whole in 0..2 * text.len() + 2 {
                let mut found = text.clone();
                let expected = match whole {
                    _ if whole == text.len() => Some(text.as_slice()),
                    _ if whole == long.len() => Some(long.as_bytes()),
                    _ => None,
                };
                let is_sure = as_on_disk(&mut found, whole).is_some();
                assert_eq!(is_sure.then_some(found.as_slice()), expected);
            }
        }
        // Git leaves such a file as it is, or it has changed another part of it.
        assert_eq!(as_on_disk(&mut b"a\r\nb\n".to_vec(), 7), None);
    }

    #[test]
    fn what_is_unusual_is_opened() {
        let project = odd(&[]);
        let path = |path: &str| project.root().path().join(path);
        git(&project, "", "add .");
        // Each object has a file of its own until Git packs them.
        assert_eq!(packed(&project), [""; 0]);
        pack(&project, ONE_PACK);
        let all = ["sub/a.odd", "sub/a.ts"];
        assert_eq!(packed(&project), all);
        git(&project, "", "update-index --index-version 4");
        assert_eq!(packed(&project), all);
        // In two parts. What comes out has to be right.
        git(&project, "", "update-index --split-index");
        packed(&project);
        git(&project, "", "update-index --no-split-index");
        assert_eq!(packed(&project), all);
        // Somebody wants another object for this one.
        project.write("b", "TEXT");
        let ids = git(&project, "", "hash-object -w sub/a.ts b");
        git(
            &project,
            "",
            &format!("replace {}", ids.trim().replace('\n', " ")),
        );
        assert_eq!(packed(&project), [""; 0]);
        git(&project, "", "pack-refs --all");
        assert_eq!(packed(&project), [""; 0]);
        git(
            &project,
            "",
            &format!("replace -d {}", ids.lines().next().unwrap()),
        );
        // Git leaves an empty folder behind, and that is reason enough.
        assert_eq!(packed(&project), [""; 0]);
        fs::remove_dir(path(".git/refs/replace")).unwrap();
        assert_eq!(packed(&project), all);
        // The objects lie in another repository.
        fs::create_dir_all(path("other/pack")).unwrap();
        fs::rename(path(".git/objects/pack"), path("other/pack")).unwrap();
        project.write(
            ".git/objects/info/alternates",
            &path("other").display().to_string(),
        );
        git(&project, "", "status");
        assert_eq!(packed(&project), [""; 0]);
        // Names of another length.
        let project = Project::new(&[("a.ts", "")]);
        git(&project, "", "init -q --object-format=sha256");
        pack(&project, ONE_PACK);
        assert_eq!(packed(&project), [""; 0]);
    }

    #[test]
    fn packs_that_go_or_break() {
        let project = Project::new(&[]);
        alike(&project);
        git(&project, "", "init -q");
        pack(&project, ONE_PACK);
        let folder = project.root().path().join(".git/objects/pack");
        let file = |end: &str| {
            let files = fs::read_dir(&folder)
                .unwrap()
                .map(|entry| entry.unwrap().path());
            files
                .into_iter()
                .find(|file| file.extension().is_some_and(|name| name == end))
                .unwrap()
        };
        let context = project.context();
        let packs = files::list(&context, &[], false, None)
            .unwrap()
            .packs
            .unwrap();
        let read = |name: &str| {
            let (path, mut text) = (ProjectPath::of_disk(name), Vec::new());
            let found = packs.read(&path, &mut text);
            found.map(|()| text)
        };
        packs.expect(FEW);
        assert!(read("0/0.ts").is_some());
        let (index, objects) = (file("idx"), file("pack"));
        let (index_, objects_) = (fs::read(&index).unwrap(), fs::read(&objects).unwrap());
        fs::remove_file(&index).unwrap();
        fs::remove_file(&objects).unwrap();
        // Who has it goes on, and for the next one there is none.
        let text = fs::read(context.root().absolute(&ProjectPath::of_disk("1/1.ts")));
        assert_eq!(read("1/1.ts"), text.ok());
        assert_eq!(packed(&project), [""; 0]);
        // Bytes that are wrong, one here and one there. The text is right, or there is none.
        let mut pick = dice(1);
        for turn in 0..60 {
            let (mut index_, mut objects_) = (index_.clone(), objects_.clone());
            let bytes = if turn % 2 == 0 {
                &mut index_
            } else {
                &mut objects_
            };
            for _ in 0..20 {
                let at = pick(bytes.len());
                bytes[at] ^= 1 << pick(8);
            }
            bytes.truncate(bytes.len() - pick(2) * pick(bytes.len()));
            fs::write(&index, index_).unwrap();
            fs::write(&objects, objects_).unwrap();
            packed(&project);
        }
    }

    #[test]
    fn nobody_knows_what_happens_in_the_same_moment() {
        let project = odd(&[]);
        let stamp = |file: &str, time: SystemTime| {
            let file = File::options()
                .write(true)
                .open(project.root().path().join(file));
            file.unwrap().set_modified(time).unwrap();
        };
        let time = |file: &str| {
            project
                .root()
                .path()
                .join(file)
                .metadata()
                .unwrap()
                .modified()
                .unwrap()
        };
        // The clock of Windows makes steps.
        while time("sub/a.odd") == time("sub/a.ts") {
            project.write("sub/a.odd", "text");
        }
        pack(&project, ONE_PACK);
        assert_eq!(packed(&project).len(), 2);
        // As if the index had been written when the second one was, or before.
        let (one, other) = (
            time("sub/a.odd").min(time("sub/a.ts")),
            time("sub/a.odd").max(time("sub/a.ts")),
        );
        stamp(".git/index", other);
        assert_eq!(packed(&project).len(), 1);
        stamp(".git/index", one);
        assert_eq!(packed(&project), [""; 0]);
    }

    /// By chance, and with all that could make somebody believe that a file is still the same.
    #[test]
    fn a_worktree_in_which_much_happens() {
        const FILES: usize = 120;
        let mut pick = dice(1);
        let project = Project::new(&[]);
        let path = |number: usize| {
            project
                .root()
                .path()
                .join(format!("{}/{number}.ts", number % 5))
        };
        // Texts of a few sizes, so that many of them have the same one.
        let text = |pick: &mut dyn FnMut(usize) -> usize, lines: usize| -> String {
            (0..lines)
                .map(|_| format!("{:>30}\n", pick(9) * 1111))
                .collect()
        };
        for number in 0..FILES {
            let lines = 1 + pick(60);
            project.write(
                &format!("{}/{number}.ts", number % 5),
                &text(&mut pick, lines),
            );
        }
        git(&project, "", "init -q");
        pack(&project, ONE_PACK);
        git(&project, "", "branch other");
        let mut found = 0;
        for turn in 0..60 {
            for _ in 0..pick(12) {
                let (one, other) = (path(pick(FILES)), path(pick(FILES)));
                let Ok(before) = one.metadata() else {
                    continue;
                };
                let lines = usize::try_from(before.len()).unwrap() / 31;
                let time = |file: &Path, time| {
                    File::options()
                        .write(true)
                        .open(file)
                        .unwrap()
                        .set_modified(time)
                        .unwrap()
                };
                let name = one
                    .strip_prefix(project.root().path())
                    .unwrap()
                    .display()
                    .to_string();
                match pick(9) {
                    // Another text of the same size, with the time of the old one.
                    0 => {
                        fs::write(&one, text(&mut pick, lines)).unwrap();
                        time(&one, before.modified().unwrap());
                    }
                    // The same, but another file takes its place.
                    1 => {
                        let new = project.root().path().join("new");
                        fs::write(&new, text(&mut pick, lines)).unwrap();
                        time(&new, before.modified().unwrap());
                        fs::rename(&new, &one).unwrap();
                    }
                    // One file with two names, to which somebody writes later. On Windows the folder of the one does not
                    // show what happens under the other one, and Git does not see it either.
                    2 if one != other && !cfg!(windows) => {
                        drop(fs::remove_file(&other));
                        fs::hard_link(&one, &other).unwrap();
                    }
                    // Two files change their places.
                    3 if one != other && other.exists() => {
                        let new = project.root().path().join("new");
                        fs::rename(&one, &new).unwrap();
                        fs::rename(&other, &one).unwrap();
                        fs::rename(&new, &other).unwrap();
                    }
                    // Git looks at it between two texts of the same size.
                    4 => {
                        fs::write(&one, text(&mut pick, lines)).unwrap();
                        git(&project, "", &format!("add {name}"));
                        fs::write(&one, text(&mut pick, lines)).unwrap();
                        time(&one, before.modified().unwrap());
                    }
                    5 => time(&one, SystemTime::now()),
                    6 => fs::remove_file(&one).unwrap(),
                    _ => fs::write(&one, text(&mut pick, 1 + turn)).unwrap(),
                }
            }
            found += packed(&project).len();
            match pick(7) {
                0 => drop(git(&project, "", "status")),
                1 => pack(&project, "gc -q"),
                2 => pack(&project, "repack -dq"),
                3 => drop(git(&project, "", "checkout -q -f other")),
                4 => drop(git(&project, "", "checkout -q -f main")),
                5 => drop(git(&project, "", "reset -q --hard")),
                _ => {}
            }
            found += packed(&project).len();
        }
        // Neither all nor nothing.
        assert!(
            (60 * FILES..2 * 60 * (FILES - 5)).contains(&found),
            "{found}"
        );
    }
}
