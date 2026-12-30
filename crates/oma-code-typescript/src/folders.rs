//! What lies where on the disk. What somebody has looked up once stays as it was for the whole question.
//!
//! Whoever looks for a module asks for many names in the same few folders, and the compiler does so for every import.
//! The walk over the project has seen all that lies in most of its folders. Any other folder is listed as soon as it has
//! been asked a few times, and from then on its list answers.

use std::io::ErrorKind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use oma_code_core::Reader;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use tsrs_vfs::{FS, osvfs};

use crate::disk::{folder, inside, is_absolute, is_below, join, name};

/// So often somebody can ask for something in a folder before all of it is listed. To list a small folder costs
/// as much as to look up two or three files.
const FEW: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    Nothing,
}

/// The folders of one question. The compiler asks from several threads.
pub struct Folders {
    disk: &'static dyn FS,
    /// The folder of the project.
    root: String,
    /// It knows what the walk over the project has seen, once there was one.
    walk: Reader,
    /// What the disk has said about single paths.
    kinds: RwLock<HashMap<String, Kind>>,
    known: RwLock<HashMap<String, Arc<Folder>>>,
}

#[derive(Default)]
struct Folder {
    asked: AtomicUsize,
    /// Nothing where nobody may list it.
    names: OnceLock<Option<Names>>,
    /// How these names begin, see [`begin_of`], once somebody has asked for that.
    begins: OnceLock<HashSet<String>>,
    /// Its path without links.
    real: OnceLock<String>,
}

/// What lies in a folder, by the names in lower case, because many disks do not tell them apart. Nothing where only
/// the disk knows more: for a link, and for names that differ in nothing else.
type Names = HashMap<String, Option<(String, Kind)>>;

impl Folders {
    pub fn new(root: String, walk: Reader) -> Self {
        Self {
            disk: osvfs::fs(),
            root,
            walk,
            kinds: RwLock::default(),
            known: RwLock::default(),
        }
    }

    pub fn root(&self) -> &str {
        &self.root
    }

    /// What is there, or what the link leads to that is there.
    pub fn kind(&self, full: &str) -> Kind {
        if let Some(kind) = read(&self.kinds).get(full) {
            return *kind;
        }
        if let Some(kind) = self.listed(full) {
            return kind;
        }
        let kind = match self.disk.stat(full) {
            Some(data) if data.is_dir() => Kind::Folder,
            Some(_) => Kind::File,
            None => Kind::Nothing,
        };
        *write(&self.kinds).entry(full.to_owned()).or_insert(kind)
    }

    /// The names of everything in a folder. Nothing where nobody may list it.
    pub fn names(&self, path: &str) -> Option<Vec<String>> {
        let folder = self.folder(path);
        let names = || self.seen(path).or_else(|| list(path));
        let names = folder.names.get_or_init(names).as_ref()?;
        Some(names.keys().cloned().collect())
    }

    /// Can something lie at this path, whatever its ending is? Most paths that somebody tries lead to nothing, and a folder
    /// that is listed already says so at once.
    pub fn can_have(&self, full: &str) -> bool {
        let (home, name) = (folder(full), name(full));
        // On Windows `cart.ts:notes` belongs to `cart.ts`. Nearly every path with such a sign is no path at all.
        let name = match cfg!(windows) {
            true => name.split(':').next().unwrap_or(name),
            false => name,
        };
        let Some(home) = home.filter(|_| !is_odd(name)) else {
            return true;
        };
        let folder = self.folder(home);
        let Some(Some(names)) = self.names_of(home, &folder) else {
            return true;
        };
        let begins = || names.keys().map(|name| begin_of(name)).collect();
        folder.begins.get_or_init(begins).contains(&begin_of(name))
    }

    /// Absence from a directory listing is conclusive. A failed stat can also mean lack of access.
    pub fn absent(&self, full: &str) -> bool {
        self.listed(full) == Some(Kind::Nothing)
    }

    /// The path without links, by which the compiler knows a file of a package. The same path when nothing is there.
    pub fn real(&self, full: &str) -> String {
        match self.listed(full) {
            Some(Kind::Nothing) => full.to_owned(),
            Some(_) => match folder(full) {
                Some(home) => join(&self.real_folder(home), name(full)),
                None => full.to_owned(),
            },
            None => self.disk.realpath(full),
        }
    }

    fn real_folder(&self, path: &str) -> String {
        let known = self.folder(path);
        let real = known.real.get_or_init(|| match is_below(path, &self.root) {
            true => self.real(path),
            // Nobody has to list what lies around the project, up to the root of the disk.
            false => self.disk.realpath(path),
        });
        real.clone()
    }

    fn folder(&self, path: &str) -> Arc<Folder> {
        if let Some(folder) = read(&self.known).get(path) {
            return folder.clone();
        }
        let mut known = write(&self.known);
        known.entry(path.to_owned()).or_default().clone()
    }

    /// What the list of its folder says. Nothing when the disk has to be asked: for a link, for another spelling, and
    /// while there is no list yet.
    fn listed(&self, full: &str) -> Option<Kind> {
        let (home, name) = (folder(full)?, name(full));
        if is_odd(name) {
            return None;
        }
        let folder = self.folder(home);
        let is_known = self.names_of(home, &folder).is_some();
        if !is_known && folder.asked.fetch_add(1, Ordering::Relaxed) < FEW {
            return None;
        }
        let names = folder.names.get_or_init(|| list(home)).as_ref()?;
        match names.get(&name.to_ascii_lowercase()) {
            Some(Some((spelling, kind))) if spelling == name => Some(*kind),
            Some(_) => None,
            None => Some(Kind::Nothing),
        }
    }

    /// Everything in a folder, when somebody has listed it, or the walk over the project has seen all of it.
    fn names_of<'f>(&self, path: &str, folder: &'f Folder) -> Option<&'f Option<Names>> {
        folder.names.get().or_else(|| {
            let names = self.seen(path)?;
            Some(folder.names.get_or_init(|| Some(names)))
        })
    }

    /// Everything in a folder, when the walk over the project has seen all of it.
    fn seen(&self, folder: &str) -> Option<Names> {
        let folder = is_written_plainly(folder).then(|| inside(&self.root, folder))??;
        let names = self.walk.names_in(&folder)?.into_iter();
        let kind = |is_folder| if is_folder { Kind::Folder } else { Kind::File };
        Some(by_name(
            names.map(|(name, is_folder)| (name, Some(kind(is_folder)))),
        ))
    }
}

/// A name in lower case, up to its first dot.
pub fn begin_of(name: &str) -> String {
    name.split('.').next().unwrap_or_default().to_lowercase()
}

/// Can the disk find something by this name that has another one in its list?
fn is_odd(name: &str) -> bool {
    let has_two_names = || name.contains(['~', ':']) || name.ends_with(['.', ' ']);
    // A disk can take another spelling of other letters for the same.
    matches!(name, "" | "." | "..") || !name.is_ascii() || cfg!(windows) && has_two_names()
}

/// Who writes a path in another way than all others gets the answers from the disk.
fn is_written_plainly(path: &str) -> bool {
    let is_plain = |part: &str| !matches!(part, "" | "." | "..");
    is_absolute(path) && path.split('/').skip(1).all(is_plain)
}

/// Everything in a folder, and nothing when the folder is not there.
fn list(folder: &str) -> Option<Names> {
    if !is_written_plainly(folder) {
        return None;
    }
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            let is_nothing = matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
            return is_nothing.then(Names::default);
        }
    };
    let entries = entries.map(|entry| {
        let entry = entry.ok()?;
        let kind = match entry.file_type() {
            Ok(kind) if kind.is_dir() => Some(Kind::Folder),
            Ok(kind) if !kind.is_symlink() => Some(Kind::File),
            _ => None,
        };
        Some((entry.file_name().to_string_lossy().into_owned(), kind))
    });
    let entries: Option<Vec<_>> = entries.collect();
    Some(by_name(entries?.into_iter()))
}

/// Each with what it is, or nothing when only the disk knows that.
fn by_name(entries: impl Iterator<Item = (String, Option<Kind>)>) -> Names {
    let mut names = Names::default();
    for (name, kind) in entries {
        let known = names.entry(name.to_ascii_lowercase());
        let known = known.and_modify(|known| *known = None);
        known.or_insert(kind.map(|kind| (name, kind)));
    }
    names
}

fn read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

fn write<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use oma_code_core::{Context, Limits, Root, Tools};

    use super::*;
    use crate::disk::with_slashes;

    /// Names that are there, as files, folders and links, in other spellings, and names that are not.
    const NAMES: [&str; 15] = [
        "a.ts",
        "A.ts",
        "B.ts",
        "b.ts",
        "in",
        "In",
        "in/c.ts",
        "in/no.ts",
        "ä.ts",
        "file",
        "folder",
        "folder/c.ts",
        "folder/no.ts",
        "gone",
        "no.ts",
    ];

    fn project() -> (Project, String) {
        let files = ["src/a.ts", "src/B.ts", "src/in/c.ts"];
        let project = Project::new(&files.map(|file| (file, "")));
        let root = with_slashes(project.root().path());
        #[cfg(unix)]
        for (to, name) in [("a.ts", "file"), ("in", "folder"), ("nothing", "gone")] {
            std::os::unix::fs::symlink(to, format!("{root}/src/{name}")).unwrap();
        }
        (project, root)
    }

    /// As long as nobody has listed the project, the walk has seen nothing.
    fn folders(project: &Project) -> Folders {
        let context = project.context();
        let root = with_slashes(project.root().path());
        Folders::new(root, context.reader())
    }

    /// Everybody asks after the walk over the project.
    fn after_the_walk(project: &Project) -> Folders {
        let context = project.context();
        let _ = context.files().unwrap();
        let root = with_slashes(project.root().path());
        Folders::new(root, context.reader())
    }

    fn on_the_disk(full: &str) -> Kind {
        match std::fs::metadata(full) {
            Ok(data) if data.is_dir() => Kind::Folder,
            Ok(_) => Kind::File,
            Err(_) => Kind::Nothing,
        }
    }

    #[test]
    fn a_folder_with_many_questions() {
        let (project, root) = project();
        // The same, whether somebody asks for one name or for all.
        let all = folders(&project);
        for name in NAMES.iter().chain(&NAMES) {
            let full = format!("{root}/src/{name}");
            let one = folders(&project);
            let kinds = (one.kind(&full), all.kind(&full));
            assert_eq!(kinds, (on_the_disk(&full), on_the_disk(&full)), "{name}");
        }
        let has_list = |folder: &str| {
            let folder = all.folder(&format!("{root}/{folder}"));
            matches!(folder.names.get(), Some(Some(_)))
        };
        assert!(has_list("src") && !has_list("src/other"));
        // Also for a folder that is not there, and for a file with a name in it.
        for home in ["gone", "src/a.ts"] {
            for name in ["x", "y", "z"] {
                let full = format!("{root}/{home}/{name}");
                assert_eq!(all.kind(&full), Kind::Nothing, "{full}");
            }
            assert!(has_list(home));
        }
    }

    /// What the walk has seen counts, and a folder with a link or with a file that Git ignores is asked for on the disk.
    #[test]
    fn a_folder_that_the_walk_has_seen() {
        let (project, root) = project();
        for (name, text) in [
            (".gitignore", "*.out\n/closed/\n"),
            ("plain/a.ts", ""),
            ("plain/In/c.ts", ""),
            ("half/a.ts", ""),
            ("half/b.out", ""),
            ("closed/a.ts", ""),
        ] {
            project.write(name, text);
        }
        let all = after_the_walk(&project);
        // Nobody sees this one any more where the walk has seen everything.
        project.write("plain/late.ts", "");
        for (name, kind) in [
            ("plain/a.ts", Kind::File),
            ("plain/In", Kind::Folder),
            ("plain/late.ts", Kind::Nothing),
            ("plain/In/c.ts", Kind::File),
            ("half/a.ts", Kind::File),
            ("half/b.out", Kind::File),
            ("closed/a.ts", Kind::File),
            ("gone/a.ts", Kind::Nothing),
        ] {
            assert_eq!(all.kind(&format!("{root}/{name}")), kind, "{name}");
        }
        let has_list = |folder: &str| {
            let folder = all.folder(&format!("{root}/{folder}"));
            matches!(folder.names.get(), Some(Some(_)))
        };
        assert!(has_list("plain") && has_list("plain/In"));
        assert!(!has_list("half") && !has_list("closed") && !has_list("gone"));
        let mut names = all.names(&format!("{root}/plain")).unwrap();
        names.sort();
        assert_eq!(names, ["a.ts", "in"]);
        // Everything else is as on the disk, also in other spellings.
        for name in NAMES.iter().chain(&NAMES) {
            let full = format!("{root}/src/{name}");
            assert_eq!(all.kind(&full), on_the_disk(&full), "{name}");
        }
    }

    #[test]
    fn a_list_says_that_nothing_begins_so() {
        let root = Root::open(&std::env::temp_dir()).unwrap();
        let context = Context::new(root, Tools::in_folder(""), Limits::default());
        let folders = Folders::new("/r".to_owned(), context.reader());
        let names = ["Cart.test.ts", "shop"].map(|name| (name.to_owned(), Some(Kind::File)));
        let src = folders.folder("/r/src");
        src.names.get_or_init(|| Some(by_name(names.into_iter())));
        for (name, can_have) in [
            ("Cart.test", true),
            // Another ending can be there, and some disks take small letters for the same.
            ("cart.js", true),
            ("shop", true),
            ("car", false),
            ("carts", false),
            ("test", false),
            ("Cart.test.ts:notes", true),
            ("{\"a\": 1, \"b\": 2}", false),
            // Only the disk knows which other letters are the same for it.
            ("c\u{e4}rt", true),
        ] {
            let full = format!("/r/src/{name}");
            assert_eq!(folders.can_have(&full), can_have, "{name}");
        }
        // Nobody has listed this one yet.
        assert!(folders.can_have("/r/lib/car"));
    }

    #[test]
    fn paths_without_links() {
        let (project, root) = project();
        let disk = osvfs::fs();
        let all = folders(&project);
        for name in NAMES.iter().chain(&NAMES) {
            let full = format!("{root}/src/{name}");
            let one = folders(&project);
            let real = disk.realpath(&full);
            assert_eq!((one.real(&full), all.real(&full)), (real.clone(), real));
        }
        // Around the project, too.
        for full in [&root, "/", folder(&root).unwrap()] {
            assert_eq!(all.real(full), disk.realpath(full));
        }
    }

    #[test]
    fn a_path_that_nobody_writes_so() {
        let (project, root) = project();
        let all = folders(&project);
        for path in ["src//a.ts", "src/./a.ts", "src/in/../a.ts", "src/.", "src/"] {
            let full = format!("{root}/{path}");
            for _ in 0..4 {
                assert_eq!(all.kind(&full), on_the_disk(&full), "{path}");
            }
        }
    }

    #[test]
    fn what_was_found_first_counts() {
        let (project, root) = project();
        let all = folders(&project);
        let [early, late] = ["early.ts", "late.ts"].map(|name| format!("{root}/src/{name}"));
        assert_eq!(all.kind(&early), Kind::Nothing);
        for name in ["src/early.ts", "src/late.ts"] {
            project.write(name, "");
        }
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..4 {
                        assert_eq!(all.kind(&early), Kind::Nothing);
                        assert_eq!(all.kind(&late), Kind::File);
                    }
                });
            }
        });
    }
}
