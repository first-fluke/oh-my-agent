//! Makes tokens as the parser asks for them, so that the parser can step over the text of a body that nobody needs.

use super::skip;
use super::token::{T, is_name_part, is_name_start};

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: T,
    pub start: u32,
    pub end: u32,
    /// The bracket that belongs to this one; `ALONE` as long as none is known.
    mate: u32,
}

const ALONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Quotes {
    mark: u8,
    triple: bool,
    raw: bool,
}

pub struct Lexer<'a> {
    text: &'a str,
    at: usize,
    tokens: Vec<Token>,
    /// Opening brackets that wait for their mate.
    open: Vec<u32>,
    /// Strings that go on behind an interpolation.
    strings: Vec<Quotes>,
    ended: bool,
    /// Strings and comments without an end: whatever stands in there was not read.
    pub unclosed: Vec<(u32, u32)>,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str, from: usize) -> Self {
        let mut at = from;
        if from == 0 && text.starts_with("#!") {
            at = skip::line_end(text.as_bytes(), 0);
        }
        Lexer {
            text,
            at,
            tokens: Vec::new(),
            open: Vec::new(),
            strings: Vec::new(),
            ended: false,
            unclosed: Vec::new(),
        }
    }

    /// The token with this number; behind the last one the end of the file.
    pub fn token(&mut self, number: usize) -> Token {
        while number >= self.tokens.len() && !self.ended {
            self.read();
        }
        *self
            .tokens
            .get(number)
            .unwrap_or(&self.tokens[self.tokens.len() - 1])
    }

    /// The closing bracket that belongs to an opening one.
    pub fn mate(&mut self, number: usize) -> Option<usize> {
        let (T::LParen | T::LBracket | T::LBrace | T::Interpolation) = self.token(number).kind
        else {
            return None;
        };
        let depth = self.open.iter().rposition(|&o| o as usize == number);
        while let Some(depth) = depth
            && self.open.get(depth) == Some(&(number as u32))
            && !self.ended
        {
            self.read();
        }
        let mate = self.tokens[number].mate;
        (mate != ALONE).then_some(mate as usize)
    }

    /// Everything that was read so far.
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// The opening brace `number` stands for the whole body up to `end` from now on, and the reading goes on behind it.
    pub fn step_over(&mut self, number: usize, end: usize) {
        while self.open.last().is_some_and(|&o| o as usize >= number) {
            self.open.pop();
        }
        // What was read ahead is read again; brackets that it had closed are open again.
        for ahead in (number..self.tokens.len()).rev() {
            let token = self.tokens[ahead];
            let closes = matches!(token.kind, T::RParen | T::RBracket | T::RBrace);
            if closes && token.mate != ALONE && (token.mate as usize) < number {
                self.tokens[token.mate as usize].mate = ALONE;
                self.open.push(token.mate);
            }
        }
        self.strings.clear();
        let start = self.tokens[number].start;
        self.tokens.truncate(number);
        self.ended = false;
        self.at = end;
        self.push(T::Skipped, start as usize, end);
    }

    fn push(&mut self, kind: T, start: usize, end: usize) {
        self.tokens.push(Token {
            kind,
            start: start as u32,
            end: end as u32,
            mate: ALONE,
        });
    }

    fn byte(&self, at: usize) -> u8 {
        self.text.as_bytes().get(at).copied().unwrap_or(0)
    }

    fn read(&mut self) {
        self.pass_space();
        let start = self.at;
        let c = self.byte(start);
        if start >= self.text.len() {
            self.ended = true;
            self.push(T::End, self.text.len(), self.text.len());
        } else if is_name_start(c) {
            let end = self.word_end(start);
            let next = self.byte(end);
            if end == start + 1 && c == b'r' && (next == b'\'' || next == b'"') {
                self.string(start, end, true);
            } else {
                self.at = end;
                self.push(T::of_word(&self.text.as_bytes()[start..end]), start, end);
            }
        } else if c.is_ascii_digit() || c == b'.' && self.byte(start + 1).is_ascii_digit() {
            self.at = self.number_end(start);
            self.push(T::Number, start, self.at);
        } else if c == b'\'' || c == b'"' {
            self.string(start, start, false);
        } else {
            self.sign(start, c);
        }
    }

    fn pass_space(&mut self) {
        let bytes = self.text.as_bytes();
        loop {
            match self.byte(self.at) {
                b' ' | b'\n' | b'\r' | b'\t' => self.at += 1,
                b'/' => match skip::comment(bytes, self.at) {
                    Some(Some(end)) => self.at = end,
                    Some(None) => return,
                    None => {
                        self.unclosed.push((self.at as u32, bytes.len() as u32));
                        self.at = bytes.len();
                    }
                },
                0xef if self.text[self.at..].starts_with('\u{feff}') => self.at += 3,
                _ => return,
            }
        }
    }

    fn word_end(&self, start: usize) -> usize {
        let bytes = &self.text.as_bytes()[start..];
        start
            + bytes
                .iter()
                .position(|&c| !is_name_part(c))
                .unwrap_or(bytes.len())
    }

    fn number_end(&self, start: usize) -> usize {
        let digits = |mut at: usize| {
            while self.byte(at).is_ascii_digit() || self.byte(at) == b'_' {
                at += 1;
            }
            at
        };
        if self.byte(start) == b'0' && self.byte(start + 1) | 32 == b'x' {
            return self.word_end(start + 2);
        }
        let mut at = digits(start);
        if self.byte(at) == b'.' && self.byte(at + 1).is_ascii_digit() {
            at = digits(at + 1);
        }
        if self.byte(at) | 32 == b'e' {
            let sign = matches!(self.byte(at + 1), b'+' | b'-') as usize;
            if self.byte(at + 1 + sign).is_ascii_digit() {
                at = digits(at + 1 + sign);
            }
        }
        at
    }

    /// `start` is where the token begins, `mark` where the first quotation mark stands: `r'…'` begins earlier.
    fn string(&mut self, start: usize, mark: usize, raw: bool) {
        let triple = skip::is_triple(self.text.as_bytes(), mark);
        self.at = mark + if triple { 3 } else { 1 };
        self.literal(
            Quotes {
                mark: self.byte(mark),
                triple,
                raw,
            },
            start,
            false,
        );
    }

    /// Reads up to the next interpolation or to the end of the string. `inside`: an interpolation came before.
    fn literal(&mut self, quotes: Quotes, mut start: usize, mut inside: bool) {
        let piece = |inside| if inside { T::StrMiddle } else { T::StrBegin };
        let last = |inside| if inside { T::StrEnd } else { T::Str };
        while self.at < self.text.len() {
            match self.byte(self.at) {
                b'\\' if !quotes.raw => self.at += 2,
                b'\n' if !quotes.triple => break,
                b'$' if !quotes.raw => {
                    let next = self.byte(self.at + 1);
                    if next == b'{' {
                        self.push(piece(inside), start, self.at);
                        self.strings.push(quotes);
                        self.bracket(T::Interpolation, 2);
                        return;
                    }
                    if !is_name_start(next) || next == b'$' {
                        self.at += 1;
                        continue;
                    }
                    self.push(piece(inside), start, self.at);
                    inside = true;
                    let name = self.at + 1;
                    let bytes = self.text.as_bytes();
                    let mut end = name;
                    while end < bytes.len() && is_name_part(bytes[end]) && bytes[end] != b'$' {
                        end += 1;
                    }
                    let word = if &bytes[name..end] == b"this" {
                        T::This
                    } else {
                        T::Name
                    };
                    self.push(word, name, end);
                    self.at = end;
                    start = end;
                }
                c if c == quotes.mark
                    && (!quotes.triple || skip::is_triple(self.text.as_bytes(), self.at)) =>
                {
                    self.at += if quotes.triple { 3 } else { 1 };
                    self.push(last(inside), start, self.at);
                    return;
                }
                _ => self.at += 1,
            }
        }
        self.at = self.at.min(self.text.len());
        self.unclosed.push((start as u32, self.at as u32));
        self.push(last(inside), start, self.at);
    }

    fn bracket(&mut self, kind: T, length: usize) {
        self.open.push(self.tokens.len() as u32);
        self.push(kind, self.at, self.at + length);
        self.at += length;
    }

    /// A closing brace also ends the parentheses that somebody forgot to close in front of it; a parenthesis never reaches
    /// beyond a brace. So a mistake in one body leaves the declarations around it whole.
    fn closing_bracket(&mut self, kind: T) {
        let number = self.tokens.len();
        let start = self.at;
        self.at += 1;
        self.push(kind, start, self.at);
        let is_brace = |k: T| matches!(k, T::LBrace | T::Interpolation);
        let mut depth = self.open.len();
        let found = loop {
            if depth == 0 {
                break None;
            }
            depth -= 1;
            let opened = self.tokens[self.open[depth] as usize].kind;
            let fits = match kind {
                T::RParen => opened == T::LParen,
                T::RBracket => opened == T::LBracket,
                _ => is_brace(opened),
            };
            if fits {
                break Some(depth);
            }
            if is_brace(opened) {
                break None;
            }
        };
        let Some(depth) = found else { return };
        let opener = self.open[depth] as usize;
        self.open.truncate(depth);
        self.tokens[opener].mate = number as u32;
        self.tokens[number].mate = opener as u32;
        if self.tokens[opener].kind == T::Interpolation
            && let Some(quotes) = self.strings.pop()
        {
            self.literal(quotes, self.at, true);
        }
    }

    fn sign(&mut self, start: usize, c: u8) {
        let (d, e, f) = (
            self.byte(start + 1),
            self.byte(start + 2),
            self.byte(start + 3),
        );
        let kind = match c {
            b'(' => return self.bracket(T::LParen, 1),
            b'[' => return self.bracket(T::LBracket, 1),
            b'{' => return self.bracket(T::LBrace, 1),
            b')' => return self.closing_bracket(T::RParen),
            b']' => return self.closing_bracket(T::RBracket),
            b'}' => return self.closing_bracket(T::RBrace),
            b';' => T::Semicolon,
            b',' => T::Comma,
            b':' => T::Colon,
            b'@' => T::At,
            b'#' => T::Hash,
            b'.' => match (d, e, f) {
                (b'.', b'.', b'?') => T::DotsQuestion,
                (b'.', b'.', _) => T::Dots,
                (b'.', _, _) => T::DotDot,
                _ => T::Dot,
            },
            b'?' => match (d, e) {
                (b'.', b'.') => T::QuestionDotDot,
                (b'.', e) if !e.is_ascii_digit() => T::QuestionDot, // `a ?.5 : 1` is a condition
                (b'?', b'=') => T::QuestionQuestionEq,
                (b'?', _) => T::QuestionQuestion,
                _ => T::Question,
            },
            b'=' => match d {
                b'=' => T::EqEq,
                b'>' => T::Arrow,
                _ => T::Eq,
            },
            b'!' if d == b'=' => T::BangEq,
            b'!' => T::Bang,
            b'&' => match d {
                b'&' => T::AndAnd,
                b'=' => T::AndEq,
                _ => T::And,
            },
            b'|' => match d {
                b'|' => T::OrOr,
                b'=' => T::OrEq,
                _ => T::Or,
            },
            b'^' if d == b'=' => T::CaretEq,
            b'^' => T::Caret,
            b'+' => match d {
                b'+' => T::PlusPlus,
                b'=' => T::PlusEq,
                _ => T::Plus,
            },
            b'-' => match d {
                b'-' => T::MinusMinus,
                b'=' => T::MinusEq,
                _ => T::Minus,
            },
            b'*' if d == b'=' => T::StarEq,
            b'*' => T::Star,
            b'/' if d == b'=' => T::SlashEq,
            b'/' => T::Slash,
            b'%' if d == b'=' => T::PercentEq,
            b'%' => T::Percent,
            b'~' => match (d, e) {
                (b'/', b'=') => T::TildeSlashEq,
                (b'/', _) => T::TildeSlash,
                _ => T::Tilde,
            },
            b'<' => match (d, e) {
                (b'<', b'=') => T::LtLtEq,
                (b'<', _) => T::LtLt,
                (b'=', _) => T::LtEq,
                _ => T::Lt,
            },
            b'>' => T::Gt,
            _ => {
                let length = self.text[start..].chars().next().map_or(1, char::len_utf8);
                self.at = start + length;
                return self.push(T::Odd, start, self.at);
            }
        };
        self.at = start + kind.text().len();
        self.push(kind, start, self.at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Vec<(T, &str)> {
        let mut lexer = Lexer::new(text, 0);
        let mut out = Vec::new();
        for number in 0.. {
            let token = lexer.token(number);
            if token.kind == T::End {
                break;
            }
            out.push((token.kind, &text[token.start as usize..token.end as usize]));
        }
        out
    }

    fn kinds(text: &str) -> Vec<T> {
        all(text).into_iter().map(|(kind, _)| kind).collect()
    }

    #[test]
    fn the_longest_sign_wins_but_a_closing_angle_stands_alone() {
        assert_eq!(
            kinds("a ??= b ?? c"),
            [
                T::Name,
                T::QuestionQuestionEq,
                T::Name,
                T::QuestionQuestion,
                T::Name
            ]
        );
        assert_eq!(
            kinds("a?..b ?.c ... ...?"),
            [
                T::Name,
                T::QuestionDotDot,
                T::Name,
                T::QuestionDot,
                T::Name,
                T::Dots,
                T::DotsQuestion
            ]
        );
        assert_eq!(kinds(">>= <<="), [T::Gt, T::Gt, T::Eq, T::LtLtEq]);
        assert_eq!(
            kinds("~/= ~/ ~"),
            [T::TildeSlashEq, T::TildeSlash, T::Tilde]
        );
        assert_eq!(
            kinds("a ?.5 : 1"),
            [T::Name, T::Question, T::Number, T::Colon, T::Number]
        );
    }

    #[test]
    fn numbers() {
        let texts = |t| all(t).into_iter().map(|(_, s)| s).collect::<Vec<_>>();
        assert_eq!(
            texts("0xFF 1_000.5e-3 1.toString() 2..x .5"),
            [
                "0xFF",
                "1_000.5e-3",
                "1",
                ".",
                "toString",
                "(",
                ")",
                "2",
                "..",
                "x",
                ".5"
            ]
        );
    }

    #[test]
    fn words_of_a_string_are_no_names_but_interpolations_are() {
        assert_eq!(all("'plain name'"), [(T::Str, "'plain name'")]);
        assert_eq!(
            all("'a $name.b ${x['y']} c'"),
            [
                (T::StrBegin, "'a "),
                (T::Name, "name"),
                (T::StrMiddle, ".b "),
                (T::Interpolation, "${"),
                (T::Name, "x"),
                (T::LBracket, "["),
                (T::Str, "'y'"),
                (T::RBracket, "]"),
                (T::RBrace, "}"),
                (T::StrEnd, " c'"),
            ]
        );
        assert_eq!(
            all(r"r'$name\' '\$name'"),
            [(T::Str, r"r'$name\'"), (T::Str, r"'\$name'")]
        );
        assert_eq!(kinds("'''a\n'b' $c'''"), [T::StrBegin, T::Name, T::StrEnd]);
        assert_eq!(kinds("'$this'"), [T::StrBegin, T::This, T::StrEnd]);
        assert_eq!(all("'${{1: '}'}}' x").last(), Some(&(T::Name, "x")));
    }

    #[test]
    fn comments_nest_and_a_shebang_is_none_of_ours() {
        assert_eq!(
            all("#!/usr/bin/env dart\n/* a /* b */ c */ d // e"),
            [(T::Name, "d")]
        );
    }

    #[test]
    fn what_has_no_end_is_told() {
        let mut lexer = Lexer::new("f('abc, d);\ng", 0);
        while lexer.token(lexer.tokens().len()).kind != T::End {}
        assert_eq!(lexer.unclosed, [(2, 11)]);
        let mut lexer = Lexer::new("a /* b", 0);
        assert_eq!(lexer.token(1).kind, T::End);
        assert_eq!(lexer.unclosed, [(2, 6)]);
        let mut lexer = Lexer::new("'\\", 0); // the escaped character is missing
        assert_eq!(lexer.token(1).kind, T::End);
    }

    #[test]
    fn brackets_find_their_mates_around_a_mistake() {
        // class A { void f() { g(1; } void h() {} }
        let mut lexer = Lexer::new("class A { void f() { g(1; } void h() {} }", 0);
        assert_eq!(lexer.mate(2).map(|n| lexer.token(n).start), Some(40)); // the class
        assert_eq!(lexer.mate(7).map(|n| lexer.token(n).start), Some(26)); // the body of f
        assert_eq!(lexer.mate(9), None); // the parenthesis that nobody closed
        assert_eq!(Lexer::new("{ ) }", 0).mate(0), Some(2));
        assert_eq!(Lexer::new("{ (", 0).mate(0), None);
    }

    #[test]
    fn a_body_is_stepped_over_even_when_it_was_read_before() {
        let text = "class A { f() { x(); } g; } class B {}";
        let mut lexer = Lexer::new(text, 0);
        assert_eq!(lexer.mate(2), Some(14)); // reads everything up to the end of A
        assert_eq!(lexer.token(6).kind, T::LBrace);
        lexer.step_over(6, text.find(" g;").unwrap());
        assert_eq!(lexer.token(6).kind, T::Skipped);
        assert_eq!(lexer.token(7).kind, T::Name);
        assert_eq!(lexer.mate(2), Some(9));
        assert_eq!(lexer.token(10).kind, T::Class);
    }

    #[test]
    fn letters_beyond_ascii_are_odd_but_harmless() {
        assert_eq!(
            all("a ü b"),
            [(T::Name, "a"), (T::Odd, "ü"), (T::Name, "b")]
        );
        assert_eq!(all("'ü\\ü' b"), [(T::Str, "'ü\\ü'"), (T::Name, "b")]);
    }
}
