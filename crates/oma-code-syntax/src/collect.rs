//! Gathers declarations while the rules of a language walk through a tree.

use std::collections::BTreeSet;
use std::ops::Range;

use oma_code_core::{Flag, Place, ProjectPath, SourceText, Symbol, SymbolKind};
use tree_sitter::Node;

/// Number of a declaration in the list: its members name it as their owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Owner(usize);

pub(crate) type Flags = BTreeSet<Flag>;

/// So many bodies inside of each other are read. Nobody writes more, and the rules call themselves for
/// each of them, so a file made to be deeper would use up the stack.
const DEEPEST: usize = 100;

pub(crate) struct Collector<'a> {
    path: &'a ProjectPath,
    text: &'a SourceText,
    symbols: Vec<Symbol>,
    depth: usize,
    /// What lies too deep and was not read.
    skipped: Vec<Range<usize>>,
}

impl<'a> Collector<'a> {
    pub fn new(path: &'a ProjectPath, text: &'a SourceText) -> Self {
        Self {
            path,
            text,
            symbols: Vec::new(),
            depth: 0,
            skipped: Vec::new(),
        }
    }

    /// All declarations, in the order of the text, and what was not read. A declaration without a name
    /// comes from broken code.
    pub fn finish(mut self) -> (Vec<Symbol>, Vec<Range<usize>>) {
        self.symbols.retain(|symbol| !symbol.own_name.is_empty());
        self.symbols.sort_by_key(|symbol| symbol.place.at);
        (self.symbols, self.skipped)
    }

    /// Reads the body of a function, a class or something else that declarations can lie in.
    pub fn enter(&mut self, body: Node, read: impl FnOnce(&mut Self)) {
        if self.depth == DEEPEST {
            self.skipped.push(body.byte_range());
            return;
        }
        self.depth += 1;
        read(self);
        self.depth -= 1;
    }

    /// The text of a node. Always that of the file: the tree can come from a text that was made neutral.
    pub fn text(&self, node: Node) -> &'a str {
        // Nodes begin and end between characters, unless an error has cut one in two.
        let text = self.text.as_str();
        let end = text.ceil_char_boundary(node.end_byte());
        &text[text.floor_char_boundary(node.start_byte())..end]
    }

    pub fn get(&self, owner: Owner) -> &Symbol {
        &self.symbols[owner.0]
    }

    /// Adds a declaration that is called as `name` is written.
    pub fn add(
        &mut self,
        name: Node,
        kind: SymbolKind,
        owner: Option<Owner>,
        whole: Range<usize>,
        flags: Flags,
    ) -> Owner {
        self.add_as(self.text(name), name, kind, owner, whole, flags)
    }

    /// Adds a declaration with another name than its place shows, like a text without its quotes.
    pub fn add_as(
        &mut self,
        own_name: &str,
        at: Node,
        kind: SymbolKind,
        owner: Option<Owner>,
        whole: Range<usize>,
        flags: Flags,
    ) -> Owner {
        let name = match owner {
            Some(owner) => format!("{}/{own_name}", self.get(owner).name),
            None => own_name.to_owned(),
        };
        self.symbols.push(Symbol {
            name,
            own_name: own_name.to_owned(),
            kind,
            place: Place {
                path: self.path.clone(),
                at: self.text.position(at.start_byte()),
            },
            start_line: self.text.position(whole.start).line(),
            end_line: self.text.position(whole.end).line(),
            flags,
        });
        Owner(self.symbols.len() - 1)
    }
}

/// The same flags and these.
pub(crate) fn with(flags: &Flags, more: impl IntoIterator<Item = Flag>) -> Flags {
    let mut all = flags.clone();
    all.extend(more);
    all
}
