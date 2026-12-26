//! The folder in which the analysis server keeps its state: above all its cache, with what it has learned about files.
//!
//! When a server starts it looks at every file of the cache, and removes the oldest if all of them need more than 4 GB.
//! With a few apps these are 20,000 files, and for a small question that is most of the work. So most servers get a view
//! of the cache: a folder of ours with a link to each folder in it, which nobody can list. Then there is nothing to look
//! at, and what a server reads and writes by its name lies in the cache all the same.

use std::hash::{BuildHasher, RandomState};
use std::path::PathBuf;
use std::{env, fs};

use oma_code_core::own_folder;

/// The variable that names another folder than the usual one.
pub const NAMED: &str = "ANALYZER_STATE_LOCATION_OVERRIDE";

/// The cache in such a folder.
const CACHE: &str = ".analysis-driver";

/// The version whose servers can work with a view. An older one does not say when it has written everything, and a newer
/// one can keep its cache in another way: there is one in a single file already, behind an option.
const VERSION: (u32, u32) = (3, 14);

/// One of so many servers gets the cache itself and tidies it up.
const TIDY: u64 = 32;

/// Where a server has its state.
#[derive(Debug)]
pub struct State {
    folder: PathBuf,
    is_view: bool,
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
        let itself = State {
            folder: named.or_else(usual)?,
            is_view: false,
        };
        if version != VERSION {
            return Some(itself);
        }
        let own = own_folder().ok();
        let view = own.and_then(|own| view::of(&itself.cache(), &own));
        match view {
            Some(view) if RandomState::new().hash_one(()).is_multiple_of(TIDY) => {
                view::tidy(&view.cache());
                Some(itself)
            }
            view => Some(view.unwrap_or(itself)),
        }
    }

    pub fn folder(&self) -> &PathBuf {
        &self.folder
    }

    /// The folder of the cache.
    pub fn cache(&self) -> PathBuf {
        self.folder.join(CACHE)
    }

    pub fn is_view(&self) -> bool {
        self.is_view
    }

    /// Can a server write into its cache now?
    pub fn is_writable(&self) -> bool {
        let file = self
            .cache()
            .join(format!("oma-code-{}", std::process::id()));
        fs::write(&file, "")
            .and_then(|()| fs::remove_file(&file))
            .is_ok()
    }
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
    use std::time::Duration;

    use super::{CACHE, State};

    /// No server writes at one file for so long.
    const LONG: Duration = Duration::from_secs(60 * 60);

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
        can_write(&view, cache).then_some(State {
            folder,
            is_view: true,
        })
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
            let file = entry.metadata().ok().filter(|entry| entry.is_file());
            let written = file.and_then(|file| file.modified().ok()?.elapsed().ok());
            written.is_some_and(|since| since > LONG)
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
                of(&self.cache(), &self.own()).map(|state| state.cache())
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
            let state = State {
                folder,
                is_view: false,
            };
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
            let view = state.cache();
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
