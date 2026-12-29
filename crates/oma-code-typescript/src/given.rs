//! The files as the compiler finds them: those on the disk, and in front of them what the question knows better.

use std::mem;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::SystemTime;

use oma_code_core::{Context, Reader};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde_json::Value;
use tsrs_vfs::{Entries, FS, FileInfo, osvfs};

use crate::config::{Leads, Options};
use crate::disk::{folder, inside, is_below, join, name};
use crate::folders::{Folders, Kind};
use crate::graph::{has_code, has_only_declarations};
use crate::program::key_of;

/// So much text of the repository stays when somebody looks into it. In a small project the compiler reads the same files next, and a
/// generated part of it can have thousands of tiny ones.
const MOST_KEPT: usize = 4 << 20;

/// The files of a question. The compiler asks for them from several threads.
pub struct Files {
    disk: &'static dyn FS,
    /// The same for everybody in this question, and so are the texts: an edit in the meantime moves no place.
    folders: Arc<Folders>,
    texts: Reader,
    /// So much text stays only because somebody has looked into it.
    kept: AtomicUsize,
    given: RwLock<Given>,
    /// See [`Files::moves`].
    moves: AtomicUsize,
    /// The files of packages that counted as empty since somebody has asked.
    emptied: Mutex<Vec<String>>,
}

/// What is not as on the disk.
#[derive(Default)]
struct Given {
    /// Texts that count in place of those on the disk, by the keys of their files.
    texts: HashMap<String, String>,
    /// The keys of files that are on the disk and count as not there.
    hidden: HashSet<String>,
    /// The texts of files that are not on the disk, by their paths.
    made: HashMap<String, String>,
    /// What a load writes for itself. The next one has its own.
    written: Written,
    /// Does the code of packages count as empty?
    has_empty_packages: bool,
}

impl Given {
    /// A file that is only here.
    fn only_here(&self, path: &str) -> Option<&String> {
        let written = self.written.texts.get(path);
        written.or_else(|| self.made.get(path))
    }
}

/// Files that are not on the disk.
#[derive(Default)]
pub struct Written {
    /// Their texts, by their paths.
    pub texts: HashMap<String, String>,
    /// Where import paths lead for the configs among them. In a large repository that is too much to write it into each.
    paths: HashMap<String, Leads>,
}

impl Written {
    /// Adds a config with these options.
    pub fn config(&mut self, path: &str, mut config: Value, options: Options) {
        config["compilerOptions"] = options.others.into();
        self.texts.insert(path.to_owned(), config.to_string());
        let paths = options.paths.map(|paths| (path.to_owned(), paths));
        self.paths.extend(paths);
    }
}

impl Files {
    pub fn new(context: &Context, folders: &Arc<Folders>) -> Self {
        Self {
            disk: osvfs::fs(),
            folders: folders.clone(),
            texts: context.reader(),
            kept: AtomicUsize::default(),
            given: RwLock::default(),
            moves: AtomicUsize::default(),
            emptied: Mutex::default(),
        }
    }

    pub fn root(&self) -> &str {
        self.folders.root()
    }

    /// Does the disk tell `A.ts` from `a.ts`?
    pub fn is_exact(&self) -> bool {
        self.disk.use_case_sensitive_file_names()
    }

    /// From the next load on, this file has another text than on the disk. It need not be there.
    pub fn write(&self, path: &str, text: &str) {
        let mut given = self.change();
        let is_new = if self.folders.kind(path) == Kind::File {
            let key = key_of(path, self.is_exact());
            given.texts.insert(key.clone(), text.to_owned());
            given.hidden.remove(&key)
        } else {
            let known = given.made.insert(path.to_owned(), text.to_owned());
            known.is_none()
        };
        // Where the imports of others lead stands in a `package.json` or a config, whatever that is called, but never in code.
        let is_move = is_new || !has_code(path) && !has_only_declarations(path);
        self.moves
            .fetch_add(usize::from(is_move), Ordering::Relaxed);
    }

    /// From the next load on, this file is not there.
    pub fn hide(&self, path: &str) {
        let mut given = self.change();
        let was_made = given.made.remove(path).is_some();
        let is_there = self.folders.kind(path) == Kind::File;
        let is_gone = is_there && given.hidden.insert(key_of(path, self.is_exact()));
        self.moves
            .fetch_add(usize::from(was_made || is_gone), Ordering::Relaxed);
    }

    /// As long as this stays the same, every import leads where it did: since then no file has come or gone, and none that says where
    /// imports lead has another text.
    pub fn moves(&self) -> usize {
        self.moves.load(Ordering::Relaxed)
    }

    fn is_hidden(&self, path: &str) -> bool {
        let given = self.given();
        !given.hidden.is_empty() && given.hidden.contains(&key_of(path, self.is_exact()))
    }

    /// What the next load has written for itself, and whether the code of packages counts as empty for it.
    pub fn prepare(&self, written: Written, has_empty_packages: bool) {
        let mut given = self.change();
        given.written = written;
        given.has_empty_packages = has_empty_packages;
    }

    /// Where import paths lead for a config, when that counts more than what it says itself.
    pub fn paths(&self, config: &str) -> Option<Leads> {
        self.given().written.paths.get(config).cloned()
    }

    /// The files of packages that counted as empty since the last call.
    pub fn emptied(&self) -> Vec<String> {
        mem::take(&mut *lock(&self.emptied))
    }

    fn given(&self) -> RwLockReadGuard<'_, Given> {
        self.given.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self) -> RwLockWriteGuard<'_, Given> {
        self.given.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// Does the question know this file better than the disk?
    pub fn is_told(&self, path: &str) -> bool {
        let given = self.given();
        let key = || key_of(path, self.is_exact());
        given.only_here(path).is_some()
            || !given.texts.is_empty() && given.texts.contains_key(&key())
            || !given.hidden.is_empty() && given.hidden.contains(&key())
    }

    /// Somebody is going to look into so many files.
    pub fn expect(&self, files: usize) {
        self.texts.expect(files);
    }

    /// What `look` finds in the text of a file. Only the first ones stay: a large project has more text than there is memory. For
    /// `room` see [`Reader::look`].
    pub fn look<T>(&self, path: &str, room: &mut Vec<u8>, look: impl Fn(&str) -> T) -> Option<T> {
        let is_ours = !path.contains("/node_modules/") && !self.is_told(path);
        let ours = inside(self.root(), path).filter(|_| is_ours);
        let found = ours.map(|path| {
            if self.kept.load(Ordering::Relaxed) >= MOST_KEPT {
                return self.texts.look(&path, room, |text| look(text.as_str()));
            }
            let text = self.texts.read(&path)?;
            let text = text.as_str();
            self.kept.fetch_add(text.len(), Ordering::Relaxed);
            Ok(look(text))
        });
        let found = found.and_then(Result::ok);
        found.or_else(|| self.read_file(path).map(|text| look(&text)))
    }

    /// Our text for a file. Nothing when the compiler shall read it by itself.
    fn text(&self, path: &str) -> Option<String> {
        let given = self.given();
        let other = || given.texts.get(&key_of(path, self.is_exact()));
        if let Some(text) = given.only_here(path).or_else(other) {
            return Some(text.clone());
        }
        if path.contains("/node_modules/") {
            let is_code = [".ts", ".tsx", ".mts", ".cts"];
            let is_code = is_code.iter().any(|ending| path.ends_with(ending));
            return (given.has_empty_packages && is_code).then(|| {
                lock(&self.emptied).push(path.to_owned());
                String::new()
            });
        }
        let text = self.texts.read(&inside(self.root(), path)?);
        text.ok().map(|text| text.as_str().to_owned())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl FS for Files {
    fn read_file(&self, path: &str) -> Option<String> {
        if self.is_hidden(path) {
            return None;
        }
        self.text(path).or_else(|| self.disk.read_file(path))
    }

    fn file_exists(&self, path: &str) -> bool {
        let is_made = self.given().only_here(path).is_some();
        is_made || self.folders.kind(path) == Kind::File && !self.is_hidden(path)
    }

    fn realpath(&self, path: &str) -> String {
        match self.given().only_here(path) {
            Some(_) => path.to_owned(),
            None => self.folders.real(path),
        }
    }

    fn use_case_sensitive_file_names(&self) -> bool {
        self.is_exact()
    }

    fn directory_exists(&self, path: &str) -> bool {
        let given = self.given();
        let mut made = given.made.keys();
        made.any(|file| is_below(file, path)) || self.folders.kind(path) == Kind::Folder
    }

    fn get_accessible_entries(&self, path: &str) -> Entries {
        let mut entries = self.disk.get_accessible_entries(path);
        let is_there = |name: &String| !self.is_hidden(&join(path, name));
        entries.files.retain(is_there);
        let given = self.given();
        let made = given.made.keys();
        let made = made.filter(|file| folder(file) == Some(path));
        entries.files.extend(made.map(|file| name(file).to_owned()));
        entries
    }

    fn stat(&self, path: &str) -> Option<FileInfo> {
        self.disk.stat(path)
    }

    // A question changes nothing.

    fn write_file(&self, path: &str, _: &str) -> Result<(), String> {
        Err(format!("{path} stays as it is"))
    }

    fn append_file(&self, path: &str, _: &str) -> Result<(), String> {
        Err(format!("{path} stays as it is"))
    }

    fn remove(&self, path: &str) -> Result<(), String> {
        Err(format!("{path} stays where it is"))
    }

    fn chtimes(&self, path: &str, _: SystemTime, _: SystemTime) -> Result<(), String> {
        Err(format!("{path} stays as it is"))
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::ProjectPath;
    use oma_code_core::testing::Project;

    use super::*;
    use crate::disk::Disk;

    #[test]
    fn what_the_question_knows_better() {
        let project = Project::new(&[("src/a.ts", "old"), ("src/b.ts", "b")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Files::new(&context, disk.folders());
        let at = |path: &str| join(disk.root(), path);
        let read = |path: &str| files.read_file(&at(path));
        files.write(&at("src/a.ts"), "new");
        files.write(&at("new/c.ts"), "c");
        let config = "tsconfig.oma1.json";
        let mut written = Written::default();
        written.texts.insert(at(config), "{}".to_owned());
        files.prepare(written, false);
        let texts = ["src/a.ts", "src/b.ts", "new/c.ts", config, "src/no.ts"].map(read);
        let expected = [Some("new"), Some("b"), Some("c"), Some("{}"), None];
        assert_eq!(texts.each_ref().map(Option::as_deref), expected);
        for path in ["src/a.ts", "src/b.ts", "new/c.ts", config] {
            assert!(files.file_exists(&at(path)), "{path}");
            assert_eq!(files.realpath(&at(path)), at(path));
        }
        assert!(files.directory_exists(&at("new")) && files.directory_exists(&at("src")));
        assert!(!files.directory_exists(&at("ne")) && !files.file_exists(&at("src/no.ts")));
        assert_eq!(files.get_accessible_entries(&at("new")).files, ["c.ts"]);
        // The next load has files of its own.
        files.prepare(Written::default(), false);
        assert!(!files.file_exists(&at(config)) && read(config).is_none());
        assert_eq!(read("new/c.ts").as_deref(), Some("c"));
    }

    #[test]
    fn a_file_that_comes_and_goes() {
        let project = Project::new(&[("src/a.ts", "a"), ("src/b.ts", "b")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Files::new(&context, disk.folders());
        let at = |path: &str| join(disk.root(), path);
        let there = || {
            let mut names = files.get_accessible_entries(&at("src")).files;
            names.sort();
            for name in ["a.ts", "b.ts", "c.ts"] {
                let (path, is_there) =
                    (at(&format!("src/{name}")), names.contains(&name.to_owned()));
                assert_eq!(files.file_exists(&path), is_there, "{name}");
                assert_eq!(files.read_file(&path).is_some(), is_there, "{name}");
            }
            names
        };
        assert_eq!(there(), ["a.ts", "b.ts"]);
        // What the question gives is there or not, whatever the disk has.
        files.write(&at("src/c.ts"), "c");
        files.hide(&at("src/a.ts"));
        assert_eq!(there(), ["b.ts", "c.ts"]);
        files.hide(&at("src/c.ts"));
        files.write(&at("src/a.ts"), "new");
        assert_eq!(there(), ["a.ts", "b.ts"]);
        assert_eq!(files.read_file(&at("src/a.ts")).as_deref(), Some("new"));
    }

    #[test]
    fn packages_that_count_as_empty() {
        let [code, about] = [
            "node_modules/kit/index.d.ts",
            "node_modules/kit/package.json",
        ];
        let project = Project::new(&[(code, "export {};"), (about, "{}"), ("a.ts", "a")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Files::new(&context, disk.folders());
        let at = |path: &str| join(disk.root(), path);
        let read = |path: &str| files.read_file(&at(path)).unwrap();
        files.prepare(Written::default(), true);
        assert_eq!([code, about, "a.ts"].map(read), ["", "{}", "a"]);
        assert_eq!(files.emptied(), [at(code)]);
        files.prepare(Written::default(), false);
        assert_eq!(read(code), "export {};");
        assert!(files.emptied().is_empty());
    }

    #[test]
    fn only_the_first_texts_stay() {
        let project = Project::new(&[("a.ts", "old"), ("b.ts", "old")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Files::new(&context, disk.folders());
        let at = |path: &str| join(disk.root(), path);
        let look = |path: &str| files.look(&at(path), &mut Vec::new(), str::to_owned);
        assert_eq!(look("a.ts").as_deref(), Some("old"));
        assert_eq!(files.kept.swap(MOST_KEPT, Ordering::Relaxed), 3);
        assert_eq!(look("b.ts").as_deref(), Some("old"));
        for path in ["a.ts", "b.ts"] {
            project.write(path, "new");
        }
        let read = |path: &str| files.read_file(&at(path)).unwrap();
        assert_eq!(["a.ts", "b.ts"].map(read), ["old", "new"]);
    }

    #[test]
    fn a_question_reads_a_file_once_and_writes_none() {
        let project = Project::new(&[("a.ts", "old")]);
        let context = project.context();
        let disk = Disk::new(&context);
        let files = Files::new(&context, disk.folders());
        let path = join(disk.root(), "a.ts");
        let known = context.read(&ProjectPath::new("a.ts").unwrap()).unwrap();
        project.write("a.ts", "new");
        assert_eq!(files.read_file(&path).as_deref(), Some(known.as_str()));

        let now = SystemTime::now();
        assert!(files.write_file(&path, "").is_err() && files.append_file(&path, "").is_err());
        assert!(files.remove(&path).is_err() && files.chtimes(&path, now, now).is_err());
        let on_disk = std::fs::read_to_string(project.root().path().join("a.ts"));
        assert_eq!(on_disk.unwrap(), "new");
    }
}
