//! From a text to a tree of tree-sitter, and the places that the parser did not understand. Only Dart is read like this.

use std::sync::Once;

use oma_code_memory::c;
use tree_sitter::{Allocator, Node, Parser, Tree, set_allocator};

use crate::collect::{Collector, Gap};

/// Reads the text and hands in what was not understood. `rules` find the declarations in its tree.
pub(crate) fn read(rules: fn(Node, &mut Collector), out: &mut Collector) {
    let tree = parse(out.whole_text());
    rules(tree.root_node(), out);
    let gaps = gaps(&tree);
    let is_balanced = gaps.is_empty() || is_balanced(&tree);
    out.miss(gaps, is_balanced);
}

impl Gap {
    fn of(node: Node) -> Self {
        let is_part = |node: &Node| {
            let above = node.parent().filter(|above| above.parent().is_some());
            above.is_some_and(|above| !has(above, &["{"]))
        };
        let around =
            std::iter::successors(Some(node), |node| node.parent().filter(|_| is_part(node)));
        let around = around.last().unwrap_or(node);
        Self {
            begin: around.start_byte(),
            ..Self::new(node.byte_range())
        }
    }
}

/// The parser is written in C, and gets its memory from [our allocator](oma_code_memory) as well.
fn parser() -> Parser {
    static BEGIN: Once = Once::new();
    BEGIN.call_once(|| {
        let own = Allocator {
            malloc: c::malloc,
            calloc: c::calloc,
            realloc: c::realloc,
            free: c::free,
        };
        // SAFETY: they belong together and never give null, and their blocks begin at a multiple of 16. Nobody has
        // parsed anything before this, and all others wait here.
        unsafe { set_allocator(Some(own)) };
    });
    Parser::new()
}

fn parse(text: &str) -> Tree {
    let mut parser = parser();
    parser
        .set_language(&tree_sitter_dart::LANGUAGE.into())
        .expect("a test loads the grammar with this version of the parser");
    parser
        .parse(text, None)
        .expect("only a missing language, a time limit or a cancelled parser gives no tree")
}

/// Where the parser skipped something or made something up.
///
/// An error inside of a function counts like any other: the parser may have taken the declarations behind
/// it for a part of the body.
fn gaps(tree: &Tree) -> Vec<Gap> {
    let root = tree.root_node();
    if root.is_error() {
        return vec![Gap::new(root.byte_range())];
    }
    let mut gaps = Vec::new();
    walk(root, |node| {
        // The grammar can make up a name without marking it: then the node is empty.
        let made_up = node.is_named() && node.byte_range().is_empty();
        let is_gap = node.is_error() || node.is_missing() || made_up;
        if is_gap {
            gaps.push(Gap::of(node));
        }
        !is_gap
    });
    gaps
}

/// Has every bracket its partner? A parser meets a missing one only somewhere behind it, and until there it understands
/// everything, but not always as what it is: a member of a class as a statement in the method in front of it.
fn is_balanced(tree: &Tree) -> bool {
    let mut open = Vec::new();
    let mut is_balanced = true;
    walk(tree.root_node(), |node| {
        let partner = match node.kind() {
            _ if node.is_missing() => return true,
            "(" => ")",
            "[" => "]",
            "{" | "${" => "}",
            closing @ (")" | "]" | "}") => {
                is_balanced &= open.pop() == Some(closing);
                return true;
            }
            _ => return true,
        };
        open.push(partner);
        true
    });
    is_balanced && open.is_empty()
}

/// Visits what lies inside of a node, in the order of the text. `visit` says whether the inside of a node
/// is visited, too.
pub(crate) fn walk<'t>(node: Node<'t>, mut visit: impl FnMut(Node<'t>) -> bool) {
    let mut cursor = node.walk();
    if !cursor.goto_first_child() {
        return;
    }
    loop {
        if visit(cursor.node()) && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// All children, the punctuation too.
pub(crate) fn children<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    node.children(&mut node.walk()).collect()
}

/// The children that are more than punctuation.
pub(crate) fn named<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    node.named_children(&mut node.walk()).collect()
}

/// Has the node a child of one of these kinds?
pub(crate) fn has(node: Node, kinds: &[&str]) -> bool {
    node.children(&mut node.walk())
        .any(|child| kinds.contains(&child.kind()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_broken_is_a_gap() {
        for (text, is_broken) in [
            ("", false),
            ("class A { void b() {} }", false),
            ("class A { void b( {} }", true),
            ("void main() { var = 1; }", true),
        ] {
            assert_eq!(!gaps(&parse(text)).is_empty(), is_broken, "{text}");
        }
    }
}
