//! A recursive descent parser for Dart up to 3.14: records, patterns, extension types, shorthands, primary
//! constructors.
//!
//! It follows the grammar as far as names need it, so it accepts more than a compiler. But it never drops a
//! name: what it does not understand becomes an `Error` node and a [`Mistake`], and the next declaration is
//! read again. [`file()`] also counts afterwards whether every place of an asked name is accounted for.

mod declarations;
mod expressions;
mod patterns;
mod statements;
mod types;

use memchr::memmem;
use rustc_hash::FxHashMap;

use super::arena::Arena;
use super::ast::{Class, Kind, Member, Members, N, Node, Ns};
use super::lexer::Lexer;
use super::skip;
use super::token::T;

/// Which names are asked about, and so which bodies have to be read.
#[derive(Clone, Copy)]
pub enum Need<'w> {
    /// Every name and every body.
    All,
    /// These names. They stand at these places in the text, in order, or in comments and strings there. A
    /// body without any of them is stepped over.
    Names {
        names: &'w [&'w str],
        places: &'w [u32],
    },
    /// Only the shape of the declarations.
    Shape,
}

/// A part of the text that was not understood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mistake {
    pub start: u32,
    pub end: u32,
    /// Where the parser gave up, and what it was looking for there.
    pub at: u32,
    pub expected: &'static str,
}

/// A whole file.
pub struct Parsed<'a> {
    pub declarations: Ns<'a>,
    /// Every place in the tree that has an asked name.
    pub hits: Ns<'a>,
    pub mistakes: &'a [Mistake],
    /// Every other place that may have one, with the mistake that hides it.
    pub lost: &'a [(u32, Mistake)],
    /// The places of asked names between quotation marks, each with its text.
    pub texts: &'a [(u32, N<'a>)],
}

/// This and everything else that uses the tree goes as deep as the text does. [`Need::Shape`] is content with a stack of
/// 1 MB. The others are for a thread with much more.
pub fn file<'a>(arena: &'a Arena, file: u32, text: &'a str, need: Need) -> Parsed<'a> {
    let mut parser = Parser::new(arena, file, text, 0, need);
    let mut list = Vec::new();
    while !parser.is(T::End) {
        let first = parser.at;
        let node = parser.declaration();
        list.push(node.unwrap_or_else(|fail| parser.recover(first, fail, false)));
    }
    let lost = parser.account();
    let texts = parser.in_texts();
    Parsed {
        declarations: arena.list(&list),
        hits: arena.list(&parser.hits),
        mistakes: arena.list(&parser.mistakes),
        lost: arena.list(&lost),
        texts: arena.list(&texts),
    }
}

/// The imports, exports and parts of a file.
pub struct Header<'a> {
    pub directives: Ns<'a>,
    /// Where the declarations begin.
    pub end: u32,
    /// Something before the last directive was not understood, so there can be more.
    pub broken: bool,
}

/// Directives stand in front of all declarations. One behind them is a mistake of the text, and counts all the same.
pub fn header<'a>(arena: &'a Arena, file: u32, text: &'a str) -> Header<'a> {
    let mut parser = Parser::new(arena, file, text, 0, Need::Shape);
    let mut directives = Vec::new();
    // The first declaration, and the last place where a directive can begin.
    let mut declares = None;
    loop {
        let first = parser.at;
        let start = parser.start();
        match parser.directive_or_nothing() {
            Ok(Some(node)) => directives.push(node),
            Ok(None) if parser.begins_declaration() => {
                let (end, last) = *declares.get_or_insert_with(|| {
                    let behind = addresses(&text[start as usize..]).last();
                    (start, behind.map(|last| start + last.at))
                });
                if parser.is(T::End) || last.is_none_or(|last| last < start) {
                    return Header {
                        directives: arena.list(&directives),
                        end,
                        broken: !parser.mistakes.is_empty(),
                    };
                }
                if let Err(fail) = parser.declaration() {
                    parser.recover(first, fail, false);
                }
            }
            Ok(None) => {
                let fail = parser.failure("a declaration");
                parser.recover(first, fail, false);
            }
            Err(fail) => {
                parser.recover(first, fail, false);
            }
        }
    }
}

/// What stands behind `import`, `export` or `part`, as the text alone says it.
pub struct Address<'t> {
    /// Where the word begins.
    pub at: u32,
    pub uri: &'t str,
    pub is_part: bool,
}

/// All addresses of Dart files in a text, also in a line that is not understood. Some can be in a comment or a string.
pub fn addresses(text: &str) -> impl Iterator<Item = Address<'_>> {
    const END: &str = ".dart";
    memmem::find_iter(text.as_bytes(), END).filter_map(|at| {
        let quote = text[..at].rfind(['\'', '"', '\n'])?;
        let before = text[..quote].trim_end();
        let words = ["import", "export", "part"];
        let word = words.into_iter().find(|word| before.ends_with(word))?;
        let is_quote = !text[quote..].starts_with('\n');
        is_quote.then(|| Address {
            at: (before.len() - word.len()) as u32,
            uri: &text[quote + 1..at + END.len()],
            is_part: word == "part",
        })
    })
}

/// The one declaration that begins here, without what stands in its braces.
pub fn declaration_at<'a>(
    arena: &'a Arena,
    file: u32,
    text: &'a str,
    at: u32,
) -> Result<N<'a>, Mistake> {
    let mut parser = Parser::new(arena, file, text, at as usize, Need::Shape);
    parser.alone = true;
    let node = parser.declaration();
    node.map_err(|fail| Mistake {
        start: at,
        end: fail.at,
        at: fail.at,
        expected: fail.expected,
    })
}

/// What the members of a class are, which were not all read with its declaration.
pub fn members_of<'a>(
    arena: &'a Arena,
    text: &'a str,
    node: N<'a>,
    class: &'a Class<'a>,
) -> &'a Members<'a> {
    class.members.get_or_init(|| {
        let trees = Arena::default();
        let from = class.body;
        let mut parser = Parser::new(&trees, node.file, text, from as usize, Need::Shape);
        match parser.members(class.kind, class.word()) {
            Ok(list) => Members::new(arena, &list, class.asked),
            Err(_) => Members::lost(arena, (from, text.len() as u32)),
        }
    })
}

/// The tree of a member, without what stands in its braces unless an asked name does.
pub fn member_of<'a>(
    arena: &'a Arena,
    text: &'a str,
    node: N<'a>,
    class: &'a Class<'a>,
    member: &'a Member<'a>,
) -> N<'a> {
    member.tree.get_or_init(|| {
        let from = member.start as usize;
        let mut parser = Parser::new(arena, node.file, text, from, Need::Shape);
        let tree = parser.known_member(class.word(), member);
        tree.set_parent(node);
        tree
    })
}

struct Fail {
    at: u32,
    expected: &'static str,
}

type Parse<T> = Result<T, Fail>;

/// What the words `await` and `yield` and the form `(a) => b` mean depends on what stands around them.
#[derive(Clone, Copy, Default)]
struct Context {
    generator: bool,
    asynchronous: bool,
    /// In a guard or an initializer `(a) => b` is a value in parentheses, and the arrow is somebody else's.
    no_closure: bool,
}

/// Beyond this depth a text is taken for broken, so that no text can exhaust the stack. One level takes up to 6 KB of it
/// when nothing is optimized.
const DEEPEST: u32 = 1000;

/// The same for the shape of a file, which is read by several threads that have a small stack.
const DEEPEST_SHAPE: u32 = 100;

struct Parser<'a, 'w> {
    arena: &'a Arena,
    file: u32,
    text: &'a str,
    lexer: Lexer<'a>,
    /// The number of the token that comes next.
    at: usize,
    need: Need<'w>,
    /// Only one declaration is read: nobody looks for the end of its body.
    alone: bool,
    context: Context,
    depth: u32,
    /// How deep the look ahead for a type is.
    types_ahead: u32,
    /// Question marks that were tried already, by their place: do they belong to `? a : b`?
    conditionals: FxHashMap<u32, bool>,
    hits: Vec<N<'a>>,
    /// Places of asked names that are part of the grammar there, like `show` in an import.
    keywords: Vec<u32>,
    /// Texts with places of asked names in them. One inside of another comes first.
    texts: Vec<N<'a>>,
    mistakes: Vec<Mistake>,
}

impl<'a, 'w> Parser<'a, 'w> {
    fn new(arena: &'a Arena, file: u32, text: &'a str, from: usize, need: Need<'w>) -> Self {
        Parser {
            arena,
            file,
            text,
            lexer: Lexer::new(text, from),
            at: 0,
            need,
            alone: false,
            context: Context::default(),
            depth: 0,
            types_ahead: 0,
            conditionals: FxHashMap::default(),
            hits: Vec::new(),
            keywords: Vec::new(),
            texts: Vec::new(),
            mistakes: Vec::new(),
        }
    }

    /// Every token with an asked name has to be in the tree. The others stand in a mistake, or this parser
    /// passed over them, which is a mistake of its own.
    fn account(&mut self) -> Vec<(u32, Mistake)> {
        for &(start, end) in &self.lexer.unclosed {
            self.mistakes.push(Mistake {
                start,
                end,
                at: start,
                expected: "the end of a string or a comment",
            });
        }
        let hits = self.hits.iter().map(|hit| hit.start);
        let mut found: Vec<u32> = hits.chain(self.keywords.iter().copied()).collect();
        found.sort_unstable();
        let tokens = self.lexer.tokens();
        let unclosed = |place| {
            let mut all = self.lexer.unclosed.iter();
            all.any(|&(start, end)| start <= place && place < end)
        };
        let is_asked = |place: u32| match tokens.binary_search_by_key(&place, |token| token.start) {
            Ok(number) => {
                let token = tokens[number];
                let word = &self.text[token.start as usize..token.end as usize];
                token.kind == T::Name && self.need.asks_for(word)
            }
            // In a comment or a string, unless nobody looked: then it can be anything.
            Err(behind) => {
                let before = behind.checked_sub(1).map(|number| tokens[number]);
                unclosed(place)
                    || before.is_some_and(|token| token.kind == T::Skipped && place < token.end)
            }
        };
        let all: Vec<u32>;
        let places = match self.need {
            Need::Shape => return Vec::new(),
            Need::Names { places, .. } => places,
            Need::All => {
                all = tokens.iter().map(|token| token.start).collect();
                &all
            }
        };
        let missing = places
            .iter()
            .filter(|&&place| found.binary_search(&place).is_err() && is_asked(place));
        missing
            .map(|&place| {
                let around = self
                    .mistakes
                    .iter()
                    .find(|m| m.start <= place && place < m.end);
                let own = Mistake {
                    start: place,
                    end: place,
                    at: place,
                    expected: "something else",
                };
                (place, around.copied().unwrap_or(own))
            })
            .collect()
    }

    /// Where asked names stand between quotation marks. In `'a$b'` the `b` is a name and does not count.
    fn in_texts(&mut self) -> Vec<(u32, N<'a>)> {
        let Need::Names { places, .. } = self.need else {
            return Vec::new();
        };
        let tokens = self.lexer.tokens();
        let is_quoted = |place: u32| {
            let behind = tokens.partition_point(|token| token.start <= place);
            let token = behind.checked_sub(1).map(|number| tokens[number]);
            token.is_some_and(|token| token.kind.is_text() && place < token.end)
        };
        let text_at = |place: u32| {
            let mut texts = self.texts.iter();
            texts.find(|text| text.start <= place && place < text.end)
        };
        let found = places
            .iter()
            .filter_map(|&place| Some((place, *text_at(place)?)));
        found.filter(|&(place, _)| is_quoted(place)).collect()
    }

    /// Steps behind one declaration that was not understood: up to `;` or behind braces. Names in there are
    /// taken back, so that they show up as not understood.
    fn recover(&mut self, first: usize, fail: Fail, member: bool) -> N<'a> {
        let mut start = self.lexer.token(first).start;
        let mut at = first;
        loop {
            let here = self.kind(at);
            match here {
                T::End => break,
                T::Semicolon => {
                    at += 1;
                    break;
                }
                T::RBrace if member => break,
                T::RBrace => {
                    // It closes nothing. Something in front of it ended too early, and nobody knows what.
                    start = 0;
                    at += 1;
                    break;
                }
                T::LParen | T::LBracket | T::LBrace | T::Interpolation => {
                    match self.lexer.mate(at) {
                        Some(mate) => at = mate + 1,
                        // Whatever follows may belong into these braces.
                        None if here == T::LBrace => {
                            while self.kind(at) != T::End {
                                at += 1;
                            }
                        }
                        None => at += 1,
                    }
                    if here == T::LBrace {
                        break;
                    }
                }
                _ => at += 1,
            }
        }
        self.at = at;
        self.context = Context::default();
        self.hits.retain(|hit| hit.start < start);
        self.keywords.retain(|&place| place < start);
        self.texts.retain(|text| text.start < start);
        let end = self.end().max(start);
        self.mistakes.push(Mistake {
            start,
            end,
            at: fail.at,
            expected: fail.expected,
        });
        Node::new(self.arena, self.file, start, end, Kind::Error)
    }

    // ---- tokens

    fn kind(&mut self, number: usize) -> T {
        self.lexer.token(number).kind
    }

    fn here(&mut self) -> T {
        self.kind(self.at)
    }

    fn next(&mut self) -> T {
        self.kind(self.at + 1)
    }

    fn is(&mut self, kind: T) -> bool {
        self.here() == kind
    }

    fn text_of(&mut self, number: usize) -> &'a str {
        let token = self.lexer.token(number);
        &self.text[token.start as usize..token.end as usize]
    }

    /// Is this token the word? Only for words that are not reserved.
    fn is_word(&mut self, number: usize, word: &str) -> bool {
        self.kind(number) == T::Name && self.text_of(number) == word
    }

    fn is_one_of(&mut self, number: usize, words: &[&str]) -> bool {
        self.kind(number) == T::Name && words.contains(&self.text_of(number))
    }

    fn eat(&mut self, kind: T) -> bool {
        let yes = self.is(kind);
        self.at += usize::from(yes);
        yes
    }

    fn eat_word(&mut self, word: &str) -> bool {
        let yes = self.is_word(self.at, word);
        if yes {
            self.keyword();
        }
        yes
    }

    /// Steps over a word that is part of the grammar here. Most of them could also be names.
    fn keyword(&mut self) {
        let word = self.text_of(self.at);
        if self.is(T::Name) && self.need.asks_for(word) {
            let start = self.start();
            self.keywords.push(start);
        }
        self.at += 1;
    }

    fn keywords_until(&mut self, end: usize) {
        while self.at < end {
            self.keyword();
        }
    }

    fn need(&mut self, kind: T) -> Parse<()> {
        if self.eat(kind) {
            Ok(())
        } else {
            self.fail(kind.text())
        }
    }

    fn failure(&mut self, expected: &'static str) -> Fail {
        Fail {
            at: self.start(),
            expected,
        }
    }

    fn fail<X>(&mut self, expected: &'static str) -> Parse<X> {
        Err(self.failure(expected))
    }

    /// Where the next token begins.
    fn start(&mut self) -> u32 {
        self.lexer.token(self.at).start
    }

    /// Where the last token ended.
    fn end(&mut self) -> u32 {
        match self.at.checked_sub(1) {
            Some(last) => self.lexer.token(last).end,
            None => 0,
        }
    }

    fn touches(&mut self, number: usize) -> bool {
        self.lexer.token(number).end == self.lexer.token(number + 1).start
    }

    fn mate(&mut self, number: usize) -> Option<usize> {
        self.lexer.mate(number)
    }

    /// The bracket that closes the one here.
    fn close(&mut self) -> Parse<usize> {
        match self.mate(self.at) {
            Some(close) => Ok(close),
            None => self.fail("a bracket that is closed"),
        }
    }

    // ---- nodes

    fn node(&mut self, start: u32, kind: Kind<'a>) -> N<'a> {
        let end = self.end().max(start);
        Node::new(self.arena, self.file, start, end, kind)
    }

    fn name(&mut self) -> Parse<N<'a>> {
        if self.is(T::Name) {
            Ok(self.word())
        } else {
            self.fail("a name")
        }
    }

    /// The word here as a name, also when it is reserved, as in `Foo.new`.
    fn word(&mut self) -> N<'a> {
        let start = self.start();
        let word = self.text_of(self.at);
        self.at += 1;
        let node = self.node(start, Kind::Name(word));
        if self.need.asks_for(word) {
            self.hits.push(node);
        }
        node
    }

    /// Behind a dot: a name or `new`.
    fn name_or_new(&mut self) -> Parse<N<'a>> {
        if self.is(T::New) {
            Ok(self.word())
        } else {
            self.name()
        }
    }

    /// `one, two, three`
    fn separated(&mut self, mut one: impl FnMut(&mut Self) -> Parse<N<'a>>) -> Parse<Ns<'a>> {
        let mut list = vec![one(self)?];
        while self.eat(T::Comma) {
            list.push(one(self)?);
        }
        Ok(self.arena.list(&list))
    }

    /// Reads with another context and goes back to the present one.
    fn within<X>(
        &mut self,
        context: Context,
        read: impl FnOnce(&mut Self) -> Parse<X>,
    ) -> Parse<X> {
        let before = std::mem::replace(&mut self.context, context);
        let out = read(self);
        self.context = before;
        out
    }

    /// Reads something in brackets, where a closure can stand again.
    fn inside<X>(&mut self, read: impl FnOnce(&mut Self) -> Parse<X>) -> Parse<X> {
        let context = Context {
            no_closure: false,
            ..self.context
        };
        self.within(context, read)
    }

    fn deeper<X>(&mut self, read: impl FnOnce(&mut Self) -> Parse<X>) -> Parse<X> {
        let deepest = match self.need {
            Need::Shape => DEEPEST_SHAPE,
            Need::All | Need::Names { .. } => DEEPEST,
        };
        if self.depth >= deepest {
            return self.fail("less nesting");
        }
        self.depth += 1;
        let out = read(self);
        self.depth -= 1;
        out
    }

    // ---- what nobody needs

    /// Steps over the braces that begin here when none of the asked names stands in there.
    fn step_over(&mut self) -> bool {
        if self.alone {
            self.at += 1;
            return true;
        }
        if matches!(self.need, Need::All) {
            return false;
        }
        let start = self.start();
        let Some(end) = skip::closing_brace(self.text.as_bytes(), start as usize) else {
            return false;
        };
        if self.need.asks_between(start, end as u32) {
            return false;
        }
        self.lexer.step_over(self.at, end);
        self.at += 1;
        true
    }

    /// The same for a value up to the semicolon, which is not stepped over. `false` also when several
    /// variables are declared here.
    fn step_over_value(&mut self) -> bool {
        if self.alone {
            return true;
        }
        if matches!(self.need, Need::All) {
            return false;
        }
        let mut number = self.at;
        loop {
            match self.kind(number) {
                T::Semicolon => break,
                T::End | T::Comma | T::RBrace | T::RParen | T::RBracket => return false,
                _ => number = self.mate(number).unwrap_or(number) + 1,
            }
        }
        let (start, end) = (self.start(), self.lexer.token(number).start);
        if self.need.asks_between(start, end) {
            return false;
        }
        self.at = number;
        true
    }
}

impl Need<'_> {
    fn asks_for(self, word: &str) -> bool {
        match self {
            Need::All => true,
            Need::Names { names, .. } => names.contains(&word),
            Need::Shape => false,
        }
    }

    fn asks_between(self, start: u32, end: u32) -> bool {
        match self {
            Need::All => true,
            Need::Names { places, .. } => {
                let first = places.partition_point(|&place| place < start);
                places.get(first).is_some_and(|&place| place < end)
            }
            Need::Shape => false,
        }
    }
}

#[cfg(test)]
mod tests;
