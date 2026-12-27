//! `ty` as a part of `oma-code`: what the names in Python files mean, and what is wrong in them.
//!
//! `ty` is written in Rust, and its parts are crates of Ruff. They are made for that project alone and change with
//! every release, so nobody but this crate names them. Only their parser also serves `oma-code-syntax`.
//!
//! It works in the process of the question. A mistake of `ty` is an error for the place that somebody asked about. A
//! text that takes all of the stack ends the process, and with it this one question.

mod ahead;
mod brief;
mod findings;
mod followed;
mod places;
mod project;
mod said;
mod system;

pub use project::{Project, Settings};
pub use said::{About, File, Finding, Found, Looked, Said, Severity};
pub use system::{Known, Read};

/// The version of `ty` to which the crates belong.
pub const VERSION: &str = "1.5.0";

/// The text of a file with the types of Python that `ty` brings along. [`File::Types`] has its name.
pub fn types(name: &str) -> Option<String> {
    let files = ty_vendored::file_system();
    files.read_to_string(name).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_types_of_python() {
        let text = types("stdlib/builtins.pyi").unwrap();
        assert!(text.contains("class object:"), "{}", text.len());
        assert_eq!(types("stdlib/builtins.py"), None);
    }
}
