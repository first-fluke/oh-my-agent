//! Files like `cart.vue`: which parts of their text are code?
//!
//! Only the compiler of the framework knows what a name in them means, so each place with the name is named
//! as open. But much of such a file is text for people, and a word there is no name. Where a look at the text
//! does not tell, it counts as code.

use std::ops::Range;

use oma_code_core::ProjectPath;

use crate::statements::{Reader, Token};

/// The parts that are code: scripts, tags with their attributes, and what stands in `{braces}`.
pub fn code(path: &ProjectPath, text: &str) -> Vec<Range<usize>> {
    let is_markdown = path.extension() == Some("mdx");
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let (end, is_code) = piece(text, at, is_markdown);
        if is_code {
            found.push(at..end);
        }
        at = end;
    }
    found
}

/// Where the piece ends that begins here, and whether it is code.
fn piece(text: &str, at: usize, is_markdown: bool) -> (usize, bool) {
    let rest = &text[at..];
    let behind = |from: usize, end: &str| match rest[from..].find(end) {
        Some(found) => at + from + found + end.len(),
        None => text.len(),
    };
    if at == 0 && rest.starts_with("---") {
        // For Astro this is a script, elsewhere it has only data.
        return (behind(3, "\n---"), !is_markdown);
    }
    if is_markdown {
        // Code to look at, not to run.
        let marks = rest.len() - rest.trim_start_matches('`').len();
        let mark = if rest.starts_with("~~~") {
            "~~~"
        } else {
            &rest[..marks]
        };
        if !mark.is_empty() {
            return (behind(mark.len(), mark), false);
        }
        let begins_line = at == 0 || text[..at].ends_with('\n');
        if begins_line && (rest.starts_with("import") || rest.starts_with("export")) {
            return (behind(0, "\n\n"), true);
        }
    }
    let mut signs = rest.chars();
    match (signs.next(), signs.next()) {
        (Some('{'), _) => (braces(text, at), true),
        (Some('<'), Some('!')) if rest.starts_with("<!--") => (behind(4, "-->"), false),
        (Some('<'), Some('!')) => (behind(2, ">"), false),
        (Some('<'), Some(next)) if next.is_alphabetic() || "/>".contains(next) => {
            let end = tag(text, at);
            let tag = &text[at..end];
            let inside = end - at;
            if tag.ends_with("/>") {
                (end, true)
            } else if tag.starts_with("<script") {
                (behind(inside, "</script"), true)
            } else if tag.starts_with("<style") {
                // `color: v-bind(color)`
                let close = behind(inside, "</style");
                (close, text[at..close].contains("v-bind("))
            } else if tag.starts_with("<template") && tag.contains("lang=") {
                // There are no tags inside, but another way to write them.
                (behind(inside, "</template"), true)
            } else {
                (end, true)
            }
        }
        (Some(sign), _) => {
            let from = sign.len_utf8();
            let next = rest[from..].find(['<', '{', '`', '~', '\n']);
            match (sign, next) {
                ('\n', _) => (at + 1, false),
                (_, Some(next)) => (at + from + next, false),
                (_, None) => (text.len(), false),
            }
        }
        (None, _) => (text.len(), false),
    }
}

/// The end of a tag. A `>` in the value of an attribute does not end it.
fn tag(text: &str, begin: usize) -> usize {
    let mut at = begin;
    while let Some(next) = text[at..].find(['>', '"', '\'', '{']) {
        let sign = at + next;
        at = match text.as_bytes()[sign] {
            b'>' => return sign + 1,
            b'{' => braces(text, sign),
            mark => match text[sign + 1..].find(char::from(mark)) {
                Some(end) => sign + 1 + end + 1,
                None => sign + 1,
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
            "«<script setup lang=\"ts\">import { total } from './cart'; // </b>\n</script»>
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
            "«<style>.a { color: v-bind(total) }</style»>«<template lang=\"pug\">\np= total\n</template»>",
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
