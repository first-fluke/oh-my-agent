//! Gathers what a language finds in a text: its declarations, and what it did not understand.
//!
//! Every language hands them in here, whatever parser it has. A place is a node of a syntax tree or a range of the text.

use std::collections::BTreeSet;
use std::ops::Range;

use oma_code_core::{Flag, Place, ProjectPath, SourceText, Symbol, SymbolKind};
use tree_sitter::Node;

/// A piece of the text.
pub(crate) trait Piece {
    fn range(&self) -> Range<usize>;
}

impl Piece for Node<'_> {
    fn range(&self) -> Range<usize> {
        self.byte_range()
    }
}

impl Piece for Range<usize> {
    fn range(&self) -> Range<usize> {
        self.clone()
    }
}

/// A piece of the text that was not understood.
#[derive(Debug, Clone)]
pub(crate) struct Gap {
    pub range: Range<usize>,
    /// Where the statement or the member around it begins. What stands there in front of the gap can also be something else
    /// than the parser says.
    pub begin: usize,
    /// And where it ends. A declaration directly behind it can have lost its decorators to it.
    pub end: usize,
}

impl Gap {
    pub fn new(range: Range<usize>) -> Self {
        let (begin, end) = (range.start, range.end);
        Self { range, begin, end }
    }

    /// Comes behind these. The next mistakes in the same statement are only what comes of the first one.
    pub fn add_to(self, gaps: &mut Vec<Self>) {
        match gaps.last_mut() {
            Some(last) if self.begin <= last.end => {
                last.range.end = last.range.end.max(self.range.end);
                last.begin = last.begin.min(self.begin);
                last.end = last.end.max(self.end);
            }
            _ => gaps.push(self),
        }
    }
}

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
    /// What the parser reads in its place, when some of it was made neutral. All places in it are the same.
    other: Option<String>,
    symbols: Vec<Symbol>,
    depth: usize,
    gaps: Vec<Gap>,
    /// Where the first statement begins that has one.
    first_gap: usize,
    /// Has every bracket its partner? Nobody asks when all was understood.
    is_balanced: bool,
}

/// What a language has found in a text.
pub(crate) struct Collected {
    /// In the order of the text.
    pub symbols: Vec<Symbol>,
    pub gaps: Vec<Gap>,
    pub is_balanced: bool,
}

impl<'a> Collector<'a> {
    pub fn new(path: &'a ProjectPath, text: &'a SourceText) -> Self {
        Self {
            path,
            text,
            other: None,
            symbols: Vec::new(),
            depth: 0,
            gaps: Vec::new(),
            first_gap: usize::MAX,
            is_balanced: true,
        }
    }

    /// An empty one for the same file, whose parser reads this in place of the text.
    pub fn with_other(&self, other: String) -> Self {
        Self {
            other: Some(other),
            ..Self::new(self.path, self.text)
        }
    }

    /// A declaration without a name comes from broken code.
    pub fn finish(mut self) -> Collected {
        self.symbols.retain(|symbol| !symbol.own_name.is_empty());
        self.symbols.sort_by_key(|symbol| symbol.place.at);
        self.gaps.sort_by_key(|gap| gap.range.start);
        Collected {
            symbols: self.symbols,
            gaps: self.gaps,
            is_balanced: self.is_balanced,
        }
    }

    pub fn path(&self) -> &'a ProjectPath {
        self.path
    }

    /// The text of the file, with its lines.
    pub fn source(&self) -> &'a SourceText {
        self.text
    }

    pub fn whole_text(&self) -> &'a str {
        self.text.as_str()
    }

    /// The text that the parser reads.
    pub fn parsed(&self) -> &str {
        self.other.as_deref().unwrap_or(self.whole_text())
    }

    /// The parser has not understood this.
    pub fn miss(&mut self, gaps: impl IntoIterator<Item = Gap>, is_balanced: bool) {
        for gap in gaps {
            self.first_gap = self.first_gap.min(gap.begin);
            self.gaps.push(gap);
        }
        self.is_balanced &= is_balanced;
    }

    /// Has the parser missed something in front of this place, or in the statement around it?
    pub fn is_behind_gap(&self, at: usize) -> bool {
        self.first_gap <= at
    }

    /// Reads the body of a function, a class or something else that declarations can lie in.
    pub fn enter(&mut self, body: impl Piece, read: impl FnOnce(&mut Self)) {
        if self.depth == DEEPEST {
            self.miss([Gap::new(body.range())], true);
            return;
        }
        self.depth += 1;
        read(self);
        self.depth -= 1;
    }

    /// The text of a piece. Always that of the file: a tree can come from a text that was made neutral.
    pub fn text(&self, piece: impl Piece) -> &'a str {
        // Pieces begin and end between characters, unless an error has cut one in two.
        let (text, range) = (self.text.as_str(), piece.range());
        let end = text.ceil_char_boundary(range.end);
        &text[text.floor_char_boundary(range.start)..end]
    }

    pub fn get(&self, owner: Owner) -> &Symbol {
        &self.symbols[owner.0]
    }

    /// Adds a declaration that is called as `name` is written.
    pub fn add(
        &mut self,
        name: impl Piece,
        kind: SymbolKind,
        owner: Option<Owner>,
        whole: Range<usize>,
        flags: Flags,
    ) -> Owner {
        let name = name.range();
        self.add_as(self.text(name.clone()), name, kind, owner, whole, flags)
    }

    /// Adds a declaration with another name than its place shows, like a text without its quotes.
    pub fn add_as(
        &mut self,
        own_name: &str,
        at: impl Piece,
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
                at: self.text.position(at.range().start),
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
