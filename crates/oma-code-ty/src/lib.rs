//! `ty` as a part of `oma-code`: what the names in Python files mean, and what is wrong in them.
//!
//! `ty` is written in Rust, and its parts are crates of Ruff. They are made for that project alone and change with
//! every release, so nobody but this crate names them.
//!
//! [`serve`] answers in a process of its own, which `oma-code` starts from itself for a question. So a limit can end it
//! at any moment, and a text that takes all of its stack ends this process and not the question. [`messages`] has what
//! the two say to each other.

mod findings;
mod followed;
pub mod messages;
mod places;
mod project;
mod serve;
mod system;

pub use serve::serve;

/// The version of `ty` to which the crates belong.
pub const VERSION: &str = "1.5.0";

/// The text of a file with the types of Python that `ty` brings along. [`messages::File::Types`] has its name.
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
