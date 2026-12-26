//! Types of Flow in JavaScript. Most of them are written like those of TypeScript. The other ones are made neutral, so that
//! the parser of the compiler finds what is declared behind them.
//!
//! What only Flow declares, like a component or a hook, stays something that is not understood.

use std::ops::Range;
use std::sync::LazyLock;

use oma_code_core::ProjectPath;
use regex::bytes::Regex;

use crate::neutral::{Forms, Instead, can_declare, compiled};

/// Forms that a pattern can find, one after the other. The words in capitals are the pieces below.
const FORMS: [(&str, Instead); 22] = [
    // (cart: Cart), which says what type a value has, and the types of parameters
    (
        r"\(\s*(?:\.\.\.)?WORD\s*\??\s*(:(?:[^()]|\((?:[^()]|\([^()]*\))*\))*)\)",
        " ",
    ),
    // { id: number, ... }
    (r"(\.\.\.)\s*,?\s*\|?\}", " "),
    // {| id: number |}
    (r"\{(\|)", " "),
    (r"(\|)\}", " "),
    // { +id: number, -[key: string]: number }
    (
        r"(?m)(?:^|[{,;])\s*(?:static\s+)?([+-])(?:KEY\s*\??\s*:|\[)",
        " ",
    ),
    // { ...Order, ...Pick<Order, "id">, id: number }
    (r"(\.\.\.NAME(?:ANGLES)?\s*[,;])", " "),
    // { [K in keyof Order]: number, }
    (r"\[\s*WORD\s+in\s[^\]]*\]\s*\??\s*:[^,;{}]*(,)\s*\}", " "),
    // class Box<+T, U: Shape = Square> {}
    (
        r"[\w$]\s*<\s*((?:[+-]?WORD\s*(?:=[^<>,:]*)?,\s*)*(?:[+-]?WORD\s*:|[+-]WORD)(?:PART|ANGLES)*)>",
        "x ",
    ),
    // const same = <T: Shape>(one: T) => one; but not <b>(one)</b>
    (
        r"[=(:,|&?]\s*(<\s*WORD\s*(?:[:,=](?:PART|ANGLES)*)?>)\s*\((?:[^()]|\([^()]*\))*\)\s*(?::|=>)",
        " ",
    ),
    // (Array<string>, ?number) => void
    (r#"\(((?:[\w$\s.,|&?\[\]'"*]|ANGLES)+)\)\s*=>"#, "x "),
    // string => void
    (
        r#"(?:[\w$'"?\]]\s*:\s*\??|[=<,(])\s*([\w$.]{2,}\s*|[\w$]\s+)=>"#,
        "() ",
    ),
    // ?(total: number) => void
    (r"[:<,(|&=]\s*(\?)\s*\(", " "),
    // (one: mixed) => implies one is Cart
    (r"\b(implies)\s+WORD\s+is\b", " "),
    // function isCart(one: mixed): boolean %checks {}
    (r"(%checks(?:\s*\([^()]*\))?)", " "),
    // { cart: interface { id: number } }
    (
        r"[:<,(|&=]\s*(interface(?:\s+extends\s+NAME(?:ANGLES)?)?)\s*\{",
        " ",
    ),
    // opaque type Id: string = string;
    (
        r"\bopaque\s+type\s+WORD\s*(?:ANGLES)?\s*(:[^=;{}()]*)=",
        " ",
    ),
    // declare opaque type Id: string;
    (r"\bopaque\s+type\s+WORD\s*(?:ANGLES)?\s*(:)[^=;]*;", "="),
    (r"\b(opaque)\s+type\b", " "),
    // enum Size of string { Small = "s" }
    (r"\benum\s+WORD\s+(of\s+\w+)\s*\{", " "),
    // import typeof Cart from "./cart"; import { typeof Cart } from "./cart";
    (r"\bimport\s+(typeof)\b", " "),
    (r"[{,]\s*(typeof)\s+WORD\s*(?:[,}]|as\b)", " "),
    // declare module.exports: Cart;
    (r"\bdeclare\s+(module\.exports)\s*:", "var [] "),
];

/// Later pieces can stand in earlier ones.
const PIECES: [(&str, &str); 5] = [
    // `<A<B<C<string>>>>`
    ("ANGLES", r"<(?:PART|<(?:PART|<(?:PART|<PART*>)*>)*>)*>"),
    ("PART", r"(?:=>|[^<>])"),
    // `Order`, `React.Node`, `Order["id"]`
    ("NAME", r#"WORD(?:\.WORD)*(?:\[[\w$.'"]*\])*"#),
    ("KEY", r#"(?:WORD|'[^'\n]*'|"[^"\n]*")"#),
    // Every letter that is not in ASCII can stand in a name.
    ("WORD", r"[\w$\x80-\xFF]+"),
];

fn complete(pattern: &str) -> String {
    let put = |pattern: String, (name, piece): &(&str, &str)| pattern.replace(name, piece);
    PIECES.iter().fold(pattern.to_owned(), put)
}

static KNOWN: LazyLock<Forms> =
    LazyLock::new(|| Forms::new(&FORMS.map(|(pattern, instead)| (complete(pattern), instead))));

/// `...Order`, or the dots alone in front of something else.
static SPREAD: LazyLock<Regex> =
    LazyLock::new(|| compiled(&complete(r"^\.\.\.(?:NAME(?:ANGLES)?)?")));

/// Nobody writes a longer type for one value.
const LONGEST: usize = 10_000;

/// Nobody writes such types in TypeScript.
pub(crate) fn can_be_in(path: &ProjectPath) -> bool {
    matches!(path.extension(), Some("js" | "jsx" | "mjs" | "cjs"))
}

/// The text with everything neutral that a pattern can find.
pub(crate) fn neutral(text: &str) -> String {
    KNOWN.neutral(text)
}

/// What only the parser can find: pieces of a type at the place of a mistake with this number.
pub(crate) fn at_mistake(text: &str, at: usize, code: i32, args: &[String]) -> Vec<Range<usize>> {
    let rest = text.as_bytes().get(at..).unwrap_or_default();
    let found = match code {
        // `(cart.rows: Rows)`. The parser wants the bracket where the colon stands.
        1005 if rest.starts_with(b":") && args == [")"] => {
            let end = partner(rest).filter(|end| rest[*end] == b')');
            [end.map(|end| 0..end), None]
        }
        // `{ ...{ id: number } }`. The parser wants a property. These are properties of the type around them.
        1131 if rest.starts_with(b"...{") => {
            let end = partner(&rest[4..]).map(|end| end + 4);
            // With a comma in front of the last bracket there would be two in a row.
            let last = |end| {
                let inside = rest[..end].trim_ascii_end();
                inside.strip_suffix(b",").unwrap_or(inside).len()..end + 1
            };
            [end.map(|_| 0..4), end.map(last)]
        }
        // `{ ...Order }`. In a pattern, where that declares a name, the parser wants nothing else.
        1131 => [SPREAD.find(rest).map(|one| one.range()), None],
        _ => [None, None],
    };
    let found = found.into_iter().flatten();
    let found = found.filter(|range| !can_declare(&rest[range.clone()]));
    found
        .map(|range| at + range.start..at + range.end)
        .collect()
}

/// Where the bracket ends in which a text begins.
fn partner(text: &[u8]) -> Option<usize> {
    let mut depth = 0;
    text.iter().take(LONGEST).position(|sign| {
        match sign {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        depth < 0
    })
}

#[cfg(test)]
mod tests {
    use super::{FORMS, complete};
    use crate::neutral::compiled;
    use crate::testing::{check, outline};

    #[test]
    fn known_forms_leave_no_gap() {
        let text = include_str!("broken/flow.txt");
        check("a.js", text);
        // Each pattern has something to find there.
        for (pattern, _) in FORMS {
            let is_found = compiled(&complete(pattern)).is_match(text.as_bytes());
            assert!(is_found, "{pattern}");
        }
        assert_ne!(outline("a.ts", text).open(), []);
    }

    /// Code that looks like one of these forms.
    #[test]
    fn the_rest_of_the_file_stays_what_it_is() {
        let text = r#"
const sum = (cart: any);  //: Variable sum
const { first, ...others } = cart;  //: Variable first Destructured Shorthand; Variable others Destructured
const [one, ...more] = [...others, sum], both = { ...one, more };  //: Variable one Destructured; Variable more Destructured; Variable both
call(...others, 2, first ? (a, b) => a : c => c);
const price = first < one ? -1 : +sum, text = `${sum}...}`;  //: Variable price; Variable text
const next = one => two => { const inner = one; };  //: Function next; Variable next/inner Local
switch (true) {
  case first < one: function inCase() {} break;  //: Function inCase Local
  case first > one:
}
const shape = { small: one < sum, run() { var there; }, large: sum > one };  //: Variable shape; Variable shape/there Local
const page = first ? <b>(one)</b> : <p>({sum})</p>;  //: Variable page
"#;
        check("a.js", text);
    }

    /// Whoever writes a component gets to know that its name is not found.
    #[test]
    fn what_only_flow_declares_is_open() {
        for text in [
            "component Cart(id: string) {}",
            "hook useCart(id: string) {}",
        ] {
            assert_ne!(outline("a.js", text).open(), [], "{text}");
        }
    }

    #[test]
    fn nothing_behind_an_unknown_form_is_sure() {
        let text =
            "// @flow\nexport function one() {}\nhook useCart() {}\nexport function two() {}\n";
        let open = outline("a.js", text).open();
        let messages: Vec<_> = open.iter().map(|open| &*open.message).collect();
        assert_eq!(
            messages,
            ["not understood: lines 3 to 5. Declarations from line 2 on can be missing"]
        );
    }

    /// Each reading finds the types around those that the one before has found.
    #[test]
    fn types_around_types() {
        let nested = |depth: usize| {
            let casts = "(".repeat(depth) + "cart" + &": any)".repeat(depth);
            format!("const total = {casts};\nfunction behind() {{}}")
        };
        assert_eq!(outline("a.js", &nested(5)).open(), []);
        let deep = outline("a.js", &nested(1000));
        assert_ne!(deep.open(), []);
        assert!(deep.all().iter().any(|symbol| symbol.name == "behind"));
    }
}
