//! From a text to a tree, and the places that the parser did not understand.

use std::ops::Range;
use std::sync::LazyLock;

use oma_code_core::{Language, ProjectPath};
use regex::bytes::{Regex, RegexBuilder};
use tree_sitter::{Node, Parser, Tree};

/// A grammar. JavaScript is read with that of TSX, which knows everything JavaScript has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Grammar {
    TypeScript,
    Tsx,
    Python,
    Dart,
}

impl Grammar {
    /// The grammar for a file.
    pub fn of(path: &ProjectPath) -> Option<Self> {
        Some(match (Language::of(path)?, path.extension()) {
            (Language::TypeScript, Some("ts" | "mts" | "cts")) => Self::TypeScript,
            (Language::TypeScript, _) => Self::Tsx,
            (Language::Python, _) => Self::Python,
            (Language::Dart, _) => Self::Dart,
        })
    }

    fn language(self) -> tree_sitter::Language {
        match self {
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX,
            Self::Python => tree_sitter_python::LANGUAGE,
            Self::Dart => tree_sitter_dart::LANGUAGE,
        }
        .into()
    }
}

/// A tree, and the stretches of the text that it does not explain.
pub(crate) struct Parsed {
    pub tree: Tree,
    pub gaps: Vec<Range<usize>>,
}

/// Reads a text. When something is not understood, forms that are valid and that the grammar does not know
/// are made neutral and the text is read once more. Every place in the tree is one of the original text.
pub(crate) fn parse(grammar: Grammar, text: &str) -> Parsed {
    let first = read(grammar, text.as_bytes());
    if first.gaps.is_empty() {
        return first;
    }
    let second = neutral(grammar, text.as_bytes()).map(|text| read(grammar, &text));
    match second {
        Some(second) if second.gaps.len() < first.gaps.len() => second,
        _ => first,
    }
}

fn read(grammar: Grammar, text: &[u8]) -> Parsed {
    let mut parser = Parser::new();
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
fn gaps(grammar: Grammar, tree: &Tree) -> Vec<Range<usize>> {
    let root = tree.root_node();
    if root.is_error() {
        return vec![root.byte_range()];
    }
    let mut gaps = Vec::new();
    walk(root, |node| {
        // The grammar of Dart can make up a name without marking it: then the node is empty.
        let made_up = grammar == Grammar::Dart && node.is_named() && node.byte_range().is_empty();
        if node.is_error() || node.is_missing() || made_up {
            gaps.push(node.byte_range());
            return false;
        }
        node.has_error() || grammar == Grammar::Dart
    });
    gaps
}

/// What stands in the place of a form that the grammar does not know: its first byte, and all others.
type Instead = (u8, u8);
const NOTHING: Instead = (b' ', b' ');
/// A name of the same length. The text of the file still says what it is called.
const NAME: Instead = (b'x', b'_');
const SHORT_NAME: Instead = (b'x', b' ');
const END: Instead = (b';', b' ');

/// Valid forms that a grammar does not know. The first group of each pattern is replaced. None of these
/// groups holds a declaration, and each has as many opening as closing brackets and quotes.
type Forms = Vec<(Regex, Instead)>;

fn forms(forms: &[(&str, Instead)]) -> Forms {
    let compiled = |&(pattern, instead): &(&str, Instead)| {
        // Blanks and the ends of words are those of ASCII, which needs no tables.
        let pattern = RegexBuilder::new(pattern).unicode(false).build();
        (pattern.expect("a test uses every pattern"), instead)
    };
    forms.iter().map(compiled).collect()
}

static TYPESCRIPT: LazyLock<Forms> = LazyLock::new(|| {
    forms(&[
        // load<typeof import("./x")>(), and import("./x").Name[] as a type
        (r#"\b(import\s*\(\s*(?:"[^"\n]*"|'[^'\n]*')\s*\))"#, NAME),
        // export type * from "./x"
        (r"\bexport\s+(type)\s*\*", NOTHING),
        // import defer * as x from "./x"
        (r"\bimport\s+(defer)\s+\*", NOTHING),
        // interface Box<in out T>
        (r"[<,]\s*(in\s+out|in|out)\s+[A-Za-z_$]", NOTHING),
        // static accessor size = 1
        (r#"\b(accessor)\s+[A-Za-z_$#\["']"#, NOTHING),
        // { abstract: boolean }
        (r"\b(abstract|accessor)\s*\??\s*[:(]", NAME),
    ])
});

static PYTHON: LazyLock<Forms> = LazyLock::new(|| {
    forms(&[
        // lazy import json, since Python 3.15
        (r"(?m)^[ \t]*lazy([ \t])[ \t]*(?:import|from)\b", END),
        // class Box[T: Shape = Square], since Python 3.13; up to two brackets lie inside of each other
        (
            r"\b(?:class|def|type)\s+\w+\s*\[\s*((?:[^\[\]]|\[(?:[^\[\]]|\[[^\[\]]*\])*\])+)\]",
            SHORT_NAME,
        ),
    ])
});

/// The text with every known form made neutral. Nothing when it has none.
fn neutral(grammar: Grammar, text: &[u8]) -> Option<Vec<u8>> {
    let forms = match grammar {
        Grammar::TypeScript | Grammar::Tsx => &*TYPESCRIPT,
        Grammar::Python => &*PYTHON,
        Grammar::Dart => return None,
    };
    let mut changed: Option<Vec<u8>> = None;
    for (pattern, (first, rest)) in forms {
        for found in pattern.captures_iter(text) {
            let group = found.get(1).expect("every pattern has one group");
            let bytes = &mut changed.get_or_insert_with(|| text.to_vec())[group.range()];
            for (at, byte) in bytes.iter_mut().enumerate() {
                if !matches!(byte, b'\n' | b'\r') {
                    *byte = if at == 0 { *first } else { *rest };
                }
            }
        }
    }
    changed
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

    const ALL: [Grammar; 4] = [
        Grammar::TypeScript,
        Grammar::Tsx,
        Grammar::Python,
        Grammar::Dart,
    ];

    fn unread(grammar: Grammar, text: &str) -> Vec<&str> {
        let gaps = parse(grammar, text).gaps;
        gaps.into_iter().map(|gap| &text[gap]).collect()
    }

    #[test]
    fn every_grammar_loads() {
        for grammar in ALL {
            assert!(read(grammar, b"").gaps.is_empty(), "{grammar:?}");
        }
    }

    #[test]
    fn the_ending_decides() {
        for (path, grammar) in [
            ("a.d.ts", Some(Grammar::TypeScript)),
            ("src/b.mts", Some(Grammar::TypeScript)),
            ("c.tsx", Some(Grammar::Tsx)),
            ("d.cjs", Some(Grammar::Tsx)),
            ("e.pyi", Some(Grammar::Python)),
            ("f.dart", Some(Grammar::Dart)),
            ("g.rs", None),
            ("ts", None),
        ] {
            assert_eq!(Grammar::of(&ProjectPath::new(path).unwrap()), grammar);
        }
    }

    /// Valid forms that the grammars of these versions do not read alone.
    #[test]
    fn known_forms_leave_no_gap() {
        for text in [
            r#"const a = await load<typeof import("./x")>();"#,
            r#"type A = { b?: import("./x").B["c"]; d: import('./y').D[] };"#,
            r#"export type * from "./x";"#,
            r#"export type * as x from "./x";"#,
            r#"import defer * as x from "./x";"#,
            "type A<in out T, in U, out V> = T;",
            "class A { static accessor x = 1; private static accessor #y = 2; }",
            "interface A { abstract: boolean; b(): void }",
            "class A { abstract: boolean; accessor?: string }",
            "interface A { abstract(): void }",
        ] {
            assert!(!read(Grammar::TypeScript, text.as_bytes()).gaps.is_empty());
            assert_eq!(unread(Grammar::TypeScript, text), [""; 0], "{text}");
        }
        for text in [
            "lazy import json\n",
            "if x:\n    lazy from . import (a,\n        b as c)\n",
            "class A[T: b.C = int, U: (int, str) = str, *Ts = *tuple[int, ...]]: ...\n",
            "def f[\n    T: list[dict[str, int]] = list[int],\n](a: T, b: int = 3) -> T: ...\n",
            "type A[T = int, **P = [int, str]] = Callable[P, T]\n",
        ] {
            assert!(!read(Grammar::Python, text.as_bytes()).gaps.is_empty());
            assert_eq!(unread(Grammar::Python, text), [""; 0], "{text}");
        }
    }

    #[test]
    fn what_is_broken_stays_a_gap() {
        for (grammar, text) in [
            (
                Grammar::TypeScript,
                "class A { one() { if (x { } two() {} }",
            ),
            (
                Grammar::TypeScript,
                "export type * from \"./x\"; const = 1;",
            ),
            (Grammar::Tsx, "const a = <div>;"),
            (Grammar::Python, "def a(:\n    pass\n"),
            (Grammar::Dart, "class A { void b( {} }"),
            (Grammar::Dart, "void main() { var = 1; }"),
        ] {
            assert_ne!(unread(grammar, text), [""; 0], "{text}");
        }
    }

    /// `accessor` is a word like any other, too. Making it neutral must not add a gap.
    #[test]
    fn the_reading_with_fewer_gaps_counts() {
        let text = "const = 1; if (accessor in b) {}";
        assert_eq!(unread(Grammar::TypeScript, text).len(), 1);
    }

    #[test]
    fn a_neutral_text_has_the_same_places() {
        let text = "export type * from \"./한\";\nlet a: import(\"./한\").B[];\r\n";
        let changed = neutral(Grammar::TypeScript, text.as_bytes()).unwrap();
        assert_eq!(changed.len(), text.len());
        let ends = |text: &[u8]| {
            let ends = text.iter().enumerate().filter(|(_, byte)| **byte == b'\n');
            ends.map(|(at, _)| at).collect::<Vec<_>>()
        };
        assert_eq!(ends(&changed), ends(text.as_bytes()));
    }
}
