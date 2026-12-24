//! What a parser alone can tell about a file: its declarations and their text. No program is started.
//!
//! A file that the parser cannot read completely gives an incomplete answer, with each place it did not
//! understand.

use oma_code_core::{Answer, Body, Context, ProjectPath, Reason, Refusal, Symbol};

/// All declarations of a file, in the order of the text.
///
/// # Errors
/// The file cannot be read, or no parser is there for files of this kind.
pub fn outline(_: &Context, _: &ProjectPath) -> Answer<Vec<Symbol>> {
    Err(not_built())
}

/// The declarations called `name`, like `total` or `Cart/total`: in one file, or in the whole project.
///
/// # Errors
/// The file cannot be read, or no parser is there for files of this kind.
pub fn find(_: &Context, _name: &str, _within: Option<&ProjectPath>) -> Answer<Vec<Symbol>> {
    Err(not_built())
}

/// The declarations called `name` in a file with their text; `line` decides between several.
///
/// # Errors
/// The file cannot be read, or no parser is there for files of this kind.
pub fn body(_: &Context, _: &ProjectPath, _name: &str, _line: Option<u32>) -> Answer<Vec<Body>> {
    Err(not_built())
}

fn not_built() -> Refusal {
    Refusal::new(Reason::Unsupported, "the parser is not built yet")
}
