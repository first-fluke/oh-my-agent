//! The files as `ty` sees them: those on the disk, and in front of them the texts that this question has changed.
//!
//! It never writes, and starts no program.

use std::any::Any;
use std::cell::Cell;
use std::collections::HashMap;
use std::env::VarError;
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::ops::Range;
use std::panic::RefUnwindSafe;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use oma_code_core::SourceText;
use ruff_db::file_revision::FileRevision;
use ruff_db::files::FilePath;
use ruff_db::system::walk_directory::WalkDirectoryBuilder;
use ruff_db::system::{
    CommandExecutor, DirectoryEntry, FileType, Metadata, OsSystem, Result, System, SystemPath,
    SystemPathBuf, SystemVirtualPath, WhichResult, WritableSystem,
};
use ruff_notebook::{Notebook, NotebookError};

use crate::brief::brief;

/// The texts that somebody else in the question has or needs as well, so that nobody reads them twice.
#[derive(Clone)]
pub struct Known(Arc<Find>);

type Find = dyn Fn(&Path) -> Option<Arc<SourceText>> + RefUnwindSafe + Send + Sync;

impl Known {
    /// Finds nothing for a file that nobody else needs, and for one that cannot be read.
    pub fn new(
        find: impl Fn(&Path) -> Option<Arc<SourceText>> + RefUnwindSafe + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(find))
    }
}

impl Default for Known {
    fn default() -> Self {
        Self::new(|_| None)
    }
}

impl fmt::Debug for Known {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Known").finish_non_exhaustive()
    }
}

/// A file that was read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Read {
    /// The parts of its text that `ty` did not get.
    pub left_out: Vec<Range<usize>>,
    /// Whoever was the first to read it did so on a [guess](guessing). Perhaps nobody needs it.
    pub is_guess: bool,
}

thread_local! {
    static IS_GUESSING: Cell<bool> = const { Cell::new(false) };
}

/// Does this thread read what somebody needs for certain, or on a guess? It is so until it says something else.
pub fn guessing(is_so: bool) {
    IS_GUESSING.set(is_so);
}

#[derive(Debug, Clone)]
pub struct Files {
    /// The other texts, and how many there were of each file. With another number it is another file for `ty`.
    texts: Arc<HashMap<SystemPathBuf, (Arc<str>, u32)>>,
    /// A module that was moved can be in a different directory listing in the earlier look.
    folders: HashMap<SystemPathBuf, Folder>,
    /// The virtual environment. The question knows which one it is, and not what it was started with.
    environment: Option<String>,
    known: Known,
    disk: OsSystem,
    /// Does `ty` get the files on the disk without what nobody else sees of them?
    pub is_brief: bool,
    /// What it has read so far, for all copies of this together. Nothing when nobody wants to know.
    pub read: Option<Arc<Mutex<HashMap<SystemPathBuf, Read>>>>,
}

#[derive(Debug, Clone, Default)]
struct Folder {
    entries: HashMap<SystemPathBuf, bool>,
    revision: u64,
}

impl Files {
    pub fn new(folder: &SystemPath, environment: Option<String>, known: Known) -> Self {
        Self {
            texts: Arc::default(),
            folders: HashMap::new(),
            environment,
            known,
            disk: OsSystem::new(folder),
            is_brief: false,
            read: None,
        }
    }

    /// Puts a text in front of the one on the disk.
    pub fn write(&mut self, file: &SystemPath, text: &str) {
        let texts = Arc::make_mut(&mut self.texts);
        let (own, number) = texts
            .entry(file.to_path_buf())
            .or_insert_with(|| (text.into(), 0));
        *own = text.into();
        *number += 1;
    }

    /// Only changes of presence affect the directory listing that `ty` uses to resolve imports.
    pub fn set_present(&mut self, parent: &SystemPath, file: &SystemPath, present: bool) -> bool {
        if self.is_file(file) == present {
            return false;
        }
        let folder = self.folders.entry(parent.to_path_buf()).or_default();
        folder.entries.insert(file.to_path_buf(), present);
        folder.revision += 1;
        true
    }

    fn hidden(&self, path: &SystemPath) -> bool {
        !self.folders.is_empty()
            && path
                .parent()
                .and_then(|parent| self.folders.get(parent))
                .and_then(|folder| folder.entries.get(path))
                == Some(&false)
    }
}

impl System for Files {
    fn path_metadata(&self, path: &SystemPath) -> Result<Metadata> {
        if let Some(folder) = self.folders.get(path) {
            return Ok(Metadata::new(
                folder.revision.into(),
                None,
                FileType::Directory,
            ));
        }
        if self.hidden(path) {
            return Err(ErrorKind::NotFound.into());
        }
        match self.texts.get(path) {
            Some((_, number)) => {
                let revision = FileRevision::new(u128::from(*number));
                Ok(Metadata::new(revision, None, FileType::File))
            }
            None => self.disk.path_metadata(path),
        }
    }

    fn read_to_string(&self, path: &SystemPath) -> Result<String> {
        if self.hidden(path) {
            return Err(ErrorKind::NotFound.into());
        }
        let (text, left_out) = match self.texts.get(path) {
            Some((text, _)) => (text.to_string(), vec![]),
            None => {
                // In the same way as everybody in `oma-code`, so that an offset means the same place. `ty` itself would
                // not read a text in UTF-16, and count a byte order mark.
                let text = match (self.known.0)(path.as_std_path()) {
                    Some(text) => text,
                    None => Arc::new(SourceText::from_bytes(fs::read(path)?)),
                };
                let is_brief = self.is_brief && path.extension() == Some("py");
                let brief = is_brief.then(|| brief(text.as_str())).flatten();
                brief.unwrap_or_else(|| (text.as_str().to_owned(), vec![]))
            }
        };
        if let Some(read) = &self.read {
            let mut read = read.lock().unwrap_or_else(PoisonError::into_inner);
            let is_guess = IS_GUESSING.get();
            read.insert(path.to_path_buf(), Read { left_out, is_guess });
        }
        Ok(text)
    }

    fn is_file_open(&self, path: &FilePath) -> bool {
        matches!(path, FilePath::System(path) if self.texts.contains_key(&**path) && !self.hidden(path))
    }

    fn canonicalize_path(&self, path: &SystemPath) -> Result<SystemPathBuf> {
        self.disk.canonicalize_path(path)
    }

    fn is_same_file(&self, first: &SystemPath, second: &SystemPath) -> Result<bool> {
        self.disk.is_same_file(first, second)
    }

    fn read_to_notebook(&self, path: &SystemPath) -> std::result::Result<Notebook, NotebookError> {
        self.disk.read_to_notebook(path)
    }

    fn read_virtual_path_to_string(&self, path: &SystemVirtualPath) -> Result<String> {
        self.disk.read_virtual_path_to_string(path)
    }

    fn read_virtual_path_to_notebook(
        &self,
        path: &SystemVirtualPath,
    ) -> std::result::Result<Notebook, NotebookError> {
        self.disk.read_virtual_path_to_notebook(path)
    }

    fn which(&self, name: &str) -> WhichResult {
        self.disk.which(name)
    }

    fn current_directory(&self) -> &SystemPath {
        self.disk.current_directory()
    }

    fn user_config_directory(&self) -> Option<SystemPathBuf> {
        self.disk.user_config_directory()
    }

    fn cache_dir(&self) -> Option<SystemPathBuf> {
        None
    }

    fn read_directory<'a>(
        &'a self,
        path: &SystemPath,
    ) -> Result<Box<dyn Iterator<Item = Result<DirectoryEntry>> + 'a>> {
        let Some(folder) = self.folders.get(path) else {
            return self.disk.read_directory(path);
        };
        let disk = self.disk.read_directory(path)?;
        let disk = disk.filter(|entry| {
            !entry
                .as_ref()
                .is_ok_and(|entry| folder.entries.contains_key(entry.path()))
        });
        let added = folder
            .entries
            .iter()
            .filter(|(_, present)| **present)
            .map(|(file, _)| Ok(DirectoryEntry::new(file.clone(), FileType::File)));
        Ok(Box::new(disk.chain(added)))
    }

    fn walk_directory(&self, path: &SystemPath) -> WalkDirectoryBuilder {
        self.disk.walk_directory(path)
    }

    fn env_var(&self, name: &str) -> std::result::Result<String, VarError> {
        match name {
            "VIRTUAL_ENV" => self.environment.clone().ok_or(VarError::NotPresent),
            _ => self.disk.env_var(name),
        }
    }

    fn command_executor(&self) -> Option<&dyn CommandExecutor> {
        None
    }

    fn as_writable(&self) -> Option<&dyn WritableSystem> {
        None
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn dyn_clone(&self) -> Box<dyn System> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    /// The disk has what nobody else in the question knows.
    #[test]
    fn who_has_a_text() {
        let project = Project::new(&[("a.py", "one"), ("b.py", "two")]);
        let folder = SystemPathBuf::from_path_buf(project.root().path().to_owned()).unwrap();
        let other = Arc::new(SourceText::new("other"));
        let known = Known::new(move |file| file.ends_with("a.py").then(|| other.clone()));
        let mut files = Files::new(&folder, None, known);
        let texts = |files: &Files| {
            ["a.py", "b.py"].map(|file| files.read_to_string(&folder.join(file)).unwrap())
        };
        assert_eq!(texts(&files), ["other", "two"]);
        files.write(&folder.join("a.py"), "new");
        assert_eq!(texts(&files), ["new", "two"]);
    }

    /// A stub has no bodies, and a text that somebody has written is one that somebody asks about.
    #[test]
    fn whose_bodies_are_left_out() {
        let text = "def total():\n    return 1\n";
        let project = Project::new(&[("a.py", text), ("b.py", text), ("c.pyi", text)]);
        let folder = SystemPathBuf::from_path_buf(project.root().path().to_owned()).unwrap();
        let mut files = Files::new(&folder, None, Known::default());
        files.read = Some(Arc::default());
        for is_brief in [false, true] {
            files.is_brief = is_brief;
            files.write(&folder.join("b.py"), text);
            let copy = files.clone();
            let names = ["a.py", "b.py", "c.pyi"];
            let is_whole = names.map(|file| {
                let file = folder.join(file);
                copy.read_to_string(&file).unwrap() == text
            });
            assert_eq!(is_whole, [!is_brief, true, true]);
            let read = files.read.as_ref().unwrap().lock().unwrap();
            let left_out = names.map(|file| read[&folder.join(file)].left_out.is_empty());
            assert_eq!(left_out, is_whole);
        }
    }
}
