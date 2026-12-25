//! Templates of Angular, and templates that are texts in a file: which places in them are code?
//!
//! Only the compiler of the framework knows what a name in them means, so each place with the name is named
//! as open. But much of a template is text for people, and a word there is no name. Where a look at the text
//! does not tell, it counts as code.

use std::collections::BTreeMap;
use std::ops::Range;

use oma_code_core::{Context, Language, Open, Position, ProjectPath, Why, Word};

use crate::statements::{Reader, Token, in_name};

/// What an agent can do about a place in a template.
const TEMPLATE: &str =
    "only the compiler of the framework understands a template, so look at this place";

/// What an agent can do about a template whose file nobody knows.
const UNKNOWN: &str = "nobody knows which file this template is, so find it out and look at it";

/// A template that a file has.
#[derive(Debug, PartialEq, Eq)]
enum Template {
    /// Its text, and whether it stands in backticks.
    Here(Range<usize>, bool),
    /// The value of a `host` object: code, all of it.
    Code(Range<usize>),
    /// The path of the file that has it.
    File(String),
    /// Where it is named, and its file is not a text.
    Unknown(usize),
}

/// The places of a member in the templates of these files, and in the files that they name. `components`: the
/// files that declare a component or a directive. The name of an attribute counts only when one of them has
/// the name.
pub fn open(
    context: &Context,
    files: &[ProjectPath],
    components: &[ProjectPath],
    name: &str,
) -> Vec<Open> {
    if files.is_empty() {
        return Vec::new();
    }
    let word = Word::new(name, Language::TypeScript);
    let has_component = components.iter().any(|file| {
        context
            .read(file)
            .is_ok_and(|text| word.is_in(text.as_str()))
    });
    // Two components can name one template.
    let mut found: BTreeMap<(ProjectPath, Position), &'static str> = BTreeMap::new();
    for file in files {
        let Ok(source) = context.read(file) else {
            continue;
        };
        let text = source.as_str();
        let is_angular = text.contains("@Component(") || text.contains("@Directive(");
        for template in templates(text, is_angular) {
            match template {
                Template::Here(range, is_backtick) => {
                    let part = &text[range.clone()];
                    let shape = shape(part, is_angular, is_backtick);
                    for at in places(part, name, &shape, has_component) {
                        let at = source.position(range.start + at);
                        found.insert((file.clone(), at), TEMPLATE);
                    }
                }
                Template::Code(range) => {
                    let shape = Shape {
                        code: vec![range],
                        attributes: Vec::new(),
                    };
                    for at in places(text, name, &shape, has_component) {
                        found.insert((file.clone(), source.position(at)), TEMPLATE);
                    }
                }
                Template::File(path) => {
                    let Ok(path) = file.folder().join(&path) else {
                        continue;
                    };
                    let Ok(source) = context.read(&path) else {
                        continue;
                    };
                    let shape = shape(source.as_str(), true, false);
                    for at in places(source.as_str(), name, &shape, has_component) {
                        found.insert((path.clone(), source.position(at)), TEMPLATE);
                    }
                }
                Template::Unknown(at) => {
                    found.insert((file.clone(), source.position(at)), UNKNOWN);
                }
            }
        }
    }
    let open = found
        .into_iter()
        .map(|((path, at), message)| Open::at(path, at, Why::Undecided, message));
    open.collect()
}

/// The templates of a file: the text behind `template:`, the file behind `templateUrl:`, and the values of
/// `host: { … }`, which only a component or a directive has.
fn templates(text: &str, is_angular: bool) -> Vec<Template> {
    let mut found = Vec::new();
    for word in ["template", "templateUrl", "host"] {
        for at in Word::new(word, Language::TypeScript).places(text) {
            let mut read = Reader {
                text,
                at: at + word.len(),
            };
            if !matches!(read.token(), Token::Sign(':' | '=')) {
                continue;
            }
            match (word, read.token()) {
                ("template", Token::Text(value)) => found.push(here(&read, value)),
                ("templateUrl", Token::Text(path)) => found.push(Template::File(path.to_owned())),
                ("templateUrl", _) => found.push(Template::Unknown(at)),
                ("host", Token::Sign('{')) if is_angular => found.extend(host(&mut read)),
                _ => {}
            }
        }
    }
    found
}

/// The template in the text that was read last.
fn here(read: &Reader, value: &str) -> Template {
    let end = read.at - 1;
    let is_backtick = read.text.as_bytes()[end - value.len() - 1] == b'`';
    Template::Here(end - value.len()..end, is_backtick)
}

/// The values of `host: { … }` behind the brace that was read last: they are code.
fn host(read: &mut Reader) -> Vec<Template> {
    let mut found = Vec::new();
    let mut depth = 1;
    while depth > 0 {
        match read.token() {
            Token::Sign('{') => depth += 1,
            Token::Sign('}') => depth -= 1,
            Token::Sign(':') if depth == 1 => {
                if let Token::Text(value) = read.token() {
                    let end = read.at - 1;
                    found.push(Template::Code(end - value.len()..end));
                }
            }
            Token::End => break,
            _ => {}
        }
    }
    found
}

/// What a template has for a name: the parts that are code, and the names of its attributes.
struct Shape {
    code: Vec<Range<usize>>,
    attributes: Vec<Range<usize>>,
}

/// Where a member is named in a template: in code, and as the name of an attribute when a component or a
/// directive of the project has the name.
fn places(text: &str, name: &str, shape: &Shape, has_component: bool) -> Vec<usize> {
    let mut found = Vec::new();
    for code in &shape.code {
        let mut read = Reader {
            text: &text[code.clone()],
            at: 0,
        };
        loop {
            match read.token() {
                Token::Word(word) if word == name => found.push(code.start + read.at - name.len()),
                // Of all texts in code only `cart['total']` has a name.
                Token::Text(word) if word == name => {
                    let open = code.start + read.at - name.len() - 2;
                    if text[..open].ends_with('[') {
                        found.push(open + 1);
                    }
                }
                Token::End => break,
                _ => {}
            }
        }
    }
    if has_component {
        for attribute in &shape.attributes {
            let (at, word) = plain(&text[attribute.clone()]);
            if word == name {
                found.push(attribute.start + at);
            }
        }
    }
    found.sort_unstable();
    found
}

fn shape(text: &str, is_angular: bool, is_backtick: bool) -> Shape {
    let mut shape = Shape {
        code: Vec::new(),
        attributes: Vec::new(),
    };
    let mut at = 0;
    while at < text.len() {
        at = piece(text, at, is_angular, is_backtick, &mut shape);
    }
    shape
}

/// Where the piece ends that begins here. What is code in it goes to the shape.
fn piece(text: &str, at: usize, is_angular: bool, is_backtick: bool, shape: &mut Shape) -> usize {
    let rest = &text[at..];
    let behind = |from: usize, end: &str| {
        rest[from..]
            .find(end)
            .map_or(text.len(), |found| at + from + found + end.len())
    };
    if rest.starts_with("<!--") {
        return behind(4, "-->");
    }
    if rest.starts_with("{{") {
        let end = closing(text, at, '{', '}');
        shape.code.push(at..end);
        return end;
    }
    // In a text with backticks `${…}` is code of the file, not of the template.
    if is_backtick && rest.starts_with('{') && text[..at].ends_with('$') {
        return closing(text, at, '{', '}');
    }
    if rest.starts_with('<') && rest.contains('>') {
        let next = &rest[1..];
        if next.starts_with(|sign: char| sign.is_alphabetic()) {
            return tag(text, at, is_angular, shape);
        }
        // The end of a tag, or something like `<!doctype html>`.
        if next.starts_with(['/', '!']) {
            return behind(0, ">");
        }
    }
    if rest.starts_with('@')
        && let Some((code, end)) = block(text, at)
    {
        shape.code.push(code);
        return end;
    }
    let next = rest
        .find(['<', '{', '@'])
        .map_or(text.len(), |found| at + found);
    match next > at {
        true => next,
        false => at + rest.chars().next().map_or(1, char::len_utf8),
    }
}

/// Where the tag ends that begins here. What is code in it goes to the shape: the value of a bound attribute,
/// and the braces in the value of any other.
fn tag(text: &str, at: usize, is_angular: bool, shape: &mut Shape) -> usize {
    let rest = &text[at + 1..];
    let name = rest
        .find(|sign: char| !(sign.is_alphanumeric() || sign == '-'))
        .unwrap_or(rest.len());
    let name = &rest[..name];
    let mut at = at + 1 + name.len();
    if let Some(end) = match name {
        "script" => Some("</script>"),
        "style" => Some("</style>"),
        _ => None,
    } {
        let open = text[at..]
            .find('>')
            .map_or(text.len(), |found| at + found + 1);
        let closed = text[open..]
            .find(end)
            .map_or(text.len(), |found| open + found + end.len());
        return closed;
    }
    loop {
        let rest = &text[at..];
        let trimmed = rest.trim_start();
        at += rest.len() - trimmed.len();
        let Some(first) = trimmed.chars().next() else {
            return text.len();
        };
        if first == '>' {
            return at + 1;
        }
        if trimmed.starts_with("/>") {
            return at + 2;
        }
        let is_name = |sign: char| sign.is_whitespace() || matches!(sign, '=' | '>' | '/');
        let length = trimmed.find(is_name).unwrap_or(trimmed.len());
        if length == 0 {
            // A sign that begins no attribute.
            at += first.len_utf8();
            continue;
        }
        let attribute = at..at + length;
        at += length;
        if is_angular {
            shape.attributes.push(attribute.clone());
        }
        if text[at..].starts_with('=') {
            let (value, next) = value(text, at + 1);
            at = next;
            if is_bound(&text[attribute], is_angular) {
                shape.code.push(value);
            } else {
                let mut from = value.start;
                while let Some(open) = text[from..value.end].find("{{") {
                    let begin = from + open;
                    let end = closing(text, begin, '{', '}').min(value.end);
                    shape.code.push(begin..end);
                    from = end;
                }
            }
        }
    }
}

/// The value of an attribute, without its quotation marks, and the place behind it.
fn value(text: &str, at: usize) -> (Range<usize>, usize) {
    let rest = &text[at..];
    match rest.chars().next() {
        Some(mark @ ('"' | '\'')) => {
            let end = rest[1..].find(mark).map_or(rest.len(), |found| found + 1);
            (at + 1..at + end, at + (end + 1).min(rest.len()))
        }
        _ => {
            let end = rest
                .find(|sign: char| sign.is_whitespace() || sign == '>')
                .unwrap_or(rest.len());
            (at..at + end, at + end)
        }
    }
}

/// The code of a block, and where the block ends: `@if (cart.total)` or `@let a = cart.total;`. Nothing
/// where `@` belongs to a name, like in an address.
fn block(text: &str, at: usize) -> Option<(Range<usize>, usize)> {
    if text[..at].ends_with(in_name) {
        return None;
    }
    let mut read = Reader { text, at: at + 1 };
    let Token::Word(mut name) = read.token() else {
        return None;
    };
    if name == "else" {
        let Token::Word("if") = read.token() else {
            return None;
        };
        name = "if";
    }
    if name == "let" {
        // `@let total = cart.total;` is code, also the name that it declares.
        let begin = read.at;
        return loop {
            match read.token() {
                Token::Sign(';') => break Some((begin..read.at - 1, read.at)),
                Token::End => break Some((begin..read.at, read.at)),
                _ => {}
            }
        };
    }
    if !["if", "for", "switch", "case"].contains(&name) {
        return None;
    }
    read.skip();
    if !text[read.at..].starts_with('(') {
        return None;
    }
    let end = closing(text, read.at, '(', ')');
    Some((read.at..end, end))
}

/// The end of what begins with this bracket: `(…)` and `{…}` can stand in each other, and a quotation mark
/// holds a text. The end of the text when there is no closing bracket.
fn closing(text: &str, at: usize, open: char, close: char) -> usize {
    let mut read = Reader { text, at };
    let mut depth = 0;
    loop {
        match read.token() {
            Token::Sign(sign) if sign == open => depth += 1,
            Token::Sign(sign) if sign == close && depth == 1 => return read.at,
            Token::Sign(sign) if sign == close => depth -= 1,
            Token::End => return text.len(),
            _ => {}
        }
    }
}

/// Is the value of this attribute code? In Angular it is bound by `[…]`, `(…)`, `[(…)]`, `*…`, `bind-…`,
/// `on-…` or `bindon-…`, in Vue by `:…`, `@…`, `#…`, `.…` or `v-…`.
fn is_bound(attribute: &str, is_angular: bool) -> bool {
    match is_angular {
        true => {
            attribute.starts_with(['[', '(', '*'])
                || ["bind-", "on-", "bindon-"]
                    .iter()
                    .any(|mark| attribute.starts_with(*mark))
        }
        false => attribute.starts_with([':', '@', '#', '.']) || attribute.starts_with("v-"),
    }
}

/// The name of an attribute without what binds it, and where it begins: `total` of `[total]`.
fn plain(attribute: &str) -> (usize, &str) {
    let marks = ["bindon-", "bind-", "on-", "[(", "[", "(", "*"];
    let mark = marks.iter().find(|mark| attribute.starts_with(**mark));
    let (at, name) = match mark {
        Some(mark) => (mark.len(), &attribute[mark.len()..]),
        None => (0, attribute),
    };
    let name = [")]", "]", ")"]
        .iter()
        .find_map(|end| name.strip_suffix(end))
        .unwrap_or(name);
    (at, name)
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    /// Compares the places of `total` with the marks `«` in front of them.
    #[track_caller]
    fn check(is_angular: bool, is_backtick: bool, has_component: bool, marked: &str) {
        let text = marked.replace('«', "");
        let mut found = text.clone();
        let shape = shape(&text, is_angular, is_backtick);
        for at in places(&text, "total", &shape, has_component).iter().rev() {
            found.insert(*at, '«');
        }
        assert_eq!(found, marked);
    }

    #[test]
    fn names_in_a_template_of_angular() {
        for marked in [
            "<b>{{ cart.«total }}</b> {{ «total }} {{ cart.«total | number }}",
            "<b [title]=\"cart.«total\" (click)=\"add(cart.«total)\" [(ngModel)]=\"cart.«total\"></b>",
            "<b *ngIf=\"cart.«total\" *ngFor=\"let one of cart.«total\" bind-title=\"cart.«total\"></b>",
            "<b [title]=\"cart['«total']\" [alt]=\"'total' + cart.«total\" [id]=\"'the total is here'\" [lang]=\"say('total')\"></b>",
            "@if (cart.«total) { <b></b> } @else if (cart.«total) { <i></i> } @else { total }",
            "@for (one of cart.«total; track one) { <b></b> } @switch (cart.«total) { @case (1) { a } }",
            "@let a = cart.«total; @let b = 1; @let «total = 2;",
            "<b title=\"a {{ cart.«total }}\" title=\"the total\">the total</b> <!-- cart.total -->",
            "<p>Größe: {{ cart.«total }}</p> 1 < 2 total@if (x) me@for (y)",
            "<script>const total = cart.total;</script><style>.total { color: red }</style>",
        ] {
            check(true, false, false, marked);
        }
        // The name of an attribute counts only when a component or a directive has the name.
        for marked in [
            "<app-row [«total]=\"1\" («total)=\"add(1)\" [(«total)]=\"one\" «total=\"1\"></app-row>",
            "<app-row bind-«total=\"1\" on-«total=\"add(1)\" bindon-«total=\"one\" *«total></app-row>",
        ] {
            check(true, false, true, marked);
            check(true, false, false, &marked.replace('«', ""));
        }
        let others = "<b title=\"total\" [attr.title]=\"one\" [class.total]=\"one\" [style.total.px]=\"one\" let-total #total></b>";
        check(true, false, true, others);
    }

    #[test]
    fn names_in_a_template_of_vue() {
        for marked in [
            "<b>{{ cart.«total }}</b> <b :title=\"cart.«total\" @click=\"add(cart.«total)\" v-if=\"cart.«total\" #default=\"{ «total }\" .prop=\"«total\" />",
            "<b title=\"a {{ cart.«total }}\" title=\"the total\">the total</b> <b total=\"1\"></b>",
        ] {
            check(false, false, true, marked);
        }
    }

    #[test]
    fn names_in_a_text_with_backticks() {
        let text = "<b>{{ cart.«total }}</b> ${cart.total} ${ok ? '<i>{{ cart.total }}</i>' : ''}";
        check(true, true, false, text);
        // Without backticks it is a text of the template like any other.
        check(
            true,
            false,
            false,
            &text.replace("{{ cart.total }}</i>", "{{ cart.«total }}</i>"),
        );
    }

    #[test]
    fn the_templates_of_a_file() {
        let text = "@Component({ templateUrl: './page.html' })\n\
            @Component({ template: `<b></b>` })\n\
            @Component({ templateUrl: file })\n\
            @Directive({ host: { '(click)': 'add()' } })\n\
            export class Row { template = `<i></i>`; }";
        assert_eq!(
            templates(text, true),
            [
                Template::Here(67..74, true),
                Template::Here(189..196, true),
                Template::File("./page.html".to_owned()),
                Template::Unknown(92),
                Template::Code(146..151),
            ]
        );
        // Without a component or a directive in the file, `host` means something else.
        assert_eq!(templates(text, false).len(), 4);
        // The values of `host: { … }` are code, all of them.
        let value = "add(cart.total); cart['total']; 'the total'";
        let whole = 0..value.len();
        let shape = Shape {
            code: vec![whole],
            attributes: Vec::new(),
        };
        assert_eq!(places(value, "total", &shape, false), [9, 23]);
    }

    /// The places stand at the names, also behind letters that are not ASCII, and with `CRLF`.
    #[test]
    fn the_places_of_an_answer() {
        let page = "import { Component } from './kit';\n@Component({ templateUrl: './page.html' })\nexport class Page {}";
        let html = "<p>Größe: {{ cart.total }}</p>\r\n<b [title]=\"cart.total\"></b>\r\n";
        let inline = "@Component({ template: `<p>Größe: {{ cart.total }}</p>` })";
        let project = Project::new(&[
            ("src/page.ts", page),
            ("src/page.html", html),
            ("src/inline.ts", inline),
        ]);
        let files = ["src/page.ts", "src/inline.ts"].map(|file| ProjectPath::new(file).unwrap());
        let open = open(&project.context(), &files, &[], "total");
        let places: Vec<_> = open
            .iter()
            .map(|one| (one.path.as_str(), one.at.unwrap().to_string()))
            .collect();
        assert_eq!(
            places,
            [
                ("src/inline.ts", "1:43".to_owned()),
                ("src/page.html", "1:19".to_owned()),
                ("src/page.html", "2:18".to_owned()),
            ]
        );
    }
}
