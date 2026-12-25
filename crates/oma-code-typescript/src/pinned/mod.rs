//! What this crate takes from one version of TypeScript: numbers of its syntax tree, and the names of its
//! library. The files beside this one are written by `scripts/typescript.ts`.

mod kinds;

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

pub use kinds::VERSION;
pub use kinds::{ENCODING, Part, objects, place, symbols, types};

/// The kind of a node in a syntax tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kind(pub u32);

/// Flags of a type or a symbol.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(transparent)]
pub struct Flags(u32);

impl Flags {
    pub fn has(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

/// `CheckFlags` of the compiler: what else it says about a symbol that it has made. The package has no list of them.
pub mod checks {
    use super::Flags;

    /// It is a member of a type with parameters, as in `Array<Cart>`.
    pub const INSTANTIATED: Flags = Flags(1 << 0);
}

/// What the library of the language and of the browser declares, and whether each is a plain type.
static LIBRARY: LazyLock<HashMap<&str, bool>> = LazyLock::new(|| {
    include_str!("library.txt")
        .lines()
        .map(|line| match line.strip_prefix('=') {
            Some(name) => (name, true),
            None => (line, false),
        })
        .collect()
});

/// Does the library of the language or of the browser declare this name?
pub fn in_library(name: &str) -> bool {
    LIBRARY.contains_key(name)
}

/// Is this a type of the library that no type of a project can pass through, like `AbortSignal`?
pub fn is_plain(name: &str) -> bool {
    LIBRARY.get(name) == Some(&true)
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::process::Command;

    use oma_code_core::Tool;
    use oma_code_core::testing::Project;

    use super::*;

    /// Another compiler needs other tables: then `scripts/typescript.ts` has to run again.
    #[test]
    fn the_compiler_has_the_version_of_the_tables() {
        let project = Project::new(&[]);
        let context = project.context();
        let mut command = Command::new(context.tool(Tool::Tsc).unwrap());
        command.arg("--version");
        let mut started = context.start(command, 25).unwrap();
        let mut version = String::new();
        started.output.read_to_string(&mut version).unwrap();
        assert_eq!(version.trim(), format!("Version {VERSION}"));
    }

    #[test]
    fn names_of_the_library() {
        for plain in ["AbortSignal", "Date", "RegExp"] {
            assert!(in_library(plain) && is_plain(plain), "{plain}");
        }
        for carrying in ["Array", "Promise", "Record", "CustomEvent"] {
            assert!(in_library(carrying) && !is_plain(carrying), "{carrying}");
        }
        assert!(!in_library("Cart") && !is_plain("Cart"));
    }
}
