//! What a file imports and exports, read from its text without a parser.
//!
//! This decides which files are loaded, and which can have the symbol, never what a name means. A statement in a
//! comment or in a text can count, too, where only a parser sees that it is one: too much costs time, too little would
//! cost places.

use std::cell::{Cell, OnceCell};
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

/// Where somebody loads a module, and can get it as a whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    /// Where the path begins.
    pub at: usize,
    pub path: String,
    /// A bundler looks for all modules that it fits: `import.meta.glob("./pages/*.ts")`, `require.context("./pages")`.
    pub is_pattern: bool,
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
    /// Paths of modules of which only single names go on, as in `(await import("./cart")).total`.
    pub parts: Vec<String>,
    /// It hands something on with `exports` or `export =`, so all of that is one object, too.
    pub is_common: bool,
    /// It exports something without a name.
    pub has_default: bool,
    /// With `export = cart` the properties of `cart` are names of the module.
    pub is_object: bool,
    /// The name of what the module is as a whole: `export = cart` and `module.exports = cart`. Without a name it is
    /// `default`, as others would call it.
    pub value: Option<String>,
    /// The paths in `import("./cart")` and `require("./cart")`. Who gets such a module as a whole takes from it what they
    /// like. So does who gets it from `export * as cart from "./cart"`, or from `import * as cart from "./cart"` when it
    /// is used like that.
    pub loads: Vec<Loaded>,
    /// Where `default` is what one module exports, and the path of that module: `export { default } from "./cart"`,
    /// `(await import("./cart")).default`. Without a path it is this file, as in `export { cart as default }`.
    pub defaults: Vec<(usize, Option<String>)>,
    /// Where these statements stand.
    ranges: Vec<Range<usize>>,
}

impl Statements {
    pub fn read(text: &str) -> Self {
        let (mut out, comments) = (Self::default(), Comments::new(text));
        for (word, read) in [
            ("import", Self::import as fn(&mut Self, &str, usize)),
            ("export", Self::export),
            ("require", Self::require),
            ("exports", Self::common),
        ] {
            let word = Word::new(word, Language::TypeScript);
            for at in word.places(text).filter(|at| !is_only_text(&comments, *at)) {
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
        let paths = paths.chain(&self.stars).chain(&self.objects);
        paths.chain(&self.parts)
    }

    /// Does this offset lie in an import, or in an export that passes a name on?
    pub fn passes(&self, offset: usize) -> bool {
        self.ranges.iter().any(|range| range.contains(&offset))
    }

    fn import(&mut self, text: &str, at: usize) {
        let mut read = Reader::behind(text, at, "import");
        let (mut names, mut listed) = (Vec::new(), Vec::new());
        let from = loop {
            if let Some(path) = read.from() {
                break path;
            }
            match read.token() {
                // `import type { Cart } from`, but not `import type from`.
                Token::Word("type" | "defer") if read.is_modifier() => {}
                Token::Word(name) => names.push((DEFAULT, name)),
                Token::Sign('{') => {
                    listed = read.list();
                    names.extend(&listed);
                }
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
                Token::Sign('.') => {
                    let is_meta = read.token() == Token::Word("meta");
                    if is_meta && read.token() == Token::Sign('.') {
                        self.collected(read);
                    }
                    return;
                }
                // `import "./cart"` takes no name.
                _ => return,
            }
        };
        let all = names
            .iter()
            .map(|(there, here)| passed(there, here, Some(from)));
        self.imports.extend(all);
        self.take_default(text, &listed, Some(from));
        let mut objects = names.iter().filter(|(there, _)| *there == ALL);
        if objects.any(|(_, name)| goes_on(text, name)) {
            self.objects.push(from.to_owned());
            self.loads.push(whole(text, from));
        }
        self.ranges.push(at..read.at);
    }

    fn require(&mut self, text: &str, at: usize) {
        let mut read = Reader::behind(text, at, "require");
        match read.token() {
            Token::Sign('(') => self.loaded(text, at, read),
            Token::Sign('.') => self.collected(read),
            _ => {}
        }
    }

    /// `import.meta.glob(["./pages/*.ts", "./more/*.ts"])` and `require.context("./pages")` give all modules at once.
    fn collected(&mut self, mut read: Reader) {
        let words = ["glob", "globEager", "context", "webpackContext"];
        if !matches!(read.token(), Token::Word(word) if words.contains(&word)) {
            return;
        }
        match read.token() {
            Token::Sign('(') => {}
            // `glob<Page>(`
            Token::Sign('<') => while !matches!(read.token(), Token::Sign('(') | Token::End) {},
            _ => return,
        }
        if read.peek() == Token::Sign('[') {
            read.token();
        }
        while let Token::Text(path) = read.token() {
            self.loads.push(Loaded {
                is_pattern: true,
                ..whole(read.text, path)
            });
            if read.token() != Token::Sign(',') {
                return;
            }
        }
    }

    /// Remembers where a list like `{ default as Cart, total }` takes the default export of a module.
    fn take_default(&mut self, text: &str, list: &[(&str, &str)], from: Option<&str>) {
        let taken = list.iter().filter(|(there, _)| *there == DEFAULT);
        let taken = taken.map(|(there, _)| (place(text, there), from.map(str::to_owned)));
        self.defaults.extend(taken);
    }

    /// `require("./cart")` and `import("./cart")`: what becomes of the module stands around them.
    fn loaded(&mut self, text: &str, at: usize, mut read: Reader) {
        let Token::Text(path) = read.token() else {
            return;
        };
        let from = Some(path);
        let before = text[..at].trim_end();
        if let Some((there, here)) = typed(before, read.clone()) {
            self.take_default(text, &[(there, here)], from);
            self.typed.push(passed(there, here, from));
            return;
        }
        self.loads.push(whole(text, path));
        let awaited = before.strip_suffix("await");
        let is_import = text[at..].starts_with("import");
        let is_promise = awaited.is_none() && is_import;
        let before = awaited.unwrap_or(before).trim_end();
        let target = before.strip_suffix('=').map(str::trim_end);
        let end = read.at;
        read.close();
        let parts = match read.peek() == Token::Sign(')') {
            // `(await import("./cart")).total`
            true if is_promise => None,
            false if is_import => parts_of_promise(read.clone()),
            _ => parts_of(before, read.clone()),
        };
        let has_parts = parts.is_some();
        let defaults = parts.into_iter().flatten();
        self.defaults
            .extend(defaults.map(|at| (at, Some(path.to_owned()))));
        // `const total = require("./cart").total`
        let part = match (read.token(), read.token()) {
            (Token::Sign('.'), Token::Word(part)) => Some(part),
            _ => None,
        };
        // Then this gets something else, and a function the module.
        let waits = matches!(part, Some("then" | "catch" | "finally"));
        let target = target.filter(|_| !waits);
        let Some((begin, target)) = target.and_then(assigned) else {
            let paths = match has_parts {
                true => &mut self.parts,
                false => &mut self.objects,
            };
            paths.push(path.to_owned());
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
                    None => {
                        // Unlike `export *` it passes on the default export, too.
                        self.exports.push(passed(DEFAULT, DEFAULT, from));
                        self.stars.push(path.to_owned());
                    }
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
                    self.take_default(text, &names, from);
                    let names = names.iter().map(|(there, here)| passed(there, here, from));
                    self.imports.extend(names);
                }
            },
            Target::Name(name) => {
                self.ranges.push(begin..end);
                self.imports
                    .push(passed(part.unwrap_or(DEFAULT), name, from));
                if part.is_some() {
                    self.parts.push(path.to_owned());
                } else if is_promise || goes_on(text, name) {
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
                if from.is_some() {
                    self.take_default(text, &names, from);
                }
                let given = names.iter();
                let given = given.filter(|(there, here)| *here == DEFAULT && there != here);
                self.defaults
                    .extend(given.map(|(_, here)| (place(text, here), None)));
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
                    if let Some(name) = name {
                        self.exports.push(passed(ALL, name, Some(from)));
                        self.loads.push(whole(text, from));
                    }
                    self.stars.push(from.to_owned());
                }
            }
            Token::Sign('=') | Token::Word(DEFAULT) => {
                self.has_default = true;
                let is_whole = token == Token::Sign('=');
                self.is_object |= is_whole;
                self.is_common |= is_whole;
                if is_whole {
                    self.value = Some(named(read.clone().value()));
                }
                if is_whole && read.peek() == Token::Sign('{') {
                    self.give_object(&mut read);
                } else {
                    let name = read.value();
                    let name = name.map(|(there, _)| passed(there, DEFAULT, None));
                    self.exports.extend(name);
                }
            }
            _ => return,
        }
        self.ranges.push(at..read.at);
    }

    /// `exports.here = there`, `module.exports = there` and `module.exports = { here: there }`.
    fn common(&mut self, text: &str, at: usize) {
        let mut read = Reader::behind(text, at, "exports");
        let (mut token, mut here) = (read.token(), DEFAULT);
        let is_whole = token == Token::Sign('=');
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
        if is_whole {
            self.value = Some(named(read.clone().value()));
        }
        if here == DEFAULT && read.peek() == Token::Sign('{') {
            self.give_object(&mut read);
        } else if let Token::Word(_) = read.peek() {
            let name = read.value();
            let name = name.map(|(there, _)| passed(there, here, None));
            self.exports.extend(name);
        } else {
            return;
        }
        self.is_common = true;
        self.ranges.push(at..read.at);
    }

    /// `{ here: there }` as all that the module is.
    fn give_object(&mut self, read: &mut Reader) {
        read.token();
        let names = read.list();
        if names.iter().any(|(here, _)| *here == DEFAULT) {
            // Then `default` is this key, and not the whole object.
            self.value = None;
        }
        let names = names.iter().map(|(here, there)| passed(there, here, None));
        self.exports.extend(names);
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

/// Where the word `default` can name what a module exports without a name: `cart.default`, `{ default: Page }`,
/// `cart["default"]`, `export { default } from`. As the word of the language it stands behind `export` and in a
/// `switch`. `taken`: only where somebody takes it from an object, and not where an object gets it.
pub fn defaults_in(text: &str, taken: bool) -> Vec<usize> {
    let word = Word::new(DEFAULT, Language::TypeScript);
    let is_name = |at: &usize| names_default(text, *at) && !(taken && gives_default(text, *at));
    word.places(text).filter(is_name).collect()
}

/// Where `default` is taken from a module that a call loads, when nobody gets more than single names of it:
/// `require("./cart").total`, `(await import("./cart")).total`. `before` ends in front of the call, and `read` stands
/// behind it. Nothing when the module goes on as a whole.
fn parts_of(mut before: &str, mut read: Reader) -> Option<Vec<usize>> {
    while read.peek() == Token::Sign(')') {
        // `load(await import("./cart")).total` is something else.
        before = before.strip_suffix('(')?.trim_end();
        let (front, word) = before.split_at(before.trim_end_matches(in_name).len());
        let is_group = match word {
            "" => !before.ends_with([')', ']', '}', '>', '"', '\'', '`']) || before.ends_with("=>"),
            "await" | "new" | "return" | "typeof" | "void" | "yield" => {
                !front.trim_end().ends_with('.')
            }
            _ => false,
        };
        if !is_group {
            return None;
        }
        read.token();
    }
    let part = read.part()?;
    let is_default = part == DEFAULT;
    Some(
        is_default
            .then(|| place(read.text, part))
            .into_iter()
            .collect(),
    )
}

/// The same for `import("./cart").then((cart) => cart.total)` and `.then(({ total }) => total)`, and for the type
/// `typeof import("./cart").total`.
fn parts_of_promise(mut read: Reader) -> Option<Vec<usize>> {
    let text = read.text;
    match read.clone().part()? {
        "then" => {}
        // They give the module, or nothing.
        "catch" | "finally" => return None,
        _ => return parts_of("", read),
    }
    read.part();
    if read.token() != Token::Sign('(') {
        return None;
    }
    let mut behind = read.clone();
    behind.close();
    let mut first = read.token();
    let is_within = first == Token::Sign('(');
    if is_within {
        first = read.token();
    }
    let mut parts = Vec::new();
    if first == Token::Sign('{') {
        // What `{ total, ...rest }` leaves over can go anywhere.
        let list = read.at;
        let names = read.list();
        if text[list..read.at].contains("...") {
            return None;
        }
        let names = names.iter().filter(|(there, _)| *there == DEFAULT);
        parts.extend(names.map(|(there, _)| place(text, there)));
    }
    let is_function = (!is_within || read.token() == Token::Sign(')'))
        && read.token() == Token::Sign('=')
        && read.token() == Token::Sign('>');
    match first {
        _ if !is_function => return None,
        Token::Word(name) => {
            let body = &text[..behind.at];
            for at in Word::new(name, Language::TypeScript).places(&body[read.at..]) {
                let mut read = Reader::behind(body, read.at + at, name);
                let part = read.part()?;
                parts.extend((part == DEFAULT).then(|| place(text, part)));
            }
        }
        Token::Sign('{') => {}
        _ => return None,
    }
    Some(parts)
}

/// Where a part of a text begins.
fn place(text: &str, part: &str) -> usize {
    part.as_ptr().addr() - text.as_ptr().addr()
}

fn names_default(text: &str, at: usize) -> bool {
    let (before, end) = (&text[..at], at + DEFAULT.len());
    let mut read = Reader { text, at: end };
    let quoted = ["\"", "'", "`"].iter().find_map(|quote| {
        let is_whole = text[end..].starts_with(quote);
        before.strip_suffix(quote).filter(|_| is_whole)
    });
    if let Some(before) = quoted {
        read.at += 1;
        let mut token = read.token();
        // `"small" | "default" | "large"` is a name only in the brackets of `Page["small" | "default"]`.
        while token == Token::Sign('|') && matches!(read.token(), Token::Text(_)) {
            token = read.token();
        }
        return match token {
            Token::Sign(']') => stands_behind(before, &["[", "|"]),
            Token::Sign(':' | '(') | Token::Word("as") => stands_behind(before, &["{", ","]),
            _ => false,
        };
    }
    let fronts: &[&str] = match read.token() {
        // `{ default: Page }`, and `default:` in a `switch`.
        Token::Sign(':') => &[".", "{", ","],
        // `{ default }`, `{ type default as Page }`, `{ page as default }`
        Token::Sign(',' | '}') => &[".", "{", ",", "type", "as"],
        Token::Word("as") => &[".", "{", ",", "type"],
        // `export * as default from "./page"`
        Token::Word("from") => &[".", "as"],
        // `{ async *default() {} }`
        Token::Sign('(') => &[".", "{", ",", "get", "set", "async", "*"],
        _ => &["."],
    };
    // A text has no such property: `find(".default")`.
    let is_text = before.ends_with('.') && before[..at - 1].ends_with(['"', '\'']);
    !is_text && stands_behind(before, fronts) && Comments::new(text).before(at).is_none()
}

/// Does a text end with one of these, but for blanks and comments? Whether `//` begins a comment or stands in a text
/// nobody knows here, so both count. But when it stands in the last line, a comment has what follows in it, too.
fn stands_behind(mut before: &str, signs: &[&str]) -> bool {
    let last = before.rfind('\n').map_or(0, |at| at + 1);
    loop {
        before = before.trim_end();
        let is_sign = |sign: &&str| {
            let rest = before.strip_suffix(*sign);
            rest.is_some_and(|rest| !sign.ends_with(in_name) || !rest.ends_with(in_name))
        };
        if signs.iter().any(is_sign) {
            return true;
        }
        let line = before.rfind('\n').map_or(0, |at| at + 1);
        let comment = match before.strip_suffix("*/") {
            Some(before) => before.rfind("/*"),
            None => {
                let comment = before[line..].rfind("//").map(|at| line + at);
                comment.filter(|_| line < last)
            }
        };
        match comment {
            Some(at) => before = &before[..at],
            None => return false,
        }
    }
}

/// Is this `default` a key of an object, as in `{ type: String, default: "" }`, and not one of a pattern like
/// `const { default: Page } = cart` or `({ default: Page }) => Page`?
fn gives_default(text: &str, at: usize) -> bool {
    let quotes = ['"', '\'', '`'];
    let end = at + DEFAULT.len();
    let is_quoted = text[end..].starts_with(quotes);
    let mut read = Reader {
        text,
        at: end + usize::from(is_quoted),
    };
    let before = text[..at].trim_end_matches(quotes);
    let is_key = matches!(read.token(), Token::Sign(':' | '('));
    if !is_key || !stands_behind(before, &["{", ","]) {
        return false;
    }
    if text[..read.at].ends_with('(') {
        // A method: a pattern has none.
        return true;
    }
    loop {
        read.close();
        match read.peek() {
            Token::Sign(',' | ')' | ']' | '}') => {}
            Token::Sign('=' | '{' | ':') | Token::Word("of" | "in") => return false,
            _ => return true,
        }
    }
}

/// The name of a value, when that is all of it.
fn named(value: Option<(&str, bool)>) -> String {
    let name = value.filter(|(_, is_all)| *is_all);
    name.map_or(DEFAULT, |(name, _)| name).to_owned()
}

/// A path in this text by which somebody loads a module.
fn whole(text: &str, path: &str) -> Loaded {
    Loaded {
        at: place(text, path),
        path: path.to_owned(),
        is_pattern: false,
    }
}

fn passed(there: &str, here: &str, from: Option<&str>) -> Passed {
    Passed {
        there: there.to_owned(),
        here: here.to_owned(),
        from: from.map(str::to_owned),
    }
}

/// Is this module used as a whole somewhere, not only as in `cart.total` or `cart()`?
pub fn goes_on(text: &str, name: &str) -> bool {
    let word = Word::new(name, Language::TypeScript);
    word.places(text).any(|at| {
        let before = text[..at].trim_end();
        let declares = ["as", "import", "const", "let", "var"].iter().any(|word| {
            // `export const cart = require("./cart")` hands it on.
            let before = before.strip_suffix(word);
            before.is_some_and(|before| !before.trim_end().ends_with("export"))
        });
        let mut read = Reader::behind(text, at, name);
        // In code no name has a quotation mark right behind it: this is the end of `"./cart"`.
        let is_text = text[read.at..].starts_with(['"', '\'']);
        let is_whole = match read.token() {
            // `cart?.total` and `cart ? 1 : 2`, but not `cart ?? {}`.
            Token::Sign('?') => read.peek() == Token::Sign('?'),
            token => !matches!(token, Token::Sign('.' | '(' | '/' | '-')),
        };
        is_whole && !is_text && !declares && Comments::new(text).before(at).is_none()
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

/// How far a line is read back. A line that is longer was not written by hand.
const LINE: usize = 400;

/// Says what can only be a comment in a text. Whoever goes through a text asks for many places in the same comment.
pub struct Comments<'t> {
    text: &'t str,
    /// It can be a page of a framework. There `{total}` is code without an element around it.
    can_be_page: bool,
    /// Where a line begins that somebody has asked about, and where the first line of its comment does.
    known: Cell<Option<(usize, usize)>>,
    /// Where the first template begins.
    template: OnceCell<Option<usize>>,
    /// Where the last closing tag stands, like `</p>`.
    tag: OnceCell<Option<usize>>,
}

impl<'t> Comments<'t> {
    pub fn new(text: &'t str) -> Self {
        Self {
            text,
            can_be_page: true,
            known: Cell::default(),
            template: OnceCell::new(),
            tag: OnceCell::new(),
        }
    }

    /// For a file that is no page of a framework.
    pub fn in_module(text: &'t str) -> Self {
        Self {
            can_be_page: false,
            ..Self::new(text)
        }
    }

    /// The comment that a place lies in, from its beginning up to the place. Nothing when the place can be code.
    ///
    /// A line that begins with `//` or `/*` is a comment. So is one that begins with `*`, when the lines in front of it
    /// begin like that, too, up to the one with `/*`. But such a line can also lie in something that began before it: in
    /// a longer comment, a text, a template, or an element. Code comes only behind a sign that ends or interrupts that.
    /// When such a sign stands in front of the place, nobody knows here, and the place counts.
    pub fn before(&self, at: usize) -> Option<&'t str> {
        let text = self.text;
        let near = &text.as_bytes()[at.saturating_sub(LINE)..at];
        let line = match memchr::memrchr(b'\n', near) {
            Some(end) => at - near.len() + end + 1,
            None if at <= LINE => 0,
            None => return None,
        };
        let own = text[line..at].trim_start();
        let first = match own.starts_with('*') {
            true => text[self.first_line(line..at)?..at].trim_start(),
            false => own,
        };
        if !own.starts_with("//") && !first.starts_with("/*") {
            return None;
        }
        let (before, comment) = text[..at].split_at(place(text, first));
        let template = *self.template.get_or_init(|| text.find('`'));
        let tag = *self.tag.get_or_init(|| pairs(text, *b"</").next_back());
        // Every element that has something in it ends with such a tag.
        let can_be_in_element = tag > Some(before.len());
        // `title="one` goes on in the next line when it is an attribute.
        let is_attribute = |mark: char| {
            let value = before.rfind(mark).map(|at| before[..at].trim_end());
            value.is_some_and(|before| before.ends_with('=')) && comment.contains(mark)
        };
        let is_unsure = pairs(comment, *b"*/").next().is_some()
            // For the compiler a line ends behind these, too.
            || rare_line_end(comment).is_some()
            // `'one \` goes on in the next line.
            || before.trim_end().ends_with('\\')
            // `// {total}`
            || (can_be_in_element || self.can_be_page) && open_braces(comment).next().is_some()
            // `// ${total}`, and `` // ` + total ``
            || template.is_some_and(|at| at < before.len())
                && (pairs(comment, *b"${").next().is_some()
                    || ends_template(text, before.len()..at))
            // `// </p>`
            || can_be_in_element && (comment.contains('<') || has_text_in_braces(comment))
            || ['"', '\''].into_iter().any(is_attribute);
        (!is_unsure).then_some(comment)
    }

    /// Where the first line of a comment begins, when all lines behind it up to this one begin with `*`.
    fn first_line(&self, line: Range<usize>) -> Option<usize> {
        let known = self.known.get();
        let first = self.text[..line.end].lines().rev().find_map(|one| {
            let at = place(self.text, one);
            let known = known.filter(|(line, _)| *line == at);
            let first = known.map(|(_, first)| first);
            first.or_else(|| (!one.trim_start().starts_with('*')).then_some(at))
        })?;
        self.known.set(Some((line.start, first)));
        Some(first)
    }
}

/// Where these two signs stand one behind the other. A comment can be long, and [`str::find`] looks at each sign of it.
fn pairs(text: &str, pair: [u8; 2]) -> impl DoubleEndedIterator<Item = usize> {
    let bytes = text.as_bytes();
    let firsts = memchr::memchr_iter(pair[0], bytes);
    firsts.filter(move |at| bytes.get(at + 1) == Some(&pair[1]))
}

/// Is there a mark in this comment that can be the end of a template from before, as in `` // ` + total ``? Behind such an
/// end no name can follow at once, so `` // see `total` `` has none.
fn ends_template(text: &str, comment: Range<usize>) -> bool {
    let marks = text[comment.clone()].match_indices('`');
    let marks = marks.map(|(at, _)| comment.start + at);
    let marks: Vec<_> = marks.filter(|at| !text[..*at].ends_with('\\')).collect();
    let is_end = |at: &usize| {
        let behind = &text[at + 1..];
        let word = behind
            .split(|sign| !in_name(sign))
            .next()
            .unwrap_or_default();
        // `` `total`as const ``
        word.is_empty() || ["as", "in", "instanceof", "of", "satisfies"].contains(&word)
    };
    marks.len() % 2 == 1 && marks.iter().step_by(2).all(is_end)
}

/// A brace in a text closes nothing: `{"}" + total}`.
fn has_text_in_braces(text: &str) -> bool {
    let inside = text.split('{').skip(1);
    let mut inside = inside.filter_map(|text| text.split('}').next());
    inside.any(|text| text.contains(['"', '\'', '`']))
}

/// The braces in this text that nothing closes, from the last one on.
fn open_braces(text: &str) -> impl Iterator<Item = usize> {
    let mut closed = 0_usize;
    let braces = memchr::memrchr2_iter(b'{', b'}', text.as_bytes());
    braces.filter(move |at| {
        let opens = text.as_bytes()[*at] == b'{';
        let is_open = opens && closed == 0;
        closed = if opens {
            closed.saturating_sub(1)
        } else {
            closed + 1
        };
        is_open
    })
}

/// Can nothing be code that begins with this word? In a comment only types can: `{import("./cart").Cart}`, and
/// `@import { Cart } from "./cart"`. And directly behind a quotation mark, as in `code: "export * from './cart'"`, no
/// statement begins, but `import("./cart")` can: in `:is="import('./cart')"` of Vue.
fn is_only_text(comments: &Comments, at: usize) -> bool {
    let (before, word) = comments.text.split_at(at);
    let is_statement = match word.strip_prefix("import").map(str::trim_start) {
        Some(behind) => !behind.starts_with(['(', '.']) && !before.ends_with('@'),
        None => word.starts_with("export") && !word.starts_with("exports"),
    };
    let last = before.trim_end_matches([' ', '\t']);
    match comments.before(at) {
        Some(comment) => is_statement || comment.starts_with("//"),
        None => is_statement && last.ends_with(['"', '\'', '`']),
    }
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

    pub fn peek(&self) -> Token<'t> {
        self.clone().token()
    }

    /// Goes to the next token.
    pub fn skip(&mut self) {
        loop {
            let rest = self.text[self.at..].trim_start_matches(|sign: char| {
                // A byte order mark can stand in the middle, where files were put together.
                sign.is_whitespace() || sign == '\u{feff}'
            });
            let behind = match rest.as_bytes() {
                [b'/', b'/', ..] => line_end(rest),
                [b'/', b'*', ..] => rest.find("*/").map_or(rest.len(), |at| at + 2),
                _ => {
                    self.at = self.text.len() - rest.len();
                    return;
                }
            };
            self.at = self.text.len() - rest.len() + behind;
        }
    }

    /// The name in the `.total`, `?.total`, `["total"]` or `?.["total"]` that follows.
    fn part(&mut self) -> Option<&'t str> {
        let mut token = self.token();
        if token == Token::Sign('?') && self.peek() == Token::Sign('.') {
            token = self.token();
            if self.peek() == Token::Sign('[') {
                token = self.token();
            }
        }
        match (token, self.token()) {
            (Token::Sign('.'), Token::Word(part)) => Some(part),
            (Token::Sign('['), Token::Text(part)) => {
                (self.token() == Token::Sign(']')).then_some(part)
            }
            _ => None,
        }
    }

    /// Does a word like `type` say something about what follows, or is it a name itself?
    pub fn is_modifier(&self) -> bool {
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

    /// Goes over the names behind a `{`, up to the `}`. `false`: something else stands there.
    pub fn has_names(&mut self) -> bool {
        let mut words = 0;
        loop {
            match self.token() {
                // `type Cart as Own`
                Token::Word(word)
                    if words < 4 && !word.starts_with(|sign: char| sign.is_ascii_digit()) =>
                {
                    words += 1;
                }
                Token::Sign(',') if words > 0 => words = 0,
                Token::Sign('}') => return true,
                _ => return false,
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

    /// What the value that follows is called: `cart`, `Shop.cart`, `class Cart {}` and `async function* cart() {}`. And is
    /// that all of it? `wrap(cart)` is something else than `wrap`.
    fn value(&mut self) -> Option<(&'t str, bool)> {
        let words = ["async", "abstract", "function", "class", "interface"];
        let mut is_declared = false;
        while let Token::Word(word) = self.peek()
            && words.contains(&word)
        {
            self.token();
            is_declared = true;
        }
        if self.peek() == Token::Sign('*') {
            self.token();
        }
        let name = self.last_name()?;
        let ends = [Token::End, Token::Sign(';'), Token::Sign('}')];
        let next = self.peek();
        let is_all = is_declared || ends.contains(&next) || matches!(next, Token::Word(_));
        Some((name, is_all))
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

/// Two signs that end a line for the compiler, too. Hardly any file has them.
const LINE_ENDS: [char; 2] = ['\u{2028}', '\u{2029}'];

/// Where the first line of a text ends.
pub fn line_end(text: &str) -> usize {
    let end = memchr::memchr(b'\n', text.as_bytes()).unwrap_or(text.len());
    rare_line_end(&text[..end]).unwrap_or(end)
}

/// The first of [`LINE_ENDS`] in a text.
fn rare_line_end(text: &str) -> Option<usize> {
    // Both of them begin with this byte, and so do the dashes in many a comment.
    let mut rare = memchr::memchr_iter(0xE2, text.as_bytes());
    rare.find(|at| text[*at..].starts_with(LINE_ENDS))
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
    fn code_that_is_only_text() {
        for text in [
            "const a = 'export * from \"x\"'",
            "a(\"import b from 'x'\")",
            "a(` export { b } from 'x'`)",
            "// export * from 'x'",
            "a();\n  // const { b } = require('x')",
            "/* export * from 'x' */",
            "/**\n * export * from 'x'\n * import a from 'x'\n */",
            "const a = 'b';\n// don't export * from 'x'",
            "// say `import a from 'x'`, or { a } export * from 'x'",
            "a = `b`;\n// say `require('x')`",
            "a = `b`;\n// `a` is `require('x')`, too",
        ] {
            let read = Statements::read(text);
            assert_eq!(read.paths().next(), None, "{text}");
            assert_eq!(read.exports, [], "{text}");
        }
        for text in [
            "'use strict'; export * from 'x'",
            "a = 'b'\nexport * from 'x'",
            "/* a */ export * from 'x'",
            "/*\n* a */ export * from 'x'",
            "/** @type {import('x').A} */",
            "/**\n * @type {import('x').A}\n */",
            "<b :is=\"import('x')\" />",
            "<img :src=\"require('x')\" />",
            "a = `\n// ${require('x').b}`",
            "a = `\n// ` + require('x').b",
            "<p>\n  // <script>import a from 'x'</script>\n</p>",
            "<p>\n  // {require('x').b}\n</p>",
            "a = `\n// } ${require('x').b}`",
            "a = `\n// \\` ` + require('x').b",
            "a = `\n// `as b, require('x').c",
            "a = `\n// ${`b`} ` + require('x').c",
            "a = `\n// ${'}' + require('x').b}`",
            "<p>\n  // {'}' + require('x').b}\n</p>",
            "a = `\n/* ${b}\n * ` + c\n* require('x').b",
            "a = 'b \\\n// ' + require('x').c",
            "a\n*2;export * from 'x'",
            "a\n* 2; export * from 'x'",
            "class A {\n* b() {} } export * from 'x'",
            "/*\n// a */ export * from 'x'",
            "// a\u{2028}export * from 'x'",
            "// a\u{2029}// b\nexport * from 'x'",
            "<a b='\n// ' />; export * from 'x'",
            "/** @import { a } from 'x' */",
            "/**\n * @import {\n *   a,\n * } from 'x'\n */",
        ] {
            let read = Statements::read(text);
            assert_eq!(read.paths().next().unwrap(), "x", "{text}");
        }
        // Nobody writes such a line, so nobody looks where it begins.
        let long = format!("{}export * from 'x'", "a();".repeat(LINE));
        assert_eq!(Statements::read(&long).stars, ["x"]);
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
    fn what_a_module_is_as_a_whole() {
        for (text, value) in [
            ("export = a;", Some("a")),
            ("module.exports = a", Some("a")),
            ("exports = module.exports = a\nb()", Some("a")),
            ("module.exports = a.b;", Some("b")),
            ("module.exports = a(b)", Some("default")),
            ("module.exports = { a }", Some("default")),
            ("module.exports.a = b", None),
            ("module.exports = function a() {}", Some("a")),
            ("module.exports = async function* a() {}", Some("a")),
            ("module.exports = class a extends b {}", Some("a")),
            ("module.exports = class {}", Some("default")),
            ("module.exports = async (a) => b", Some("default")),
            ("export = () => a;", Some("default")),
            ("export = { a };", Some("default")),
            ("module.exports = { default: a }", None),
            ("exports.default = a", None),
            ("export default a", None),
        ] {
            let statements = Statements::read(text);
            assert_eq!(statements.value.as_deref(), value, "{text}");
        }
    }

    #[test]
    fn modules_that_are_loaded() {
        for (text, loads) in [
            ("const a = await import('./x')", vec!["./x"]),
            ("load(() => import(/* now */ \"./x\"))", vec!["./x"]),
            (
                "import(`./${name}`); import('./' + name)",
                vec!["./${name}", "./"],
            ),
            ("const { a } = require('./x').b", vec!["./x"]),
            ("import a = require('./x')", vec!["./x"]),
            ("import a, * as b from './x'; c(b)", vec!["./x"]),
            ("import * as a from './x'; a.b", vec![]),
            ("export * as a from './x'", vec!["./x"]),
            ("import a from './x'; export * from './y'", vec![]),
            ("const a: typeof import('./x')['b'] = c", vec![]),
            ("import(path); require.resolve('./x')", vec![]),
            (
                "import.meta.glob<{ a: 1 }>('./*.ts', { eager: true })",
                vec!["./*.ts"],
            ),
            (
                "import.meta.glob(['./*.ts', '!./x.ts',])",
                vec!["./*.ts", "!./x.ts"],
            ),
            ("import.meta\n  .glob('./*.ts')", vec!["./*.ts"]),
            ("import.meta.url; import.meta.env.glob('./x')", vec![]),
            ("require.context('./x', true, /[.]ts$/)", vec!["./x"]),
            ("glob('./*.ts'); a.context('./x')", vec![]),
        ] {
            let found = Statements::read(text).loads;
            for load in &found {
                assert!(text[load.at..].starts_with(&load.path), "{text}");
                let is_pattern = text.contains("glob") || text.contains("context");
                assert_eq!(load.is_pattern, is_pattern, "{text}");
            }
            let paths: Vec<_> = found.iter().map(|load| load.path.as_str()).collect();
            assert_eq!(paths, loads, "{text}");
        }
    }

    /// The `|` stands in front of the word when it can be a name.
    #[test]
    fn where_default_is_a_name() {
        for (text, is_name) in [
            ("cart.|default", true),
            ("cart?.\n  |default()", true),
            ("cart[\"|default\"]", true),
            ("type A = B[\"c\" | '|default']", true),
            ("export { |default } from './x'", true),
            ("export { a as |default }", true),
            ("export * as |default from './x'", true),
            ("import { b, |default as c } from './x'", true),
            ("const { |default: a } = b", true),
            ("const {\n  // which one?\n  |default: a } = b", true),
            ("export { type |default } from './x'", true),
            ("import { type |default as a } from './x'", true),
            ("export { a as |default, b }", true),
            ("a({ async *|default() {} })", true),
            ("type A = B[\"c\" | '|default' | \"d\"]", true),
            ("a({ url: \"https://x\", |default: b })", true),
            ("a({ // see https://x, too\n |default: b })", true),
            ("a({ b, /* one */ /* two */ |default: c })", true),
            ("a({ '|default': b })", true),
            ("a({ get |default() { return b } })", true),
            ("export |default a", false),
            ("export |default (a, b) => c", false),
            ("switch (a) { case 1: b(); |default: c() }", false),
            ("switch (a) { case 1: // or\n |default: c() }", false),
            ("switch (a) { case b: { c() } |default: d() }", false),
            ("interface A { b: 1; |default: 2 }", false),
            ("a = \"|default\"", false),
            ("a(\"|default\", b)", false),
            ("a = \"the |default: b\"", false),
            ("// the |default value", false),
            ("a()\n  // b.|default", false),
            ("/* b.|default */", false),
            ("/**\n * once\n * b.|default\n */", false),
            ("a(`\n// ${b.|default}\n`)", true),
            ("a(`/**\n * ${b.|default}\n */`)", true),
            ("/* a */ b.|default", true),
            ("/**\n * a\n */ b.|default", true),
            ("a\n  * b.|default", true),
            ("/* a\n b */ c\n  * b.|default", true),
            ("a // b\n  .|default", true),
            ("a(\".|default-b\")", false),
            ("a('.|default')", false),
            ("a({ // by |default, b\n })", false),
            ("a({ // once\n // by |default, b\n })", false),
            ("/** used as |default value */", false),
            ("/**\n * |default: 1\n */", false),
            ("a: \"b\" | \"|default\" | \"c\";", false),
            ("<slot name=\"|default\" />", false),
        ] {
            let at = text
                .find('|')
                .filter(|at| text[*at..].starts_with("|default"));
            let at = at.or_else(|| text.find("|default")).unwrap();
            let text = format!("{}{}", &text[..at], &text[at + 1..]);
            let found = defaults_in(&text, false);
            assert_eq!(found, if is_name { vec![at] } else { vec![] }, "{text}");
        }
    }

    #[test]
    fn where_somebody_takes_the_default() {
        for (text, is_taken) in [
            ("cart.default(1)", true),
            ("const { default: a } = b", true),
            ("const { a, default: b }: C = d", true),
            ("({ default: a }) => a", true),
            ("function a({ default: b }) {}", true),
            ("a.map(([b, { default: c }]) => c)", true),
            ("const { a: { default: b }, c } = d", true),
            ("for (const { default: a } of b) {}", true),
            ("import { default as a } from './x'", true),
            ("a({ b: { type: String, default: '' }, c })", false),
            ("a({ 'default': b })", false),
            ("a({ default() {} })", false),
            ("export a = { default: b };", false),
        ] {
            assert_eq!(
                defaults_in(text, true).len(),
                usize::from(is_taken),
                "{text}"
            );
        }
    }

    /// The `|` stands in front of the word when a path says from which module it comes, and `x` is that path.
    #[test]
    fn a_default_that_comes_from_one_module() {
        for (text, is_known) in [
            ("export { |default } from './x'", true),
            ("export { a, |default as b } from './x'", true),
            ("export { type |default as b } from './x'", true),
            ("import { |default as a, b } from './x'", true),
            ("import a, { type |default as b } from './x'", true),
            ("const a = require('./x').|default", true),
            ("const a = (await import('./x')).|default;", true),
            ("return (await import('./x', { with: {} }))?.|default", true),
            ("a(((await import('./x'))).|default)", true),
            ("a(() => (await import('./x'))[\"|default\"])", true),
            ("import('./x').then((a) => a.|default)", true),
            ("import('./x').then(a => a?.|default ?? b, c)", true),
            ("import('./x').then(({ b, |default: a }) => a)", true),
            ("const { |default: a } = await import('./x')", true),
            ("const { b, |default: a } = require('./x')", true),
            ("type A = typeof import('./x').|default", true),
            ("const a: typeof import('./x')['|default'] = b", true),
            ("const a = b(require('./x')).|default", false),
            ("const a = b.await(await import('./x')).|default", false),
            ("const a = b()(await import('./x')).|default", false),
            ("const a = (b, await import('./x')).|default", false),
            ("(await import('./x').catch(b)).|default", false),
            ("require('./x').a.|default", false),
            ("import('./x').then((a) => b.|default)", false),
            ("import('./x').then((a, b) => b.|default)", false),
            ("import('./x').then((a) => ({ |default: a.b }))", false),
            ("import('./x').then((a) => c((a) => a.|default))", false),
            ("import('./x').then((a) => { b(a.|default); a.c; })", true),
            ("import('./x').then((a) => a.|default || a)", false),
            ("import('./x').then(({ |default: a, ...b }) => a)", false),
            ("import('./x').catch((a) => a.|default)", false),
            ("import('./x').then({ |default: a })", false),
            ("const { a: { |default: b } } = require('./x')", false),
            ("const { |default: b } = require('./x').a", false),
            ("import * as a from './x'; a.|default", false),
            ("exports.|default = a", false),
        ] {
            let at = text.find('|').unwrap();
            let text = text.replacen('|', "", 1);
            let found = Statements::read(&text).defaults;
            let expected = [(at, Some("./x".to_owned()))];
            assert_eq!(found, if is_known { &expected[..] } else { &[] }, "{text}");
        }
        for text in [
            "export { a, b as |default }",
            "export { a as |default } from './x'",
        ] {
            let at = text.find('|').unwrap();
            let found = Statements::read(&text.replacen('|', "", 1)).defaults;
            assert_eq!(found, [(at, None)], "{text}");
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
            // `export *` leaves it out.
            let has_default = shown(&statements.exports).contains(&"default>default<x".to_owned());
            assert_eq!(has_default, text.starts_with("module"), "{text}");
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
            ("import a = require('x'); a(1)", false),
            ("import a = require('x'); load(a ?? {})", true),
            ("import a = require('x'); load(a ? 1 : 2)", false),
            ("load(new (require('x')).b())", false),
            ("// what a does\nimport * as a from 'x'; a.b()", false),
            ("import * as a from 'x'; import b from './a'; a.b()", false),
            (
                "import * as a from 'x'; import b from './a/a-b'; a.b()",
                false,
            ),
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
            ("const a = import('x').then(({ b }) => b)", false),
            ("const a = import('x').then(({ b, ...c }) => b)", true),
            ("const a = import('x').then((b) => b)", true),
            ("const a = import('x').then((b) => ({ c: b.c }))", false),
            ("const a = import('x').then(load)", true),
            (
                "const a = await import('x')\n.then(({ b }) => b); a.b()",
                false,
            ),
            ("const { a } = await import('x').catch(() => b)", true),
            (
                "const a = await import('x', { with: {} },).then(({ b }) => b)",
                false,
            ),
            ("load((await import('x')).a)", false),
            ("load(await import('x')).a", true),
            ("load(require('x').a, require('x')?.['b'])", false),
            ("load(require('x')[b])", true),
            ("const a = require('x').b; load(a)", false),
            ("await import('x').then(load)", true),
            ("(import('x')).then(load)", true),
            ("load<typeof import('x').a>()", false),
            ("load<typeof import('x')>()", true),
            ("const a = import('x'); a.then(({ b }) => b)", true),
            ("load(() => import('x'))", true),
            ("this.a = require('x')", true),
            ("let a: typeof import('x')", true),
            ("import a from 'x'; load(a)", false),
            ("export const a = require('x')", true),
            ("export const a = await import('x')", true),
            ("export import a = require('x')", true),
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
