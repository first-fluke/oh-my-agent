//! What somebody asks, and what `ty` says to it.
//!
//! An offset counts the bytes of a text in UTF-8, as [`SourceText`](oma_code_core::SourceText) has it.

/// An answer, or why there is none.
pub type Said<T> = Result<T, String>;

/// What is asked about a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum About {
    /// Where the name is declared. Imports on the way are followed. For a name that declares itself it is the
    /// [`Definition`](Self::Definition): to ask for it later would cost much more than here.
    Declaration,
    /// The same, but the source in place of a stub, and the fixture in place of the parameter of a test.
    Definition,
    /// Where the type of the value is declared.
    Type,
    /// The classes in the brackets behind this class.
    Bases,
}

#[derive(Debug)]
pub struct Looked {
    /// All files in which something was found.
    pub files: Vec<File>,
    /// What was found for each place, in the order of the question.
    pub found: Vec<Said<Vec<Found>>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum File {
    /// A file on the disk.
    Disk(String),
    /// A file with the types of Python that `ty` brings along; [`types`](crate::types) has its text.
    Types(String),
}

/// A stretch of a file: its number in [`Looked::files`], and the offsets of its two ends. Without any length it means
/// the whole file, as a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found(pub usize, pub u32, pub u32);

#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub from: u32,
    pub to: u32,
    pub severity: Severity,
    /// A hint has none.
    pub code: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Info,
    Hint,
}
