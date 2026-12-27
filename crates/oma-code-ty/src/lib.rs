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
    use std::fs;
    use std::path::Path;

    use super::*;

    #[test]
    fn the_types_of_python() {
        let text = types("stdlib/builtins.pyi").unwrap();
        assert!(text.contains("class object:"), "{}", text.len());
        assert_eq!(types("stdlib/builtins.py"), None);
    }

    /// When the copy has another version than `ty` wants, Cargo takes the published crate and only warns.
    #[test]
    fn the_copy_of_salsa_is_used() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let read = |file| fs::read_to_string(folder.join(file)).unwrap();
        let version = |package: &str| -> String {
            let mut lines = package.lines();
            let version = lines.find_map(|line| line.strip_prefix("version = "));
            version.unwrap().trim_matches('"').to_owned()
        };
        let (copy, lock) = (
            version(&read("vendor/salsa/Cargo.toml")),
            read("Cargo.lock"),
        );
        let packages = lock.split("[[package]]\n");
        let used: Vec<_> = packages
            .filter(|package| package.starts_with("name = \"salsa\"\n"))
            .collect();
        for package in &used {
            // Only what comes from elsewhere has a source.
            assert!(
                !package.contains("\nsource = "),
                "`ty` needs salsa {}, and the copy in crates/vendor/salsa is {copy}. \
                 At its end crates/README.md says how to renew it.",
                version(package)
            );
        }
        assert_eq!(used.len(), 1);
    }
}
