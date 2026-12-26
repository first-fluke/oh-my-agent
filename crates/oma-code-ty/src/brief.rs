//! What others see of a file.
//!
//! `ty` reads and indexes the whole of every file that a type goes through, and about half of it is the bodies of
//! functions. It takes next to nothing from them: a function returns what it declares, or nobody knows what. So for a
//! question about errors it gets the files that nobody asks about without these bodies. Every line and every column
//! outside of them stays as it is.
//!
//! These bodies stay, because somebody else can see something of them:
//! - one that sets an attribute of the first parameter, which is `self` most of the time
//! - one with a name that is `global`
//! - one with an import like `import a.b`, because then `a.b` is there in the whole file
//! - one with a `yield` in an `async def`, because a call of it gives something else
//! - one that does nothing, or only raises an error, because such a method can be an abstract one
//!
//! This is not a parser. A text with something unusual stays as it is.

use std::ops::Range;

use memchr::{memchr2, memchr2_iter, memchr3, memmem};

/// More fields in each other are unusual.
const NESTED: usize = 20;

/// The same text without the bodies that nobody else can see, and where these are. Nothing when there are none, or when
/// it is not certain.
pub fn brief(text: &str) -> Option<(String, Vec<Range<usize>>)> {
    // Its own settings can say that a function returns what its body does.
    if memmem::find(text.as_bytes(), b"# /// script").is_some() {
        return None;
    }
    let bodies = bodies(text.as_bytes())?;
    let left_out: usize = bodies.iter().map(Range::len).sum();
    if left_out == 0 {
        return None;
    }
    let mut brief = String::with_capacity(text.len() - left_out / 2);
    let mut at = 0;
    for body in &bodies {
        brief.push_str(&text[at..body.start]);
        // It is no empty function, and nobody goes on behind it.
        brief.push_str("raise");
        let lines = &text.as_bytes()[body.clone()];
        brief.extend(memchr2_iter(b'\n', b'\r', lines).map(|end| char::from(lines[end])));
        at = body.end;
    }
    brief.push_str(&text[at..]);
    Some((brief, bodies))
}

/// The bodies that can be left out, from the first statement to the last one. Nothing is said about a text with
/// something unusual.
fn bodies(text: &[u8]) -> Option<Vec<Range<usize>>> {
    let mut reader = Reader {
        text,
        at: 0,
        from: 0,
        depth: 0,
        nested: 0,
    };
    let mut bodies = Vec::new();
    while let Some(indent) = reader.line()? {
        let mut part = reader.next()?;
        let is_async = part == Part::Word && reader.word() == b"async";
        if is_async {
            part = reader.next()?;
        }
        if part == Part::Word && reader.word() == b"def" {
            let own = reader.head()?;
            part = reader.next()?;
            if part == Part::End {
                bodies.extend(reader.body(&indent, own, is_async)?);
                continue;
            }
        }
        while part != Part::End {
            part = reader.next()?;
        }
    }
    Some(bodies)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    /// Also a number.
    Word,
    /// A text. Can it be one that describes what it stands in?
    Text(bool),
    Sign(u8),
    /// The end of a line in which nothing is open.
    End,
}

struct Reader<'t> {
    text: &'t [u8],
    /// Behind the last part.
    at: usize,
    /// Where the last part begins.
    from: usize,
    /// So many brackets are open.
    depth: usize,
    /// So many fields of texts are open, one in the other.
    nested: usize,
}

/// What a line in a body says.
struct Line {
    /// It does nothing.
    is_empty: bool,
    has_raise: bool,
    /// Somebody outside of the function can see something of it.
    is_seen: bool,
    /// Behind its last part.
    end: usize,
}

impl<'t> Reader<'t> {
    fn word(&self) -> &'t [u8] {
        &self.text[self.from..self.at]
    }

    fn left(&self) -> &'t [u8] {
        &self.text[self.at..]
    }

    fn peek(&self) -> u8 {
        self.left().first().copied().unwrap_or_default()
    }

    /// Goes to the next line with a statement, and gives what stands in front of it. Nothing behind the last one.
    fn line(&mut self) -> Option<Option<Range<usize>>> {
        let mut start = self.at;
        loop {
            match self.left().first() {
                None => return Some(None),
                Some(b' ' | b'\t') => self.at += 1,
                // The line begins behind a form feed, too.
                Some(b'\n' | b'\r' | b'\x0c') => {
                    self.at += 1;
                    start = self.at;
                }
                Some(b'#') => self.comment(),
                Some(b'\\') => return None,
                Some(_) => return Some(Some(start..self.at)),
            }
        }
    }

    /// The next part of a statement. Nothing when the text is unusual.
    fn next(&mut self) -> Option<Part> {
        loop {
            self.from = self.at;
            let Some(&byte) = self.left().first() else {
                return (self.depth == 0).then_some(Part::End);
            };
            self.at += 1;
            match byte {
                b' ' | b'\t' | b'\x0c' => {}
                b'\n' | b'\r' if self.depth > 0 => {}
                b'\n' | b'\r' => return Some(Part::End),
                b'#' => self.comment(),
                b'\\' => {
                    self.at += match self.left() {
                        [b'\r', b'\n', ..] => 2,
                        [b'\r' | b'\n', ..] => 1,
                        _ => return None,
                    }
                }
                b'"' | b'\'' => {
                    self.quoted(byte, false)?;
                    return Some(Part::Text(true));
                }
                b'(' | b'[' | b'{' => {
                    self.depth += 1;
                    return Some(Part::Sign(byte));
                }
                b')' | b']' | b'}' => {
                    self.depth = self.depth.checked_sub(1)?;
                    return Some(Part::Sign(byte));
                }
                b'0'..=b'9' => {
                    // A word can stand right behind it.
                    while matches!(self.peek(), b'0'..=b'9' | b'_') {
                        self.at += 1;
                    }
                    return Some(Part::Word);
                }
                _ if is_in_word(byte) => {
                    while is_in_word(self.peek()) {
                        self.at += 1;
                    }
                    let quote = self.peek();
                    if !matches!(quote, b'"' | b'\'') || !is_prefix(self.word()) {
                        return Some(Part::Word);
                    }
                    let has = |letter| self.word().to_ascii_lowercase().contains(&letter);
                    let (is_bytes, has_fields) = (has(b'b'), has(b'f') || has(b't'));
                    self.at += 1;
                    self.quoted(quote, has_fields)?;
                    return Some(Part::Text(!is_bytes && !has_fields));
                }
                _ => return Some(Part::Sign(byte)),
            }
        }
    }

    /// Up to the end of the line.
    fn comment(&mut self) {
        let left = self.left();
        self.at += memchr2(b'\n', b'\r', left).unwrap_or(left.len());
    }

    /// Goes from behind the first quote to the end of a text.
    fn quoted(&mut self, sign: u8, has_fields: bool) -> Option<()> {
        let quotes = [sign; 3];
        let is_long = self.left().starts_with(&quotes[1..]);
        let quote = if is_long { &quotes } else { &quotes[..1] };
        self.at += quote.len() - 1;
        loop {
            if !has_fields {
                self.at += match is_long {
                    true => memchr2(sign, b'\\', self.left())?,
                    false => memchr3(sign, b'\\', b'\n', self.left())?,
                };
            }
            if self.left().starts_with(quote) {
                self.at += quote.len();
                return Some(());
            }
            if self.letter(quote)? == b'{' && has_fields {
                match self.peek() {
                    b'{' => self.at += 1,
                    _ => self.field(quote)?,
                }
            }
        }
    }

    /// The next letter of a text. A backslash takes the one behind it along, but no bracket of a field.
    fn letter(&mut self, quote: &[u8]) -> Option<u8> {
        let byte = *self.left().first()?;
        self.at += 1;
        match byte {
            b'\\' => {
                self.at += match self.left() {
                    [] => return None,
                    [b'{' | b'}', ..] => 0,
                    [b'\r', b'\n', ..] => 2,
                    _ => 1,
                }
            }
            b'\n' | b'\r' if quote.len() == 1 => return None,
            _ => {}
        }
        Some(byte)
    }

    /// Goes from behind the `{` of a field in a text to behind its `}`. A field that somebody else can see something
    /// of is unusual.
    fn field(&mut self, quote: &[u8]) -> Option<()> {
        self.nested += 1;
        if self.nested > NESTED {
            return None;
        }
        let depth = std::mem::replace(&mut self.depth, 1);
        let mut is_target = false;
        while self.depth > 0 {
            match self.next()? {
                Part::Word => match self.word() {
                    b"yield" => return None,
                    b"for" => is_target = true,
                    b"in" => is_target = false,
                    _ => {}
                },
                Part::Sign(b'.') if is_target => return None,
                // Behind it stands how the value gets written. A quote is only a letter there.
                Part::Sign(b':') if self.depth == 1 => {
                    while self.peek() != b'}' {
                        if self.left().starts_with(quote) {
                            return None;
                        }
                        if self.letter(quote)? == b'{' {
                            self.field(quote)?;
                        }
                    }
                    self.at += 1;
                    self.depth = 0;
                }
                _ => {}
            }
        }
        self.depth = depth;
        self.nested -= 1;
        Some(())
    }

    /// Goes behind the `:` of a function, from its name on. The name of the first parameter that takes one value, when
    /// there is one.
    fn head(&mut self) -> Option<Option<&'t [u8]>> {
        if self.next()? != Part::Word {
            return None;
        }
        let mut part = self.next()?;
        if part == Part::Sign(b'[') {
            while self.depth > 0 {
                self.next()?;
            }
            part = self.next()?;
        }
        if part != Part::Sign(b'(') {
            return None;
        }
        let (mut own, mut is_begin, mut takes_many) = (None, true, false);
        while self.depth > 0 {
            match self.next()? {
                Part::Sign(b',') if self.depth == 1 => (is_begin, takes_many) = (true, false),
                Part::Sign(b'*') if is_begin => takes_many = true,
                Part::Word if is_begin => {
                    is_begin = false;
                    if own.is_none() && !takes_many {
                        own = Some(self.word());
                    }
                }
                _ => {}
            }
        }
        // It can be written in several ways.
        if !own.is_none_or(<[u8]>::is_ascii) {
            return None;
        }
        loop {
            match self.next()? {
                Part::Sign(b':') if self.depth == 0 => return Some(own),
                Part::End => return None,
                _ => {}
            }
        }
    }

    /// Goes behind the body of a function, and gives it when nobody else sees anything of it.
    fn body(
        &mut self,
        outside: &Range<usize>,
        own: Option<&[u8]>,
        is_async: bool,
    ) -> Option<Option<Range<usize>>> {
        let mut body = None::<Range<usize>>;
        let (mut count, mut has_raise, mut is_seen) = (0, false, false);
        loop {
            let start = self.at;
            let Some(indent) = self.line()? else {
                break;
            };
            if !self.is_deeper(&indent, outside)? {
                self.at = start;
                break;
            }
            let line = self.statement(own, is_async)?;
            count += usize::from(!line.is_empty);
            has_raise |= line.has_raise;
            is_seen |= line.is_seen;
            body.get_or_insert(indent.end..line.end).end = line.end;
        }
        let body = body?;
        let stays = is_seen || count == 0 || count == 1 && has_raise;
        Some((!stays).then_some(body))
    }

    /// Does a line with this in front of it belong to the block below one with that?
    fn is_deeper(&self, inside: &Range<usize>, outside: &Range<usize>) -> Option<bool> {
        let [inside, outside] = [inside, outside].map(|range| &self.text[range.clone()]);
        if inside.starts_with(outside) {
            Some(inside.len() > outside.len())
        } else {
            outside.starts_with(inside).then_some(false)
        }
    }

    /// Goes to the end of a line in a function.
    fn statement(&mut self, own: Option<&[u8]>, is_async: bool) -> Option<Line> {
        let mut line = Line {
            is_empty: true,
            has_raise: false,
            is_seen: false,
            end: self.at,
        };
        // A new statement can begin here.
        let mut is_begin = true;
        let mut begins_with_bracket = false;
        let mut is_import = false;
        // Whatever stands here gets set. Behind `for` that goes up to an `in` with so many open brackets, and what is
        // behind that is in this call.
        let mut target = None;
        // It is set when a `=` comes.
        let mut can_be_target = false;
        // So many brackets are open in a call, or in a place of something. Nothing in there is set.
        let mut call = None;
        let mut can_be_called = false;
        let mut part = self.next()?;
        loop {
            let (was_begin, was_called) = (is_begin, can_be_called);
            line.is_empty &= match part {
                Part::End => break,
                Part::Text(describes) => describes,
                Part::Word => self.word() == b"pass",
                Part::Sign(sign) => matches!(sign, b'.' | b';'),
            };
            line.end = self.at;
            (is_begin, can_be_called) = (false, true);
            match part {
                Part::Word if call.is_none() && self.is_own(own) => {
                    part = self.next()?;
                    // `(self).total = 1` is the same as without the brackets.
                    line.is_seen |= part == Part::Sign(b')');
                    if part != Part::Sign(b'.') {
                        continue;
                    }
                    line.end = self.at;
                    part = self.next()?;
                    if part != Part::Word {
                        continue;
                    }
                    line.end = self.at;
                    part = self.next()?;
                    line.is_seen |= match part {
                        Part::Sign(b'.' | b'(' | b'[') => false,
                        Part::Sign(b':') if was_begin => true,
                        Part::Sign(b'=') if self.peek() != b'=' => true,
                        Part::Sign(sign) if self.is_change(sign) => true,
                        _ => {
                            can_be_target = true;
                            target.is_some()
                        }
                    };
                    continue;
                }
                Part::Word => match self.word() {
                    b"global" => line.is_seen = true,
                    b"yield" => line.is_seen |= is_async,
                    b"raise" => line.has_raise |= was_begin,
                    b"import" => is_import = true,
                    b"for" => {
                        (target, can_be_called) = (Some(Some((self.depth, call))), false);
                        call = None;
                    }
                    b"in" => {
                        if let Some(Some((depth, before))) = target
                            && depth == self.depth
                        {
                            (target, call) = (None, before);
                        }
                    }
                    b"as" | b"del" => (target, can_be_called) = (Some(None), false),
                    b"with" => can_be_called = false,
                    _ => {}
                },
                Part::Sign(b'(' | b'[') => {
                    begins_with_bracket |= was_begin;
                    can_be_called = false;
                    if was_called && call.is_none() {
                        call = Some(self.depth);
                    }
                }
                Part::Sign(b')' | b']' | b'}') => {
                    if call.is_some_and(|call| self.depth < call) {
                        call = None;
                    }
                }
                Part::Sign(b'.') => line.is_seen |= is_import,
                Part::Sign(b';') if self.depth == 0 => {
                    (is_begin, begins_with_bracket, is_import) = (true, false, false);
                    (target, can_be_target, can_be_called) = (None, false, false);
                }
                Part::Sign(b':') if self.depth == 0 => {
                    line.is_seen |= can_be_target && begins_with_bracket;
                    (is_begin, begins_with_bracket) = (true, false);
                    (can_be_target, can_be_called) = (false, false);
                }
                Part::Sign(b'=') => {
                    can_be_called = false;
                    let before = self.text[self.from - 1];
                    if self.peek() == b'=' {
                        self.at += 1;
                    } else if self.depth == 0 && !matches!(before, b'!' | b'<' | b'>' | b':') {
                        line.is_seen |= can_be_target;
                    }
                }
                Part::Sign(_) => can_be_called = false,
                Part::Text(_) | Part::End => {}
            }
            part = self.next()?;
        }
        Some(line)
    }

    /// Is the last word this name? One with other letters can be the same name for Python.
    fn is_own(&self, own: Option<&[u8]>) -> bool {
        own.is_some_and(|own| self.word() == own || !self.word().is_ascii())
    }

    /// Is this the begin of `+=` or `//=`?
    fn is_change(&self, sign: u8) -> bool {
        match sign {
            b'+' | b'-' | b'%' | b'@' | b'&' | b'|' | b'^' => self.peek() == b'=',
            b'*' | b'/' => {
                matches!(self.left(), [b'=', ..]) || self.left().starts_with(&[sign, b'='])
            }
            b'<' | b'>' => self.left().starts_with(&[sign, b'=']),
            _ => false,
        }
    }
}

fn is_in_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
}

/// Can this stand in front of a quote and belong to the text?
fn is_prefix(word: &[u8]) -> bool {
    word.len() <= 2 && word.iter().all(|letter| b"rRuUbBfFtT".contains(letter))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Does this function keep its body? The other ones in front of it and behind it do not.
    fn stays(function: &str) -> bool {
        let other = "def other():\n    return 1\n";
        let text = format!("{other}{function}\n{other}");
        let bodies = bodies(text.as_bytes()).expect(function);
        assert!(matches!(bodies.len(), 2 | 3), "{function}");
        bodies.len() == 2
    }

    #[test]
    fn a_body_stays_when_others_see_something_of_it() {
        for line in [
            "self.total = 1",
            "self.total: int",
            "self.total: int = 1",
            "(self.total): int = 1",
            "(self).total = 1",
            "self . total = 1",
            "self.\\\n    total = 1",
            "self.total += 1",
            "self.total //= 2",
            "self.total <<= 2",
            "one = self.total = 1",
            "self.total = one = 1",
            "self.total, one = 1, 2",
            "one, [*self.total] = 1, 2",
            "one[self.other], self.total = 1, 2",
            "one = 1; self.total = one",
            "if one: self.total = 1",
            "for self.total in one: pass",
            "for one, (self.total, two) in three: pass",
            "for one[self.other], self.total in three: pass",
            "with one as self.total: pass",
            "with (one(self.other) as two, three as (self.total, four)): pass",
            "async with one as self.total: pass",
            "del self.total",
            "del one[self.other], self.total",
            "return [one for self.total in two]",
            "return sum(one for self.total in two(self.other))",
            "return sum(one(self.other) for one in two for self.total in one)",
            "return lambda: [one for self.total in two]",
            "def set():\n        self.total = 1",
            "def set():\n        global total\n        total = 1",
            "global total\n    total = 1",
            "import shop.cart",
            "import shop, shop.cart as cart",
            "try: import shop.cart\n    except ImportError: pass",
        ] {
            for function in ["def f(self):", "async def f(self, one, *two):"] {
                let alone = format!("{function}\n    {line}");
                let among_others = format!("{function}\n    one = 1\n    {line}\n    return one");
                assert!(stays(&alone) && stays(&among_others), "{line}");
            }
        }
        for function in [
            // A call of it gives something else.
            "async def f():\n    yield 1\n    return",
            "async def f():\n    one = 1\n    two = yield one",
            "async def f():\n    return [one, (yield two)]",
            // The first parameter that takes one value.
            "def f(this, /, self):\n    this.total = 1",
            "def f(*, this):\n    this.total = 1",
            "def f(*all, this):\n    this.total = 1",
            "def f[T: (int, str)](this: T = f'{1:,}') -> 'T':\n    this.total = 1",
            "class Cart:\n    @one\n    def f(self):\n        self.total = 1",
            // The same name in other letters.
            "def f(self):\n    ｓｅｌｆ.total = 1",
            // There is nothing to win.
            "def f(): return 1",
        ] {
            assert!(stays(function), "{function}");
        }
    }

    #[test]
    fn a_body_stays_when_the_method_can_be_an_abstract_one() {
        for body in [
            "pass",
            "...",
            "'''What it does.'''",
            "'''What it does.'''\n    ...",
            "'What' ' it does.'; pass",
            "raise NotImplementedError",
            "raise NotImplementedError('total')  # One",
            "'''What it does.'''\n    raise NotImplementedError",
            "'''What it does.'''; raise NotImplementedError",
        ] {
            assert!(stays(&format!("def f(self):\n    {body}")), "{body}");
            let more = format!("def f(self):\n    {body}\n    return 1");
            assert!(!stays(&more), "{body}");
        }
    }

    #[test]
    fn a_body_goes_when_nobody_sees_anything_of_it() {
        for line in [
            "return self.total",
            "return self.total == 1",
            "return self.total <= 1 or self.total != 2",
            "self = one",
            "self.total.one = 1",
            "self.total[0] = 1",
            "self.total(one).two = 1",
            "one[self.total] = 1",
            "one(self.total)[0] = self.total",
            "one[tuple(two for two in self.total)] = 1",
            "one = self.total",
            "one.total = 1",
            "one = lambda two=self.total: two",
            "one(total=self.total)",
            "one(self, two)",
            "if self.total: one = 1",
            "for one in self.total: pass",
            "for one in (two for two in self.total): pass",
            "with self.total: pass",
            "with self.total as one: pass",
            "import shop",
            "from shop.cart import Cart",
            "from . import cart; cart.total = 1",
            "yield 1",
            "raise",
            "return 'self.total = 1'",
            "return \"\"\"\n    self.total = 1\n\"\"\"",
            "return f'self.total = {self.total:{one}} {{yield}}'",
            "return 1  # self.total = 1",
            "def total(this):\n        this.total = 1",
            "class One:\n        total = 1",
        ] {
            let function = format!("def f(self):\n    one = 1\n    {line}");
            assert!(!stays(&function), "{line}");
        }
        for function in [
            "def f(*self):\n    self.total = 1",
            "def f(**self):\n    self.total = 1",
            "def f():\n    self.total = 1",
            "def f(\n    self\n) -> int:  # One\n\n  # Two\n    return 1",
            "async  def f(self):\n\treturn 1",
        ] {
            assert!(!stays(function), "{function}");
        }
    }

    #[test]
    fn every_line_and_column_outside_stays() {
        let before = "class Cart:
    @property
    def total(self) -> int:  # In cents
        # Everything
        def sum():
            return '''
one'''

        return sum()  # Two
      # Three
    tax = 1
    def add(self, item): self.item = item
if Cart:
\tdef get():
\t\tcart = Cart(); return cart;

\x0ccart = get()
";
        let after = "class Cart:
    @property
    def total(self) -> int:  # In cents
        # Everything
        raise



  # Two
      # Three
    tax = 1
    def add(self, item): self.item = item
if Cart:
\tdef get():
\t\traise

\x0ccart = get()
";
        for end in ["\n", "\r\n", "\r"] {
            let [before, after] = [before, after].map(|text| text.replace('\n', end));
            let (brief, bodies) = brief(&before).unwrap();
            assert_eq!(brief, after, "{end:?}");
            let bodies = Vec::from_iter(bodies.into_iter().map(|body| &before[body]));
            assert!(bodies[0].starts_with("def sum()") && bodies[0].ends_with("sum()"));
            assert_eq!(bodies[1..], ["cart = Cart(); return cart;"]);
        }
    }

    #[test]
    fn a_text_with_something_unusual_stays() {
        let function = "def f(self):\n    return 1\n";
        assert!(brief(function).is_some());
        assert_eq!(brief("total = 1\n"), None);
        for lines in [
            // It can have settings of its own.
            "# /// script",
            "total = 'one",
            "total = 'one\\",
            "total = '''one\n",
            "total = f'{one",
            "total = f'{one:",
            "total = f'{one:\n}'",
            "total = f'{(yield)}'",
            "total = f'{[one for one.two in three]}'",
            "total = (1",
            "total = 1)",
            "total = 1 \\ 2",
            "\\\ntotal = 1",
            "def f():",
            "def f(größe):\n    größe.one = 1",
            "if f:\n    def f():\n\treturn 1",
        ] {
            let text = format!("{function}{lines}\n{function}");
            assert_eq!(brief(&text), None, "{lines}");
            assert_eq!(brief(&format!("{function}{lines}")), None, "{lines}");
        }
        // Nobody writes so many fields in each other, and reading them takes stack.
        let deep = |count| format!("{}1{}\n", "f'{".repeat(count), "}'".repeat(count));
        assert!(brief(&(deep(3) + function)).is_some());
        assert_eq!(brief(&(deep(100_000) + function)), None);
    }

    #[test]
    fn a_text_with_fields_ends_where_it_ends_for_python() {
        for text in [
            "f'{one}{{'",
            "f'{one!r:>{two}}'",
            "f'{one:\"^3}{two:#x}'",
            "f'{one[\"}\"]}'",
            "f'{one['two']}'",
            "f'{one:%H:%M}'",
            "f'{one = }'",
            "f'{lambda: 1}'",
            "f'{ {1: 2}[1] }'",
            "f'\\N{DASH}\\{one}\\''",
            "rf'\\{one}\\''",
            "f'''{\n  one  # Two }\n}'\n{three:\n}'''",
            "t'{one}' f'{f'{two}'}'",
            "f'{sum(one for one, (two, three) in four)}'",
        ] {
            let function = "def f():\n    return 1\n";
            let bodies = bodies(format!("total = {text}\n{function}").as_bytes());
            assert_eq!(bodies.map(|bodies| bodies.len()), Some(1), "{text}");
        }
    }
}
