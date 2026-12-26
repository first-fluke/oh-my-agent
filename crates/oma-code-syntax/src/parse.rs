//! From a text to a tree of tree-sitter, and the places that the parser did not understand.

use std::sync::{LazyLock, Once};

use oma_code_memory::c;
use tree_sitter::{Allocator, Node, Parser, Tree, set_allocator};

use crate::collect::{Collector, Gap};
use crate::neutral::Forms;

/// The languages that are read with a grammar of tree-sitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Grammar {
    Python,
    Dart,
}

impl Grammar {
    fn language(self) -> tree_sitter::Language {
        match self {
            Self::Python => tree_sitter_python::LANGUAGE,
            Self::Dart => tree_sitter_dart::LANGUAGE,
        }
        .into()
    }

    /// Reads the text and hands in what was not understood. `rules` find the declarations in its tree.
    pub fn read(self, rules: fn(Node, &mut Collector), out: &mut Collector) {
        let Parsed { tree, gaps } = parse(self, out.whole_text());
        rules(tree.root_node(), out);
        let is_balanced = gaps.is_empty() || is_balanced(&tree);
        out.miss(gaps, is_balanced);
    }
}

/// A tree, and the stretches of the text that it does not explain.
struct Parsed {
    tree: Tree,
    gaps: Vec<Gap>,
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
            range: node.byte_range(),
            begin: around.start_byte(),
        }
    }
}

/// Reads a text. When something is not understood, forms that are valid and that the grammar does not know
/// are made neutral and the text is read once more. Every place in the tree is one of the original text.
fn parse(grammar: Grammar, text: &str) -> Parsed {
    let first = read(grammar, text);
    if first.gaps.is_empty() || grammar == Grammar::Dart {
        return first;
    }
    let other = PYTHON.neutral(text);
    if other == text {
        return first;
    }
    let second = read(grammar, &other);
    if second.gaps.len() < first.gaps.len() {
        second
    } else {
        first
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

fn read(grammar: Grammar, text: &str) -> Parsed {
    let mut parser = parser();
    parser
        .set_language(&grammar.language())
        .expect("a test loads every grammar with this version of the parser");
    let tree = parser
        .parse(text, None)
        .expect("only a missing language, a time limit or a cancelled parser gives no tree");
    let gaps = gaps(grammar, &tree);
    Parsed { tree, gaps }
}

/// Where the parser skipped something or made something up.
///
/// An error inside of a function counts like any other: the parser may have taken the declarations behind
/// it for a part of the body.
fn gaps(grammar: Grammar, tree: &Tree) -> Vec<Gap> {
    let root = tree.root_node();
    if root.is_error() {
        return vec![Gap::new(root.byte_range())];
    }
    let mut gaps = Vec::new();
    walk(root, |node| {
        // The grammar of Dart can make up a name without marking it: then the node is empty.
        let made_up = grammar == Grammar::Dart && node.is_named() && node.byte_range().is_empty();
        if node.is_error() || node.is_missing() || made_up {
            gaps.push(Gap::of(node));
            return false;
        }
        node.has_error() || grammar == Grammar::Dart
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

/// Forms that the grammar of Python does not know.
static PYTHON: LazyLock<Forms> = LazyLock::new(|| {
    Forms::new(&[
        // lazy import json, since Python 3.15
        (r"(?m)^[ \t]*lazy([ \t])[ \t]*(?:import|from)\b", "; "),
        // class Box[T: Shape = Square], since Python 3.13; up to two brackets lie inside of each other
        (
            r"\b(?:class|def|type)\s+\w+\s*\[\s*((?:[^\[\]]|\[(?:[^\[\]]|\[[^\[\]]*\])*\])+)\]",
            "x ",
        ),
    ])
});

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

    fn unread(grammar: Grammar, text: &str) -> Vec<&str> {
        let gaps = parse(grammar, text).gaps;
        gaps.into_iter().map(|gap| &text[gap.range]).collect()
    }

    #[test]
    fn every_grammar_loads() {
        for grammar in [Grammar::Python, Grammar::Dart] {
            assert!(read(grammar, "").gaps.is_empty(), "{grammar:?}");
        }
    }

    /// Valid forms that the grammars of these versions do not read alone.
    #[test]
    fn known_forms_leave_no_gap() {
        for text in [
            "lazy import json\n",
            "if x:\n    lazy from . import (a,\n        b as c)\n",
            "class A[T: b.C = int, U: (int, str) = str, *Ts = *tuple[int, ...]]: ...\n",
            "def f[\n    T: list[dict[str, int]] = list[int],\n](a: T, b: int = 3) -> T: ...\n",
            "type A[T = int, **P = [int, str]] = Callable[P, T]\n",
        ] {
            assert!(!read(Grammar::Python, text).gaps.is_empty());
            assert_eq!(unread(Grammar::Python, text), [""; 0], "{text}");
        }
    }

    #[test]
    fn what_is_broken_stays_a_gap() {
        for (grammar, text) in [
            (Grammar::Python, "def a(:\n    pass\n"),
            (Grammar::Dart, "class A { void b( {} }"),
            (Grammar::Dart, "void main() { var = 1; }"),
        ] {
            assert_ne!(unread(grammar, text), [""; 0], "{text}");
        }
    }

    /// Making a form neutral must not add a gap.
    #[test]
    fn the_reading_with_fewer_gaps_counts() {
        let text = "def a(:\n    pass\nclass B[C]: pass\n";
        assert_eq!(unread(Grammar::Python, text).len(), 1);
    }
}
