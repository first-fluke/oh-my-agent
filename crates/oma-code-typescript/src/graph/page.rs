//! What a page like `cart.mdx` only shows, and what it passes on.
//!
//! Such a page is text with imports and elements in it. When it explains how something is used, it has examples, too,
//! often whole files with their imports. They stand between two lines with "```", and nobody runs them.

use std::ops::Range;

pub struct Page {
    /// The lines of its examples.
    shown: Vec<Range<usize>>,
    is_open: bool,
}

impl Page {
    /// An example in a list or a quote ends together with it, also without a mark. So a line that begins further left
    /// than the example counts as one of the page.
    pub fn new(text: &str) -> Self {
        let (mut shown, mut is_open) = (Vec::new(), text.contains("@typedef"));
        let mut fence: Option<(usize, &str)> = None;
        let mut end = 0;
        for line in text.split_inclusive('\n') {
            let begin = end;
            end += line.len();
            let inner = line.trim_start_matches(|sign: char| sign.is_whitespace() || sign == '>');
            match fence {
                Some((_, marks)) if is_end(inner, marks) => fence = None,
                Some((left, _)) if line.len() - inner.len() >= left => shown.push(begin..end),
                _ => {
                    is_open |= inner.starts_with("export");
                    fence = fence.or_else(|| opened(line));
                }
            }
        }
        Self { shown, is_open }
    }

    /// Does this part of the text belong to an example?
    pub fn is_shown(&self, at: usize) -> bool {
        self.shown.iter().any(|lines| lines.contains(&at))
    }

    /// Can a type get through this page to a file that imports it? That needs an `export`, or a `@typedef` that says
    /// what the page takes.
    pub fn is_open(&self) -> bool {
        self.is_open
    }
}

/// The marks with which this line begins an example, and how far from the left they stand. In a list there can be a
/// sign or a number in front of them.
fn opened(line: &str) -> Option<(usize, &str)> {
    let left = line.find("```").into_iter().chain(line.find("~~~")).min()?;
    let (front, rest) = line.split_at(left);
    let is_front = |sign: char| {
        sign.is_whitespace()
            || sign.is_ascii_digit()
            || matches!(sign, '>' | '-' | '*' | '+' | '.' | ')')
    };
    let (marks, info) = split(rest);
    // "```cart```" is a part of a line.
    let is_line = !marks.starts_with('`') || !info.contains('`');
    (front.chars().all(is_front) && is_line).then_some((left, marks))
}

fn is_end(line: &str, marks: &str) -> bool {
    let (end, rest) = split(line);
    end.starts_with(marks) && rest.trim().is_empty()
}

/// The marks at the beginning of a line, all of one kind, and the rest.
fn split(line: &str) -> (&str, &str) {
    let mark = if line.starts_with('~') { '~' } else { '`' };
    let rest = line.trim_start_matches(mark);
    line.split_at(line.len() - rest.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_page_only_shows() {
        for (text, shown) in [
            ("one\n```\ntwo\n```\none", "two"),
            ("one\n```tsx\ntwo\n\ntwo\n```\none", "two two"),
            // Another mark or a shorter one does not end it.
            ("~~~\ntwo\n```\ntwo\n~~~\none", "two ``` two"),
            ("````md\n```ts\ntwo\n```\n````\none", "```ts two ```"),
            ("```\ntwo\n```ts\ntwo\n`````\none", "two ```ts two"),
            // No line begins one here.
            ("a ```one```\none ```\none", ""),
            ("```one```\none", ""),
            ("It`s one.\n\none\n\nAnd `more`.", ""),
            // It does not have to end.
            ("```\ntwo", "two"),
            ("- ```\n  two\n  ```\none", "two"),
            ("1. a\n   ```\n   two\none\n   two\n   ```\none", "two two"),
            ("> ```\n> two\none", "two"),
            ("<Tab>\n  ```\n  two\n  ```\n</Tab>\none", "two"),
        ] {
            let page = Page::new(text);
            let lines: String = page
                .shown
                .iter()
                .map(|lines| &text[lines.clone()])
                .collect();
            let words: Vec<_> = lines
                .split_whitespace()
                .filter(|word| *word != ">")
                .collect();
            assert_eq!(words.join(" "), shown, "{text}");
        }
    }

    #[test]
    fn what_a_page_passes_on() {
        for (text, is_open) in [
            ("import { Cart } from './cart'\n\n<Cart />", false),
            ("```ts\nexport const cart = 1\n```\n", false),
            ("We export carts.", false),
            ("export { cart } from './cart'\n\n# Cart", true),
            ("# Cart\n\nexport const cart = 1", true),
            ("{/** @typedef {import('./cart').Cart} Props */}", true),
        ] {
            assert_eq!(Page::new(text).is_open(), is_open, "{text}");
        }
    }
}
