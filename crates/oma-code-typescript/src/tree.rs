//! The syntax tree of a file as the compiler hands it out: seven numbers for each node, in the order of the
//! text, and behind them the strings. It is read where it lies, nothing is built from it.
//!
//! Places are UTF-16 units from the beginning of the file, as the compiler counts.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::HashMap;
use std::ops::Range;

use crate::pinned::{ENCODING, Flags, Kind, Part, nodes, place};

/// Where the parts of the encoding begin is written at these bytes.
const STRING_OFFSETS: usize = 24;
const STRINGS: usize = 28;
const EXTENDED: usize = 32;
const NODES: usize = 40;
/// The number that the compiler has given to this tree.
const ID: usize = 44;

/// Numbers of a node.
const KIND: usize = 0;
const BEGIN: usize = 1;
const END: usize = 2;
const NEXT: usize = 3;
const PARENT: usize = 4;
const DATA: usize = 5;
const FLAGS: usize = 6;
const NUMBERS: usize = 7;

/// A list of nodes is no node of the language, but it has a place in the encoding.
const LIST: Kind = Kind(u32::MAX);

/// What the data of a node is: which children it has, a string, or the place of more data.
const FORM: u32 = 0b11 << 30;
const IS_STRING: u32 = 0b01 << 30;
const IS_EXTENDED: u32 = 0b10 << 30;
const CHILDREN: u32 = 0xFF;
const INDEX: u32 = 0xFF_FFFF;

/// In the data of the part of a class that names others: it says `implements`, not `extends`. In that of the type
/// `import("./cart").total`: it has `typeof` in front. In that of an export: it is `export = cart`.
const IMPLEMENTS: u32 = 1 << 24;
const TYPEOF: u32 = 1 << 24;
const EQUALS: u32 = 1 << 24;

/// Where the data of a file says by which node it is a module.
const MODULE: usize = 44;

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
    pub fn read(mut bytes: Vec<u8>) -> Option<Self> {
        // The compiler has written it with room for twice as much.
        bytes.shrink_to_fit();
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

    /// So many bytes it takes.
    pub fn size(&self) -> usize {
        self.bytes.len()
    }

    /// The number of this tree in questions.
    pub fn id(&self) -> u64 {
        let half = |at| u64::from(number(&self.bytes, at).unwrap_or(0));
        half(ID) | half(ID + 4) << 32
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

    /// Is the file an ES module? Then only those who import it know what it declares.
    pub fn is_module(&self) -> bool {
        let sign = self.extended(self.number(1, DATA), MODULE);
        sign.is_some_and(|node| node != 0)
    }

    /// The smallest node that covers this place, with the space and the comments in front of it.
    pub fn around(&self, at: u32) -> Node<'_> {
        let covers = |node: &Node| node.begin() <= at && at < node.end();
        let nodes = self.root().below().filter(covers);
        nodes.last().unwrap_or(self.node(0))
    }

    /// The name that ends at this place, or the string whose text does. Nothing inside of comments and text.
    pub fn name_at(&self, end: u32) -> Node<'_> {
        let names = self.names.get_or_init(|| {
            let mut names = HashMap::new();
            for node in self.root().below() {
                if node.is_word() {
                    names.insert(node.end(), node.at);
                } else if node.is_quoted() {
                    // Its end lies behind the quote.
                    names.entry(node.end() - 1).or_insert(node.at);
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

    /// More data of a node, for which its own number has no room.
    fn extended(&self, data: u32, offset: usize) -> Option<u32> {
        let extended = number(&self.bytes, EXTENDED)? as usize;
        number(&self.bytes, extended + (data & INDEX) as usize + offset)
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

    /// Where a name or a word like `this` stands, without the space in front of it, and a text without its
    /// quotes.
    pub fn word(self) -> Range<u32> {
        let end = self.end() - u32::from(self.is_quoted());
        let length = match self.kind() {
            Kind::THIS_KEYWORD | Kind::THIS_TYPE => 4,
            Kind::SUPER_KEYWORD => 5,
            _ if self.is_word() || self.is_quoted() => {
                let length = self.text().encode_utf16().count();
                u32::try_from(length).unwrap_or(u32::MAX)
            }
            _ => end - self.begin(),
        };
        end.saturating_sub(length)..end
    }

    /// The node that this one is part of. A list is none.
    pub fn parent(self) -> Self {
        let mut above = self.with(self.number(PARENT));
        while above.kind() == LIST {
            above = above.with(above.number(PARENT));
        }
        above
    }

    /// A missing node of the same tree.
    pub fn missing(self) -> Self {
        self.with(0)
    }

    /// All nodes that this one is part of, the nearest first.
    pub fn above(self) -> impl Iterator<Item = Self> + use<'t> {
        let next = |node: &Self| Some(node.parent());
        let all = std::iter::successors(Some(self), next).skip(1);
        all.take_while(|node| !node.is_missing())
    }

    /// Is it a name, or a number that stands for one?
    pub fn is_word(self) -> bool {
        let words = [
            Kind::IDENTIFIER,
            Kind::PRIVATE_IDENTIFIER,
            Kind::NUMERIC_LITERAL,
        ];
        words.contains(&self.kind())
    }

    /// Is it a text in quotation marks?
    pub fn is_quoted(self) -> bool {
        let texts = [Kind::STRING_LITERAL, Kind::NO_SUBSTITUTION_TEMPLATE_LITERAL];
        texts.contains(&self.kind())
    }

    /// Does this part of a class begin with `implements`? Else it begins with `extends`.
    pub fn implements(self) -> bool {
        self.number(DATA) & IMPLEMENTS != 0
    }

    /// Does this type begin with `typeof`, as in `typeof import("./cart").total`?
    pub fn is_typeof(self) -> bool {
        self.kind() == Kind::IMPORT_TYPE && self.number(DATA) & TYPEOF != 0
    }

    /// Is it `export = cart`, and not `export default cart`?
    pub fn is_export_equals(self) -> bool {
        self.kind() == Kind::EXPORT_ASSIGNMENT && self.number(DATA) & EQUALS != 0
    }

    /// Could the compiler not read a part of this node?
    pub fn has_mistake(self) -> bool {
        Flags(self.number(FLAGS)).has(nodes::THIS_NODE_OR_ANY_SUB_NODES_HAS_ERROR)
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
        (self.at + 1..self.behind())
            .map(move |at| self.with(at))
            .filter(|node| node.kind() != LIST)
    }

    /// Goes over this node and all inside of it, in the order of the text. Where `enter` says no it passes
    /// over what is inside.
    pub fn visit(self, mut enter: impl FnMut(Self) -> bool) {
        let (mut at, behind) = (self.at, self.behind());
        while at < behind {
            let node = self.with(at);
            let goes_in = node.kind() == LIST || enter(node);
            at = if goes_in { at + 1 } else { node.behind() };
        }
    }

    /// Is this the other node, or does that one stand somewhere inside of it?
    pub fn covers(self, other: Self) -> bool {
        (self.at..self.behind()).contains(&other.at)
    }

    /// The number of the node that follows behind all of this one.
    fn behind(self) -> u32 {
        let mut last = self;
        while !last.is_missing() && last.number(NEXT) == 0 {
            last = last.with(last.number(PARENT));
        }
        match last.number(NEXT) {
            0 if self.is_missing() => 0,
            0 => self.tree.count,
            next => next,
        }
    }

    /// What a name, a string or a piece of text says, without quotes; and the text of the whole file.
    pub fn text(self) -> Cow<'t, str> {
        let data = self.number(DATA);
        match data & FORM {
            IS_STRING => self.tree.string(data & INDEX),
            IS_EXTENDED => {
                let first = self.tree.extended(data, 0);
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
        assert_eq!(tree.root().text(), text);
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
    fn where_a_word_stands() {
        let text = "class A { /* é🚀 */ total = 1; \"b c\" = `d`; e(): this { return this; } }";
        let tree = tree("a.ts", text);
        let units: Vec<_> = text.encode_utf16().collect();
        let words = tree.root().below().map(|node| (node.kind(), node.word()));
        let words = words.map(|(kind, word)| {
            let word = &units[word.start as usize..word.end as usize];
            (kind, String::from_utf16(word).unwrap())
        });
        let kinds = [
            Kind::IDENTIFIER,
            Kind::STRING_LITERAL,
            Kind::NO_SUBSTITUTION_TEMPLATE_LITERAL,
            Kind::THIS_TYPE,
            Kind::THIS_KEYWORD,
        ];
        let words = words.filter(|(kind, _)| kinds.contains(kind));
        let words: Vec<_> = words.map(|(_, word)| word).collect();
        assert_eq!(words, ["A", "total", "b c", "d", "e", "this", "this"]);
    }

    #[test]
    fn what_covers_a_place() {
        let text = "const cart = { total: 1 };";
        let tree = tree("a.ts", text);
        let around = |word: &str| tree.around(u32::try_from(text.find(word).unwrap()).unwrap());
        assert_eq!(around("total").text(), "total");
        assert_eq!(around("1").kind(), Kind::NUMERIC_LITERAL);
        assert_eq!(
            tree.name_at(u32::try_from(text.find(" }").unwrap()).unwrap())
                .text(),
            "1"
        );
        assert_eq!(around("};").kind(), Kind::OBJECT_LITERAL_EXPRESSION);
        assert!(tree.around(1000).is_missing());
    }

    #[test]
    fn what_makes_a_module() {
        for (name, text, module) in [
            ("a.ts", "export const a = 1;", true),
            ("a.ts", "import \"./b\";", true),
            ("a.ts", "const a = 1;", false),
            (
                "a.d.ts",
                "declare module \"a\" { export const b: 1 }",
                false,
            ),
            ("a.js", "exports.a = 1;", false),
        ] {
            assert_eq!(tree(name, text).is_module(), module, "{text}");
        }
    }

    #[test]
    fn two_ways_to_export_a_value() {
        for (text, is_equal) in [
            ("export = cart;", true),
            ("export default cart;", false),
            ("export default (class {});", false),
            ("export { cart };", false),
        ] {
            let tree = tree("a.ts", text);
            let export = tree.root().children().next().unwrap();
            assert_eq!(export.is_export_equals(), is_equal, "{text}");
        }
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
        let mut seen = Vec::new();
        tree.root().visit(|node| {
            seen.push(node.text().into_owned());
            node.kind() != Kind::BLOCK && node.kind() != Kind::PARAMETER
        });
        seen.retain(|text| !text.is_empty() && !text.contains(' '));
        assert_eq!(seen, ["f", "c"]);
        tree.node(0).visit(|node| panic!("{node:?}"));
        let inside = tree.root().below().filter(|node| f.covers(*node));
        assert_eq!(inside.count(), 1 + f.below().count());
        assert!(!tree.node(0).covers(tree.root()));
        let a = f.children().nth(1).unwrap();
        assert_eq!((a.parent(), a.child(Part::Name).text().as_ref()), (f, "a"));
        assert!(tree.root().parent().is_missing());
        assert!(tree.node(0).parent().is_missing());
        assert!(tree.node(u32::MAX).is_missing());
    }

    #[test]
    fn what_a_node_says_beside_its_children() {
        let text = "let a: typeof import(\"b\").c, d: import(\"b\").C, e; class F extends G implements H {}";
        let tree = tree("a.ts", text);
        for (name, is_typeof) in [("a", true), ("d", false), ("e", false)] {
            let variable = named(&tree, name);
            assert_eq!(variable.child(Part::Type).is_typeof(), is_typeof, "{name}");
            assert!(!variable.is_typeof(), "{name}");
        }
        let parts = tree.root().below();
        let parts = parts.filter(|node| node.kind() == Kind::HERITAGE_CLAUSE);
        let parts: Vec<_> = parts
            .map(|part| (part.implements(), part.is_typeof()))
            .collect();
        assert_eq!(parts, [(false, false), (true, false)]);
    }

    #[test]
    fn a_mistake() {
        for (text, has_mistake) in [
            ("f(a, b); let c", false),
            ("f(a b); let c", true),
            ("const a = ; let c", true),
            ("(a in b, d); let c", false),
            ("{ a: ) } let c", true),
        ] {
            let tree = tree("a.ts", text);
            assert_eq!(tree.root().has_mistake(), has_mistake, "{text}");
            assert!(!named(&tree, "c").has_mistake(), "{text}");
        }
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
