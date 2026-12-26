//! The files as `ty` sees them: those on the disk, and in front of them the texts that this question has changed.
//!
//! It never writes, and starts no program.

use std::any::Any;
use std::collections::HashMap;
use std::env::VarError;
use std::fs;
use std::sync::Arc;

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

#[derive(Debug, Clone)]
pub struct Files {
    /// The other texts, and how many there were of each file. With another number it is another file for `ty`.
    texts: Arc<HashMap<SystemPathBuf, (Arc<str>, u32)>>,
    /// The virtual environment. The question knows which one it is, and not what it was started with.
    environment: Option<String>,
    disk: OsSystem,
    /// Does `ty` get the files on the disk without what nobody else sees of them?
    pub is_brief: bool,
}

impl Files {
    pub fn new(folder: &SystemPath, environment: Option<String>) -> Self {
        Self {
            texts: Arc::default(),
            environment,
            disk: OsSystem::new(folder),
            is_brief: false,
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
}

impl System for Files {
    fn path_metadata(&self, path: &SystemPath) -> Result<Metadata> {
        match self.texts.get(path) {
            Some((_, number)) => {
                let revision = FileRevision::new(u128::from(*number));
                Ok(Metadata::new(revision, None, FileType::File))
            }
            None => self.disk.path_metadata(path),
        }
    }

    fn read_to_string(&self, path: &SystemPath) -> Result<String> {
        match self.texts.get(path) {
            Some((text, _)) => Ok(text.to_string()),
            None => {
                // In the same way as everybody in `oma-code`, so that an offset means the same place. `ty` itself would
                // not read a text in UTF-16, and count a byte order mark.
                let text = SourceText::from_bytes(fs::read(path)?);
                let is_brief = self.is_brief && path.extension() == Some("py");
                let brief = is_brief.then(|| brief(text.as_str())).flatten();
                Ok(brief.unwrap_or_else(|| text.as_str().to_owned()))
            }
        }
    }

    fn is_file_open(&self, path: &FilePath) -> bool {
        matches!(path, FilePath::System(path) if self.texts.contains_key(&**path))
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
        self.disk.read_directory(path)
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

    /// A stub has no bodies, and a text that somebody has written is one that somebody asks about.
    #[test]
    fn whose_bodies_are_left_out() {
        let text = "def total():\n    return 1\n";
        let project = Project::new(&[("a.py", text), ("b.py", text), ("c.pyi", text)]);
        let folder = SystemPathBuf::from_path_buf(project.root().path().to_owned()).unwrap();
        let mut files = Files::new(&folder, None);
        for is_brief in [false, true] {
            files.is_brief = is_brief;
            files.write(&folder.join("b.py"), text);
            let is_whole = ["a.py", "b.py", "c.pyi"]
                .map(|file| files.read_to_string(&folder.join(file)).unwrap() == text);
            assert_eq!(is_whole, [!is_brief, true, true]);
        }
    }
}
