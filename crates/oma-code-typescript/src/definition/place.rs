//! The place of a declaration: where its name stands.

use oma_code_core::{Context, Declaration, Location, Position, SourceText};

use crate::pinned::{Kind, Part};
use crate::program::{Checker, File, Handle, Reply};
use crate::statements::{Reader, Token};
use crate::tree::Node;
use crate::ways::Ways;

/// What it takes to say where something stands.
#[derive(Clone, Copy)]
pub struct Places<'l> {
    pub context: &'l Context,
    pub ways: &'l Ways<'l>,
    pub checker: Checker<'l>,
}

impl Places<'_> {
    /// Where the name of a declaration stands. When it has none, that is where it begins.
    pub fn of(self, declared: &Handle) -> Reply<Declaration> {
        let file = self.checker.file_by(declared.file())?;
        let node = file.tree.node(declared.index());
        self.at(&file, |text| match node.kind() {
            Kind::SOURCE_FILE => Position::START,
            _ => text.position(begin(text, node)),
        })
    }

    pub fn of_name(self, file: &File, name: Node) -> Reply<Declaration> {
        self.at(file, |text| text.position(first(text, name)))
    }

    fn at(self, file: &File, at: impl FnOnce(&SourceText) -> Position) -> Reply<Declaration> {
        let full = self.checker.spelled(file)?;
        // Installed packages are no part of the project, wherever they lie.
        let path = match self.ways.inside(&full) {
            // An import can write `./Cart` for `cart.ts`, and not every disk minds.
            Some(path) => {
                let spelled = self.context.root().locate(path.as_str());
                Location::Project(spelled.unwrap_or(path))
            }
            None => Location::Outside(full.into()),
        };
        let at = at(&SourceText::new(file.tree.root().text()));
        Ok(Declaration { path, at })
    }
}

fn begin(text: &SourceText, node: Node) -> usize {
    let named = match node.kind() {
        // `exports.total = 1`, `Cart.total = 1`
        Kind::BINARY_EXPRESSION => node.child(Part::Left),
        _ => node,
    };
    let parts = [Part::Name, Part::ArgumentExpression, Part::Label];
    let mut names = parts.iter().map(|part| named.child(*part));
    if let Some(name) = names.find(|name| !name.is_missing()) {
        return first(text, name);
    }
    let word = match node.kind() {
        Kind::CONSTRUCTOR => "constructor",
        // What has no name is called `default`, as for whoever imports it.
        Kind::EXPORT_ASSIGNMENT | Kind::FUNCTION_DECLARATION | Kind::CLASS_DECLARATION => "default",
        _ => return first(text, node),
    };
    let mut read = reader(text, node);
    loop {
        match read.token() {
            Token::Word(found) if found == word => return read.at - word.len(),
            // `export = cart`
            Token::Sign('=' | '{') | Token::End => return first(text, node),
            _ => {}
        }
    }
}

/// Where a node begins, without the space and the comments in front of it.
fn first(text: &SourceText, node: Node) -> usize {
    let mut read = reader(text, node);
    read.skip();
    read.at
}

fn reader<'t>(text: &'t SourceText, node: Node) -> Reader<'t> {
    Reader {
        text: text.as_str(),
        at: text.from_utf16(node.begin()),
    }
}
