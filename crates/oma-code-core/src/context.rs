//! What an engine works with while it answers one question.

use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::{
    Open, Position, ProjectPath, Reason, Refusal, Root, SourceText, Started, Why, process,
};

/// Larger files are not read. No source file is near it, and offsets in a text have 32 bits.
const LARGEST_FILE: u64 = 512 * 1024 * 1024;

/// How much a question may use. Whoever reaches a limit gets a refusal with this reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// For each program that the question starts, with everything that this one starts.
    pub memory_mb: u32,
    /// From the question to the answer, waiting for memory included.
    pub time: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            memory_mb: 1000,
            time: Duration::from_secs(60),
        }
    }
}

/// Ends a question from outside. All copies mean the same question.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// A program that OMA brings along, in one pinned version. The Dart SDK is none: it is the one of the
/// project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tool {
    /// The compiler of TypeScript 7.
    Tsc,
    /// The type checker for Python.
    Ty,
}

/// Where the programs lie that OMA brings along.
#[derive(Debug, Clone)]
pub struct Tools {
    folder: PathBuf,
}

impl Tools {
    pub fn in_folder(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// # Errors
    /// The program is not there.
    pub fn find(&self, tool: Tool) -> Result<PathBuf, Refusal> {
        let (name, file) = match tool {
            Tool::Tsc => ("tsc", "tsc/lib/tsc"),
            Tool::Ty => ("ty", "ty/ty"),
        };
        let path = self
            .folder
            .join(file)
            .with_extension(std::env::consts::EXE_EXTENSION);
        if path.is_file() {
            Ok(path)
        } else {
            Err(Refusal::new(
                Reason::NotInstalled,
                format!("`{name}` is not installed at {}", path.display()),
            ))
        }
    }
}

/// One question on its way: the project, the texts that were read for it, and its limits.
///
/// It is made for the question and dropped after the answer.
#[derive(Debug)]
pub struct Context {
    root: Root,
    tools: Tools,
    limits: Limits,
    begin: Instant,
    cancel: Cancel,
    texts: Mutex<HashMap<ProjectPath, Result<Arc<SourceText>, Unread>>>,
}

/// A file that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread {
    pub path: ProjectPath,
    pub reason: Reason,
    pub message: String,
}

impl From<Unread> for Open {
    /// For a file among many: the answer goes on without it and names it.
    fn from(unread: Unread) -> Self {
        Self::file(unread.path, Why::Unread, unread.message)
    }
}

impl From<Unread> for Refusal {
    /// For the file that the question is about: without it there is no answer.
    fn from(unread: Unread) -> Self {
        Self::new(unread.reason, unread.message)
    }
}

impl Context {
    pub fn new(root: Root, tools: Tools, limits: Limits, cancel: Cancel) -> Self {
        Self {
            root,
            tools,
            limits,
            begin: Instant::now(),
            cancel,
            texts: Mutex::default(),
        }
    }

    pub fn root(&self) -> &Root {
        &self.root
    }

    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Where a program lies that OMA brings along.
    ///
    /// # Errors
    /// It is not installed.
    pub fn tool(&self, tool: Tool) -> Result<PathBuf, Refusal> {
        self.tools.find(tool)
    }

    /// Still in time and still wanted? Work that takes long inside of oma-code asks this now and then.
    ///
    /// # Errors
    /// The question was cancelled, or its time is over.
    pub fn check(&self) -> Result<(), Refusal> {
        if self.cancel.is_cancelled() {
            return Err(Refusal::new(
                Reason::Cancelled,
                "the question was cancelled",
            ));
        }
        if self.begin.elapsed() > self.limits.time {
            let seconds = self.limits.time.as_secs();
            return Err(Refusal::new(
                Reason::TimeLimit,
                format!("it takes longer than {seconds} s"),
            ));
        }
        Ok(())
    }

    /// The text of a file. It is read from the disk once for a question, and everybody gets the same.
    ///
    /// # Errors
    /// The file does not exist or cannot be read. This, too, stays as it was found first.
    pub fn read(&self, path: &ProjectPath) -> Result<Arc<SourceText>, Unread> {
        if let Some(known) = self.texts().get(path) {
            return known.clone();
        }
        // Not under the lock, so that threads can read at the same time. The first one counts.
        let text = self.read_from_disk(path);
        self.texts().entry(path.clone()).or_insert(text).clone()
    }

    /// The line at a place, to show it. Nothing when it cannot be read.
    pub fn line(&self, path: &ProjectPath, at: Position) -> Option<String> {
        self.read(path).ok()?.line(at.line()).map(str::to_owned)
    }

    fn texts(&self) -> MutexGuard<'_, HashMap<ProjectPath, Result<Arc<SourceText>, Unread>>> {
        self.texts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn read_from_disk(&self, path: &ProjectPath) -> Result<Arc<SourceText>, Unread> {
        let unread = |reason, message| Unread {
            path: path.clone(),
            reason,
            message,
        };
        let failed = |error: std::io::Error| match error.kind() {
            ErrorKind::NotFound | ErrorKind::NotADirectory => {
                unread(Reason::NoSuchFile, format!("there is no {path}"))
            }
            _ => unread(Reason::Unreadable, format!("cannot read {path}: {error}")),
        };
        let file = self.root.absolute(path);
        let size = file.metadata().map_err(failed)?.len();
        if size > LARGEST_FILE {
            let megabytes = size / 1024 / 1024;
            return Err(unread(
                Reason::Unreadable,
                format!("{path} has {megabytes} MB and is not read"),
            ));
        }
        let bytes = std::fs::read(file).map_err(failed)?;
        Ok(Arc::new(SourceText::from_bytes(bytes)))
    }

    /// Starts a program for this question. It ends when [`Started::process`] is dropped, at the latest
    /// with the question, and nothing of it stays.
    ///
    /// The command says what to run, with which arguments, folder and environment; the three standard
    /// streams are set here. `usual_mb` is the memory that the program normally needs.
    ///
    /// # Errors
    /// The question is over, or the program cannot be started.
    pub fn start(&self, command: Command, usual_mb: u32) -> Result<Started, Refusal> {
        self.check()?;
        process::start(command, usual_mb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Project;

    fn path(text: &str) -> ProjectPath {
        ProjectPath::new(text).unwrap()
    }

    #[test]
    fn a_question_sees_one_state_of_a_file() {
        let project = Project::new(&[("a.ts", "one")]);
        let context = project.context();
        assert_eq!(context.read(&path("a.ts")).unwrap().as_str(), "one");
        assert_eq!(
            context.read(&path("b.ts")).unwrap_err().reason,
            Reason::NoSuchFile
        );
        project.write("a.ts", "two");
        project.write("b.ts", "new");
        assert_eq!(context.read(&path("a.ts")).unwrap().as_str(), "one");
        assert!(context.read(&path("b.ts")).is_err());
        let next = project.context();
        assert_eq!(next.read(&path("a.ts")).unwrap().as_str(), "two");
        let line = next.line(&path("a.ts"), Position::START);
        assert_eq!(line.as_deref(), Some("two"));
        assert_eq!(next.read(&path("b.ts")).unwrap().as_str(), "new");
    }

    #[test]
    fn a_folder_is_no_text() {
        let project = Project::new(&[("src/a.ts", "")]);
        let unread = project.context().read(&path("src")).unwrap_err();
        assert_eq!(unread.reason, Reason::Unreadable);
        assert_eq!(Open::from(unread).why, Why::Unread);
    }

    #[test]
    fn a_question_can_be_over() {
        let project = Project::new(&[]);
        let cancel = Cancel::default();
        let limits = Limits::default();
        let context = project.context_with(limits, cancel.clone());
        assert_eq!(context.check(), Ok(()));
        cancel.cancel();
        assert_eq!(context.check().unwrap_err().reason, Reason::Cancelled);
        let limits = Limits {
            time: Duration::ZERO,
            ..limits
        };
        let late = project.context_with(limits, Cancel::default());
        assert_eq!(late.check().unwrap_err().reason, Reason::TimeLimit);
        let refusal = late.start(Command::new("nothing"), 1).err().unwrap();
        assert_eq!(refusal.reason, Reason::TimeLimit);
    }

    #[test]
    fn a_tool_that_is_not_there() {
        let project = Project::new(&[]);
        let refusal = project.context().tool(Tool::Ty).unwrap_err();
        assert_eq!(refusal.reason, Reason::NotInstalled);
        let file = format!("tools/ty/ty{}", std::env::consts::EXE_SUFFIX);
        project.write(&file, "");
        let tools = Tools::in_folder(project.root().path().join("tools"));
        assert_eq!(
            tools.find(Tool::Ty),
            Ok(project.root().absolute(&path(&file)))
        );
    }
}
