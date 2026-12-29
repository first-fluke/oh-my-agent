//! When a text says beyond doubt what the compiler imports for it.
//!
//! The graph may have an edge too many. Whoever goes the way of the compiler may not, see [`crate::trail`]: with one file more,
//! or with the same ones in another order, another declaration can count. And somebody can be in the middle of writing a file.
//! Then the compiler takes whatever follows a mistake for something else, and only a parser knows for what. So a file has to
//! begin with all of its imports, each of them complete, and behind them nothing may even look like one, not in a comment
//! either. Nearly all files are like that. Of any other one somebody has to look at the syntax tree.

use memchr::{memchr_iter, memmem};
use oma_code_core::{Language, Word};

use super::{Comment, first_comments, is_script};
use crate::statements::{Reader, Token, in_name, line_end};

/// So many of these paths, the first ones, are all that a module asks for, and it asks for each in the usual way. Nothing when
/// that is in doubt, or whether it is a module at all.
pub(super) fn imports(path: &str, text: &str, leads: &[String]) -> Option<usize> {
    // In JavaScript the compiler takes types from comments.
    if is_script(path) || path.ends_with(".tsx") && tells_about_tags(text) {
        return None;
    }
    let at = match text.starts_with("#!") {
        true => line_end(text),
        false => 0,
    };
    let mut head = Head {
        read: Reader { text, at },
        paths: Vec::new(),
    };
    let end = head.end()?;
    let before = &text[..head.read.at];
    // The compiler finds `import("./cart")` in many a comment, too.
    let is_call = |at| before[at + "import".len()..].trim_start().starts_with('(');
    // Without the other half of a line end it ends a comment for the compiler, but not for our reader.
    let is_half = |at| !before[at + 1..].starts_with('\n');
    let count = head.paths.len();
    let is_sure = leads.get(..count)? == head.paths
        && !memmem::find_iter(before.as_bytes(), "import").any(is_call)
        && !memchr_iter(b'\r', before.as_bytes()).any(is_half)
        && !can_ask(&text[end..]);
    is_sure.then_some(count)
}

/// Does a file say itself how the compiler treats its tags, as with `/** @jsxImportSource kit */`?
fn tells_about_tags(text: &str) -> bool {
    first_comments(text).any(|comment| match comment {
        Comment::Block(block) => block.to_ascii_lowercase().contains("@jsx"),
        Comment::Line(_) => false,
    })
}

/// The imports with which a file begins, and the exports between them that are no declarations.
struct Head<'t> {
    read: Reader<'t>,
    paths: Vec<&'t str>,
}

impl<'t> Head<'t> {
    /// Goes over all of them. Nothing when one is not complete, or when nothing makes the file a module up to there.
    fn end(&mut self) -> Option<usize> {
        let mut is_module = false;
        loop {
            let at = self.read.at;
            let is_complete = match self.read.token() {
                Token::Sign(';') => continue,
                // `"use client"`
                Token::Text(_) if !self.is_template() => continue,
                Token::Word("import") => self.import(),
                Token::Word("export") if !is_declaration(self.read.clone()) => self.export(),
                next => {
                    is_module |= next == Token::Word("export");
                    return is_module.then_some(at);
                }
            };
            if !is_complete {
                return None;
            }
            is_module = true;
        }
    }

    /// Goes over an import, from behind its first word. `false`: it is not complete, or it is an unusual one.
    fn import(&mut self) -> bool {
        let mut next = self.first();
        if matches!(next, Token::Text(_)) {
            return self.is_path(next);
        }
        if let Token::Word(name) = next {
            let is_name = can_be_name(name);
            if self.read.peek() == Token::Word("from") {
                return is_name && self.from();
            }
            if !is_name || self.read.token() != Token::Sign(',') {
                return false;
            }
            next = self.read.token();
        }
        let has_names = match next {
            Token::Sign('{') => self.read.has_names(),
            Token::Sign('*') => self.read.token() == Token::Word("as") && self.name(),
            _ => false,
        };
        has_names && self.from()
    }

    /// The same for an export.
    fn export(&mut self) -> bool {
        match self.first() {
            Token::Sign('*') => {
                if self.read.peek() != Token::Word("as") {
                    return self.from();
                }
                self.read.token();
                self.name() && self.from()
            }
            Token::Sign('{') if self.read.has_names() => match self.read.peek() {
                Token::Word("from") => self.from(),
                // Without `from` the compiler goes there as well.
                _ => !begins_path(&self.read),
            },
            _ => false,
        }
    }

    /// The next token, behind a `type` that says something about the whole statement.
    fn first(&mut self) -> Token<'t> {
        let first = self.read.token();
        match first == Token::Word("type") && self.read.is_modifier() {
            true => self.read.token(),
            false => first,
        }
    }

    fn name(&mut self) -> bool {
        matches!(self.read.token(), Token::Word(name) if can_be_name(name))
    }

    /// `from "./cart"`
    fn from(&mut self) -> bool {
        let is_from = self.read.token() == Token::Word("from");
        let path = self.read.token();
        is_from && self.is_path(path)
    }

    /// Is the last token a path that is what it looks like, and does the statement end there?
    fn is_path(&mut self, path: Token<'t>) -> bool {
        let Token::Text(path) = path else {
            return false;
        };
        self.paths.push(path);
        // `"\x2e/cart"`
        let is_plain = !path.is_empty() && !path.contains('\\') && !self.is_template();
        // `with { "resolution-mode": "import" }` asks for it in another way.
        is_plain && !matches!(self.read.peek(), Token::Word("with" | "assert"))
    }

    /// Does the last token stand between backticks?
    fn is_template(&self) -> bool {
        self.read.text[..self.read.at].ends_with('`')
    }
}

/// Does a path in quotation marks come next? Nobody has to have closed it. But it cannot go over the end of a line, so a mark
/// in front of that only closes something: `| "@import"`.
fn begins_path(read: &Reader) -> bool {
    let mut read = read.clone();
    read.skip();
    let mut signs = read.text[read.at..].chars();
    match signs.next() {
        Some('\'' | '"') => !matches!(signs.next(), Some('\n' | '\r')),
        sign => sign == Some('`'),
    }
}

/// Does a declaration come next, behind `export`? When it has another word there, the compiler does not know what the `export`
/// belongs to.
fn is_declaration(mut read: Reader) -> bool {
    loop {
        let word = read.token();
        let rest = read.text[read.at..].trim_start_matches([' ', '\t']);
        let name = rest.split(|sign| !in_name(sign)).next();
        let name = name.unwrap_or_default();
        match word {
            Token::Word("class" | "const" | "default" | "enum" | "function" | "let" | "var") => {
                return true;
            }
            // Not `=>`.
            Token::Sign('=') => return !rest.starts_with(['=', '>']),
            Token::Word("interface" | "module" | "namespace" | "type") => {
                return can_be_name(name);
            }
            // The compiler wants these in the same line as the next word.
            Token::Word("abstract" | "async" | "declare") if !name.is_empty() => {}
            _ => return false,
        }
    }
}

/// Can somebody give this name to something? Nobody asks here which other letters the compiler knows.
fn can_be_name(name: &str) -> bool {
    const TAKEN: [&str; 36] = [
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "debugger",
        "default",
        "delete",
        "do",
        "else",
        "enum",
        "export",
        "extends",
        "false",
        "finally",
        "for",
        "function",
        "if",
        "import",
        "in",
        "instanceof",
        "new",
        "null",
        "return",
        "super",
        "switch",
        "this",
        "throw",
        "true",
        "try",
        "typeof",
        "var",
        "void",
        "while",
        "with",
    ];
    let begins = name.starts_with(|sign: char| !sign.is_ascii_digit());
    begins && name.is_ascii() && !TAKEN.contains(&name)
}

/// Does anything in this text look as if it asked for a file, or added something to one?
fn can_ask(text: &str) -> bool {
    ["import", "export", "module"].into_iter().any(|name| {
        let word = Word::new(name, Language::TypeScript);
        let behind = |at| Reader {
            text,
            at: at + name.len(),
        };
        word.places(text).any(|at| asks(name, behind(at)))
    })
}

/// Does this word ask for a file, or would it when somebody had finished what stands behind it?
fn asks(word: &str, mut read: Reader) -> bool {
    if matches!(read.peek(), Token::Word("defer" | "source" | "type")) {
        read.token();
    }
    // `import "./cart"`, `declare module "./cart"`
    if word != "export" && begins_path(&read) {
        return true;
    }
    match (word, read.token()) {
        // `export as namespace Shop`
        ("export", Token::Sign('*') | Token::Word("as")) => true,
        ("export", Token::Sign('{')) => {
            !read.has_names() || read.peek() == Token::Word("from") || begins_path(&read)
        }
        ("import", Token::Sign('.')) => {
            // Not `import.meta`.
            matches!(read.token(), Token::Word("defer" | "source"))
        }
        ("import", Token::Sign(sign)) => ['(', '<', '{', '*', ','].contains(&sign),
        ("import", Token::Word(_)) => match read.peek() {
            // Not `import Row = Shop.Row`.
            Token::Sign('=') => {
                read.token();
                read.token() == Token::Word("require")
            }
            Token::Sign(',') | Token::Word("from" | "require") => true,
            _ => begins_path(&read),
        },
        _ => false,
    }
}
