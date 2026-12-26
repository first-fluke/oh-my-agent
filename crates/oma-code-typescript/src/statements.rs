//! What a file imports and exports, read from its text without a parser.
//!
//! This decides which files are loaded, never what a name means. A statement in a comment counts, too: too
//! much costs time, too little would cost places.

use std::collections::BTreeSet;
use std::ops::Range;

use oma_code_core::{Language, Word};

/// What a module exports without a name.
pub const DEFAULT: &str = "default";

/// All that a module exports, as in `import * as cart from "./cart"`.
pub const ALL: &str = "*";

/// A name on its way from one place to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passed {
    /// Its name where it comes from.
    pub there: String,
    /// What it is called from here on.
    pub here: String,
    /// The import path. Nothing for a name of the file itself.
    pub from: Option<String>,
}

/// The statements that take names from other modules or hand them on.
#[derive(Debug, Default)]
pub struct Statements {
    /// `import { there as here } from "from"`, and `import here = Some.there`.
    pub imports: Vec<Passed>,
    /// `export { there as here }`, with and without `from`; the same for `export default`, `export =` and
    /// the `exports` of a CommonJS module.
    pub exports: Vec<Passed>,
    /// Names that stand for one of another module by their type: `const here: typeof import("from")["there"]` and
    /// `type here = import("from").there`. Where a tool brings names in, it says for everyone what they are like that.
    pub typed: Vec<Passed>,
    /// Paths of modules that are passed on with all they have.
    pub stars: Vec<String>,
    /// Paths of modules that are used as an object which can go anywhere, as in `load(import("./cart"))`.
    pub objects: Vec<String>,
    /// It hands something on with `exports`, so all of that is one object, too.
    pub is_common: bool,
    /// It exports something without a name.
    pub has_default: bool,
    /// With `export = cart` the properties of `cart` are names of the module.
    pub is_object: bool,
    /// Where these statements stand.
    ranges: Vec<Range<usize>>,
}

impl Statements {
    pub fn read(text: &str) -> Self {
        let mut out = Self::default();
        // Most texts have none of the last two.
        for (word, read) in [
            ("import", Self::import as fn(&mut Self, &str, usize)),
            ("export", Self::export),
            ("require", Self::require),
            ("exports", Self::common),
        ] {
            for at in Word::new(word, Language::TypeScript).places(text) {
                read(&mut out, text, at);
            }
        }
        out
    }

    /// Every import path that says where something comes from.
    pub fn paths(&self) -> impl Iterator<Item = &String> {
        let passed = self.imports.iter().chain(&self.exports);
        let passed = passed.chain(&self.typed);
        let paths = passed.filter_map(|passed| passed.from.as_ref());
        paths.chain(&self.stars).chain(&self.objects)
    }

    /// Does this offset lie in an import, or in an export that passes a name on?
    pub fn passes(&self, offset: usize) -> bool {
        self.ranges.iter().any(|range| range.contains(&offset))
    }

    fn import(&mut self, text: &str, at: usize) {
        let mut read = Reader::behind(text, at, "import");
        let mut names = Vec::new();
        let from = loop {
            if let Some(path) = read.from() {
                break path;
            }
            match read.token() {
                // `import type { Cart } from`, but not `import type from`.
                Token::Word("type" | "defer") if read.is_modifier() => {}
                Token::Word(name) => names.push((DEFAULT, name)),
                Token::Sign('{') => names.extend(read.list()),
                Token::Sign('*') => {
                    // `* as all`
                    read.token();
                    if let Token::Word(name) = read.token() {
                        names.push((ALL, name));
                    }
                }
                Token::Sign('=') => {
                    let Some((_, name)) = names.pop() else { return };
                    if text[..at].trim_end().ends_with("export") {
                        self.exports.push(passed(name, name, None));
                    }
                    match read.last_name() {
                        None | Some("require") => {}
                        Some(there) => {
                            self.imports.push(passed(there, name, None));
                            self.ranges.push(at..read.at);
                        }
                    }
                    return;
                }
                Token::Sign('(') => return self.loaded(text, at, read),
                Token::Sign(',') => {}
                // `import "./cart"` takes no name, `import.meta` is something else.
                _ => return,
            }
        };
        let all = names
            .iter()
            .map(|(there, here)| passed(there, here, Some(from)));
        self.imports.extend(all);
        let mut objects = names.iter().filter(|(there, _)| *there == ALL);
        if objects.any(|(_, name)| goes_on(text, name)) {
            self.objects.push(from.to_owned());
        }
        self.ranges.push(at..read.at);
    }

    fn require(&mut self, text: &str, at: usize) {
        let mut read = Reader::behind(text, at, "require");
        if read.token() == Token::Sign('(') {
            self.loaded(text, at, read);
        }
    }

    /// `require("./cart")` and `import("./cart")`: what becomes of the module stands around them.
    fn loaded(&mut self, text: &str, at: usize, mut read: Reader) {
        let Token::Text(path) = read.token() else {
            return;
        };
        let from = Some(path);
        let before = text[..at].trim_end();
        if let Some((there, here)) = typed(before, read.clone()) {
            self.typed.push(passed(there, here, from));
            return;
        }
        let awaited = before.strip_suffix("await");
        let is_promise = awaited.is_none() && text[at..].starts_with("import");
        let before = awaited.unwrap_or(before).trim_end();
        let target = before.strip_suffix('=').map(str::trim_end);
        let end = read.at;
        read.close();
        // `const total = require("./cart").total`
        let part = match (read.token(), read.token()) {
            (Token::Sign('.'), Token::Word(part)) => Some(part),
            _ => None,
        };
        // Then this gets something else, and a function the module.
        let waits = matches!(part, Some("then" | "catch" | "finally"));
        let target = target.filter(|_| !waits);
        let Some((begin, target)) = target.and_then(assigned) else {
            self.objects.push(path.to_owned());
            return;
        };
        match target {
            Target::Exports => {
                self.ranges.push(begin..end);
                match part {
                    Some(there) => {
                        self.exports.push(passed(there, DEFAULT, from));
                        self.objects.push(path.to_owned());
                    }
                    None => self.stars.push(path.to_owned()),
                }
            }
            Target::Pattern(pattern) => match part {
                Some(there) => {
                    // `const { total } = require("./shop").cart`: `cart` comes from `./shop`, not `total`.
                    self.imports.push(passed(there, there, from));
                    self.objects.push(path.to_owned());
                }
                None => {
                    self.ranges.push(begin..end);
                    // What `{ total, ...rest }` leaves over can go anywhere.
                    if pattern.contains("...") {
                        self.objects.push(path.to_owned());
                    }
                    let names = Reader {
                        text: pattern,
                        at: 0,
                    }
                    .list();
                    let names = names.iter().map(|(there, here)| passed(there, here, from));
                    self.imports.extend(names);
                }
            },
            Target::Name(name) => {
                self.ranges.push(begin..end);
                self.imports
                    .push(passed(part.unwrap_or(DEFAULT), name, from));
                if is_promise && part.is_none() || goes_on(text, name) {
                    self.objects.push(path.to_owned());
                }
            }
        }
    }

    fn export(&mut self, text: &str, at: usize) {
        let mut read = Reader::behind(text, at, "export");
        let mut token = read.token();
        if token == Token::Word("type") && read.is_modifier() {
            token = read.token();
        }
        match token {
            Token::Sign('{') => {
                let names = read.list();
                let from = read.from();
                let names = names.iter().map(|(there, here)| passed(there, here, from));
                self.exports.extend(names);
            }
            Token::Sign('*') => {
                let (mut ahead, mut name) = (read.clone(), None);
                if ahead.token() == Token::Word("as") {
                    if let Token::Word(word) | Token::Text(word) = ahead.token() {
                        name = Some(word);
                    }
                    read = ahead;
                }
                if let Some(from) = read.from() {
                    let name = name.map(|name| passed(ALL, name, Some(from)));
                    self.exports.extend(name);
                    self.stars.push(from.to_owned());
                }
            }
            Token::Sign('=') | Token::Word(DEFAULT) => {
                self.has_default = true;
                self.is_object |= token == Token::Sign('=');
                let words = ["async", "abstract", "function", "class", "interface"];
                while let Token::Word(word) = read.peek()
                    && words.contains(&word)
                {
                    read.token();
                }
                if read.peek() == Token::Sign('*') {
                    read.token();
                }
                let name = read.last_name();
                let name = name.map(|name| passed(name, DEFAULT, None));
                self.exports.extend(name);
            }
            _ => return,
        }
        self.ranges.push(at..read.at);
    }

    /// `exports.here = there`, `module.exports = there` and `module.exports = { here: there }`.
    fn common(&mut self, text: &str, at: usize) {
        let mut read = Reader::behind(text, at, "exports");
        let (mut token, mut here) = (read.token(), DEFAULT);
        if token == Token::Sign('.') {
            let Token::Word(name) = read.token() else {
                return;
            };
            (token, here) = (read.token(), name);
        }
        if token != Token::Sign('=') {
            return;
        }
        if here == DEFAULT {
            self.has_default = true;
            self.is_object = true;
        }
        if here == DEFAULT && read.peek() == Token::Sign('{') {
            read.token();
            let names = read.list();
            let names = names.iter().map(|(here, there)| passed(there, here, None));
            self.exports.extend(names);
        } else if let Some(there) = read.last_name() {
            self.exports.push(passed(there, here, None));
        } else {
            return;
        }
        self.is_common = true;
        self.ranges.push(at..read.at);
    }
}

/// The names that a text declares and exports in the same statement, as in `export const total = 1`. Of
/// `export const total = 1, sum = 2` it is only the first one.
pub fn declared(text: &str) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    for at in Word::new("export", Language::TypeScript).places(text) {
        let mut read = Reader::behind(text, at, "export");
        let mut is_declared = false;
        loop {
            match read.token() {
                Token::Word(word) if DECLARING.contains(&word) => is_declared = true,
                // `export function* total() {}`
                Token::Sign('*') if is_declared => {}
                Token::Word(name) if is_declared => {
                    names.insert(name);
                    break;
                }
                // `export const { total, sum } = cart`
                Token::Sign('{') if is_declared => {
                    names.extend(read.list().into_iter().map(|(_, here)| here));
                    break;
                }
                _ => break,
            }
        }
    }
    names
}

/// The words that can stand between `export` and the name of what is declared.
const DECLARING: [&str; 13] = [
    "abstract",
    "async",
    "class",
    "const",
    "declare",
    "enum",
    "function",
    "interface",
    "let",
    "module",
    "namespace",
    "type",
    "var",
];

/// What a text takes from the object with this name, as in `cart.total` and `cart?.total`.
pub fn taken_from<'t>(text: &'t str, name: &str) -> Vec<&'t str> {
    let word = Word::new(name, Language::TypeScript);
    let taken = word.places(text).filter_map(|at| {
        let mut read = Reader::behind(text, at, name);
        let mut token = read.token();
        if token == Token::Sign('?') {
            token = read.token();
        }
        match (token, read.token()) {
            (Token::Sign('.'), Token::Word(part)) => Some(part),
            _ => None,
        }
    });
    taken.collect()
}

fn passed(there: &str, here: &str, from: Option<&str>) -> Passed {
    Passed {
        there: there.to_owned(),
        here: here.to_owned(),
        from: from.map(str::to_owned),
    }
}

/// Is this module used as a whole somewhere, not only as in `cart.total`?
fn goes_on(text: &str, name: &str) -> bool {
    let word = Word::new(name, Language::TypeScript);
    word.places(text).any(|at| {
        let before = text[..at].trim_end();
        let declares = ["as", "import", "const", "let", "var"]
            .iter()
            .any(|word| before.ends_with(word));
        let mut read = Reader::behind(text, at, name);
        !declares && !matches!(read.token(), Token::Sign('.' | '?'))
    })
}

/// What a module is assigned to.
enum Target<'t> {
    Name(&'t str),
    /// What stands behind the `{` of a pattern.
    Pattern(&'t str),
    /// `module.exports`
    Exports,
}

/// The variable, or the `exports`, at the end of a text, and where it begins.
fn assigned(before: &str) -> Option<(usize, Target<'_>)> {
    let declares = |at: usize| {
        let before = before[..at].trim_end();
        ["const", "let", "var", ",", "import", "type"]
            .iter()
            .any(|word| before.ends_with(word))
    };
    if before.ends_with('}') {
        let begin = opening(before, '{', '}')?;
        return declares(begin).then(|| (begin, Target::Pattern(&before[begin + 1..])));
    }
    let begin = before.trim_end_matches(in_name).len();
    let name = &before[begin..];
    match name {
        "exports" => Some((begin, Target::Exports)),
        _ if !name.is_empty() && declares(begin) => Some((begin, Target::Name(name))),
        _ => None,
    }
}

/// Where the bracket begins that ends with a text.
fn opening(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    for (at, sign) in text.char_indices().rev() {
        if close == '>' && sign == '>' && text[..at].ends_with('=') {
            continue;
        }
        depth += i32::from(sign == close) - i32::from(sign == open);
        if depth == 0 {
            return Some(at);
        }
    }
    None
}

/// The names `there` and `here` in `const here: typeof import("./cart")["there"]` and in
/// `type here = import("./cart").there`. `before` ends in front of the `import`, and `read` stands behind the path.
fn typed<'t>(before: &'t str, mut read: Reader<'t>) -> Option<(&'t str, &'t str)> {
    let (words, before) = match before.strip_suffix("typeof") {
        Some(before) => (
            &["const", "let", "var"][..],
            before.trim_end().strip_suffix(':')?,
        ),
        None => (&["type"][..], before.strip_suffix('=')?),
    };
    let mut before = before.trim_end();
    if before.ends_with('>') {
        // `type Cart<T = any> = import("./cart").Cart<T>`
        before = before[..opening(before, '<', '>')?].trim_end();
    }
    let begin = before.trim_end_matches(in_name).len();
    let (front, here) = (before[..begin].trim_end(), &before[begin..]);
    let is_declared = words.iter().any(|word| {
        front
            .strip_suffix(word)
            .is_some_and(|rest| !rest.ends_with(in_name))
    });
    read.token();
    let there = match read.token() {
        Token::Sign('.') => read.last_name()?,
        Token::Sign('[') => match read.token() {
            Token::Text(there) => there,
            _ => return None,
        },
        _ => return None,
    };
    (is_declared && !here.is_empty()).then_some((there, here))
}

pub fn in_name(sign: char) -> bool {
    sign.is_alphanumeric() || sign == '_' || sign == '$'
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'t> {
    Word(&'t str),
    /// What stands between two quotation marks.
    Text(&'t str),
    Sign(char),
    End,
}

/// Goes over a text from token to token, past blanks and comments.
#[derive(Debug, Clone)]
pub struct Reader<'t> {
    pub text: &'t str,
    pub at: usize,
}

impl<'t> Reader<'t> {
    fn behind(text: &'t str, at: usize, word: &str) -> Self {
        let at = at + word.len();
        Self { text, at }
    }

    pub fn token(&mut self) -> Token<'t> {
        self.skip();
        let rest = &self.text[self.at..];
        let Some(sign) = rest.chars().next() else {
            return Token::End;
        };
        let (token, length) = if in_name(sign) {
            let end = rest.find(|sign| !in_name(sign)).unwrap_or(rest.len());
            (Token::Word(&rest[..end]), end)
        } else if matches!(sign, '\'' | '"' | '`')
            && let Some(end) = closing(rest, sign)
        {
            (Token::Text(&rest[1..end]), end + 1)
        } else {
            (Token::Sign(sign), sign.len_utf8())
        };
        self.at += length;
        token
    }

    fn peek(&self) -> Token<'t> {
        self.clone().token()
    }

    /// Goes to the next token.
    pub fn skip(&mut self) {
        loop {
            let rest = self.text[self.at..].trim_start_matches(|sign: char| {
                // A byte order mark can stand in the middle, where files were put together.
                sign.is_whitespace() || sign == '\u{feff}'
            });
            let (end, length) = match rest.as_bytes() {
                [b'/', b'/', ..] => ("\n", 1),
                [b'/', b'*', ..] => ("*/", 2),
                _ => {
                    self.at = self.text.len() - rest.len();
                    return;
                }
            };
            let behind = rest.find(end).map_or(rest.len(), |at| at + length);
            self.at = self.text.len() - rest.len() + behind;
        }
    }

    /// Does a word like `type` say something about what follows, or is it a name itself?
    fn is_modifier(&self) -> bool {
        match self.peek() {
            Token::Word("from") => {
                let mut ahead = self.clone();
                ahead.token();
                !matches!(ahead.token(), Token::Text(_))
            }
            Token::Word(_) => true,
            Token::Sign(sign) => sign == '{' || sign == '*',
            _ => false,
        }
    }

    /// Goes on behind the bracket that closes the open one.
    fn close(&mut self) {
        let mut depth = 1;
        while depth > 0 {
            match self.token() {
                Token::Sign('(' | '[' | '{') => depth += 1,
                Token::Sign(')' | ']' | '}') => depth -= 1,
                Token::End => return,
                _ => {}
            }
        }
    }

    /// The path in `from "path"`, if that follows.
    fn from(&mut self) -> Option<&'t str> {
        let mut ahead = self.clone();
        match (ahead.token(), ahead.token()) {
            (Token::Word("from"), Token::Text(path)) => {
                *self = ahead;
                Some(path)
            }
            _ => None,
        }
    }

    /// The last name in `A.B.c`.
    fn last_name(&mut self) -> Option<&'t str> {
        let Token::Word(mut last) = self.peek() else {
            return None;
        };
        self.token();
        loop {
            let mut ahead = self.clone();
            match (ahead.token(), ahead.token()) {
                (Token::Sign('.'), Token::Word(name)) => {
                    last = name;
                    *self = ahead;
                }
                _ => return Some(last),
            }
        }
    }

    /// What stands in front of the next `}`: pairs like `there as here` or `there: here`, and names that
    /// stay as they are. What an object has beside names is passed over.
    fn list(&mut self) -> Vec<(&'t str, &'t str)> {
        let (mut out, mut item, mut depth) = (Vec::new(), Vec::new(), 0);
        loop {
            let token = self.token();
            let ends = token == Token::End || (depth == 0 && token == Token::Sign('}'));
            match token {
                Token::Sign('{' | '(' | '[') => depth += 1,
                Token::Sign('}' | ')' | ']') if depth > 0 => depth -= 1,
                _ if ends || (depth == 0 && token == Token::Sign(',')) => {
                    match item[..] {
                        [.., there, "as" | ":", here] => out.push((there, here)),
                        [.., name] => out.push((name, name)),
                        [] => {}
                    }
                    item.clear();
                    if ends {
                        return out;
                    }
                }
                // The rest is a value in case there is none.
                Token::Sign('=') if depth == 0 => {
                    while !matches!(self.peek(), Token::Sign(',' | '}') | Token::End) {
                        self.token();
                    }
                }
                Token::Word(word) | Token::Text(word) if depth == 0 => item.push(word),
                Token::Sign(':') if depth == 0 => item.push(":"),
                _ => {}
            }
        }
    }
}

/// Where a text in quotation marks ends. Nothing when it does not end in its line.
fn closing(rest: &str, mark: char) -> Option<usize> {
    if mark != '`' {
        let mut escaped = false;
        let end = rest[1..].find(|sign| {
            let ends = !escaped && (sign == mark || sign == '\n');
            escaped = !escaped && sign == '\\';
            ends
        });
        return end
            .map(|end| end + 1)
            .filter(|end| rest[*end..].starts_with(mark));
    }
    let bytes = rest.as_bytes();
    let mut at = 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => {
                at += 1;
                if let Some(sign) = rest[at..].chars().next() {
                    at += sign.len_utf8();
                }
            }
            b'`' => return Some(at),
            b'$' if bytes.get(at + 1) == Some(&b'{') => {
                let mut read = Reader {
                    text: rest,
                    at: at + 2,
                };
                let mut depth = 1_u32;
                while depth > 0 {
                    match read.token() {
                        Token::Sign('{') => depth += 1,
                        Token::Sign('}') => depth -= 1,
                        Token::End => return None,
                        _ => {}
                    }
                }
                at = read.at;
            }
            _ => at += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `there>here<from` for each name.
    fn shown(names: &[Passed]) -> Vec<String> {
        let show = |name: &Passed| {
            let from = name.from.as_ref().map(|from| format!("<{from}"));
            format!("{}>{}{}", name.there, name.here, from.unwrap_or_default())
        };
        names.iter().map(show).collect()
    }

    fn imports(text: &str) -> Vec<String> {
        shown(&Statements::read(text).imports)
    }

    fn exports(text: &str) -> Vec<String> {
        shown(&Statements::read(text).exports)
    }

    #[test]
    fn names_that_are_imported() {
        for (text, names) in [
            ("import a from 'x'", vec!["default>a<x"]),
            (
                "import a, { b, c as d, } from \"x\"",
                vec!["default>a<x", "b>b<x", "c>d<x"],
            ),
            (
                "import type { a, type b as c } from 'x'",
                vec!["a>a<x", "b>c<x"],
            ),
            (
                "import {\n  a, // the first\n  /* and */ b\n} from 'x'",
                vec!["a>a<x", "b>b<x"],
            ),
            ("import type a from 'x'", vec!["default>a<x"]),
            ("import type from 'x'", vec!["default>type<x"]),
            (
                "import type, { b } from 'x'",
                vec!["default>type<x", "b>b<x"],
            ),
            ("import type from from 'x'", vec!["default>from<x"]),
            ("import { type } from 'x'", vec!["type>type<x"]),
            ("import { default as a } from 'x'", vec!["default>a<x"]),
            ("import { 'any text' as a } from 'x'", vec!["any text>a<x"]),
            ("import a, * as b from 'x'", vec!["default>a<x", "*>b<x"]),
            ("import type * as a from 'x'", vec!["*>a<x"]),
            (
                "import a from 'x' with { type: 'json' }",
                vec!["default>a<x"],
            ),
            ("import a = B.C.d", vec!["d>a"]),
            ("import a = require('x')", vec!["default>a<x"]),
            ("import 'x'", vec![]),
            ("import.meta.url", vec![]),
        ] {
            assert_eq!(imports(text), names, "{text}");
        }
    }

    #[test]
    fn names_that_are_exported() {
        for (text, names) in [
            ("export { a, b as c }", vec!["a>a", "b>c"]),
            ("export type { a } from 'x'", vec!["a>a<x"]),
            ("export { default } from 'x'", vec!["default>default<x"]),
            ("export { a as default }", vec!["a>default"]),
            ("export { a as 'any text' }", vec!["a>any text"]),
            ("export * as a from 'x'", vec!["*>a<x"]),
            ("export * from 'x'", vec![]),
            ("export default a", vec!["a>default"]),
            ("export default async function* a() {}", vec!["a>default"]),
            ("export default abstract class A<T> {}", vec!["A>default"]),
            ("export default (a) => a", vec![]),
            ("export = a.b", vec!["b>default"]),
            ("export import a = B.c", vec!["a>a"]),
            ("export const a = 1", vec![]),
            ("exports.a = b", vec!["b>a"]),
            ("module.exports.a = b.c", vec!["c>a"]),
            ("module.exports = a", vec!["a>default"]),
            (
                "module.exports = { a, b: c, 'd': e, f() {} }",
                vec!["a>a", "c>b", "e>d", "f>f"],
            ),
            ("if (exports.a == b) {}", vec![]),
        ] {
            let exports = exports(text);
            assert_eq!(exports, names, "{text}");
        }
    }

    #[test]
    fn what_is_exported_without_a_name() {
        for (text, has_default, is_object) in [
            ("export default 1", true, false),
            ("export default a", true, false),
            ("export = a", true, true),
            ("module.exports = { a }", true, true),
            ("module.exports = () => 1", true, true),
            ("exports.a = b", false, false),
            ("export { a as b }", false, false),
        ] {
            let statements = Statements::read(text);
            let found = (statements.has_default, statements.is_object);
            assert_eq!(found, (has_default, is_object), "{text}");
        }
    }

    #[test]
    fn modules_that_are_passed_on() {
        for text in [
            "export * from 'x'",
            "export * as a from 'x'",
            "export type * from 'x'",
            "export * as 'any text' from 'x'",
            "module.exports = require('x')",
        ] {
            let statements = Statements::read(text);
            assert_eq!(statements.stars, ["x"], "{text}");
            assert!(statements.objects.is_empty(), "{text}");
        }
    }

    #[test]
    fn a_part_of_a_module_that_is_passed_on() {
        let statements = Statements::read("module.exports = require('x').a");
        assert!(shown(&statements.exports).contains(&"a>default<x".to_owned()));
        assert!(statements.stars.is_empty());
    }

    #[test]
    fn modules_that_are_an_object() {
        for (text, goes) in [
            ("import * as a from 'x'; a.b()", false),
            ("import * as a from 'x'; a?.b()", false),
            ("import * as a from 'x'; load(a)", true),
            ("import * as a from 'x'; export { a }", true),
            ("import * as a from 'x'; type A = typeof a", true),
            ("import a = require('x'); a.b()", false),
            ("import a = require('x'); load(a)", true),
            ("const a = require('x'); a.b()", false),
            ("const a = require('x'); load(a)", true),
            ("const a = await import('x'); a.b()", false),
            ("const { a } = await import('x')", false),
            ("const { a, ...b } = require('x')", true),
            ("const { a } = require('x').b", true),
            ("module.exports = require('x').a", true),
            ("const a = import('x').then(({ b }) => b)", true),
            (
                "const a = await import('x')\n.then(({ b }) => b); a.b()",
                true,
            ),
            ("const { a } = await import('x').catch(() => b)", true),
            (
                "const a = await import('x', { with: {} },).then(({ b }) => b)",
                true,
            ),
            ("const a = import('x'); a.then(({ b }) => b)", true),
            ("load(() => import('x'))", true),
            ("this.a = require('x')", true),
            ("let a: typeof import('x')", true),
            ("import a from 'x'; load(a)", false),
        ] {
            let objects = Statements::read(text).objects;
            assert_eq!(objects.len(), usize::from(goes), "{text}");
        }
    }

    #[test]
    fn names_of_a_required_module() {
        for (text, names) in [
            ("const a = require('x')", vec!["default>a<x"]),
            (
                "const { a, b: c, d = 1 } = require('x')",
                vec!["a>a<x", "b>c<x", "d>d<x"],
            ),
            ("const a = require('x').b", vec!["b>a<x"]),
            ("const { total } = require('x').cart", vec!["cart>cart<x"]),
            (
                "const { total: sum } = require('x').cart",
                vec!["cart>cart<x"],
            ),
            (
                "var a = require('y'), b = require('x')",
                vec!["default>a<y", "default>b<x"],
            ),
            ("const { a: b } = await import('x')", vec!["a>b<x"]),
            ("a === require('x')", vec![]),
        ] {
            assert_eq!(imports(text), names, "{text}");
        }
    }

    #[test]
    fn names_that_stand_for_others() {
        for (text, names) in [
            ("const a: typeof import('x')['b']", vec!["b>a<x"]),
            (
                "const a: typeof import('x').b\nlet c: typeof import('y').d;",
                vec!["b>a<x", "d>c<y"],
            ),
            (
                "export const a: typeof import(\"x\")['default']",
                vec!["default>a<x"],
            ),
            ("type A = import('x').B", vec!["B>A<x"]),
            (
                "type A<T = Set<any>, U = 1> = import('x').B<T, U>",
                vec!["B>A<x"],
            ),
            (
                "type Foo<T = () => void> = import('./x').Foo<T>",
                vec!["Foo>Foo<./x"],
            ),
            (
                "type Foo<T = (a: Set<number>) => Promise<void>> = import('./x').Bar.Foo<T>",
                vec!["Foo>Foo<./x"],
            ),
            ("const a: typeof import('b').c.d", vec!["d>a<b"]),
            ("const a: typeof import('x')", vec![]),
            ("const a: Ref<typeof import('x')['b']>", vec![]),
            ("type A = typeof import('x')['b']", vec![]),
            ("interface A { b: typeof import('x')['b'] }", vec![]),
            ("const a = import('x').b", vec![]),
            ("const a: import('x').B = 1", vec![]),
        ] {
            let Statements { typed, objects, .. } = Statements::read(text);
            assert_eq!(shown(&typed), names, "{text}");
            assert!(typed.is_empty() || objects.is_empty(), "{text}");
        }
    }

    #[test]
    fn names_that_are_declared_and_exported() {
        for (text, names) in [
            ("export const a = 1, b = 2", vec!["a"]),
            ("export const { a, b: c, d = 1 } = e", vec!["a", "c", "d"]),
            ("export let a: number;\nexport var b", vec!["a", "b"]),
            ("export async function a() {}", vec!["a"]),
            ("export function* a() {}", vec!["a"]),
            ("export declare abstract class A<T> {}", vec!["A"]),
            ("export interface A {}\nexport type B = A", vec!["A", "B"]),
            ("export const enum A {}\nexport enum B {}", vec!["A", "B"]),
            ("export namespace a.b {}", vec!["a"]),
            ("export default class A {}", vec![]),
            ("export { a }; const b = 1", vec![]),
            ("export * from 'x'", vec![]),
            ("const a = 1", vec![]),
        ] {
            let found: Vec<_> = declared(text).into_iter().collect();
            assert_eq!(found, names, "{text}");
        }
    }

    #[test]
    fn what_a_text_takes_from_an_object() {
        let text = "import * as a from 'x'; a.b(a?.c, a [d], ba.e, a\n  .f, [...a], a ? 1 : a)";
        assert_eq!(taken_from(text, "a"), ["b", "c", "f"]);
    }

    #[test]
    fn where_the_statements_stand() {
        let text = "import { a } from 'x';\na();\nexport { a };\nexport default a;\n\
            export const b = a;\nconst { a: c } = require('x').cart;\n";
        let statements = Statements::read(text);
        let places = Word::new("a", Language::TypeScript);
        let passes: Vec<_> = places
            .places(text)
            .map(|at| statements.passes(at))
            .collect();
        assert_eq!(passes, [true, false, true, true, false, false]);
    }

    #[test]
    fn nested_backticks_in_a_template_text() {
        let text = "`a ${ok ? `<i>${b ? `x` : ''}</i>` : ''} {{ cart.total }}` after";
        let mut read = Reader { text, at: 0 };
        assert_eq!(
            read.token(),
            Token::Text("a ${ok ? `<i>${b ? `x` : ''}</i>` : ''} {{ cart.total }}")
        );
        assert_eq!(read.token(), Token::Word("after"));
        assert_eq!(read.token(), Token::End);

        // Escaped backticks and braces inside comments or quotes do not close early.
        let escaped = r"`\${not_expr} ${/* } */ '}'} \`still\`` end";
        let mut read = Reader {
            text: escaped,
            at: 0,
        };
        assert_eq!(
            read.token(),
            Token::Text(r"\${not_expr} ${/* } */ '}'} \`still\`")
        );
        assert_eq!(read.token(), Token::Word("end"));

        // An unclosed expression leaves the backtick unclosed.
        let unclosed = "`a ${ok ? `<i>x</i>` : ''";
        let mut read = Reader {
            text: unclosed,
            at: 0,
        };
        assert_eq!(read.token(), Token::Sign('`'));
    }

    #[test]
    fn texts_that_end_in_the_middle() {
        let text = "import a, { b as c } from 'x'; export * as d from 'y'; module.exports = { e: f }; \
            — → 'é' <p>⺀</p> const { g } = require(`z ${ok ? `ü` : ''}`) /* ü */ // ü";
        for end in 0..=text.len() {
            if text.is_char_boundary(end) {
                Statements::read(&text[..end]);
                let mut read = Reader { text, at: end };
                while read.token() != Token::End {}
            }
        }
    }
}
