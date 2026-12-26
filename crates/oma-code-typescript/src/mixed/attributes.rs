//! What stands in the tags of a file like `cart.vue`, and in its styles.

use std::ops::Range;

use super::braces;
use crate::statements::Reader;

/// Where the name of an attribute stands, and its value without quotation marks.
pub struct Attribute {
    pub name: Range<usize>,
    pub value: Option<Range<usize>>,
}

/// The attributes of a tag, from the one behind its name on. `is_svelte`: see [`end_of_quote`].
pub fn attributes(
    text: &str,
    tag: Range<usize>,
    is_svelte: bool,
) -> impl Iterator<Item = Attribute> {
    let text = &text[..tag.end];
    let ends = |sign: char| sign.is_whitespace() || matches!(sign, '=' | '>' | '/');
    let mut at = until(text, name_of(text, tag.start).start, ends);
    std::iter::from_fn(move || {
        let begin = loop {
            at = until(text, at, |sign| !sign.is_whitespace());
            at = match end_of_comment(text, at) {
                Some(end) => end,
                None if text[at..].starts_with('/') => at + 1,
                None => break at,
            };
        };
        let first = text[begin..].chars().next().filter(|sign| *sign != '>')?;
        let name = begin..match first {
            // `{...rest}`
            '{' => braces(text, begin),
            first => until(text, begin + first.len_utf8(), ends),
        };
        at = name.end;
        let mut value = None;
        let equals = until(text, at, |sign| !sign.is_whitespace());
        if text[equals..].starts_with('=') {
            let begin = until(text, equals + 1, |sign| !sign.is_whitespace());
            let found = match text[begin..].chars().next() {
                Some(mark @ ('"' | '\'')) => {
                    begin + 1..end_of_quote(text, begin + 1, mark, is_svelte)
                }
                Some('{') => begin..braces(text, begin),
                // Only Astro has these.
                Some('`') => {
                    let mut read = Reader { text, at: begin };
                    read.token();
                    begin..read.at
                }
                _ => begin..until(text, begin, |sign| sign.is_whitespace() || sign == '>'),
            };
            // Behind the second quotation mark.
            at = text.len().min(found.end + found.start - begin);
            value = Some(found);
        }
        Some(Attribute { name, value })
    })
}

/// Where a value ends that stands in these quotation marks, or the end of the text. In Svelte it can have code in it,
/// and that can have the same marks: `title="{cart["total"]}"`.
pub fn end_of_quote(text: &str, mut at: usize, mark: char, is_svelte: bool) -> usize {
    loop {
        at = until(text, at, |sign| sign == mark || is_svelte && sign == '{');
        if !text[at..].starts_with('{') {
            return at;
        }
        at = braces(text, at);
    }
}

/// The end of a comment that begins here between two attributes, as in Svelte and in TypeScript. In `<a href=//b>`
/// there is none.
pub fn end_of_comment(text: &str, at: usize) -> Option<usize> {
    let rest = &text[at..];
    let end = match rest.get(..2)? {
        "//" => "\n",
        "/*" => "*/",
        _ => return None,
    };
    let is_between = text[..at].ends_with(char::is_whitespace);
    is_between.then(|| at + rest.find(end).map_or(rest.len(), |found| found + end.len()))
}

/// Of these HTML says that they are a text, a name or an address.
const PLAIN: [&str; 22] = [
    "alt",
    "class",
    "content",
    "for",
    "height",
    "href",
    "id",
    "label",
    "lang",
    "media",
    "name",
    "placeholder",
    "rel",
    "role",
    "sizes",
    "src",
    "style",
    "target",
    "title",
    "type",
    "value",
    "width",
];

/// Can a browser, or a library for its pages, run the text of this attribute, as in `onclick="total()"` and
/// `x-text="total"`? There it knows what holds for everyone. `value`: the text, or code that makes it.
pub fn can_run(attribute: &str, value: &str) -> bool {
    let is_plain = PLAIN.contains(&attribute) || attribute.starts_with("aria-");
    !is_plain || value.contains("javascript:")
}

/// The name of a tag, which can be a closing one.
pub fn name_of(text: &str, tag: usize) -> Range<usize> {
    let begin = tag + if text[tag..].starts_with("</") { 2 } else { 1 };
    begin..until(text, begin, |sign| {
        sign.is_whitespace() || matches!(sign, '>' | '/')
    })
}

/// What stands in each `v-bind(…)` in a style: `total`, or `"cart.total"` without its quotation marks.
pub fn bound(text: &str, style: Range<usize>) -> impl Iterator<Item = Range<usize>> {
    let end = text[style.clone()]
        .strip_suffix("</style")
        .map_or(style.end, |inner| style.start + inner.len());
    let text = &text[..end];
    let front = "v-bind(";
    let found = text[style.start..end].match_indices(front);
    found.map(move |(at, _)| {
        let begin = style.start + at + front.len();
        let begin = until(text, begin, |sign| !sign.is_whitespace());
        match text[begin..].chars().next() {
            Some(mark @ ('"' | '\'')) => begin + 1..until(text, begin + 1, |sign| sign == mark),
            _ => begin..until(text, begin, |sign| sign == ')'),
        }
    })
}

/// The next place at which a sign is like this, or the end of the text.
pub fn until(text: &str, at: usize, is: impl Fn(char) -> bool) -> usize {
    text[at..].find(is).map_or(text.len(), |found| at + found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag() {
        for (tag, wanted) in [
            ("<b>", ""),
            ("</b >", ""),
            ("<b a b=1 c = '2 3'/>", "a|b=1|c=2 3"),
            (
                "<b :a=\"b > 1\" @c.d=\"e = 'f'\" />",
                ":a=b > 1|@c.d=e = 'f'",
            ),
            ("<b a={{ b: 1 }} {...c} />", "a={{ b: 1 }}|{...c}"),
            ("<b { ...a } b=`c ${d} e` f>", "{ ...a }|b=`c ${d} e`|f"),
            ("<b a='b", "a=b"),
        ] {
            assert_eq!(read(tag, false), wanted, "{tag}");
        }
    }

    /// Its attributes, with `|` between them.
    fn read(tag: &str, is_svelte: bool) -> String {
        let found = attributes(tag, 0..tag.len(), is_svelte);
        let found = found.map(|Attribute { name, value }| match value {
            Some(value) => format!("{}={}", &tag[name], &tag[value]),
            None => tag[name].to_owned(),
        });
        found.collect::<Vec<_>>().join("|")
    }

    /// Only in Svelte a brace in quotation marks begins code.
    #[test]
    fn code_in_quotation_marks() {
        let tag = "<b a=\"{c[\"d\"]} > e\" f>";
        assert_eq!(read(tag, true), "a={c[\"d\"]} > e|f");
        assert_eq!(read(tag, false), "a={c[|d\"]}");
        assert_eq!(super::super::tag(tag, 0, true), tag.len());
        assert_eq!(read("<b a=\"{\" c>", false), "a={|c");
    }

    #[test]
    fn comments_between_attributes() {
        let tag = "<b // it's > one\n /* a=\"b\" > */ c=//d.e /f>";
        assert_eq!(read(tag, false), "c=//d.e|f");
        assert_eq!(super::super::tag(tag, 0, false), tag.len());
    }

    #[test]
    fn a_style() {
        let style = "<style>a { b: v-bind(c); d: v-bind( 'e.f' ); g: v-bind(";
        let found = bound(style, 0..style.len()).map(|part| &style[part]);
        assert_eq!(found.collect::<Vec<_>>(), ["c", "e.f", ""]);

        // An unclosed `v-bind(` must stop inside `<style>` and never scan into `<script setup>`.
        let full = "<style>a { b: v-bind(x }</style><script setup>const y = () => 1;</script>";
        let style_end = full.find("</style").unwrap() + "</style".len();
        let found: Vec<_> = bound(full, 0..style_end).map(|part| &full[part]).collect();
        assert_eq!(found, ["x }"]);
    }
}
