//! What `oma-code` asks, and what it hears.
//!
//! Both sides are the same program, so nobody has to understand an older message. An offset counts the bytes of a text
//! in UTF-8, as [`SourceText`](oma_code_core::SourceText) has it.

use std::borrow::Cow;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// An answer, or why there is none.
pub type Said<T> = Result<T, String>;

/// A message that has an answer.
pub trait Ask: Serialize + DeserializeOwned {
    const NAME: &'static str;
    type Answer: Serialize + DeserializeOwned;
}

/// The first message: how to look at the project.
#[derive(Debug, Serialize, Deserialize)]
pub struct Begin {
    /// Here, and in the folders above, `ty` looks for the settings of the project.
    pub folder: String,
    /// They look like those in `ty.toml`, and count more than the project's own.
    pub settings: Value,
    /// Does one thing after the other. Otherwise, where types need each other in a circle, it depends on the fastest
    /// thread whether there is an error, and how `ty` words it.
    pub is_steady: bool,
}

impl Ask for Begin {
    const NAME: &'static str = "begin";
    type Answer = Said<()>;
}

/// Another text for a file than the one on the disk. This has no answer.
#[derive(Debug, Serialize, Deserialize)]
pub struct Write<'t> {
    #[serde(borrow)]
    pub file: Cow<'t, str>,
    #[serde(borrow)]
    pub text: Cow<'t, str>,
}

impl Write<'_> {
    pub const NAME: &'static str = "write";
}

/// What is asked about a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum About {
    /// Where the name is declared. Imports on the way are followed.
    Declaration,
    /// The same, but the source in place of a stub, and the fixture in place of the parameter of a test.
    Definition,
    /// Where the type of the value is declared.
    Type,
    /// Every place that means the same, the declarations as well.
    Uses,
    /// The classes in the brackets behind this class.
    Bases,
}

/// The same question about many places.
#[derive(Debug, Serialize, Deserialize)]
pub struct Look {
    pub about: About,
    /// The files with the offsets in them.
    pub places: Vec<(String, Vec<u32>)>,
}

impl Ask for Look {
    const NAME: &'static str = "look";
    type Answer = Looked;
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Looked {
    /// All files in which something was found.
    pub files: Vec<File>,
    /// What was found for each place, in the order of the question.
    pub found: Vec<Said<Vec<Found>>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum File {
    /// A file on the disk.
    Disk(String),
    /// A file with the types of Python that `ty` brings along; [`types`](crate::types) has its text.
    Types(String),
}

/// A stretch of a file: its number in [`Looked::files`], and the offsets of its two ends. Without any length it means
/// the whole file, as a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found(pub usize, pub u32, pub u32);

/// What is wrong in these files.
#[derive(Debug, Serialize, Deserialize)]
pub struct Check {
    pub files: Vec<String>,
}

impl Ask for Check {
    const NAME: &'static str = "check";
    type Answer = Vec<Said<Vec<Finding>>>;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub from: u32,
    pub to: u32,
    pub severity: Severity,
    /// A hint has none.
    pub code: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Error,
    Warning,
    Info,
    Hint,
}

/// The files in which `ty` has followed imports for its answers so far.
#[derive(Debug, Serialize, Deserialize)]
pub struct Followed {}

impl Ask for Followed {
    const NAME: &'static str = "followed";
    type Answer = Vec<String>;
}
