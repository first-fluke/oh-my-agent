//! Files like `cart.vue`: which parts of their text are code?
//!
//! A word in text for people is no name. Where a look at the text does not tell, it counts as code.
//! The compiler reads the scripts as modules. What only the framework can decide stays open.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use oma_code_core::{Language, ProjectPath, SourceText, Word};

use crate::references::is_end_of_text;
use crate::statements::{DEFAULT, Reader, Token, defaults_in};

mod attributes;
mod called;
mod declared;
mod markdown;
mod module;
mod page;
mod tags;

pub use attributes::can_run;
use attributes::{Attribute, attributes, bound, end_of_comment, end_of_quote, name_of};
pub use called::{Given, Said, calls_itself, flat, own_name, sayings};
pub use declared::{
    Declared, bases, framework, given_in_tags, gives_name, has_twice, is_option, is_whole,
    props_type,
};
pub use module::{Modules, TAIL};
pub use page::render;
pub use tags::{ANY, Tags, components, extends, is_of_elements};

/// Who knows the symbol of a question without an import.
#[derive(Debug, Clone, Copy)]
pub struct Reach {
    /// The elements of a browser: the repository says something about them and their attributes, so a name of this one
    /// can be among them.
    pub elements: bool,
    /// Whoever has a value with it, as with a member of a type. All others need its name.
    pub by_value: bool,
    /// Everyone, so also the code that a browser takes from the text of an attribute: `onclick="total()"`.
    pub everyone: bool,
}

/// A file as modules that TypeScript can read. `names` are those that the question is about, by their places.
/// Nothing when somebody has to know more than the framework to read the file.
pub fn modules<'n>(
    path: &ProjectPath,
    source: &SourceText,
    names: &'n BTreeMap<usize, &'n str>,
    reach: Reach,
) -> Option<Modules<'n>> {
    match path.extension()? {
        "vue" => module::vue(path, source, names, reach),
        "astro" | "mdx" | "svelte" => page::page(path, source, names, reach),
        _ => None,
    }
}

/// The scripts of such a file.
fn scripts(path: &ProjectPath, text: &str) -> impl Iterator<Item = Range<usize>> {
    let pieces = pieces(path, text).into_iter();
    pieces.filter(move |part| text[part.start..].starts_with("<script"))
}

/// A spread can carry data through several components without ever naming the prop.
pub fn handed_to<'t>(path: &ProjectPath, text: &'t str) -> BTreeSet<&'t str> {
    let mut tags = BTreeSet::new();
    for part in pieces(path, text) {
        if !text[part.clone()].starts_with('<') {
            continue;
        }
        let called = &text[name_of(text, part.start)];
        if matches!(called, "script" | "style") {
            continue;
        }
        let mut props = attributes(text, part, true);
        if props.any(|item| {
            let key = &text[item.name];
            let short = key
                .strip_prefix('{')
                .and_then(|value| value.strip_suffix('}'));
            let key = short.map_or(key, str::trim);
            key.starts_with("...") || matches!(key, "data" | "form")
        }) {
            tags.insert(called);
        }
    }
    tags
}

/// Has the template of this page of Vue all that its script declares and imports? That is so with `<script setup>`.
pub fn has_setup(path: &ProjectPath, text: &str) -> bool {
    let mut heads = scripts(path, text).map(|part| part.start..tag(text, part.start, false));
    heads.any(|head| attributes(text, head, false).any(|one| &text[one.name] == "setup"))
}

/// Where one of these names stands in code, and which one it is.
pub fn places<'n>(
    path: &ProjectPath,
    text: &str,
    names: &BTreeSet<&'n str>,
) -> BTreeMap<usize, &'n str> {
    let code = code(path, text);
    let part = |at: usize| code.iter().find(|part| part.contains(&at));
    let mut found = BTreeMap::new();
    for name in names {
        if *name == DEFAULT {
            // `{ type: String, default: "" }` gives something a default value.
            let taken = defaults_in(text, true).into_iter();
            let taken = taken.filter(|at| part(*at).is_some());
            found.extend(taken.map(|at| (at, *name)));
            continue;
        }
        for at in Word::new(name, Language::TypeScript).places(text) {
            let (before, behind) = (&text[..at], &text[at + name.len()..]);
            let is_text = is_end_of_text(before, behind) && !is_end_of_code(before, behind);
            if !is_text && part(at).is_some() {
                found.insert(at, *name);
            }
        }
        for other in other_names(path, name) {
            for at in Word::new(&other, Language::TypeScript).places(text) {
                let behind = &text[at + other.len()..];
                // `v-model:total` is the prop `total`.
                let ends: &[char] = if other == MODEL { &['-', ':'] } else { &['-'] };
                let is_whole = !text[..at].ends_with('-') && !behind.starts_with(ends);
                let is_used = |part: &Range<usize>| match other.contains('-') {
                    true => is_whole && is_attribute(&text[part.start..at]),
                    false => true,
                };
                if part(at).is_some_and(is_used) {
                    found.insert(at, *name);
                }
            }
        }
    }
    found
}

/// What gives a component of Vue its prop `modelValue`, when it does not name another one.
const MODEL: &str = "v-model";

/// How such a file can write a name in other ways. In Svelte `$cart` is what the store `cart` holds, and in a template
/// of Vue `cart-total` is the attribute `cartTotal`, and `v-model` is `modelValue`.
pub fn other_names(path: &ProjectPath, name: &str) -> Vec<String> {
    match path.extension() {
        Some("svelte") => vec![format!("${name}")],
        Some("vue") => {
            let mut other = String::new();
            for sign in name.chars() {
                if sign.is_uppercase() && !other.is_empty() {
                    other.push('-');
                }
                other.extend(sign.to_lowercase());
            }
            let model = (name == "modelValue").then(|| MODEL.to_owned());
            let other = other.contains('-').then_some(other);
            other.into_iter().chain(model).collect()
        }
        _ => Vec::new(),
    }
}

/// Can what follows this beginning of a tag be its name or that of an attribute? `class="cart-total"` has nothing to do
/// with a name.
fn is_attribute(before: &str) -> bool {
    let mut mark = None;
    for sign in before.chars() {
        match mark {
            Some(open) if open == sign => mark = None,
            None if matches!(sign, '"' | '\'') => mark = Some(sign),
            _ => {}
        }
    }
    let is_tag =
        before.starts_with('<') && !["script", "style"].contains(&&before[name_of(before, 0)]);
    is_tag && mark.is_none()
}

/// Does the quotation mark between these two texts end code, although everywhere else it ends a text for people? In
/// Vue it does so in `:title="cart.total"` and `v-if="cart.total"`, and in a style in `v-bind("cart.total")`. A browser
/// runs `onclick="sum = total"`.
fn is_end_of_code(before: &str, behind: &str) -> bool {
    let mark = behind.chars().next().unwrap_or_default();
    let Some((front, _)) = before.rsplit_once(mark) else {
        return false;
    };
    let front = front.trim_end();
    let name = front.strip_suffix('=').map(|front| {
        // `b(:title="cart.total")` is how it looks in Pug.
        let is_apart = |sign: char| sign.is_whitespace() || matches!(sign, '(' | ',');
        front.trim_end().rsplit(is_apart).next().unwrap_or_default()
    });
    // In `@click="mode='the total'"` the text for people stands inside of the code.
    let is_bound = |name: &str| {
        let signs = [':', '@', '#', '.'];
        let is_word = ["v-", "on"].iter().any(|word| name.starts_with(word));
        let is_bound = name.starts_with(signs) || is_word || is_generic(name);
        is_bound && !name.contains(['"', '\''])
    };
    front.ends_with("v-bind(") || name.is_some_and(is_bound)
}

/// `<script generic="T extends Cart">` in Vue, `generics` in Svelte.
fn is_generic(attribute: &str) -> bool {
    ["generic", "generics"].contains(&attribute)
}

/// The parts that are code: scripts, tags with their attributes, and what stands in `{braces}`.
pub fn code(path: &ProjectPath, text: &str) -> Vec<Range<usize>> {
    let is_svelte = path.extension() == Some("svelte");
    let mut found = Vec::new();
    for part in pieces(path, text) {
        let piece = &text[part.clone()];
        let tag_name = (piece.starts_with('<') && !piece.starts_with("</"))
            .then(|| &text[name_of(text, part.start)]);
        let is_script = tag_name == Some("script");
        if !is_script && tag_name != Some("style") {
            found.push(part);
            continue;
        }
        // `lang` and `setup` in such a tag are no names, but `<style define:vars={{ total }}>` has some.
        let begin = tag(text, part.start, is_svelte);
        for Attribute { name, value } in attributes(text, part.start..begin, is_svelte) {
            let called = &text[name.clone()];
            let is_code = |value: &Range<usize>| {
                let value = &text[value.clone()];
                is_generic(called)
                    || value.starts_with(['{', '`'])
                    || is_svelte && value.contains('{')
            };
            found.extend(called.starts_with('{').then_some(name));
            found.extend(value.filter(is_code));
        }
        match is_script {
            true => found.push(begin..part.end),
            false => found.extend(bound(text, part)),
        }
    }
    found
}

/// The same with whole scripts and styles, each with its tag.
fn pieces(path: &ProjectPath, text: &str) -> Vec<Range<usize>> {
    let kind = path.extension().unwrap_or_default();
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let (end, is_code) = piece(text, at, kind);
        if is_code {
            found.push(at..end);
        }
        at = end;
    }
    found
}

/// Where the piece ends that begins here, and whether it is code.
fn piece(text: &str, at: usize, kind: &str) -> (usize, bool) {
    let rest = &text[at..];
    let behind = |from: usize, end: &str| match rest[from..].find(end) {
        Some(found) => at + from + found + end.len(),
        None => text.len(),
    };
    let is_front = at == 0 || kind == "astro" && has_no_code(&text[..at]);
    if is_front && rest.starts_with("---") {
        // For Astro this is a script, elsewhere it has only data.
        return (behind(3, "\n---"), kind != "mdx");
    }
    if kind == "mdx"
        && let Some(piece) = markdown::piece(text, at)
    {
        return piece;
    }
    let mut signs = rest.chars();
    match (signs.next(), signs.next()) {
        (Some('{'), _) => (braces(text, at), true),
        (Some('<'), Some('!')) if rest.starts_with("<!--") => (behind(4, "-->"), false),
        (Some('<'), Some('!')) => (behind(2, ">"), false),
        (Some('<'), Some(next)) if next.is_alphabetic() || "/>".contains(next) => {
            let end = tag(text, at, kind == "svelte");
            let tag = &text[at..end];
            let inside = end - at;
            let tag_name = &text[name_of(text, at)];
            if tag.ends_with("/>") || tag.starts_with("</") {
                (end, true)
            } else if tag_name == "script" {
                (behind(inside, "</script"), true)
            } else if tag_name == "style" {
                (behind(inside, "</style"), true)
            } else if tag_name == "template" && tag.contains("lang=") {
                // There are no tags inside, but another way to write them.
                (behind(inside, "</template"), true)
            } else {
                (end, true)
            }
        }
        (Some(sign), _) => {
            let from = sign.len_utf8();
            let next = rest[from..].find(['<', '{', '`', '~', '\\', '\n']);
            match (sign, next) {
                ('\n', _) => (at + 1, false),
                (_, Some(next)) => (at + from + next, false),
                (_, None) => (text.len(), false),
            }
        }
        (None, _) => (text.len(), false),
    }
}

/// Are there only blanks and comments in this beginning of a page?
fn has_no_code(text: &str) -> bool {
    let mut rest = text.trim_start();
    while let Some(comment) = rest.strip_prefix("<!--") {
        rest = comment.split_once("-->").map_or("", |(_, rest)| rest);
        rest = rest.trim_start();
    }
    rest.is_empty()
}

/// Where these words stand in this code. What is in brackets does not count, and no name behind a dot.
fn outside<'c>(code: &'c str, words: &'c [&str]) -> impl Iterator<Item = Range<usize>> + 'c {
    let (mut read, mut depth, mut is_member) = (Reader { text: code, at: 0 }, 0, false);
    std::iter::from_fn(move || {
        loop {
            let token = read.token();
            let is_name = std::mem::replace(&mut is_member, token == Token::Sign('.'));
            match token {
                Token::End => return None,
                Token::Word(word) if depth == 0 && !is_name && words.contains(&word) => {
                    return Some(read.at - word.len()..read.at);
                }
                Token::Sign('(' | '[' | '{') => depth += 1,
                Token::Sign(')' | ']' | '}') => depth -= 1,
                _ => {}
            }
        }
    })
}

/// The end of a tag. A `>` in the value of an attribute does not end it. `is_svelte`: see [`end_of_quote`].
fn tag(text: &str, begin: usize, is_svelte: bool) -> usize {
    let mut at = begin;
    while let Some(next) = text[at..].find(['>', '"', '\'', '{', '/']) {
        let sign = at + next;
        at = match text.as_bytes()[sign] {
            b'>' => return sign + 1,
            b'{' => braces(text, sign),
            b'/' => end_of_comment(text, sign).unwrap_or(sign + 1),
            mark => match end_of_quote(text, sign + 1, char::from(mark), is_svelte) {
                // Without a second one it is only a sign.
                end if end == text.len() => sign + 1,
                end => end + 1,
            },
        };
    }
    text.len()
}

/// The end of what begins with this brace.
fn braces(text: &str, begin: usize) -> usize {
    let mut read = Reader { text, at: begin };
    let mut depth = 0;
    loop {
        match read.token() {
            Token::Sign('{') => depth += 1,
            Token::Sign('}') if depth == 1 => return read.at,
            Token::Sign('}') => depth -= 1,
            Token::End => return text.len(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares what is code with the parts between `«` and `»`.
    #[track_caller]
    fn check(path: &str, marked: &str) {
        let text = marked.replace(['«', '»'], "");
        let mut found = text.clone();
        let code = code(&ProjectPath::new(path).unwrap(), &text);
        for part in code.iter().rev() {
            found.insert(part.end, '»');
            found.insert(part.start, '«');
        }
        // Two parts can follow each other without a gap.
        assert_eq!(found.replace("»«", ""), marked.replace("»«", ""));
    }

    #[test]
    fn vue_and_svelte() {
        check(
            "cart.vue",
            "<script setup lang=\"ts\">«import { total } from './cart'; // </b>\n</script»>
«<template>» The total is «{{ cart.total + '}' }}», it's «<b :title=\"total > 1\">»total«</b>».
<!-- total --> 1 < 2 «<Cart @sum=\"(total) => total\" />» «</template>»
<style>.total { color: red }</style>
",
        );
        check(
            "cart.svelte",
            "«{#if cart.total}»total«{/if}» «<Row on:pick={() => { total > 1 }} />» total",
        );
        check(
            "cart.vue",
            "<style lang=\"scss\">.a { color: v-bind(«total») }</style>«<template lang=\"pug\">\np= total\n</template»>",
        );
    }

    /// Compares the places of a name with the marks `«` in front of them.
    #[track_caller]
    fn check_places(path: &str, name: &str, marked: &str) {
        let text = marked.replace('«', "");
        let mut found = text.clone();
        let path = ProjectPath::new(path).unwrap();
        let places = places(&path, &text, &BTreeSet::from([name]));
        for at in places.into_keys().rev() {
            found.insert(at, '«');
        }
        assert_eq!(found, marked);
    }

    #[test]
    fn names_in_quotation_marks() {
        for text in [
            "<b :title=\"cart.«total\" title=\"the total\">the total</b>",
            "<b class=\"a\" v-if='«total' v-for=\"a in «total\" @click = \"«total\" />",
            "<b :title=\"say('the total') + 'a' + «total\" #default=\"{ «total }\" />",
            "<b @click=\"mode='the total'\" @input='mode=\"the total\"' v-if=\"mode=='the total'\" />",
            "<b onclick=\"a = «total\" title=\"a = total\" />",
            "<script setup total=\"a\" generic=\"T extends «total\"></script>",
            "<style>a { width: v-bind(\"cart.«total\"); height: v-bind('«total'); }</style>",
            "<template lang=\"pug\">\nb(title=\"the total\", :title=\"cart.«total\")\n</template>",
            "<script>const a = 'the total', b = \"total\", c = «total;</script>",
        ] {
            // A text that is nothing but the name can be one: `cart["total"]`.
            check_places(
                "cart.vue",
                "total",
                &text.replace("\"total\"", "\"«total\""),
            );
        }
    }

    #[test]
    fn names_that_are_written_in_another_way() {
        check_places(
            "cart.vue",
            "cartTotal",
            "<Row :«cart-total=\"1\" «cart-total v-model:«cart-total.trim=\"a\" class=\"a cart-total\"
              :cart-total-sum=\"1\" :a=\"«cartTotal\" /> cart-total
              <style>.cart-total { width: v-bind(«cartTotal); }</style>",
        );
        check_places(
            "cart.vue",
            "CartItem",
            "<«cart-item></«cart-item> <my-cart-item />",
        );
        check_places(
            "cart.vue",
            "StyleGuide",
            "<«style-guide :a=\"1\"></«style-guide> <style>.style-guide {}</style>",
        );
        check_places(
            "cart.vue",
            "ScriptLoader",
            "<«script-loader :a=\"1\"></«script-loader>",
        );
        check_places(
            "cart.vue",
            "total",
            "<style-guide :title=\"«total\">total</style-guide><script-loader :title=\"«total\" />",
        );
        check_places(
            "cart.astro",
            "cartTotal",
            "<Row cart-total=\"1\" «cartTotal=\"1\" />",
        );
        check_places(
            "cart.svelte",
            "cart",
            "<script>const a = «$cart.total, b = «cart, $carts = 1;</script>{«$cart} $cart",
        );
    }

    /// Only what is code in a style counts, and the attributes of its tag do not.
    #[test]
    fn names_in_a_style() {
        check_places(
            "cart.vue",
            "color",
            "<style color=\"a\">.color { color: v-bind(«color); --color: red; }</style>",
        );
        check_places(
            "cart.astro",
            "color",
            "<style define:vars={{ «color, a: 1 }}>.a { color: var(--color); }</style>",
        );
        check_places(
            "cart.astro",
            "color",
            "<script color=\"a color b\" set:html={«color} a=`${«color}` {«color}>«color</script>",
        );
        check_places(
            "cart.svelte",
            "color",
            "<p><script color=\"a color b\" src=\"{«color}.js\" {...«color}>«color</script></p>",
        );
    }

    #[test]
    fn astro_and_markdown() {
        check(
            "cart.astro",
            "«---\nconst total = 1;\n---»\n«<p>»total «{total}»«</p>»\n",
        );
        // Only a comment goes on to `-->`.
        check(
            "cart.astro",
            "<!doctype html>\n«<p>»«{total}»«</p>» <!-- {total} > --> «{total}» <!-- {total}",
        );
        check(
            "cart.mdx",
            "---\ntotal: 1\n---
«import { total } from './cart'
export const sum = total

»The total, not `total`, and
```ts
import { total } from './cart'
```
«<Cart total={total}>» total «</Cart>» «{total}»
",
        );
    }
}
