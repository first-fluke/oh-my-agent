//! The syntax tree of a file as the compiler hands it out: seven numbers for each node, in the order of the
//! text, and behind them the strings. It is read where it lies, nothing is built from it.
//!
//! Places are UTF-16 units from the beginning of the file, as the compiler counts.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::HashMap;

use crate::pinned::{ENCODING, Kind, Part, place};

/// Where the parts of the encoding begin is written at these bytes.
const STRING_OFFSETS: usize = 24;
const STRINGS: usize = 28;
const EXTENDED: usize = 32;
const NODES: usize = 40;

/// Numbers of a node.
const KIND: usize = 0;
const BEGIN: usize = 1;
const END: usize = 2;
const NEXT: usize = 3;
const PARENT: usize = 4;
const DATA: usize = 5;
const NUMBERS: usize = 7;

/// A list of nodes is no node of the language, but it has a place in the encoding.
const LIST: Kind = Kind(u32::MAX);

/// What the data of a node is: which children it has, a string, or the place of more data.
const FORM: u32 = 0b11 << 30;
const IS_STRING: u32 = 0b01 << 30;
const IS_EXTENDED: u32 = 0b10 << 30;
const CHILDREN: u32 = 0xFF;
const INDEX: u32 = 0xFF_FFFF;

pub struct Tree {
    bytes: Vec<u8>,
    nodes: usize,
    count: u32,
    names: OnceCell<HashMap<u32, u32>>,
}

/// A node, or nothing: what a missing node is asked for is missing, too. So a way through the tree needs no
/// check at every step.
#[derive(Clone, Copy)]
pub struct Node<'t> {
    tree: &'t Tree,
    at: u32,
}

impl Tree {
    /// Nothing when this is not a tree in the encoding of the pinned version.
    pub fn read(bytes: Vec<u8>) -> Option<Self> {
        let nodes = number(&bytes, NODES)? as usize;
        let length = bytes.len().checked_sub(nodes)?;
        let whole = bytes[3] == ENCODING && length % (4 * NUMBERS) == 0;
        let count = u32::try_from(length / (4 * NUMBERS)).ok()?;
        (whole && count > 1).then_some(Self {
            bytes,
            nodes,
            count,
            names: OnceCell::new(),
        })
    }

    /// The whole file.
    pub fn root(&self) -> Node<'_> {
        self.node(1)
    }

    /// The node with this number, which is the beginning of its handle.
    pub fn node(&self, at: u32) -> Node<'_> {
        let there = at < self.count;
        Node {
            tree: self,
            at: if there { at } else { 0 },
        }
    }

    /// The text of the file.
    pub fn text(&self) -> Cow<'_, str> {
        self.root().text()
    }

    /// The name that ends at this place, or the string whose text does. Nothing inside of comments and text.
    pub fn name_at(&self, end: u32) -> Node<'_> {
        let names = self.names.get_or_init(|| {
            let mut names = HashMap::new();
            for node in self.root().below() {
                match node.kind() {
                    Kind::IDENTIFIER | Kind::PRIVATE_IDENTIFIER => {
                        names.insert(node.end(), node.at);
                    }
                    // Its end lies behind the quote.
                    Kind::STRING_LITERAL | Kind::NO_SUBSTITUTION_TEMPLATE_LITERAL => {
                        names.entry(node.end() - 1).or_insert(node.at);
                    }
                    _ => {}
                }
            }
            names
        });
        self.node(names.get(&end).copied().unwrap_or(0))
    }

    fn number(&self, at: u32, which: usize) -> u32 {
        number(
            &self.bytes,
            self.nodes + 4 * (NUMBERS * at as usize + which),
        )
        .unwrap_or(0)
    }

    fn string(&self, index: u32) -> Cow<'_, str> {
        let part = |header| number(&self.bytes, header).unwrap_or(0) as usize;
        let edge = |index| part(part(STRING_OFFSETS) + 4 * index as usize);
        let strings = part(STRINGS);
        let bytes = self
            .bytes
            .get(strings + edge(index)..strings + edge(index + 1));
        String::from_utf8_lossy(bytes.unwrap_or_default())
    }
}

fn number(bytes: &[u8], at: usize) -> Option<u32> {
    let four = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes(four.try_into().ok()?))
}

impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at
    }
}

impl std::fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{:?}[{}]", self.at, self.kind(), self.end())
    }
}

impl<'t> Node<'t> {
    pub fn is_missing(self) -> bool {
        self.at == 0
    }

    pub fn index(self) -> u32 {
        self.at
    }

    fn number(self, which: usize) -> u32 {
        self.tree.number(self.at, which)
    }

    fn with(self, at: u32) -> Self {
        Self { at, ..self }
    }

    /// `Kind::UNKNOWN` for a missing node.
    pub fn kind(self) -> Kind {
        Kind(self.number(KIND))
    }

    /// Where it begins, with the space and the comments in front of it.
    pub fn begin(self) -> u32 {
        self.number(BEGIN)
    }

    pub fn end(self) -> u32 {
        self.number(END)
    }

    /// The node that this one is part of. A list is none.
    pub fn parent(self) -> Self {
        let mut above = self.with(self.number(PARENT));
        while above.kind() == LIST {
            above = above.with(above.number(PARENT));
        }
        above
    }

    /// What stands directly in this node, in the order of the encoding. A list counts as one.
    fn parts(self) -> impl Iterator<Item = Self> + use<'t> {
        let first = self.tree.node(self.at + 1);
        let has = !self.is_missing() && first.number(PARENT) == self.at;
        let mut next = if has { first } else { self.with(0) };
        std::iter::from_fn(move || {
            let part = next;
            next = part.with(part.number(NEXT));
            (!part.is_missing()).then_some(part)
        })
    }

    /// The nodes that are part of this one, in the order of the text; the comment that documents it is none.
    pub fn children(self) -> impl Iterator<Item = Self> + use<'t> {
        self.parts()
            .flat_map(|part| {
                let list = part.kind() == LIST;
                let inside = if list { part } else { part.with(0) };
                (!list).then_some(part).into_iter().chain(inside.parts())
            })
            .filter(|part| part.kind() != Kind::JS_DOC)
    }

    /// The child that is this to the node, like the initializer of a variable.
    pub fn child(self, part: Part) -> Self {
        let data = self.number(DATA);
        let bit = place(self.kind(), part).map_or(0, |place| 1 << place);
        if data & FORM != 0 || data & CHILDREN & bit == 0 {
            return self.with(0);
        }
        let before = (data & (bit - 1)).count_ones() as usize;
        self.parts().nth(before).unwrap_or(self.with(0))
    }

    /// Every node inside of this one, in the order of the text.
    pub fn below(self) -> impl Iterator<Item = Self> + use<'t> {
        let mut last = self;
        while !last.is_missing() && last.number(NEXT) == 0 {
            last = last.with(last.number(PARENT));
        }
        let behind = match last.number(NEXT) {
            0 if self.is_missing() => 0,
            0 => self.tree.count,
            next => next,
        };
        (self.at + 1..behind)
            .map(move |at| self.with(at))
            .filter(|node| node.kind() != LIST)
    }

    /// What a name, a string or a piece of text says, without quotes; and the text of the whole file.
    pub fn text(self) -> Cow<'t, str> {
        let data = self.number(DATA);
        match data & FORM {
            IS_STRING => self.tree.string(data & INDEX),
            IS_EXTENDED => {
                let extended = number(&self.tree.bytes, EXTENDED).unwrap_or(0) as usize;
                let first = number(&self.tree.bytes, extended + (data & INDEX) as usize);
                first.map_or(Cow::Borrowed(""), |index| self.tree.string(index))
            }
            _ => Cow::Borrowed(""),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::tree;

    /// The first node with a name that says this.
    fn named<'t>(tree: &'t Tree, name: &str) -> Node<'t> {
        let mut all = tree.root().below();
        all.find(|node| node.child(Part::Name).text() == name)
            .unwrap_or(tree.node(0))
    }

    #[test]
    fn a_name_by_its_end() {
        let text = "/* é🚀 a */ let a = \"b\", c = `d`; // a";
        let tree = tree("a.ts", text);
        assert_eq!(tree.text(), text);
        let units = |text: &str| u32::try_from(text.encode_utf16().count()).unwrap();
        let end = |before: &str| units(&text[..text.find(before).unwrap() + before.len()]);
        assert_eq!(tree.name_at(end("let a")).text(), "a");
        assert_eq!(tree.name_at(end("\"b")).kind(), Kind::STRING_LITERAL);
        assert_eq!(tree.name_at(end("\"b")).text(), "b");
        assert_eq!(tree.name_at(end("`d")).text(), "d");
        assert!(tree.name_at(end("🚀 a")).is_missing(), "in a comment");
        assert!(tree.name_at(units(text)).is_missing(), "in a comment");
        assert!(tree.name_at(end("let")).is_missing(), "a keyword");
    }

    #[test]
    fn a_child_by_what_it_is() {
        let text = "/** says it */
            const list: number[] = [1, 2], none = () => 1;
            class Cart { /** says it */ total?: number; #open = 1; add(item: string, count = 1) {} }
            abstract class Shop { abstract close(): void }";
        let tree = tree("a.ts", text);
        let list = named(&tree, "list");
        assert_eq!(list.child(Part::Initializer).children().count(), 2);
        let end = text.find("[] =").unwrap() + 2;
        assert_eq!(list.child(Part::Type).end() as usize, end);
        assert!(named(&tree, "none").child(Part::Type).is_missing());
        assert!(named(&tree, "#open").child(Part::Type).is_missing());
        // The comment that says what `total` is comes last in the tree, but it is no initializer.
        let total = named(&tree, "total");
        assert!(total.child(Part::Initializer).is_missing());
        assert!(!total.child(Part::Type).is_missing());
        assert_eq!(total.children().last(), Some(total.child(Part::Type)));
        let add = named(&tree, "add");
        assert_eq!(add.child(Part::Body).end(), add.end());
        assert_eq!(add.children().count(), 4, "a name, two parameters, a body");
        assert!(named(&tree, "close").child(Part::Body).is_missing());
        // A node has no child that nodes of its kind never have.
        assert!(tree.root().child(Part::Name).is_missing());
    }

    #[test]
    fn a_way_up_and_down() {
        let tree = tree("a.ts", "function f(a, b) { return a }\nlet c");
        let f = named(&tree, "f");
        assert_eq!(f.parent(), tree.root());
        let names = |node: Node<'_>| -> Vec<String> {
            let names = node.below().filter(|node| node.kind() == Kind::IDENTIFIER);
            names.map(|name| name.text().into_owned()).collect()
        };
        assert_eq!(names(f), ["f", "a", "b", "a"]);
        assert_eq!(names(f.child(Part::Body)), ["a"]);
        assert_eq!(names(tree.root()), ["f", "a", "b", "a", "c"]);
        assert_eq!(names(tree.node(0)), [""; 0]);
        let a = f.children().nth(1).unwrap();
        assert_eq!((a.parent(), a.child(Part::Name).text().as_ref()), (f, "a"));
        assert!(tree.root().parent().is_missing());
        assert!(tree.node(0).parent().is_missing());
        assert!(tree.node(u32::MAX).is_missing());
    }

    /// The types in the comments of a JavaScript file are types of the tree.
    #[test]
    fn a_type_in_a_comment() {
        let tree = tree("a.js", "/** @type {Cart} */ let a = 1;");
        let a = named(&tree, "a");
        assert_eq!(a.child(Part::Type).end(), 15);
        assert_eq!(a.child(Part::Initializer).end(), 29);
    }

    #[test]
    fn what_is_no_tree() {
        assert!(Tree::read(Vec::new()).is_none());
        assert!(Tree::read(vec![0; 100]).is_none());
        let mut bytes = tree("a.ts", "let a").bytes;
        assert!(Tree::read(bytes.clone()).is_some());
        assert!(Tree::read(bytes[..bytes.len() - 1].to_vec()).is_none());
        bytes[3] += 1;
        assert!(Tree::read(bytes).is_none(), "another version");
    }
}
