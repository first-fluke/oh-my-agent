//! A Python file as tokens. This is enough to say what a name does at a place; what it means is for `ty`.

use std::ops::Range;
use std::sync::Arc;

use oma_code_core::SourceText;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A name or a keyword.
    Name,
    /// A text between quotes, with its prefix. The code in the braces of `f"{total}"` has tokens of its own,
    /// the text around them has none.
    Text,
    /// A number, a bracket or another sign.
    Sign,
    /// The end of a statement: `;`, or the end of a line that no bracket goes over.
    End,
}

#[derive(Debug, Clone, Copy)]
struct Token {
    kind: Kind,
    from: u32,
    to: u32,
    /// The bracket that is open here, as the number of its token.
    within: Option<u32>,
}

/// What a name does at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Behind a dot: `cart.total`.
    Attribute,
    /// The name of an argument: `f(total=1)`, also in `case Cart(total=1)`.
    Argument,
    /// Anywhere in an import statement.
    Import,
    /// Behind `def` or `class`.
    Declared,
    /// The name of a parameter of a `def`.
    Parameter,
    /// A name that stands for itself.
    Name,
    /// In a text between quotes.
    Text,
    /// In a comment, or between the braces of a template text.
    Comment,
}

/// `from module import a, b as c`, or `import a.b, c as d`. The numbers are those of tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    /// From `from` or `import` to the last name.
    pub all: Range<usize>,
    /// Dots in front of the module: `..` in `from ..a import b`.
    pub dots: usize,
    /// The parts of the module behind `from`. With neither dots nor parts this is `import a`.
    pub module: Vec<usize>,
    /// Each name with its parts, and what it is called here.
    pub names: Vec<(Vec<usize>, Option<usize>)>,
    /// `from module import *`.
    pub star: bool,
}

impl Import {
    pub fn is_from(&self) -> bool {
        self.dots > 0 || !self.module.is_empty()
    }
}

#[derive(Debug)]
pub struct Tokens {
    source: Arc<SourceText>,
    all: Vec<Token>,
    imports: Vec<Import>,
}

/// What encloses the place that is read.
enum Frame {
    /// The text of `f"…"`.
    Template { quote: u8, long: bool, raw: bool },
    /// Code in the braces of such a text, and behind a colon its format, which is text again.
    Field { bracket: u32, format: bool },
}

impl Tokens {
    pub fn new(source: Arc<SourceText>) -> Self {
        let text = source.as_str();
        let mut reader = Reader {
            text,
            bytes: text.as_bytes(),
            at: 0,
            all: Vec::new(),
            brackets: Vec::new(),
            frames: Vec::new(),
        };
        reader.read();
        let mut tokens = Self {
            all: reader.all,
            imports: Vec::new(),
            source,
        };
        let imports = (0..tokens.len()).filter(|at| tokens.is(*at, "import"));
        tokens.imports = imports.map(|at| tokens.import(at)).collect();
        tokens
    }

    /// Of a text that is no file of the question.
    pub fn of(text: &str) -> Self {
        Self::new(Arc::new(SourceText::new(text)))
    }

    /// The text that the tokens were read from.
    pub fn source(&self) -> &SourceText {
        &self.source
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn kind(&self, token: usize) -> Option<Kind> {
        self.all.get(token).map(|token| token.kind)
    }

    pub fn range(&self, token: usize) -> Range<usize> {
        let token = &self.all[token];
        token.from as usize..token.to as usize
    }

    /// A token as it is written. Empty when there is none, also for the end of a statement.
    pub fn text(&self, token: usize) -> &str {
        match self.all.get(token) {
            Some(token) if token.kind != Kind::End => {
                &self.source.as_str()[token.from as usize..token.to as usize]
            }
            _ => "",
        }
    }

    pub fn is(&self, token: usize, text: &str) -> bool {
        self.text(token) == text
    }

    /// The token in front of this one, as it is written.
    pub fn before(&self, token: usize) -> &str {
        token.checked_sub(1).map_or("", |before| self.text(before))
    }

    fn is_name(&self, token: usize) -> bool {
        self.kind(token) == Some(Kind::Name)
    }

    /// The token at an offset.
    pub fn at(&self, offset: usize) -> Option<usize> {
        let behind = self
            .all
            .partition_point(|token| token.from as usize <= offset);
        let token = behind.checked_sub(1)?;
        self.range(token).contains(&offset).then_some(token)
    }

    /// The bracket around a token.
    pub fn bracket(&self, token: usize) -> Option<usize> {
        self.all[token].within.map(|bracket| bracket as usize)
    }

    /// The content of a text without its prefix and quotes, as it is written.
    pub fn content(&self, token: usize) -> Range<usize> {
        let range = self.range(token);
        let text = &self.source.as_str()[range.clone()];
        let begin = text.find(['"', '\'']).unwrap_or_default();
        let quote = &text[begin..];
        let long = quote.len() >= 6 && (quote.starts_with("\"\"\"") || quote.starts_with("'''"));
        let quotes = if long { 3 } else { 1 };
        // The one at the end can be missing.
        let from = (range.start + begin + quotes).min(range.end);
        from..range.end.saturating_sub(quotes).max(from)
    }

    pub fn imports(&self) -> &[Import] {
        &self.imports
    }

    /// The import statement that a token belongs to.
    pub fn import_at(&self, token: usize) -> Option<&Import> {
        let behind = self
            .imports
            .partition_point(|import| import.all.start <= token);
        let import = &self.imports[behind.checked_sub(1)?];
        import.all.contains(&token).then_some(import)
    }

    /// The module behind `from`, as it is written: `..a.b`.
    pub fn module(&self, import: &Import) -> String {
        let parts = import.module.iter().map(|part| self.text(*part));
        ".".repeat(import.dots) + &parts.collect::<Vec<_>>().join(".")
    }

    /// The modules that an import names behind its dots, each with the names that it takes from there.
    pub fn modules(&self, import: &Import) -> Vec<(Vec<&str>, Vec<&str>)> {
        let texts = |parts: &[usize]| parts.iter().map(|part| self.text(*part)).collect();
        if import.is_from() {
            let names = import.names.iter().map(|(parts, _)| self.text(parts[0]));
            vec![(texts(&import.module), names.collect())]
        } else {
            let modules = import.names.iter();
            modules.map(|(parts, _)| (texts(parts), vec![])).collect()
        }
    }

    pub fn role(&self, offset: usize) -> Role {
        let Some(token) = self.at(offset) else {
            return Role::Comment;
        };
        match self.all[token].kind {
            Kind::Name => self.role_of(token),
            Kind::Text => Role::Text,
            Kind::Sign | Kind::End => Role::Comment,
        }
    }

    pub fn role_of(&self, token: usize) -> Role {
        if self.import_at(token).is_some() {
            return Role::Import;
        }
        match self.before(token) {
            "." => return Role::Attribute,
            "def" | "class" => return Role::Declared,
            _ => {}
        }
        match self.bracket(token) {
            Some(bracket) if self.is(bracket, "(") => {
                let first = matches!(self.before(token), "(" | "," | "*" | "**");
                if self.function(bracket).is_some() {
                    if first { Role::Parameter } else { Role::Name }
                } else if first && self.is(token + 1, "=") && self.is_call(bracket) {
                    Role::Argument
                } else {
                    Role::Name
                }
            }
            _ => Role::Name,
        }
    }

    /// The name behind `def` whose parameters stand in this bracket.
    pub fn function(&self, bracket: usize) -> Option<usize> {
        let mut name = bracket.checked_sub(1)?;
        if self.is(name, "]") {
            // `def first[T](items)`
            name = self.bracket(name)?.checked_sub(1)?;
        }
        (self.is_name(name) && self.before(name) == "def").then_some(name)
    }

    /// Does this bracket hold arguments, or the bases of a class?
    fn is_call(&self, bracket: usize) -> bool {
        let Some(called) = bracket.checked_sub(1) else {
            return false;
        };
        match self.all[called].kind {
            Kind::Name => true,
            Kind::Sign => matches!(self.text(called), ")" | "]" | "}"),
            Kind::Text | Kind::End => false,
        }
    }

    fn import(&self, keyword: usize) -> Import {
        // Back to `from`, if there is one: only names and dots stand between.
        let mut start = keyword;
        while start > 0
            && !matches!(self.before(start), "from" | "")
            && (self.is_name(start - 1) || self.before(start) == ".")
        {
            start -= 1;
        }
        let (mut dots, mut module, mut all) = (0, Vec::new(), keyword..keyword + 1);
        if start > 0 && self.before(start) == "from" {
            all.start = start - 1;
            dots = (start..keyword).take_while(|at| self.is(*at, ".")).count();
            module = (start + dots..keyword)
                .filter(|at| self.is_name(*at))
                .collect();
        }
        let mut at = keyword + 1;
        let bracket = self.is(at, "(");
        at += usize::from(bracket);
        let star = self.is(at, "*");
        let mut names = Vec::new();
        while self.is_name(at) && !self.is(at, "import") {
            let mut parts = vec![at];
            while self.is(at + 1, ".") && self.is_name(at + 2) {
                at += 2;
                parts.push(at);
            }
            let alias = (self.is(at + 1, "as") && self.is_name(at + 2)).then_some(at + 2);
            at = alias.unwrap_or(at);
            all.end = at + 1;
            names.push((parts, alias));
            at += 1;
            if !self.is(at, ",") {
                break;
            }
            at += 1;
        }
        Import {
            all,
            dots,
            module,
            names,
            star,
        }
    }
}

struct Reader<'t> {
    text: &'t str,
    bytes: &'t [u8],
    at: usize,
    all: Vec<Token>,
    brackets: Vec<u32>,
    frames: Vec<Frame>,
}

/// `$` and the like belong to no name in Python.
pub fn in_name(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

impl Reader<'_> {
    fn read(&mut self) {
        while self.at < self.bytes.len() {
            match self.frames.last() {
                Some(Frame::Template { quote, long, raw }) => {
                    let (quote, long, raw) = (*quote, *long, *raw);
                    self.template(quote, long, raw);
                }
                Some(Frame::Field { format: true, .. }) => self.format(),
                Some(Frame::Field { format: false, .. }) | None => self.code(),
            }
        }
    }

    fn peek(&self, ahead: usize) -> u8 {
        self.bytes.get(self.at + ahead).copied().unwrap_or_default()
    }

    fn push(&mut self, kind: Kind, length: usize) {
        let small = |offset: usize| u32::try_from(offset).expect("a text has less than 4 GiB");
        self.all.push(Token {
            kind,
            from: small(self.at),
            to: small(self.at + length),
            within: self.brackets.last().copied(),
        });
        self.at += length;
    }

    /// One token of code, or what stands between two of them.
    fn code(&mut self) {
        let byte = self.peek(0);
        match byte {
            b'\n' | b'\r' | b';' => {
                let ends = self.brackets.is_empty() && !self.all.is_empty();
                if ends && self.all.last().is_some_and(|last| last.kind != Kind::End) {
                    self.push(Kind::End, 1);
                } else {
                    self.at += 1;
                }
            }
            b'\\' => {
                // It joins two lines.
                self.at += 1;
                self.at += usize::from(self.peek(0) == b'\r');
                self.at += usize::from(self.peek(0) == b'\n');
            }
            b'#' => {
                let rest = &self.bytes[self.at..];
                let end = rest.iter().position(|byte| matches!(byte, b'\n' | b'\r'));
                self.at += end.unwrap_or(rest.len());
            }
            b'"' | b'\'' => self.quoted(0),
            b'(' | b'[' | b'{' => {
                self.push(Kind::Sign, 1);
                self.brackets.push(self.all.len() as u32 - 1);
            }
            b')' | b']' | b'}' => self.close(byte),
            b':' | b'!' if self.is_field_itself() && !(byte == b'!' && self.peek(1) == b'=') => {
                if byte == b':' {
                    if let Some(Frame::Field { format, .. }) = self.frames.last_mut() {
                        *format = true;
                    }
                    self.at += 1;
                } else {
                    // `!r` is no name.
                    self.at += 1;
                    self.at += self.name_length();
                }
            }
            b'0'..=b'9' => self.number(),
            _ if byte.is_ascii_whitespace() || byte == 0x0C => self.at += 1,
            _ => {
                let length = self.name_length();
                if length > 0 {
                    let prefix = &self.bytes[self.at..self.at + length];
                    let is_prefix = length <= 2
                        && prefix.iter().all(|byte| b"rRbBuUfFtT".contains(byte))
                        && matches!(self.peek(length), b'"' | b'\'');
                    if is_prefix {
                        self.quoted(length);
                    } else {
                        self.push(Kind::Name, length);
                    }
                } else if byte.is_ascii() {
                    let pair = b"=!<>:+-*/%&|^@".contains(&byte) && self.peek(1) == b'=';
                    let power = byte == b'*' && self.peek(1) == b'*';
                    let arrow = byte == b'-' && self.peek(1) == b'>';
                    self.push(Kind::Sign, 1 + usize::from(pair || power || arrow));
                } else {
                    // A sign that Python does not know.
                    let character = self.text[self.at..].chars().next();
                    self.at += character.map_or(1, char::len_utf8);
                }
            }
        }
    }

    /// Is this place directly in the braces of a template, and in no other bracket?
    fn is_field_itself(&self) -> bool {
        match self.frames.last() {
            Some(Frame::Field { bracket, .. }) => self.brackets.last() == Some(bracket),
            _ => false,
        }
    }

    fn name_length(&self) -> usize {
        let rest = &self.text[self.at..];
        rest.find(|character| !in_name(character))
            .unwrap_or(rest.len())
    }

    fn number(&mut self) {
        let mut length = self.name_length();
        // `1.5`, but not `1.real` and `1..real`.
        while self.peek(length) == b'.' && self.peek(length + 1).is_ascii_digit() {
            let rest = &self.text[self.at + length + 1..];
            length += 1 + rest.find(|c| !in_name(c)).unwrap_or(rest.len());
        }
        self.push(Kind::Sign, length);
    }

    fn close(&mut self, byte: u8) {
        let opening = match byte {
            b')' => b'(',
            b']' => b'[',
            _ => b'{',
        };
        let opened = |bracket: &u32| self.bytes[self.all[*bracket as usize].from as usize];
        let matching = self.brackets.iter().rposition(|b| opened(b) == opening);
        // One that is not closed inside of a template must not end the code around it.
        let field = match self.frames.last() {
            Some(Frame::Field { bracket, .. }) => Some(*bracket),
            _ => None,
        };
        let lowest = field.and_then(|field| self.brackets.iter().position(|b| *b == field));
        match matching.filter(|matching| lowest.is_none_or(|lowest| *matching >= lowest)) {
            Some(matching) => {
                let bracket = self.brackets[matching];
                self.brackets.truncate(matching + 1);
                // The closing one knows its counterpart.
                self.push(Kind::Sign, 1);
                self.brackets.truncate(matching);
                if field == Some(bracket) {
                    self.frames.pop();
                }
            }
            None => self.push(Kind::Sign, 1),
        }
    }

    /// A text that begins behind its prefix.
    fn quoted(&mut self, prefix: usize) {
        let quote = self.peek(prefix);
        let long = self.peek(prefix + 1) == quote && self.peek(prefix + 2) == quote;
        let letters = &self.bytes[self.at..self.at + prefix];
        if letters.iter().any(|byte| b"fFtT".contains(byte)) {
            let raw = letters.iter().any(|byte| b"rR".contains(byte));
            self.frames.push(Frame::Template { quote, long, raw });
            self.at += prefix + if long { 3 } else { 1 };
            return;
        }
        let mut length = prefix + if long { 3 } else { 1 };
        loop {
            match self.bytes.get(self.at + length) {
                Some(b'\\') => {
                    // Also in a raw text a quote behind it does not end the text.
                    let two = self.peek(length + 1) == b'\r' && self.peek(length + 2) == b'\n';
                    length += if two { 3 } else { 2 };
                }
                Some(b'\n' | b'\r') if !long => break,
                Some(byte) if *byte == quote && !long => {
                    length += 1;
                    break;
                }
                Some(byte)
                    if *byte == quote
                        && self.peek(length + 1) == quote
                        && self.peek(length + 2) == quote =>
                {
                    length += 3;
                    break;
                }
                Some(_) => length += 1,
                None => break,
            }
        }
        let mut length = length.min(self.bytes.len() - self.at);
        // The byte behind a backslash can be the first of a longer character.
        while !self.text.is_char_boundary(self.at + length) {
            length += 1;
        }
        self.push(Kind::Text, length);
    }

    fn is_end_of_template(&self, quote: u8, long: bool) -> bool {
        self.peek(0) == quote && (!long || self.peek(1) == quote && self.peek(2) == quote)
    }

    /// One step in the text of a template.
    fn template(&mut self, quote: u8, long: bool, raw: bool) {
        match (self.peek(0), self.peek(1)) {
            _ if self.is_end_of_template(quote, long) => {
                self.at += if long { 3 } else { 1 };
                self.frames.pop();
            }
            (b'\n' | b'\r', _) if !long => drop(self.frames.pop()),
            (b'{', b'{') | (b'}', b'}') => self.at += 2,
            (b'{', _) => self.field(),
            (b'\\', b'N') if !raw && self.peek(2) == b'{' => {
                // `\N{BULLET}` is one character.
                let rest = &self.bytes[self.at..];
                let end = rest
                    .iter()
                    .position(|byte| matches!(byte, b'}' | b'\n' | b'"' | b'\''));
                self.at += end.unwrap_or(rest.len());
                self.at += usize::from(self.peek(0) == b'}');
            }
            (b'\\', b'{' | b'}') => self.at += 1,
            (b'\\', b'\r') if self.peek(2) == b'\n' => self.at += 3,
            (b'\\', next) if next.is_ascii() => self.at += 2,
            _ => self.at += 1,
        }
    }

    /// Code begins inside of a template.
    fn field(&mut self) {
        self.push(Kind::Sign, 1);
        let bracket = self.all.len() as u32 - 1;
        self.brackets.push(bracket);
        self.frames.push(Frame::Field {
            bracket,
            format: false,
        });
    }

    /// One step in the format behind the colon of a field: `>{width}` in `f"{total:>{width}}"`.
    fn format(&mut self) {
        let around = self.frames.iter().rev().find_map(|frame| match frame {
            Frame::Template { quote, long, .. } => Some((*quote, *long)),
            Frame::Field { .. } => None,
        });
        let (quote, long) = around.expect("a field stands in a template");
        match self.peek(0) {
            b'}' => self.close(b'}'),
            b'{' => self.field(),
            _ if self.is_end_of_template(quote, long) => self.abandon(),
            b'\n' | b'\r' if !long => self.abandon(),
            _ => self.at += 1,
        }
    }

    /// The template ends although a brace in it is open.
    fn abandon(&mut self) {
        while let Some(Frame::Field { bracket, .. }) = self.frames.last() {
            let bracket = *bracket;
            let opened = self.brackets.iter().position(|b| *b == bracket);
            self.brackets
                .truncate(opened.unwrap_or(self.brackets.len()));
            self.frames.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All tokens of a text as they are written, with a bar for the end of a statement.
    fn tokens(text: &str) -> Vec<String> {
        let tokens = Tokens::of(text);
        let shown = |token| match tokens.kind(token) {
            Some(Kind::End) => "|".to_owned(),
            _ => tokens.text(token).to_owned(),
        };
        (0..tokens.len()).map(shown).collect()
    }

    /// The role of `total` at each place where it stands.
    fn roles(text: &str) -> Vec<Role> {
        let tokens = Tokens::of(text);
        text.match_indices("total")
            .map(|(offset, _)| tokens.role(offset))
            .collect()
    }

    #[test]
    fn statements_and_their_ends() {
        assert_eq!(tokens("a = 1\n\n\nb"), ["a", "=", "1", "|", "b"]);
        assert_eq!(tokens("a; b;\r\nc # d\n"), ["a", "|", "b", "|", "c", "|"]);
        assert_eq!(tokens("f(\n  a,\n)\n"), ["f", "(", "a", ",", ")", "|"]);
        assert_eq!(tokens("a \\\n + b"), ["a", "+", "b"]);
        assert_eq!(tokens("a \\\r\n + b"), ["a", "+", "b"]);
        assert_eq!(tokens(""), [""; 0]);
    }

    #[test]
    fn signs_and_numbers() {
        assert_eq!(
            tokens("a==b:=c->d**e<=1.5e3"),
            [
                "a", "==", "b", ":=", "c", "->", "d", "**", "e", "<=", "1.5e3"
            ]
        );
        assert_eq!(tokens("1.real 0x1F 1_0"), ["1", ".", "real", "0x1F", "1_0"]);
        assert_eq!(tokens("größe = 名前"), ["größe", "=", "名前"]);
        assert_eq!(tokens("a € b"), ["a", "b"]);
    }

    #[test]
    fn texts() {
        assert_eq!(
            tokens(r#"f(r'\'', b"a", '''b'"c''') + x"#),
            [
                "f",
                "(",
                r"r'\''",
                ",",
                "b\"a\"",
                ",",
                "'''b'\"c'''",
                ")",
                "+",
                "x"
            ]
        );
        // Not closed: it ends with its line.
        assert_eq!(tokens("a = 'b\nc"), ["a", "=", "'b", "|", "c"]);
        assert_eq!(tokens("'''a\n"), ["'''a\n"]);
        assert_eq!(tokens("'\\"), ["'\\"]);
        assert_eq!(tokens("'\\\n' \"\\é\""), ["'\\\n'", "\"\\é\""]);
        assert_eq!(tokens("'\\\r\n' + a"), ["'\\\r\n'", "+", "a"]);
        let content = |text: &'static str| &text[Tokens::of(text).content(0)];
        assert_eq!(content("rb'ab'"), "ab");
        assert_eq!(content("'''ab'''"), "ab");
        assert_eq!(content("''"), "");
        assert_eq!(content("'"), "");
    }

    #[test]
    fn code_in_templates() {
        assert_eq!(tokens(r#"f"a {b} c""#), ["{", "b", "}"]);
        assert_eq!(
            tokens(r#"f"{{a}} {b!r:>{c}} {d:%Y}" + e"#).join(" "),
            "{ b { c } } { d } + e"
        );
        // Since 3.12 the same quotes may stand inside.
        assert_eq!(
            tokens(r#"f"{a["b"]}" + c"#),
            ["{", "a", "[", "\"b\"", "]", "}", "+", "c"]
        );
        assert_eq!(
            tokens(r#"f"{f"{a}"}{b != c}""#).join(" "),
            "{ { a } } { b != c }"
        );
        assert_eq!(
            tokens(r#"f"{(lambda x: x)(a)}""#).join(" "),
            "{ ( lambda x : x ) ( a ) }"
        );
        assert_eq!(
            tokens(r#"f"\N{BULLET} {a}" t'{b}' rf"\{c}""#).join(" "),
            "{ a } { b } { c }"
        );
        assert_eq!(tokens("f'''\n{\na\n}\n''' + b").join(" "), "{ a } + b");
        assert_eq!(tokens("f'{a=}' F'''{b}'''").join(" "), "{ a = } { b }");
    }

    #[test]
    fn a_template_that_is_not_closed() {
        for text in ["f'{a:x'\nb", "f'{a:x\nb", "f'a\nb"] {
            let tokens = Tokens::of(text);
            assert_eq!(tokens.text(tokens.len() - 1), "b", "{text}");
            assert_eq!(tokens.bracket(tokens.len() - 1), None, "{text}");
        }
        assert_eq!(tokens("f'{(a}' + b").join(" "), "{ ( a } + b");
    }

    #[test]
    fn brackets_that_do_not_match() {
        for text in ["([a) b", "a) b", "(a]) b"] {
            let tokens = Tokens::of(text);
            assert_eq!(tokens.bracket(tokens.len() - 1), None, "{text}");
        }
    }

    #[test]
    fn what_a_name_does() {
        use Role::{Argument, Attribute, Comment, Declared, Import, Name, Parameter, Text};
        assert_eq!(
            roles("total = cart.total + cart . total # total"),
            [Name, Attribute, Attribute, Comment]
        );
        assert_eq!(
            roles("def total(total, *total, x: total = total, **total): ..."),
            [Declared, Parameter, Parameter, Name, Name, Parameter]
        );
        assert_eq!(roles("def f[T](a, total=1): ..."), [Parameter]);
        assert_eq!(
            roles("f(total=1, x=total, y=(total)); a[0](total = 2); f(total == 1)"),
            [Argument, Name, Name, Argument, Name]
        );
        assert_eq!(roles("(total=1)\nx = [total]"), [Name, Name]);
        assert_eq!(
            roles("class total(total, total=1): total: int"),
            [Declared, Name, Argument, Name]
        );
        assert_eq!(roles("case Cart(total=1): ..."), [Argument]);
        assert_eq!(
            roles("'total' f'total {total} {cart.total!r:total}' f'{f(total=1)}'"),
            [Text, Comment, Name, Attribute, Comment, Argument]
        );
        assert_eq!(
            roles("from total.total import (total as x,\n total, # total\n)\ntotal"),
            [Import, Import, Import, Import, Comment, Name]
        );
        assert_eq!(
            roles("import total.a, b as total; total"),
            [Import, Import, Name]
        );
    }

    #[test]
    fn imports() {
        let text = "from ..a.b import (c as d, e)\nimport f.g as h, i.j\nfrom . import k\n\
                    if x: from l import *\nlazy import m\nyield from n\nraise o from p\n\
                    from q import \\\n  r\nfrom s import (t,)\nfrom . u import v";
        let tokens = Tokens::of(text);
        let names = |list: &[usize]| {
            let names: Vec<_> = list.iter().map(|name| tokens.text(*name)).collect();
            names.join(".")
        };
        let shown = |import: &Import| {
            let names = import.names.iter().map(|(parts, alias)| match alias {
                Some(alias) => format!("{}={}", names(parts), tokens.text(*alias)),
                None => names(parts),
            });
            let list: Vec<_> = names.collect();
            let star = if import.star { "*" } else { "" };
            format!("{}:{}{star}", tokens.module(import), list.join(","))
        };
        let shown: Vec<_> = tokens.imports().iter().map(shown).collect();
        assert_eq!(
            shown,
            [
                "..a.b:c=d,e",
                ":f.g=h,i.j",
                ".:k",
                "l:*",
                ":m",
                "q:r",
                "s:t",
                ".u:v"
            ]
        );
        assert!(tokens.imports()[2].is_from() && !tokens.imports()[1].is_from());
        // Broken ones end before what does not belong to them.
        let tokens = Tokens::of("from a import\nb = 1\nimport\nfrom c import (d e");
        let ends: Vec<_> = tokens.imports().iter().map(|one| one.names.len()).collect();
        assert_eq!(ends, [0, 0, 1]);
    }

    /// Whatever a file holds, reading it comes to an end and every token lies in the text.
    #[test]
    fn broken_texts_of_every_kind() {
        let pieces = [
            "f'", "\"", "'''", "{", "}", "(", ")", "]", ":", "!", "\\", "\n", "a", "é", "#", "1.",
            "import", "from", ".", "N{",
        ];
        let mut number = 7_u32;
        for _ in 0..4000 {
            let mut text = String::new();
            for _ in 0..12 {
                number = number.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                text.push_str(pieces[(number >> 16) as usize % pieces.len()]);
            }
            let tokens = Tokens::of(&text);
            let mut end = 0;
            for token in 0..tokens.len() {
                let range = tokens.range(token);
                assert!(range.start >= end && !range.is_empty(), "{text:?}");
                assert!(text.get(range.clone()).is_some(), "{text:?}");
                end = range.end;
                tokens.role(range.start);
                tokens.content(token);
            }
        }
    }

    #[test]
    fn the_modules_of_an_import() {
        let tokens = Tokens::of("from ..a.b import c as d, e\nimport f.g as h, i\nfrom . import j");
        let all = tokens.imports().iter().flat_map(|one| tokens.modules(one));
        let all: Vec<_> = all
            .map(|(module, names)| (module.join("."), names))
            .collect();
        let named = |module: &str, names: &[&'static str]| (module.to_owned(), names.to_vec());
        assert_eq!(
            all,
            [
                named("a.b", &["c", "e"]),
                named("f.g", &[]),
                named("i", &[]),
                named("", &["j"]),
            ]
        );
    }
}
