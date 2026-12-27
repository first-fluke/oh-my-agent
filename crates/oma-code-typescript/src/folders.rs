//! What lies where on the disk. What somebody has looked up once stays as it was for the whole question.
//!
//! Whoever looks for a module asks for many names in the same few folders, and the compiler does so for every import.
//! So a folder is listed as soon as it has been asked a few times, and from then on its list answers.

use std::io::ErrorKind;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use rustc_hash::FxHashMap as HashMap;
use tsrs_vfs::{FS, osvfs};

use crate::disk::{folder, is_absolute, is_below, join, name};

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
    /// What the disk has said about single paths.
    kinds: RwLock<HashMap<String, Kind>>,
    known: RwLock<HashMap<String, Arc<Folder>>>,
}

#[derive(Default)]
struct Folder {
    asked: AtomicUsize,
    /// Nothing where nobody may list it.
    names: OnceLock<Option<Names>>,
    /// Its path without links.
    real: OnceLock<String>,
}

/// What lies in a folder, by the names in lower case, because many disks do not tell them apart. Nothing where only
/// the disk knows more: for a link, and for names that differ in nothing else.
type Names = HashMap<String, Option<(String, Kind)>>;

impl Folders {
    pub fn new(root: String) -> Self {
        Self {
            disk: osvfs::fs(),
            root,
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
        let names = folder.names.get_or_init(|| list(path)).as_ref()?;
        Some(names.keys().cloned().collect())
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
        if folder.names.get().is_none() && folder.asked.fetch_add(1, Ordering::Relaxed) < FEW {
            return None;
        }
        let names = folder.names.get_or_init(|| list(home)).as_ref()?;
        match names.get(&name.to_ascii_lowercase()) {
            Some(Some((spelling, kind))) if spelling == name => Some(*kind),
            Some(_) => None,
            None => Some(Kind::Nothing),
        }
    }
}

/// Can the disk find something by this name that has another one in its list?
fn is_odd(name: &str) -> bool {
    let has_two_names = || name.contains(['~', ':']) || name.ends_with(['.', ' ']);
    // A disk can take another spelling of other letters for the same.
    matches!(name, "" | "." | "..") || !name.is_ascii() || cfg!(windows) && has_two_names()
}

/// Everything in a folder, and nothing when the folder is not there.
fn list(folder: &str) -> Option<Names> {
    // Who writes a path in another way than all others gets the answers from the disk.
    let is_plain = |part: &str| !matches!(part, "" | "." | "..");
    if !is_absolute(folder) || !folder.split('/').skip(1).all(is_plain) {
        return None;
    }
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            let is_nothing = matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
            return is_nothing.then(Names::default);
        }
    };
    let mut names = Names::default();
    for entry in entries {
        let entry = entry.ok()?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = match entry.file_type() {
            Ok(kind) if kind.is_dir() => Some(Kind::Folder),
            Ok(kind) if !kind.is_symlink() => Some(Kind::File),
            _ => None,
        };
        let known = names.entry(name.to_ascii_lowercase());
        let known = known.and_modify(|known| *known = None);
        known.or_insert(kind.map(|kind| (name, kind)));
    }
    Some(names)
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

    fn on_the_disk(full: &str) -> Kind {
        match std::fs::metadata(full) {
            Ok(data) if data.is_dir() => Kind::Folder,
            Ok(_) => Kind::File,
            Err(_) => Kind::Nothing,
        }
    }

    #[test]
    fn a_folder_with_many_questions() {
        let (_project, root) = project();
        // The same, whether somebody asks for one name or for all.
        let all = Folders::new(root.clone());
        for name in NAMES.iter().chain(&NAMES) {
            let full = format!("{root}/src/{name}");
            let one = Folders::new(root.clone());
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

    #[test]
    fn paths_without_links() {
        let (_project, root) = project();
        let disk = osvfs::fs();
        let all = Folders::new(root.clone());
        for name in NAMES.iter().chain(&NAMES) {
            let full = format!("{root}/src/{name}");
            let one = Folders::new(root.clone());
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
        let (_project, root) = project();
        let all = Folders::new(root.clone());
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
        let all = Folders::new(root.clone());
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
