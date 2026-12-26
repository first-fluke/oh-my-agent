//! From a text to a tree, and the places that the parser did not understand.

use std::ops::Range;
use std::sync::{LazyLock, Once};

use oma_code_core::{Language, ProjectPath};
use oma_code_memory::c;
use regex::bytes::{Regex, RegexBuilder};
use tree_sitter::{Allocator, Node, Parser, Tree, set_allocator};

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
    pub gaps: Vec<Gap>,
}

/// A stretch of the text that a tree does not explain.
#[derive(Debug, Clone)]
pub(crate) struct Gap {
    pub range: Range<usize>,
    /// Where the statement or the member around it begins. What stands there in front of the gap can also be something else
    /// than the tree says.
    pub begin: usize,
}

impl Gap {
    pub fn new(range: Range<usize>) -> Self {
        let begin = range.start;
        Self { range, begin }
    }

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

fn read(grammar: Grammar, text: &[u8]) -> Parsed {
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
pub(crate) fn is_balanced(tree: &Tree) -> bool {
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

/// What stands in the place of a form that the grammar does not know: this text, and its last sign as often as it takes to
/// make it as long as the form.
type Instead = &'static str;
const NOTHING: Instead = " ";
/// A name of the same length. The text of the file still says what it is called.
const NAME: Instead = "x_";
const SHORT_NAME: Instead = "x ";
const END: Instead = "; ";
/// It declares a constant, too, and is as long.
const USING: Instead = "const";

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
        // interface Box<in out T>, also with a comment in front of it
        (
            r"[<,](?:\s|//[^\n]*\n|/\*[^*]*\*+(?:[^/*][^*]*\*+)*/)*(in\s+out|in|out)\s+[A-Za-z_$]",
            NOTHING,
        ),
        // static accessor size = 1
        (r#"\b(accessor)\s+[A-Za-z_$#\["']"#, NOTHING),
        // { abstract: boolean }, and class Box { abstract = false }
        (r"\b(abstract|accessor)\s*\??\s*[:(=;]", NAME),
        // sql<{ total?: number }[]>`select total`. Nothing here ends a statement or calls something, so what stands between
        // the brackets is a type.
        (
            r"(?x) [\w$)\]] (< \s*
                (?: [\w\x20\t$.\[\]-] | \s* [,|&] \s* | '[^'\n]*' | \x22[^\x22\n]*\x22
                  | \{ (?: [^{}`=] | => | \{ (?: [^{}`=] | => | \{ (?: [^{}`=] | => )* \} )* \} )* \}
                  | \( [\w\s$.,|&'\x22\[\]-]* \) \[
                  | < (?: [\w\s$.,|&'\x22\[\]-] | < [\w\s$.,|&'\x22\[\]-]* >
                        | \{ (?: [^{}`=] | => | \{ (?: [^{}`=] | => )* \} )* \} )* >
                )* \s* >) \s* `",
            NOTHING,
        ),
        // `no \`${Name}\`` as a type
        (r"(\\[`\\${}nt])", NOTHING),
        // Where the line before has no semicolon, a form of a function with type parameters, and a property with this name:
        // interface Load { (): Cart
        //   <T>(key: T): Cart
        //   in: string }
        (
            r"(?x) (?: [\w$)\]}'\x22`] | [^=]> ) (?: \s | //[^\n]*\n | /\*[^*]*\*+(?:[^/*][^*]*\*+)*/ )* \n
                [\x20\t]* ([\x20\t]) < \s* (?: const \s+ )? [A-Za-z_$][\w$]* \s* (?: [,=] | > \s* \( | extends \s )",
            END,
        ),
        (
            r"(?x) (?: [\w$)\]}'\x22`] | [^=]> ) (?: \s | //[^\n]*\n | /\*[^*]*\*+(?:[^/*][^*]*\*+)*/ )* \n
                [\x20\t]* (in) \s* \?? :",
            NAME,
        ),
        // [symbol: string, type?: Cart]
        (
            r"\[[\s.]*(any|boolean|never|number|object|string|symbol|type|unknown)\s*\??\s*:",
            NAME,
        ),
        (
            r"\[[^\[\]{}()]*,[\s.]*(any|boolean|never|number|object|string|symbol|type|unknown)\s*\??\s*:",
            NAME,
        ),
        // load<[Cart?]>(cart)
        (r"(\?)\s*[\],]", NOTHING),
        // (typeof undefined | string)[]
        (r"\btypeof\s+(undefined)\b", NAME),
        // using cart: Cart = open(), and a parameter with this name
        (r"\b(await)[ \t]+using[ \t]+[A-Za-z_$]", NOTHING),
        (r"\b(using)[ \t]+[A-Za-z_$][\w$]*\s*[:=]", USING),
        (r"\b(using)\s*[^\w$\s]", NAME),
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
    for (pattern, instead) in forms {
        for found in pattern.captures_iter(text) {
            let group = found.get(1).expect("every pattern has one group");
            let bytes = &mut changed.get_or_insert_with(|| text.to_vec())[group.range()];
            let last = instead.bytes().last().expect("none of them is empty");
            let instead = instead.bytes().chain(std::iter::repeat(last));
            for (byte, other) in bytes.iter_mut().zip(instead) {
                if !matches!(byte, b'\n' | b'\r') {
                    *byte = other;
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
        gaps.into_iter().map(|gap| &text[gap.range]).collect()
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
            "type A<\n  /** @ts-ignore: * and **\n   */\n  out T,\n  // and in\n  in U = T,\n> = T;",
            "const a = b<{ c?: string; d: E }>`x`;",
            "const a = await b.c<{ d: string }[]>`x`.e(1);",
            "const a = b<string[]>`x` + c<'d'[] | undefined[]>`x` + (b)<(string | null)[]>`x`;",
            "const a = b<C<{ d: (e: string) => { f?: G<H> } }>[]>`x`;",
            "const a = b<\n  | C[]\n  | { d: { e: { f: 1 } } }\n>`x`;",
            "type A<B extends string> = `\\`${B}\\` is \\\\ or \\n`;",
            "interface A {\n  (): B\n  <C>(c: C): B\n  // d\n  /** e */\n  <\n    const C extends B,\n  >(c: C): D[]\n}",
            "const a = <B>(b: B) =>\n  <C>(c: C): D<C> => c; type E<in F> = F;",
            "type A = [symbol: string, ...type: C[]]; type D = [b: Map<E, F>, any?: G];",
            "interface A {\n  b: string\n  // d\n  in?: 'c'\n}",
            "class A { abstract = false; accessor; }",
            "const a = b<[C?]>(d), e = b<[C?, D?]>(d);",
            "function a(...b: (typeof undefined | string)[]) {}",
            "function a() { using b: C = d(); }",
            "async function a() { await using b: C = d(); }",
            "type A = { b(using: C): D; e(f: G, using?: C): void }",
            "const a = { b(c, using) { return [...using, using.d, { using }]; } };",
        ] {
            assert!(
                !read(Grammar::TypeScript, text.as_bytes()).gaps.is_empty(),
                "{text}"
            );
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

    /// What stands between `<` and `>` is not always a type, and what is neutral is lost.
    #[test]
    fn no_declaration_becomes_neutral() {
        for text in [
            "a<b; function total() {} c>`x`;",
            "a<b\nfunction total() {}\nc>`x`;",
            "if (a<b) { let total; } c>`x`;",
            "for (let a = 0; a<b; a++) { class total {} } c>`x`;",
            "a<b, total = c>`x`;",
            "a<b(() => { let total; }) && c>`x`;",
            "a < b\nlet total\nc > `x`;",
            "a<b\nlet total\nc>`x`;",
            "a<b\n{ let total }\nc>`x`;",
            "interface A { b: B\n  <total>(c: C): D }",
        ] {
            let changed = neutral(Grammar::TypeScript, text.as_bytes());
            let changed = changed.unwrap_or_else(|| text.as_bytes().to_vec());
            let changed = String::from_utf8(changed).unwrap();
            assert!(changed.contains("total"), "{changed}");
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
