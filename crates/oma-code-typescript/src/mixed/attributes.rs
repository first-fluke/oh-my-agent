//! What stands in the tags of a file like `cart.vue`, and in its styles.

use std::ops::Range;

use super::braces;

/// Where the name of an attribute stands, and its value without quotation marks.
pub struct Attribute {
    pub name: Range<usize>,
    pub value: Option<Range<usize>>,
}

/// The attributes of a tag, from the one behind its name on.
pub fn attributes(text: &str, tag: Range<usize>) -> impl Iterator<Item = Attribute> {
    let text = &text[..tag.end];
    let ends = |sign: char| sign.is_whitespace() || matches!(sign, '=' | '>' | '/');
    let mut at = until(text, name_of(text, tag.start).start, ends);
    std::iter::from_fn(move || {
        let begin = until(text, at, |sign| !sign.is_whitespace() && sign != '/');
        let first = text[begin..].chars().next().filter(|sign| *sign != '>')?;
        let name = begin..until(text, begin + first.len_utf8(), ends);
        at = name.end;
        let mut value = None;
        let equals = until(text, at, |sign| !sign.is_whitespace());
        if text[equals..].starts_with('=') {
            let begin = until(text, equals + 1, |sign| !sign.is_whitespace());
            let found = match text[begin..].chars().next() {
                Some(mark @ ('"' | '\'')) => begin + 1..until(text, begin + 1, |sign| sign == mark),
                Some('{') => begin..braces(text, begin),
                _ => begin..until(text, begin, |sign| sign.is_whitespace() || sign == '>'),
            };
            // Behind the second quotation mark.
            at = text.len().min(found.end + found.start - begin);
            value = Some(found);
        }
        Some(Attribute { name, value })
    })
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
            ("<b a='b", "a=b"),
        ] {
            let found = attributes(tag, 0..tag.len());
            let found = found.map(|Attribute { name, value }| match value {
                Some(value) => format!("{}={}", &tag[name], &tag[value]),
                None => tag[name].to_owned(),
            });
            assert_eq!(found.collect::<Vec<_>>().join("|"), wanted, "{tag}");
        }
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
