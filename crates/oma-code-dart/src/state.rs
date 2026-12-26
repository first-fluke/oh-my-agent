//! The folder in which the analysis server keeps its state: above all its cache, with what it has learned about files.
//!
//! When a server starts it looks at every file of the cache, and removes the oldest if all of them need more than 4 GB.
//! With a few apps these are 20,000 files, and for a small question that is most of the work. So most servers get a view
//! of the cache: a folder of ours with a link to each folder in it, which nobody can list. Then there is nothing to look
//! at, and what a server reads and writes by its name lies in the cache all the same.
//!
//! From Dart 3.15 on the cache is one large file. A server that may not write into it does not read it either, and
//! learns everything anew for every question. So in a sandbox it gets a copy, where that costs nothing: on a Mac.

use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs};

use oma_code_core::{clone_file, own_folder};

/// The variable that names another folder than the usual one.
pub const NAMED: &str = "ANALYZER_STATE_LOCATION_OVERRIDE";

/// The cache in such a folder, with many files or with one.
const CACHE: &str = ".analysis-driver";
const NEWER_CACHE: &str = ".analysis-cache";

/// The version whose servers can work with a view. An older one does not say when it has written everything, and a newer
/// one has the cache in one file.
const VERSION: (u32, u32) = (3, 14);

/// One of so many servers gets the cache itself and tidies it up.
const TIDY: u64 = 32;

/// No question takes so long, and no server writes at one file for so long.
const LONG: Duration = Duration::from_secs(60 * 60);

/// Where a server has its state.
#[derive(Debug)]
pub struct State {
    folder: PathBuf,
    cache: PathBuf,
    kind: Kind,
}

#[derive(Debug, PartialEq, Eq)]
enum Kind {
    /// What the server uses by itself, as every editor does.
    Usual,
    View,
    /// It is gone with this value.
    Copy,
}

impl Drop for State {
    fn drop(&mut self) {
        if self.kind == Kind::Copy {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }
}

impl State {
    /// For a server that starts now, from an SDK of this version.
    pub fn of(version: (u32, u32)) -> Option<Self> {
        let named = env::var_os(NAMED).map(PathBuf::from);
        let home = if cfg!(windows) {
            "LOCALAPPDATA"
        } else {
            "HOME"
        };
        let usual = || Some(PathBuf::from(env::var_os(home)?).join(".dartServer"));
        let folder = named.or_else(usual)?;
        Some(Self::within(folder, own_folder().ok(), version))
    }

    /// The same with this folder, and one of ours beside it.
    fn within(folder: PathBuf, own: Option<PathBuf>, version: (u32, u32)) -> Self {
        let is_newer = version > VERSION;
        let cache = if is_newer { NEWER_CACHE } else { CACHE };
        let itself = State::new(folder, cache, Kind::Usual);
        let Some(own) = own.filter(|_| version >= VERSION) else {
            return itself;
        };
        if is_newer {
            let copy = (!itself.is_writable()).then(|| copy_of(&itself.cache, &own));
            return copy.flatten().unwrap_or(itself);
        }
        match view::of(&itself.cache, &own) {
            Some(view) if RandomState::new().hash_one(()).is_multiple_of(TIDY) => {
                view::tidy(&view.cache);
                itself
            }
            view => view.unwrap_or(itself),
        }
    }

    fn new(folder: PathBuf, cache: &str, kind: Kind) -> Self {
        State {
            cache: folder.join(cache),
            folder,
            kind,
        }
    }

    /// Another folder than the one that the server uses by itself.
    pub fn other_folder(&self) -> Option<&Path> {
        (self.kind != Kind::Usual).then_some(self.folder.as_path())
    }

    /// The folder of the cache.
    pub fn cache(&self) -> &Path {
        &self.cache
    }

    pub fn is_view(&self) -> bool {
        self.kind == Kind::View
    }

    pub fn is_copy(&self) -> bool {
        self.kind == Kind::Copy
    }

    /// Can a server write into its cache now?
    pub fn is_writable(&self) -> bool {
        let file = self.cache.join(format!("oma-code-{}", std::process::id()));
        fs::write(&file, "")
            .and_then(|()| fs::remove_file(&file))
            .is_ok()
    }
}

/// A copy of a cache that we may only read, in a folder of ours. The disk of a Mac keeps only once what is the same in
/// both, so it takes neither time nor room. Nothing on other disks, or when there is no cache yet.
fn copy_of(cache: &Path, own: &Path) -> Option<State> {
    // Usually one, but a newer server can keep it in another form.
    let mut files = fs::read_dir(cache).ok()?.flatten().peekable();
    files.peek()?;

    let copies = own.join("dart/copies");
    // Those of questions that somebody has ended.
    for left in fs::read_dir(&copies).into_iter().flatten().flatten() {
        if is_older(&left.path(), LONG) {
            let _ = fs::remove_dir_all(left.path());
        }
    }

    let folder = copies.join(format!("{:016x}", RandomState::new().hash_one(())));
    let copy = State::new(folder, NEWER_CACHE, Kind::Copy);
    fs::create_dir_all(&copy.cache).ok()?;
    for file in files {
        clone_file(&file.path(), &copy.cache.join(file.file_name())).ok()?;
    }
    Some(copy)
}

/// Has nobody written to it for so long?
fn is_older(path: &Path, long: Duration) -> bool {
    let written = path.metadata().and_then(|there| there.modified());
    let since = written.ok().and_then(|written| written.elapsed().ok());
    since.is_some_and(|since| since > long)
}

#[cfg(unix)]
mod view {
    use std::collections::HashSet;
    use std::ffi::OsStr;
    use std::fs::{self, DirEntry, Permissions};
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::io::ErrorKind;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;

    use super::{CACHE, Kind, LONG, State, is_older};

    /// A file lies in the folder that has the first two digits of its name.
    fn folders() -> impl Iterator<Item = String> {
        (0..=u8::MAX).map(|number| format!("{number:02x}"))
    }

    /// A view of this cache in a folder of ours, the same one for every server. Nothing when it would not help or not
    /// work.
    pub fn of(cache: &Path, own: &Path) -> Option<State> {
        // One that does not have all its folders yet is small, and the server makes those that it lacks.
        let there = fs::read_dir(cache).ok()?.flatten();
        let there: HashSet<_> = there.map(|entry| entry.file_name()).collect();
        let is_whole = folders().all(|name| there.contains(OsStr::new(&name)));
        if !is_whole || !cache.is_absolute() {
            return None;
        }

        let mut number = DefaultHasher::new();
        cache.hash(&mut number);
        let folder = own.join("dart").join(format!("{:016x}", number.finish()));
        let view = folder.join(CACHE);
        fs::create_dir_all(&view).ok()?;
        fs::set_permissions(&view, Permissions::from_mode(0o300)).ok()?;
        // Root can list everything.
        if fs::read_dir(&view).is_ok() {
            return None;
        }
        for name in folders() {
            let (link, folder) = (view.join(&name), cache.join(&name));
            match fs::read_link(&link) {
                Ok(leads_to) if leads_to == folder => continue,
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                // Somebody has tidied up the temporary folder, and a server has made this folder itself.
                _ => drop(fs::remove_dir_all(&link)),
            }
            match symlink(&folder, &link) {
                // Another process makes them just now.
                Err(error) if error.kind() != ErrorKind::AlreadyExists => return None,
                _ => {}
            }
        }
        can_write(&view, cache).then(|| State::new(folder, CACHE, Kind::View))
    }

    /// Does this work what a server does with each file? It writes it into the view and then moves it into the cache.
    /// When the two lie on different disks, or a sandbox protects the cache, everything would stay in the view.
    fn can_write(view: &Path, cache: &Path) -> bool {
        let name = format!("oma-code-{}", std::process::id());
        let (here, there) = (view.join(&name), cache.join(&name));
        let moved = fs::write(&here, "").and_then(|()| fs::rename(&here, &there));
        let _ = fs::remove_file(if moved.is_ok() { there } else { here });
        moved.is_ok()
    }

    /// Removes the files at which a server was ended while it wrote them. In the cache the next server finds them, but
    /// nobody does in a view.
    pub fn tidy(view: &Path) {
        // Until the next question takes this right away again.
        let _ = fs::set_permissions(view, Permissions::from_mode(0o700));
        let is_left = |entry: &DirEntry| {
            entry.file_type().is_ok_and(|kind| kind.is_file()) && is_older(&entry.path(), LONG)
        };
        let entries = fs::read_dir(view).into_iter().flatten().flatten();
        for left in entries.filter(is_left) {
            let _ = fs::remove_file(left.path());
        }
    }

    #[cfg(test)]
    mod tests {
        use std::path::PathBuf;
        use std::time::SystemTime;

        use oma_code_core::testing::Project;

        use super::*;
        use crate::analyzer::Analyzer;
        use crate::paths;
        use crate::sdk::Sdk;
        use crate::state::VERSION;

        /// A cache with all its folders and one file, and beside it a folder of ours.
        struct Folders {
            project: Project,
        }

        impl Folders {
            fn new() -> Self {
                let project = Project::new(&[("cache/0a/0abc", "one"), ("own/gate", "")]);
                let folders = Self { project };
                for name in super::folders() {
                    fs::create_dir_all(folders.cache().join(name)).unwrap();
                }
                folders
            }

            fn cache(&self) -> PathBuf {
                self.project.root().path().join("cache")
            }

            fn own(&self) -> PathBuf {
                self.project.root().path().join("own")
            }

            /// Nothing when root runs the tests.
            fn view(&self) -> Option<PathBuf> {
                of(&self.cache(), &self.own()).map(|state| state.cache().to_owned())
            }

            /// How many files are in the cache.
            fn files(&self) -> usize {
                let files = |name| fs::read_dir(self.cache().join(name)).unwrap().count();
                super::folders().map(files).sum()
            }
        }

        impl Drop for Folders {
            /// Nobody could remove a folder that he cannot list.
            fn drop(&mut self) {
                for one in fs::read_dir(self.own().join("dart")).into_iter().flatten() {
                    list(&one.unwrap().path().join(CACHE));
                }
            }
        }

        fn list(view: &Path) -> Vec<String> {
            let _ = fs::set_permissions(view, Permissions::from_mode(0o700));
            let names = fs::read_dir(view).into_iter().flatten().flatten();
            let names = names.map(|entry| entry.file_name().into_string().unwrap());
            names.collect()
        }

        #[test]
        fn a_cache_that_nobody_can_list() {
            let folders = Folders::new();
            let Some(view) = folders.view() else { return };
            assert!(fs::read_dir(&view).is_err());
            assert_eq!(fs::read_to_string(view.join("0a/0abc")).unwrap(), "one");
            // So a server writes a file.
            fs::write(view.join("ffee-temp-7"), "two").unwrap();
            fs::rename(view.join("ffee-temp-7"), view.join("ff/ffee")).unwrap();
            let written = fs::read_to_string(folders.cache().join("ff/ffee"));
            assert_eq!(written.unwrap(), "two");

            // It is the same for the next question, and nothing else was left in the two.
            assert_eq!(folders.view().as_ref(), Some(&view));
            assert_eq!(list(&view).len(), 256);
            assert_eq!(fs::read_dir(folders.cache()).unwrap().count(), 256);
            // Somebody else can list it now, until the next question.
            assert_eq!(folders.view().as_ref(), Some(&view));
            assert!(fs::read_dir(&view).is_err());
        }

        #[test]
        fn a_cache_without_a_view() {
            let folders = Folders::new();
            assert!(of(&folders.own().join("nothing"), &folders.own()).is_none());
            // Nobody may write into the cache, as in a sandbox.
            let allow = |mode| fs::set_permissions(folders.cache(), Permissions::from_mode(mode));
            allow(0o500).unwrap();
            assert_eq!(folders.view(), None);
            allow(0o700).unwrap();
            fs::remove_dir(folders.cache().join("0b")).unwrap();
            assert_eq!(folders.view(), None);
        }

        #[test]
        fn a_cache_that_nobody_can_write() {
            let project = Project::new(&[(".analysis-driver/gate", "")]);
            let folder = project.root().path().to_owned();
            let state = State::new(folder, CACHE, Kind::Usual);
            let files = || fs::read_dir(state.cache()).unwrap().count();
            assert!(state.is_writable());
            assert_eq!(files(), 1);
            let allow = |mode| fs::set_permissions(state.cache(), Permissions::from_mode(mode));
            allow(0o500).unwrap();
            // Root can write everywhere.
            let is_root = fs::write(state.cache().join("other"), "").is_ok();
            assert_eq!(state.is_writable(), is_root);
            allow(0o700).unwrap();
        }

        /// The system removes old files from the temporary folder, and links as well.
        #[test]
        fn a_link_that_is_gone() {
            let folders = Folders::new();
            let Some(view) = folders.view() else { return };
            for name in ["0a", "0b"] {
                fs::remove_file(view.join(name)).unwrap();
            }
            // A server had to make a folder in its place.
            fs::create_dir(view.join("0b")).unwrap();
            fs::write(view.join("0b/0bcd"), "").unwrap();
            assert_eq!(folders.view().as_ref(), Some(&view));
            assert_eq!(fs::read_to_string(view.join("0a/0abc")).unwrap(), "one");
            assert_eq!(folders.files(), 1);
            fs::write(view.join("0b/0bcd"), "").unwrap();
            assert_eq!(folders.files(), 2);
        }

        #[test]
        fn files_of_a_server_that_was_ended() {
            let folders = Folders::new();
            let Some(view) = folders.view() else { return };
            for (name, age) in [("0abc-temp-7", 2 * LONG), ("0abc-temp-8", LONG / 2)] {
                fs::write(view.join(name), "").unwrap();
                let file = fs::File::options().write(true).open(view.join(name));
                file.unwrap().set_modified(SystemTime::now() - age).unwrap();
            }
            tidy(&view);
            assert!(!view.join("0abc-temp-7").exists());
            assert!(view.join("0abc-temp-8").exists());
            assert_eq!(list(&view).len(), 257);
            assert_eq!(folders.files(), 1);
        }

        #[test]
        fn a_server_writes_into_the_cache() {
            let folders = Folders::new();
            let project = Project::new(&[("a.dart", "int a = '';\n")]);
            let context = project.context();
            let sdk = Sdk::of(&context).unwrap();
            let state = of(&folders.cache(), &folders.own());
            let Some(state) = state.filter(|_| sdk.number() == VERSION) else {
                return;
            };
            let view = state.cache().to_owned();
            let mut analyzer = Analyzer::start(&context, &sdk, Some(state)).unwrap();
            let folder = paths::from_system(project.root().path());
            analyzer.set_roots(&[&folder]).unwrap();
            let said = analyzer.check(&[&paths::join(&folder, "a.dart")]).unwrap();
            assert_eq!(said[0].as_ref().map(Vec::len), Ok(1));
            analyzer.write_all();
            assert!(folders.files() > 1);
            assert_eq!(list(&view).len(), 256);
        }
    }
}

/// It takes special rights to make a link.
#[cfg(not(unix))]
mod view {
    use std::path::Path;

    use super::State;

    pub fn of(_: &Path, _: &Path) -> Option<State> {
        None
    }

    pub fn tidy(_: &Path) {}
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;
    use std::time::SystemTime;

    use oma_code_core::testing::Project;

    use super::*;
    use crate::analyzer::Analyzer;
    use crate::paths;
    use crate::sdk::Sdk;

    /// A folder for the server and one of ours. What the server has in its own can be closed, as in a sandbox.
    struct Folders {
        project: Project,
    }

    impl Folders {
        fn new() -> Self {
            let project =
                Project::new(&[("state/.analysis-cache/v1.bin", "one"), ("own/gate", "")]);
            Self { project }
        }

        fn at(&self, path: &str) -> PathBuf {
            self.project.root().path().join(path)
        }

        /// Without an effect when root runs the tests.
        fn allow(&self, mode: u32) {
            let cache = self.at("state").join(NEWER_CACHE);
            fs::set_permissions(cache, Permissions::from_mode(mode)).unwrap();
        }

        fn state(&self, version: (u32, u32)) -> State {
            State::within(self.at("state"), Some(self.at("own")), version)
        }
    }

    #[test]
    fn a_copy_of_the_cache() {
        let folders = Folders::new();
        let newer = (VERSION.0, VERSION.1 + 1);
        assert_eq!(folders.state(newer).other_folder(), None);
        folders.allow(0o500);
        // Somebody has ended these questions.
        for (name, age) in [("before", 2 * LONG), ("now", LONG / 2)] {
            let left = folders.at("own/dart/copies").join(name);
            fs::create_dir_all(&left).unwrap();
            let left = fs::File::open(left).unwrap();
            left.set_modified(SystemTime::now() - age).unwrap();
        }
        assert_eq!(folders.state(VERSION).other_folder(), None);
        let state = folders.state(newer);
        folders.allow(0o700);
        let Some(folder) = state.other_folder().map(Path::to_owned) else {
            return;
        };
        assert!(state.is_copy() && state.is_writable());
        let left = |name| folders.at("own/dart/copies").join(name).exists();
        assert!(!left("before") && left("now"));

        // What the server does with it changes nothing else, and it is gone with the question.
        let file = state.cache().join("v1.bin");
        assert_eq!(fs::read_to_string(&file).unwrap(), "one");
        fs::write(&file, "two").unwrap();
        drop(state);
        assert!(!folder.exists());
        let cache = folders.at("state").join(NEWER_CACHE);
        assert_eq!(fs::read_to_string(cache.join("v1.bin")).unwrap(), "one");

        // Nothing is there to copy.
        fs::remove_file(cache.join("v1.bin")).unwrap();
        folders.allow(0o500);
        assert_eq!(folders.state(newer).other_folder(), None);
        folders.allow(0o700);
    }

    /// Only with an SDK that has its cache in one file.
    #[test]
    fn a_server_with_a_copy() {
        let folders = Folders::new();
        let project = Project::new(&[("a.dart", "int a = '';\n")]);
        let context = project.context();
        let sdk = Sdk::of(&context).unwrap();
        if sdk.number() <= VERSION {
            return;
        }
        let root = paths::from_system(project.root().path());
        fs::remove_file(folders.at("state").join(NEWER_CACHE).join("v1.bin")).unwrap();
        let said = |state: State| {
            let files = fs::read_dir(state.cache()).unwrap().count();
            let mut analyzer = Analyzer::start(&context, &sdk, Some(state)).unwrap();
            analyzer.set_roots(&[&root]).unwrap();
            let said = analyzer.check(&[&paths::join(&root, "a.dart")]).unwrap();
            analyzer.write_all();
            (files, said[0].as_ref().map(Vec::len).unwrap())
        };
        // The first one has the folder for itself, and writes its cache there.
        let first = State::new(folders.at("state"), NEWER_CACHE, Kind::View);
        assert_eq!(said(first), (0, 1));
        folders.allow(0o500);
        let state = folders.state(sdk.number());
        folders.allow(0o700);
        if state.is_copy() {
            assert_eq!(said(state), (1, 1));
        }
    }
}
