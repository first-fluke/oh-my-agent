//! For the tests of this crate.

use std::rc::Rc;

use oma_code_core::{Context, Language, ProjectPath};

use crate::engine::Parsed;
use crate::parts;
use crate::program::File;
use crate::tree::Tree;

/// The files of the language that somebody wrote.
pub fn sources(context: &Context) -> Vec<ProjectPath> {
    let (files, _) = parts(context.files().unwrap());
    let files = files.into_iter();
    let files = files.filter(|path| Language::of(path) == Some(Language::TypeScript));
    files.filter(|path| !context.is_ignored(path)).collect()
}

/// The syntax tree of a file with this name and text.
pub fn tree(name: &str, text: &str) -> Tree {
    Tree::new(Parsed::of(name, text))
}

/// The same without the only `|`, which marks the end of a name, and where that ends in UTF-16 units.
pub fn marked(name: &str, text: &str) -> (Tree, u32) {
    let (before, behind) = text.split_once('|').expect("a place is marked");
    let end = u32::try_from(before.encode_utf16().count()).unwrap();
    (tree(name, &format!("{before}{behind}")), end)
}

/// The same with its path.
pub fn file(path: &str, text: &str) -> Rc<File> {
    File::new(Parsed::of(path, text), None)
}
