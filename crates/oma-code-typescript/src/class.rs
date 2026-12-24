//! Uses of a class that do not write its name, or that a constructor has through the name of its class.

use crate::pinned::{Kind, Part};
use crate::tree::Node;

const CLASSES: [Kind; 2] = [Kind::CLASS_DECLARATION, Kind::CLASS_EXPRESSION];

/// What has a `this` of its own.
const APART: [Kind; 9] = [
    Kind::CLASS_DECLARATION,
    Kind::CLASS_EXPRESSION,
    Kind::FUNCTION_DECLARATION,
    Kind::FUNCTION_EXPRESSION,
    Kind::METHOD_DECLARATION,
    Kind::GET_ACCESSOR,
    Kind::SET_ACCESSOR,
    Kind::CONSTRUCTOR,
    Kind::CLASS_STATIC_BLOCK_DECLARATION,
];

pub fn is_class(node: Node) -> bool {
    CLASSES.contains(&node.kind())
}

/// Every `this` in a static method or accessor: it is the class. Like the compiler's own search this leaves
/// out those in functions inside of them.
pub fn selves(class: Node) -> Vec<Node> {
    statics(class)
        .flat_map(|member| inside(member.child(Part::Body), Kind::THIS_KEYWORD, false))
        .collect()
}

/// `new this()` in a static method.
pub fn makes_itself(class: Node) -> Vec<Node> {
    let selves = statics(class)
        .flat_map(|member| inside(member.child(Part::Body), Kind::THIS_KEYWORD, true));
    selves.filter(|this| is_made(*this)).collect()
}

fn statics<'t>(class: Node<'t>) -> impl Iterator<Item = Node<'t>> {
    let methods = [
        Kind::METHOD_DECLARATION,
        Kind::GET_ACCESSOR,
        Kind::SET_ACCESSOR,
    ];
    class.children().filter(move |member| {
        let mut words = member.child(Part::Modifiers).children();
        methods.contains(&member.kind()) && words.any(|word| word.kind() == Kind::STATIC_KEYWORD)
    })
}

/// All words of this kind in a part of a function, except in what has a `this` of its own.
fn inside(part: Node, word: Kind, through_arrows: bool) -> Vec<Node> {
    let mut found = Vec::new();
    let mut queue = vec![part];
    while let Some(node) = queue.pop() {
        for child in node.children() {
            let kind = child.kind();
            if kind == word {
                found.push(child);
            } else if !APART.contains(&kind) && (through_arrows || kind != Kind::ARROW_FUNCTION) {
                queue.push(child);
            }
        }
    }
    found
}

/// Is the class with this name made here: `new Cart()`, `new shop.Cart()`?
pub fn is_made(name: Node) -> bool {
    let class = whole(name);
    let new = class.parent();
    new.kind() == Kind::NEW_EXPRESSION && new.child(Part::Expression) == class
}

/// The class that extends the one with this name, or a missing node.
pub fn heir(name: Node) -> Node {
    let clause = whole(name).parent().parent();
    let class = clause.parent();
    if clause.kind() == Kind::HERITAGE_CLAUSE && !clause.implements() && is_class(class) {
        class
    } else {
        name.missing()
    }
}

/// `shop.Cart`, when the name stands at its end.
fn whole(name: Node) -> Node {
    let access = name.parent();
    let is_last = access.child(Part::Name) == name;
    if access.kind() == Kind::PROPERTY_ACCESS_EXPRESSION && is_last {
        access
    } else {
        name
    }
}

/// The `super` in every `super()`, or nothing when the class takes over the constructor of the one above.
pub fn supers(class: Node) -> Option<Vec<Node>> {
    let constructors = class.children();
    let mut constructors = constructors
        .filter(|member| member.kind() == Kind::CONSTRUCTOR)
        .peekable();
    constructors.peek()?;
    let words = constructors.flat_map(|one| inside(one, Kind::SUPER_KEYWORD, true));
    let is_called = |word: &Node| word.parent().kind() == Kind::CALL_EXPRESSION;
    Some(words.filter(is_called).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::tree;
    use crate::tree::Tree;

    /// The class with this name.
    fn class<'t>(tree: &'t Tree, name: &str) -> Node<'t> {
        let mut classes = tree.root().below().filter(|node| is_class(*node));
        classes
            .find(|class| class.child(Part::Name).text() == name)
            .unwrap()
    }

    /// The lines in which some nodes end, from 1.
    fn lines(text: &str, nodes: &[Node]) -> Vec<usize> {
        let line = |node: &Node| text[..node.end() as usize].lines().count();
        let mut lines: Vec<_> = nodes.iter().map(line).collect();
        lines.sort_unstable();
        lines
    }

    #[test]
    fn this_is_the_class_in_static_methods() {
        let text = "class Cart {
            static count = this.name;
            static make() { return new this(); }
            static get size() { return this.length; }
            static set size(value) { this.name; }
            static late() { return () => new this(); }
            static other() { return function () { return new this(); }; }
            static inner() { return class { static make() { return new this(); } }; }
            static { this.name; }
            plain() { return this; }
        }";
        let tree = tree("cart.ts", text);
        let cart = class(&tree, "Cart");
        assert_eq!(lines(text, &selves(cart)), [3, 4, 5]);
        assert_eq!(lines(text, &makes_itself(cart)), [3, 6]);
    }

    #[test]
    fn classes_that_extend_another() {
        let text = "class Own extends Cart {
            constructor() { super(1); super.plain(); (() => super(2))(); }
        }
        class Heir extends shop.Cart {}
        class Other implements Cart {}
        class Declared extends Cart { constructor(); }
        interface Kind extends Cart {}
        new Cart(Cart); new shop.Cart(); new Cart.Part();";
        let tree = tree("cart.ts", text);
        let names: Vec<_> = tree
            .root()
            .below()
            .filter(|node| node.text() == "Cart")
            .collect();
        let heirs = names.iter().map(|name| heir(*name).child(Part::Name));
        let heirs: Vec<_> = heirs.map(|name| name.text().into_owned()).collect();
        let none = String::new;
        assert_eq!(heirs[..3], ["Own".into(), "Heir".into(), none()]);
        assert_eq!(heirs[3], "Declared");
        assert!(heirs[4..].iter().all(String::is_empty), "{heirs:?}");
        let made: Vec<_> = names.iter().map(|name| is_made(*name)).collect();
        assert_eq!(made[5..], [true, false, true, false]);

        let supers = |name| supers(class(&tree, name)).map(|words| lines(text, &words));
        assert_eq!(supers("Own"), Some(vec![2, 2]));
        assert_eq!(supers("Heir"), None);
        assert_eq!(supers("Declared"), Some(vec![]));
    }
}
