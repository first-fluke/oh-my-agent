//! Stepping over text without making tokens of it: comments, strings and whole bodies.

use memchr::{memchr, memmem};

use super::token::is_name_part;

/// Strings inside of strings inside of strings: beyond this depth a text is taken for broken.
const DEEPEST: usize = 100;

/// The place behind the brace that closes the one at `at`. `None`: it is never closed.
pub fn closing_brace(text: &[u8], at: usize) -> Option<usize> {
    braces(text, at, 0)
}

fn braces(text: &[u8], mut at: usize, deep: usize) -> Option<usize> {
    let mut open = 0usize;
    loop {
        match text.get(at)? {
            b'{' => {
                open += 1;
                at += 1;
            }
            b'}' => {
                open -= 1;
                at += 1;
                if open == 0 {
                    return Some(at);
                }
            }
            b'/' => at = comment(text, at)?.unwrap_or(at + 1),
            b'\'' | b'"' => at = string(text, at, deep)?,
            _ => at += 1,
        }
    }
}

/// Behind the comment that begins at `at`. `Some(None)`: there is none; `None`: it has no end.
pub fn comment(text: &[u8], at: usize) -> Option<Option<usize>> {
    match text.get(at + 1) {
        Some(b'/') => Some(Some(line_end(text, at))),
        Some(b'*') => {
            let mut open = 1;
            let mut at = at + 2;
            while open > 0 {
                at += memchr::memchr2(b'*', b'/', text.get(at..)?)?;
                match (text[at], text.get(at + 1)) {
                    (b'*', Some(b'/')) => {
                        open -= 1;
                        at += 2;
                    }
                    (b'/', Some(b'*')) => {
                        open += 1; // block comments of Dart nest
                        at += 2;
                    }
                    _ => at += 1,
                }
            }
            Some(Some(at))
        }
        _ => Some(None),
    }
}

/// The newline that ends the line of `at`, or the end of the text.
pub fn line_end(text: &[u8], at: usize) -> usize {
    memchr(b'\n', &text[at..]).map_or(text.len(), |n| at + n)
}

/// Is the quotation mark at `at` the first of three?
pub fn is_triple(text: &[u8], at: usize) -> bool {
    text.get(at + 1) == Some(&text[at]) && text.get(at + 2) == Some(&text[at])
}

/// Behind the string whose quotation mark stands at `at`. `None`: it has no end.
fn string(text: &[u8], at: usize, deep: usize) -> Option<usize> {
    if deep > DEEPEST {
        return None;
    }
    let quote = text[at];
    let triple = is_triple(text, at);
    let raw = at > 0 && text[at - 1] == b'r' && !(at > 1 && is_name_part(text[at - 2]));
    let mut at = at + if triple { 3 } else { 1 };
    if raw {
        return if triple {
            memmem::find(&text[at..], &[quote; 3]).map(|n| at + n + 3)
        } else {
            memchr::memchr2(quote, b'\n', &text[at..])
                .map(|n| at + n)
                .filter(|&end| text[end] == quote)
                .map(|end| end + 1)
        };
    }
    loop {
        match *text.get(at)? {
            b'\\' => at += 2,
            b'\n' if !triple => return None,
            b'$' if text.get(at + 1) == Some(&b'{') => at = braces(text, at + 1, deep + 1)?,
            c if c == quote && (!triple || is_triple(text, at)) => {
                return Some(at + if triple { 3 } else { 1 });
            }
            _ => at += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn behind(text: &str) -> Option<&str> {
        closing_brace(text.as_bytes(), 0).map(|at| &text[at..])
    }

    #[test]
    fn a_body_ends_at_its_own_brace() {
        assert_eq!(behind("{ if (x) { y(); } } rest"), Some(" rest"));
        assert_eq!(behind("{} rest"), Some(" rest"));
        assert_eq!(behind("{ if (x) { y(); }"), None);
    }

    #[test]
    fn braces_in_comments_and_strings_do_not_count() {
        assert_eq!(behind("{ // }\n } rest"), Some(" rest"));
        assert_eq!(behind("{ /* } /* } */ } */ } rest"), Some(" rest"));
        assert_eq!(behind("{ '}' + \"}\" + '\\'}' } rest"), Some(" rest"));
        assert_eq!(
            behind("{ '''\n}\n''' + \"\"\"}\"\"\" } rest"),
            Some(" rest")
        );
        assert_eq!(behind("{ r'\\' + r\"}\" } rest"), Some(" rest"));
        assert_eq!(behind("{ a / b } rest"), Some(" rest"));
    }

    #[test]
    fn an_interpolation_holds_code() {
        assert_eq!(behind("{ '${a ? '}' : {1}}' } rest"), Some(" rest"));
        assert_eq!(behind("{ '$a}' } rest"), Some(" rest"));
        assert_eq!(behind("{ 'open } rest"), None);
        assert_eq!(behind("{ 'open\n' } rest"), None);
    }

    #[test]
    fn nothing_is_too_deep() {
        assert_eq!(behind(&format!("{{ {}", "'${".repeat(100_000))), None);
    }
}
