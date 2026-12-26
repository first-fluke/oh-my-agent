//! A Python file as tokens. This is enough to say what a name does at a place; what it means is for `ty`.

use std::collections::{HashMap, HashSet};
use std::iter;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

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
    from: u32,
    to: u32,
    /// Two low bits for the kind, then one plus the number of the enclosing
    /// bracket, or zero outside brackets. Every token takes at least one byte
    /// and the core reads files up to 512 MiB, so 30 bits suffice.
    tag: u32,
}

impl Token {
    fn new(kind: Kind, from: u32, to: u32, within: Option<u32>) -> Self {
        let bracket = within.map_or(0, |at| at + 1);
        let bits = bracket
            .checked_mul(4)
            .expect("a bracket number fits in 30 bits");
        let kind = match kind {
            Kind::Name => 0,
            Kind::Text => 1,
            Kind::Sign => 2,
            Kind::End => 3,
        };
        Self {
            from,
            to,
            tag: bits | kind,
        }
    }

    fn kind(self) -> Kind {
        match self.tag & 3 {
            0 => Kind::Name,
            1 => Kind::Text,
            2 => Kind::Sign,
            _ => Kind::End,
        }
    }

    fn within(self) -> Option<usize> {
        ((self.tag >> 2) as usize).checked_sub(1)
    }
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
/// The tokens of a condition, paired with whether it must hold (`true`) or not (`false`).
pub type Branch = (Range<usize>, bool);

/// What a branch needs for the program to enter it, and a token in its body whose type tells whether `ty` thinks it can.
#[derive(Debug, Clone)]
pub struct BranchProbe {
    pub conditions: Vec<Range<usize>>,
    pub token: Option<usize>,
    pub has_import: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    /// From `from` or `import` to the last name, or to the star.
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

/// Functions that get the name of a module as a text and give back the module.
pub const LOADERS: [&str; 3] = ["import_module", "importorskip", "__import__"];
/// So many names of texts lead from one to the next at most.
const TEXTS: usize = 5;

/// A call of one of the [`LOADERS`], which is as good as an import.
#[derive(Debug)]
pub struct Load {
    /// The first token of the argument with the name of the module.
    pub argument: usize,
    /// The names that this can be, as in `import_module("shop.cart")`. For `import_module(NAME)` that is each one that the
    /// file gives to `NAME`.
    pub modules: Vec<String>,
}

/// Where a file binds a name.
#[derive(Debug)]
pub struct Bound {
    /// How many imports give this name to something.
    imports: usize,
    /// With one import, the first two places that declare the name as well or give it a value or a type.
    others: Vec<usize>,
}

impl Bound {
    /// Does the file import the name, and bind it at another place than this token as well (e.g. two imports in
    /// different branches, or an import and an assignment)?
    pub fn is_elsewhere(&self, token: usize) -> bool {
        match self.imports {
            0 => false,
            1 => self.others.iter().any(|other| *other != token),
            _ => true,
        }
    }
}

#[derive(Debug)]
pub struct Tokens {
    source: Arc<SourceText>,
    all: Vec<Token>,
    /// The tokens that end a statement.
    ends: Vec<u32>,
    imports: Vec<Import>,
    loaded: OnceLock<Vec<Load>>,
    sound: bool,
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
        let mut reader = Reader::new(source.as_str());
        reader.read();
        Self::read_by(reader, &source)
    }

    /// Only the statements with an import, for a file in which nothing else matters. That is much less to read, but the
    /// words in a text can look like an import as well.
    pub fn of_imports(source: &Arc<SourceText>) -> Self {
        let mut reader = Reader::new(source.as_str());
        reader.read_imports();
        Self::read_by(reader, source)
    }

    fn read_by(reader: Reader, source: &Arc<SourceText>) -> Self {
        let ends = (0..).zip(&reader.all);
        let ends = ends.filter_map(|(at, token)| (token.kind() == Kind::End).then_some(at));
        let mut tokens = Self {
            sound: reader.sound && reader.brackets.is_empty(),
            ends: ends.collect(),
            all: reader.all,
            imports: Vec::new(),
            loaded: OnceLock::new(),
            source: source.clone(),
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

    /// Is every text and every bracket closed? If not, a place in the file can be something else than it
    /// seems here.
    pub fn is_sound(&self) -> bool {
        self.sound
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn kind(&self, token: usize) -> Option<Kind> {
        self.all.get(token).map(|token| token.kind())
    }

    pub fn range(&self, token: usize) -> Range<usize> {
        let token = &self.all[token];
        token.from as usize..token.to as usize
    }

    /// A token as it is written. Empty when there is none, also for the end of a statement.
    pub fn text(&self, token: usize) -> &str {
        match self.all.get(token) {
            Some(token) if token.kind() != Kind::End => {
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
        self.all[token].within()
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

    /// Does this text hold bytes, like `b"Cart"`? Python takes them for a value, also where a type stands.
    pub fn is_bytes(&self, token: usize) -> bool {
        let prefix = self.text(token).split(['"', '\'']).next();
        prefix.is_some_and(|prefix| prefix.contains(['b', 'B']))
    }

    pub fn imports(&self) -> &[Import] {
        &self.imports
    }

    /// The import that begins at this offset. In the middle of a text there is none, whatever it says.
    pub fn import_from(&self, offset: usize) -> Option<&Import> {
        let mut imports = self.imports.iter();
        imports.find(|import| self.range(import.all.start).start == offset)
    }

    /// The import statement that a token belongs to.
    pub fn import_at(&self, token: usize) -> Option<&Import> {
        let behind = self
            .imports
            .partition_point(|import| import.all.start <= token);
        let import = &self.imports[behind.checked_sub(1)?];
        import.all.contains(&token).then_some(import)
    }

    /// The imported name behind an `as` alias: `Y` in `from new import Y as T`, or `engine` in `import shop.engine as e`.
    pub fn import_alias_target(&self, token: usize) -> Option<usize> {
        let import = self.import_at(token)?;
        import
            .names
            .iter()
            .find_map(|(parts, alias)| (*alias == Some(token)).then(|| parts.last().copied())?)
    }

    /// The names under which the file can call the [`LOADERS`]: also `load` behind `from importlib import import_module as load`
    /// or `load = importlib.import_module`.
    pub fn loaders(&self) -> Vec<&str> {
        let is_loader = |at: usize| LOADERS.contains(&self.text(at));
        let imported = self.imports.iter().flat_map(|import| &import.names);
        let imported = imported.filter(|(parts, _)| is_loader(parts[0]));
        let imported = imported.filter_map(|(_, alias)| *alias);
        let given = (0..self.len()).filter(|at| is_loader(*at) && self.is(*at + 1, ""));
        let given = given.filter(|at| self.before(self.value(*at + 1)) == "=");
        let given = given.map(|at| self.statement(at));
        let given = given.filter(|name| self.is(*name + 1, "="));
        let others = imported.chain(given).map(|name| self.text(name));
        LOADERS.into_iter().chain(others).collect()
    }

    /// The calls of the [`LOADERS`].
    pub fn loaded(&self) -> &[Load] {
        self.loaded.get_or_init(|| {
            let source = self.source.as_str();
            if !LOADERS.iter().any(|name| source.contains(name)) {
                return vec![];
            }
            let loaders = self.loaders();
            let is_call = |at: &usize| {
                self.is(*at, "(")
                    && loaders.contains(&self.before(*at))
                    && self.function(*at).is_none()
            };
            let brackets = (0..self.len()).filter(is_call);
            let all = brackets.filter_map(|bracket| self.load(bracket));
            all.collect()
        })
    }

    /// The call with this bracket. Nothing when it has no end.
    fn load(&self, bracket: usize) -> Option<Load> {
        let mut inside = self.around(bracket);
        let named = inside.find(|at| {
            matches!(self.text(*at), "name" | "modname")
                && self.is(at + 1, "=")
                && self.bracket(*at) == Some(bracket)
        });
        let argument = named.map_or(bracket + 1, |name| name + 2);
        let whole = argument..self.end_of_part(argument, &[",", ")"])?;
        let values = if whole.len() == 1 && self.is_name(argument) {
            self.values(self.text(argument))
        } else {
            vec![whole]
        };
        let modules = values.into_iter();
        let modules = modules.filter_map(|value| self.joined(value, TEXTS));
        Some(Load {
            argument,
            modules: modules.collect(),
        })
    }

    /// What stands behind `NAME =`, wherever a statement begins with this name.
    fn values(&self, name: &str) -> Vec<Range<usize>> {
        let begins = (0..self.len()).filter(|at| self.is(*at, name) && self.statement(*at) == *at);
        let values = begins.filter_map(|begin| {
            let mut all = self.around(begin);
            let end = all.end;
            let sign = all.rfind(|at| self.is(*at, "=") && self.bracket(*at).is_none());
            sign.map(|sign| sign + 1..end)
        });
        values.collect()
    }

    /// The text that an expression gives when nothing but texts and names of texts stand in it: `"shop" ".cart"`,
    /// `SHOP + ".cart"`.
    fn joined(&self, all: Range<usize>, depth: usize) -> Option<String> {
        let source = self.source.as_str();
        // One like `f"shop.{name}"` is no token.
        let is_missed = |at: usize| {
            let next = self.all.get(at);
            let next = next.map_or(source.len(), |next| next.from as usize);
            source[self.range(at - 1).end..next].contains(['"', '\''])
        };
        if (all.start..=all.end).any(is_missed) {
            return None;
        }
        let mut text = String::new();
        for at in all {
            match self.kind(at)? {
                Kind::Text if !self.is_bytes(at) => text += &source[self.content(at)],
                Kind::Name if depth > 0 && !self.is(at + 1, "(") => {
                    let [value] = &self.values(self.text(at))[..] else {
                        return None;
                    };
                    text += &self.joined(value.clone(), depth - 1)?;
                }
                Kind::Sign if matches!(self.text(at), "+" | "(" | ")") => {}
                _ => return None,
            }
        }
        (!text.contains('\\')).then_some(text)
    }

    /// Does an import begin at this offset, or the argument of a call that is as good as one?
    pub fn is_import(&self, offset: usize) -> bool {
        let mut loaded = self.loaded().iter();
        self.import_from(offset).is_some()
            || loaded.any(|load| self.range(load.argument).start == offset)
    }

    /// Where this file binds a name. This goes through the whole file, so ask once for all places with the name.
    pub fn bound(&self, name: &str) -> Bound {
        let imported = self.imports.iter().flat_map(|import| &import.names);
        let imported = imported.filter(|(parts, alias)| self.is(alias.unwrap_or(parts[0]), name));
        let imports = imported.count();
        let named = (0..self.len()).filter(|at| self.is(*at, name));
        let others = match imports {
            1 => named.filter(|at| self.is_binding(*at)).take(2).collect(),
            _ => Vec::new(),
        };
        Bound { imports, others }
    }

    /// Is this name declared here, or does it get a value or a type?
    fn is_binding(&self, name: usize) -> bool {
        match self.role_of(name) {
            Role::Declared => true,
            Role::Name => {
                let next = self.text(name + 1);
                let is_followed = next == "=" || next == ":" && self.bracket(name).is_none();
                // This looks through the statement in front of the name, so it comes last.
                is_followed && !self.is_in_type(name)
            }
            _ => false,
        }
    }

    /// The first token of the `def` or `async def` that encloses a place, if there is one.
    pub fn enclosing_def(&self, token: usize) -> Option<usize> {
        self.above(token)
            .find(|at| self.is(*at, "def") || (self.is(*at, "async") && self.is(*at + 1, "def")))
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

    /// The modules that a test tells pytest to load, which is as good as an import: `a.b` and `c` of
    /// `pytest_plugins = ["a.b", "c"]`.
    pub fn plugins(&self) -> Vec<Vec<&str>> {
        let named = (0..self.len()).filter(|at| self.is(*at, "pytest_plugins"));
        let texts = named
            .filter(|at| self.statement(*at) == *at)
            .flat_map(|at| {
                let statement = (at..self.len()).take_while(|at| self.kind(*at) != Some(Kind::End));
                statement.filter(|at| self.kind(*at) == Some(Kind::Text))
            });
        let names = texts.flat_map(|text| self.source.as_str()[self.content(text)].split(','));
        names.map(|name| name.trim().split('.').collect()).collect()
    }

    pub fn role(&self, offset: usize) -> Role {
        let Some(token) = self.at(offset) else {
            return Role::Comment;
        };
        match self.all[token].kind() {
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
                // `*Items` in `*items: *Items` is a type.
                let first = match self.before(token) {
                    "(" | "," => true,
                    "*" | "**" => matches!(self.before(token - 1), "(" | ","),
                    _ => false,
                };
                let is_parameter = first && self.function(bracket).is_some();
                let is_argument = first && self.is(token + 1, "=") && self.is_call(bracket);
                if !(is_parameter || is_argument) || self.is_of_lambda(token, bracket) {
                    Role::Name
                } else if is_parameter {
                    Role::Parameter
                } else {
                    Role::Argument
                }
            }
            _ => Role::Name,
        }
    }

    /// Does this stand between `lambda` and its colon, like `total` in `call(lambda item, total=1: item)`?
    fn is_of_lambda(&self, token: usize, bracket: usize) -> bool {
        let mut colons = 0;
        let mut before = (bracket + 1..token).rev();
        before.any(|at| {
            match self.text(at) {
                ":" if self.bracket(at) == Some(bracket) => colons += 1,
                "lambda" if self.bracket(at) == Some(bracket) => {
                    if colons == 0 {
                        return true;
                    }
                    colons -= 1;
                }
                _ => {}
            }
            false
        })
    }

    /// The name behind `def` whose parameters stand in this bracket.
    pub fn function(&self, bracket: usize) -> Option<usize> {
        self.declared("def", bracket)
    }

    /// The functions that have a parameter with this name, each with the parameter.
    pub fn with_parameter(&self, name: &str) -> impl Iterator<Item = (usize, usize)> {
        let named = (0..self.len()).filter(move |at| self.is(*at, name));
        let parameters = named.filter(|at| self.role_of(*at) == Role::Parameter);
        parameters.filter_map(|at| Some((self.function(self.bracket(at)?)?, at)))
    }

    /// The parameter of a function that gets an argument with this name. One in front of `/` only gets what stands at its
    /// place, and `**total` gets all that no other one takes.
    pub fn taking(&self, function: usize, name: &str) -> Option<usize> {
        let mut own = self.with_parameter(name).filter(|(of, _)| *of == function);
        let (_, at) = own.next()?;
        let bracket = self.bracket(at)?;
        let mut behind = at..self.around(function).end;
        let is_placed = behind.any(|sign| {
            let ends_them = self.is(sign, "/") && self.before(sign) == ",";
            ends_them && self.bracket(sign) == Some(bracket) && !self.is_of_lambda(sign, bracket)
        });
        (!is_placed && !matches!(self.before(at), "*" | "**")).then_some(at)
    }

    /// Does this bracket hold the bases of a class?
    pub fn has_bases(&self, bracket: usize) -> bool {
        self.declared("class", bracket).is_some()
    }

    fn declared(&self, keyword: &str, bracket: usize) -> Option<usize> {
        let name = self.named(bracket)?;
        (self.before(name) == keyword).then_some(name)
    }

    /// The name in front of a bracket, also when types stand between them: `first` in `def first[T](items)`.
    fn named(&self, bracket: usize) -> Option<usize> {
        let mut name = bracket.checked_sub(1)?;
        if self.is(name, "]") {
            name = self.bracket(name)?.checked_sub(1)?;
        }
        self.is_name(name).then_some(name)
    }

    /// What gets the argument with this name: `submit` in `pool.submit(total=1)`.
    pub fn called(&self, argument: usize) -> Option<usize> {
        self.named(self.bracket(argument)?)
    }

    /// The name whose type tells what stands at a place. An argument has the one of what gets it.
    pub fn typed(&self, name: usize) -> usize {
        let called = self.called(name);
        called
            .filter(|_| self.role_of(name) == Role::Argument)
            .unwrap_or(name)
    }

    /// Is this the name of an attribute that a pattern looks at: `case Cart(total=1)`?
    pub fn in_pattern(&self, argument: usize) -> bool {
        let start = self.statement(argument);
        // It can be a variable or a function as well: `case = Cart(total=1)`.
        let next = self.text(start + 1);
        if !self.is(start, "case") || next.ends_with('=') || matches!(next, "." | ",") {
            return false;
        }
        let header = (start..self.len()).take_while(|at| self.kind(*at) != Some(Kind::End));
        let is_sign =
            |at: &usize| self.bracket(*at).is_none() && ["if", ":"].contains(&self.text(*at));
        let signs: Vec<_> = header.filter(is_sign).collect();
        // `case(total=1) if a else b` has no colon.
        signs.iter().any(|at| self.is(*at, ":")) && argument < signs[0]
    }

    /// Does this bracket hold arguments, or the bases of a class?
    fn is_call(&self, bracket: usize) -> bool {
        let Some(called) = bracket.checked_sub(1) else {
            return false;
        };
        match self.all[called].kind() {
            Kind::Name => true,
            Kind::Sign => matches!(self.text(called), ")" | "]" | "}"),
            Kind::Text | Kind::End => false,
        }
    }

    /// The names of `module.a.b` in front of a token, from the last to the first, where nothing else than
    /// dots stands between them. Empty when there is something else, like a call.
    pub fn chain(&self, before: usize) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut end = before;
        while let Some(name) = end.checked_sub(1)
            && self.is_name(name)
        {
            chain.push(name);
            if self.before(name) != "." {
                return chain;
            }
            end = name - 1;
        }
        Vec::new()
    }

    /// The value that something is taken from by this name: `cart` in `cart.total`, `cart["total"]`,
    /// `cart.get("total")`, `getattr(cart, "total")` and `replace(cart, total=1)`. Of `shop.cart` it is the last
    /// name, and there is none when more than names and dots stand there.
    pub fn subject(&self, token: usize) -> Option<usize> {
        if self.before(token) == "." {
            return self.chain(token - 1).first().copied();
        }
        let bracket = self.bracket(token)?;
        if self.is(bracket, "[") {
            return self.chain(bracket).first().copied();
        }
        if !self.is(bracket, "(") {
            return None;
        }
        // In operator.attrgetter("size")(cart) the object comes later.
        // Neither the module nor another argument supplies the attribute.
        if matches!(self.before(bracket), "attrgetter" | "methodcaller") {
            return None;
        }
        if self.before(token) == "(" {
            let dot = bracket.checked_sub(2).filter(|dot| self.is(*dot, "."))?;
            return self.chain(dot).first().copied();
        }
        let mut inside = bracket + 1..token;
        let comma = inside.find(|at| self.is(*at, ",") && self.bracket(*at) == Some(bracket))?;
        let first = self.chain(comma);
        (first.last() == Some(&(bracket + 1))).then(|| first[0])
    }

    /// The first token of the statement that a token belongs to.
    pub fn statement(&self, token: usize) -> usize {
        self.around(token).start
    }

    /// All tokens of the statement that a token belongs to. A table of thousands of values is one statement as well, so
    /// this does not walk through it.
    pub fn around(&self, token: usize) -> Range<usize> {
        let before = self.ends.partition_point(|end| (*end as usize) < token);
        let (before, behind) = self.ends.split_at(before);
        let start = before.last().map_or(0, |end| *end as usize + 1);
        start..behind.first().map_or(self.len(), |end| *end as usize)
    }

    /// The first of these signs from a token on, in the same bracket and the same statement. The end of the bracket can be
    /// one of them.
    pub fn end_of_part(&self, token: usize, signs: &[&str]) -> Option<usize> {
        let around = self.all.get(token)?.within();
        let mut behind = (token..self.len()).take_while(|at| self.kind(*at) != Some(Kind::End));
        behind.find(|at| self.all[*at].within() == around && signs.contains(&self.text(*at)))
    }

    /// Does a type stand behind this name or attribute, as in `total: int = 1` and `self.total: int`?
    pub fn has_type(&self, name: usize) -> bool {
        let begin = self.statement(name);
        let is_first = name == begin || name == begin + 2 && self.before(name) == ".";
        is_first && self.is(name + 1, ":")
    }

    /// Does this bracket belong to the value in front of it, as in `f(…)` and `a[…]`?
    pub fn is_behind_value(&self, bracket: usize) -> bool {
        let Some(before) = bracket.checked_sub(1) else {
            return false;
        };
        match self.kind(before) {
            Some(Kind::Name) => !matches!(
                self.text(before),
                "and"
                    | "as"
                    | "assert"
                    | "await"
                    | "case"
                    | "del"
                    | "elif"
                    | "else"
                    | "except"
                    | "for"
                    | "from"
                    | "if"
                    | "import"
                    | "in"
                    | "is"
                    | "lambda"
                    | "match"
                    | "not"
                    | "or"
                    | "raise"
                    | "return"
                    | "while"
                    | "with"
                    | "yield"
            ),
            Some(Kind::Sign) => matches!(self.text(before), ")" | "]" | "}"),
            Some(Kind::Text) => true,
            Some(Kind::End) | None => false,
        }
    }

    /// Where the value begins that ends in front of a token: at `shop` in `shop.carts[0].total`, for the last dot.
    pub fn value(&self, end: usize) -> usize {
        let mut start = end;
        while let Some(last) = start.checked_sub(1) {
            match self.kind(last) {
                Some(Kind::Sign) if matches!(self.text(last), ")" | "]" | "}") => {
                    start = self.bracket(last).unwrap_or(last);
                    if self.is_behind_value(start) {
                        continue;
                    }
                }
                Some(Kind::Name | Kind::Text) => start = last,
                _ => break,
            }
            if self.before(start) != "." {
                break;
            }
            start -= 1;
        }
        start
    }

    /// How far to the right a token begins.
    pub fn column(&self, token: usize) -> u32 {
        self.source.position(self.range(token).start).column()
    }

    /// The whole lines of a `class` or `def` with everything in it, from a token in its first line. What belongs to
    /// it starts further right.
    pub fn block(&self, token: usize) -> &str {
        let Range { start, end } = self.inside(token);
        let text = self.source.as_str();
        let line = |token: usize| {
            let before = &text[..self.range(token).start];
            before.rfind(['\n', '\r']).map_or(0, |end| end + 1)
        };
        let end = if end < self.len() {
            line(end)
        } else {
            text.len()
        };
        &text[line(start)..end]
    }

    /// The same as tokens.
    pub fn inside(&self, token: usize) -> Range<usize> {
        let start = self.statement(token);
        let ends = (start..self.len()).filter(|at| self.kind(*at) == Some(Kind::End));
        let mut statements = ends.map(|end| end + 1).filter(|next| *next < self.len());
        let next = statements.find(|next| self.column(*next) <= self.column(start));
        start..next.unwrap_or(self.len())
    }

    /// The names that are taken from `self` in a `class` or `def`: `cart` in `self.cart`.
    pub fn of_self(&self, token: usize) -> impl Iterator<Item = usize> {
        self.inside(token).filter(|name| self.is_of_self(*name))
    }

    pub fn is_of_self(&self, name: usize) -> bool {
        self.before(name) == "." && self.before(name - 1) == "self"
    }

    /// The first tokens of the statements around that of a token, from the inside to the outside. What is around a
    /// line starts further left than it.
    pub fn above(&self, token: usize) -> impl Iterator<Item = usize> {
        let mut at = self.statement(token);
        let mut limit = self.column(at);
        iter::from_fn(move || {
            while limit > 1
                && let Some(end) = at.checked_sub(1)
            {
                at = self.statement(end);
                if self.column(at) < limit {
                    limit = self.column(at);
                    return Some(at);
                }
            }
            None
        })
    }

    /// The first tokens of the statements in front of that of a token, in its block and in those around it. The nearest
    /// one comes first.
    fn in_front(&self, token: usize) -> impl Iterator<Item = usize> {
        let before = |at: usize| Some(self.statement(at.checked_sub(1)?));
        let own = self.statement(token);
        let mut limit = self.column(own);
        iter::successors(before(own), move |at| before(*at)).filter(move |at| {
            let column = self.column(*at);
            let is_around = column <= limit;
            limit = limit.min(column);
            is_around
        })
    }

    /// The name of the class in whose methods a token stands.
    pub fn class_around(&self, token: usize) -> Option<usize> {
        let mut above = self.above(token);
        let class = above.find(|at| self.is(*at, "class"))?;
        self.is_name(class + 1).then_some(class + 1)
    }

    /// The same class, and the first token of the method around a token.
    pub fn method_around(&self, token: usize) -> Option<(usize, usize)> {
        let mut method = None;
        for at in self.above(token) {
            if self.is(at, "class") {
                let class = at + 1;
                let method = method?;
                let is_method = self.is(method + usize::from(self.is(method, "async")), "def");
                return (self.is_name(class) && is_method).then_some((class, method));
            }
            method = Some(at);
        }
        None
    }

    /// Does the program come here as soon as it has done everything above? What stands in a function has to wait for a call.
    pub fn runs_at_once(&self, token: usize) -> bool {
        let own = self.statement(token);
        let is_function = |at: usize| self.is(at + usize::from(self.is(at, "async")), "def");
        let mut before = own..token;
        !before.any(|at| self.is(at, "lambda"))
            && !iter::once(own).chain(self.above(token)).any(is_function)
    }

    /// The class in whose body a token stands, and in none of its methods.
    fn body(&self, token: usize) -> Option<usize> {
        let own = self.statement(token);
        // `class Held: total = 1`
        let is_behind = (own..token).any(|at| self.is(at, ":") && self.bracket(at).is_none());
        let own = is_behind.then_some(own);
        let mut around = own.into_iter().chain(self.above(token));
        let inner = around.find(|at| matches!(self.text(*at), "class" | "def" | "async"))?;
        self.is(inner, "class").then_some(inner)
    }

    /// Does the body of a class take something by the name at this place, and neither make nor call it?
    pub fn is_read_by_class(&self, offset: usize) -> bool {
        let name = self.at(offset);
        name.is_some_and(|name| {
            self.role_of(name) == Role::Name
                && !self.is(name + 1, "(")
                && self.statement(name) != name
                && self.body(name).is_some()
        })
    }

    /// Does an assignment read its target first? Some operators span two tokens.
    pub fn is_update(&self, sign: usize) -> bool {
        match self.text(sign) {
            "/" | "**" | "<" | ">" => self.text(sign + 1).ends_with('='),
            sign => sign.ends_with('=') && !matches!(sign, "=" | "==" | "!=" | "<=" | ">=" | ":="),
        }
    }

    /// Does a name in the body of a class mean that of the module? It does until the class has made one of its
    /// `own`: `total = total`.
    pub fn is_of_module(&self, name: usize, own: &[usize]) -> bool {
        // `total += 1` makes it from the other one.
        let is_only_made = own.contains(&name) && !self.is_update(name + 1);
        if own.is_empty() || is_only_made || self.role_of(name) != Role::Name {
            return false;
        }
        let Some(class) = self.body(name) else {
            return false;
        };
        let here = self.statement(name);
        let is_late = self.puts_types_off() && self.is_in_type(name);
        let is_made = |own: &usize| {
            let there = self.statement(*own);
            let is_type = there == *own && self.is(own + 1, ":");
            let has_value = !is_type || self.around(*own).any(|at| self.is(at, "="));
            has_value && there != here && (there < here || is_late)
        };
        let mut own = own.iter().filter(|own| self.body(**own) == Some(class));
        own.clone().next().is_some() && !own.any(is_made)
    }

    /// Does Python read the types in this file only when somebody asks for them? Then every class has all its names.
    fn puts_types_off(&self) -> bool {
        self.imports.iter().any(|import| {
            let mut names = import.names.iter();
            self.module(import) == "__future__"
                && names.any(|(parts, _)| self.is(parts[0], "annotations"))
        })
    }

    /// Does a name belong to the type of a variable, of a parameter or of a result?
    pub fn is_in_type(&self, name: usize) -> bool {
        let start = self.statement(name);
        let mut before = start..name;
        let sign = before.rfind(|at| matches!(self.text(*at), "->" | ":" | "="));
        sign.is_some_and(|sign| match self.bracket(sign) {
            Some(bracket) => self.is(sign, ":") && self.function(bracket).is_some(),
            None if self.is(sign, "->") => true,
            None if self.is(sign, ":") => {
                let after_colon =
                    (start..sign).rfind(|at| self.is(*at, ":") && self.bracket(*at).is_none());
                let is_header = after_colon.is_none()
                    && (matches!(
                        self.text(start),
                        "if" | "elif"
                            | "else"
                            | "for"
                            | "while"
                            | "with"
                            | "try"
                            | "except"
                            | "finally"
                            | "class"
                            | "def"
                            | "async"
                    ) || matches!(self.text(start), "match" | "case") && sign > start + 1);
                let from = after_colon.map_or(start, |at| at + 1);
                let is_expression = (from..sign).any(|at| {
                    self.bracket(at).is_none() && matches!(self.text(at), "=" | "lambda")
                });
                !is_header && !is_expression
            }
            None => false,
        })
    }

    /// What stands in the brackets behind a class, from its own name: `Base` of `class Cart(shop.Base[int], total=1)`.
    /// Nothing stands for what has no name, like the result of a call.
    pub fn bases(&self, class: usize) -> Vec<Option<usize>> {
        let mut head =
            (class + 1..self.len()).take_while(|token| self.kind(*token) != Some(Kind::End));
        let is_open = |at: &usize| self.is(*at, "(") && self.declared("class", *at) == Some(class);
        let Some(open) = head.by_ref().find(is_open) else {
            return vec![];
        };
        let mut bases = Vec::new();
        let mut begin = open + 1;
        for end in head.filter(|at| self.bracket(*at) == Some(open)) {
            if !matches!(self.text(end), "," | ")") {
                continue;
            }
            let is_other = self.is(begin + 1, "=") || self.is(begin, "**");
            if begin < end && !is_other {
                let types = Some(end - 1).filter(|last| self.is(*last, "]"));
                let types = types.and_then(|last| self.bracket(last));
                let chain = self.chain(types.unwrap_or(end));
                let is_name = chain.last() == Some(&begin);
                bases.push(is_name.then(|| chain[0]));
            }
            begin = end + 1;
        }
        bases
    }

    /// What stands between the name of a class and the colon: `[T](Base[T])`.
    pub fn head(&self, class: usize) -> Option<Range<usize>> {
        let mut behind = class + 1..self.around(class).end;
        let colon = behind.find(|at| self.is(*at, ":") && self.bracket(*at).is_none())?;
        Some(self.range(class).end..self.range(colon).start)
    }

    /// The class whose `super()` has this attribute.
    pub fn super_of(&self, attribute: usize) -> Option<usize> {
        let end = attribute.checked_sub(2)?;
        let open = self.bracket(end)?;
        let class = self.class_around(attribute)?;
        let is_super = self.is(end + 1, ".")
            && self.is(end, ")")
            && self.before(open) == "super"
            && open.checked_sub(1).is_some_and(|at| self.before(at) != ".");
        // `super(Cart, self)`
        let is_own =
            open + 1 == end || (self.is(open + 1, self.text(class)) && self.is(open + 2, ","));
        (is_super && is_own).then_some(class)
    }

    /// The decorators above a `def`, from the name behind it.
    pub fn decorators(&self, name: usize) -> Range<usize> {
        let end = self.statement(name);
        let mut start = end;
        while let Some(before) = start.checked_sub(1).map(|end| self.statement(end))
            && self.is(before, "@")
        {
            start = before;
        }
        start..end
    }

    /// The text of the file with these calls written as `total[1]`. Every name stays where it is, and so does what this
    /// `text` has behind the end of the file.
    pub fn without_calls(&self, text: &str, names: &[usize]) -> String {
        let mut text = text.to_owned();
        for name in names {
            let open = name + 1;
            let mut behind = open + 1..self.len();
            let end = behind.find(|at| self.bracket(*at) == Some(open) && self.is(*at, ")"));
            text.replace_range(self.range(open), "[");
            if let Some(end) = end {
                text.replace_range(self.range(end), "]");
            }
        }
        text
    }

    /// The text of the file as if every function ran to its end: `return`, `raise`, `assert`, `continue` and `break` let
    /// it go on, an endless loop can end, and nobody knows what is called where a statement does nothing else. Every name
    /// stays where it is, and those at these `places` stay as they are. So does what this `text` has behind the end of the file.
    pub fn without_exits(&self, text: &str, places: &[usize]) -> String {
        let typed: Vec<_> = places.iter().map(|place| self.typed(*place)).collect();
        let in_front = places.iter().flat_map(|place| self.in_front(*place));
        let in_front: HashSet<_> = in_front.collect();
        // Nobody comes to what stands behind an exit. When no place is there either, it would tell something wrong about
        // what comes later.
        let hides_code = |exit| {
            let Range { start, end } = self.around(exit);
            let next = end + 1;
            let has_more = next < self.len() && self.column(next) >= self.column(start);
            has_more && !in_front.contains(&start)
        };
        let mut text = text.to_owned();
        let mut raises = false;
        for token in 0..self.len() {
            let is_alone = matches!(self.kind(token + 1), None | Some(Kind::End));
            let instead = match self.text(token) {
                "assert" if !is_alone => "__ =  ",
                "return" | "raise" | "continue" | "break" if hides_code(token) => continue,
                "return" if !is_alone => "__ =  ",
                "return" => "pass  ",
                "raise" if !is_alone => "__ = ",
                "raise" => "pass ",
                // `raise Lost from error`
                "from" if raises => "or  ",
                "continue" => "pass    ",
                "break" => "pass ",
                other => {
                    // The end of a statement has no text.
                    raises &= !other.is_empty();
                    let is_exit = || self.is_only_call(token) && !hides_code(token);
                    if !typed.contains(&token) && (self.is_endless(token) || is_exit()) {
                        text.replace_range(self.range(token), &unknown(self.range(token).len()));
                    }
                    continue;
                }
            };
            raises |= self.is(token, "raise");
            text.replace_range(self.range(token), instead);
        }
        text
    }

    /// The same, and nobody knows either whether the program comes to these places: the conditions around them are
    /// forced to the side that holds each place, and where two places need different sides, nobody knows them. Any
    /// other dead conditions in `extra_dead` that do not match one of the forced conditions become unknown as well.
    pub fn without_conditions(
        &self,
        text: &str,
        places: &[usize],
        extra_dead: &[Range<usize>],
    ) -> String {
        let mut text = self.without_exits(text, places);
        let mut forced: Vec<(Vec<&str>, Option<bool>)> = Vec::new();
        for place in places {
            let (branches, matchers) = self.branch_conditions(*place);
            for (range, truth) in branches {
                let (key, negated) = self.condition_key(range);
                if key.is_empty() {
                    continue;
                }
                let value = truth ^ negated;
                match forced.iter_mut().find(|(known, _)| *known == key) {
                    Some((_, existing)) if *existing != Some(value) => *existing = None,
                    Some(_) => {}
                    None => forced.push((key, Some(value))),
                }
            }
            for range in matchers {
                let (key, _) = self.condition_key(range);
                if !key.is_empty() && !forced.iter().any(|(known, _)| *known == key) {
                    forced.push((key, None));
                }
            }
        }
        for range in extra_dead {
            let (key, _) = self.condition_key(range.clone());
            if !key.is_empty() && !forced.iter().any(|(known, _)| *known == key) {
                forced.push((key, None));
            }
        }
        let mut scopes = vec![None];
        for place in places {
            let def = self.enclosing_def(*place);
            if !scopes.contains(&def) {
                scopes.push(def);
            }
        }
        let mut choice_statements = HashSet::new();
        for place in places {
            if self.choices(*place).next().is_some() {
                choice_statements.insert(self.statement(*place));
            }
        }
        text = self.with_conditions(&text, &forced, Some(&scopes), places, &choice_statements);
        for place in places {
            for token in self.choices(*place) {
                // Both sides count, whatever the other one is.
                let length = self.range(token).len();
                text.replace_range(self.range(token), &format!("{:length$}", "|"));
            }
        }
        text
    }

    /// Replaces matching condition slots in `text` with `1`, `0`, or `O` in the same byte length, preserving newlines,
    /// matching brackets, any token in `keep`, and any extra text appended after the original file.
    pub fn with_conditions(
        &self,
        text: &str,
        forced: &[(Vec<&str>, Option<bool>)],
        scopes: Option<&[Option<usize>]>,
        keep: &[usize],
        skip_ternary_statements: &HashSet<usize>,
    ) -> String {
        let mut text = text.to_owned();
        if forced.is_empty() {
            return text;
        }
        let mut edits: Vec<(Range<usize>, String)> = Vec::new();
        for (range, is_matcher, is_ternary, stmt) in self.decision_slots() {
            if range.is_empty() {
                continue;
            }
            if is_ternary && skip_ternary_statements.contains(&stmt) {
                continue;
            }
            if keep.iter().any(|place| range.contains(place)) {
                continue;
            }
            if let Some(allowed) = scopes {
                let def = self.enclosing_def(stmt);
                if !allowed.contains(&def) {
                    continue;
                }
            }
            let (key, negated) = self.condition_key(range.clone());
            let Some((_, truth)) = forced.iter().find(|(known, _)| *known == key) else {
                continue;
            };
            let effective = if is_matcher {
                None
            } else {
                truth.map(|t| t ^ negated)
            };
            let span = self.range(range.start).start..self.range(range.end - 1).end;
            let replacement = mark(self.source.as_str(), span.clone(), effective);
            edits.push((span, replacement));
        }
        // Outer spans win over nested ones, e.g. a ternary inside an `if` condition.
        edits.sort_by(|(a, _), (b, _)| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
        let mut kept: Vec<(Range<usize>, String)> = Vec::new();
        for (span, replacement) in edits {
            if kept.last().is_some_and(|(prev, _)| span.start < prev.end) {
                continue;
            }
            kept.push((span, replacement));
        }
        for (span, replacement) in kept.into_iter().rev() {
            text.replace_range(span, &replacement);
        }
        text
    }

    /// Replaces the exact condition token ranges in `ranges` with `1`, `0`, or `O` in the same byte length,
    /// preserving newlines, matching brackets, and any extra text appended after the original file.
    pub fn replace_conditions(
        &self,
        text: &str,
        ranges: &[(Range<usize>, Option<bool>)],
    ) -> String {
        let mut text = text.to_owned();
        if ranges.is_empty() {
            return text;
        }
        let mut edits: Vec<(Range<usize>, String)> = Vec::new();
        for (range, truth) in ranges {
            if range.is_empty() {
                continue;
            }
            let span = self.range(range.start).start..self.range(range.end - 1).end;
            let replacement = mark(self.source.as_str(), span.clone(), *truth);
            edits.push((span, replacement));
        }
        edits.sort_by(|(a, _), (b, _)| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
        let mut kept: Vec<(Range<usize>, String)> = Vec::new();
        for (span, replacement) in edits {
            if kept.last().is_some_and(|(prev, _)| span.start < prev.end) {
                continue;
            }
            kept.push((span, replacement));
        }
        for (span, replacement) in kept.into_iter().rev() {
            text.replace_range(span, &replacement);
        }
        text
    }

    /// Canonicalizes a condition range so `not PY2` and `(PY2)` share the key `["PY2"]`, returning `(words, negated)`.
    pub fn condition_key(&self, mut range: Range<usize>) -> (Vec<&str>, bool) {
        let mut negated = false;
        loop {
            while range.len() >= 2
                && self.is(range.start, "(")
                && self.is(range.end - 1, ")")
                && self.bracket(range.end - 1) == Some(range.start)
            {
                range = range.start + 1..range.end - 1;
            }
            if range.len() >= 2 && self.is(range.start, "not") {
                let outer = self.bracket(range.start);
                let has_top_logic = (range.start + 1..range.end)
                    .any(|at| self.bracket(at) == outer && matches!(self.text(at), "and" | "or"));
                if !has_top_logic {
                    negated = !negated;
                    range.start += 1;
                    continue;
                }
            }
            break;
        }
        let words = range.map(|at| self.text(at)).collect();
        (words, negated)
    }

    /// Every condition that decides whether the program reaches `place`, paired with whether it must hold (`true`)
    /// or not (`false`). `match` expressions are returned separately.
    pub fn branch_conditions(&self, place: usize) -> (Vec<Branch>, Vec<Range<usize>>) {
        let mut conditions = Vec::new();
        let mut matchers = Vec::new();
        for header in iter::once(self.statement(place)).chain(self.above(place)) {
            let mut at = header;
            let mut truth = true;
            loop {
                let colon = self
                    .top_colon(at)
                    .filter(|colon| (at + 2..place).contains(colon));
                if let Some(colon) = colon
                    && matches!(self.text(at), "if" | "elif" | "while" | "match")
                {
                    if self.is(at, "match") {
                        matchers.push(at + 1..colon);
                    } else {
                        conditions.push((at + 1..colon, truth));
                    }
                }
                let is_other = matches!(self.text(at), "elif" | "else");
                match self.in_front(at).next().filter(|_| is_other) {
                    Some(before) => {
                        at = before;
                        truth = false;
                    }
                    None => break,
                }
            }
        }
        (conditions, matchers)
    }

    /// One probe per branch body and ternary arm in this file, so `ty` can say which branches it takes for unreachable.
    pub fn branch_probes(&self) -> Vec<BranchProbe> {
        let mut probes = Vec::new();
        for at in 0..self.len() {
            if self.kind(at) == Some(Kind::End) || (at > 0 && self.kind(at - 1) != Some(Kind::End))
            {
                continue;
            }
            let word = self.text(at);
            if matches!(word, "if" | "elif" | "else" | "while")
                && let Some(colon) = self.top_colon(at)
            {
                let conditions = self.immediate_conditions(at);
                if !conditions.is_empty()
                    && let Some(body) = self.branch_body(at, colon)
                {
                    let (token, has_import) = self.probe_in_body(body);
                    let import_only =
                        token.is_none() && has_import && !self.is_live_type_checking(at, colon);
                    if token.is_some() || import_only {
                        probes.push(BranchProbe {
                            conditions,
                            token,
                            has_import: import_only,
                        });
                    }
                }
            }
            let all = self.around(at);
            for tok in all.clone() {
                if tok == at || !self.is(tok, "if") {
                    continue;
                }
                let bracket = self.bracket(tok);
                let Some(else_tok) = (tok + 1..all.end)
                    .find(|other| self.is(*other, "else") && self.bracket(*other) == bracket)
                else {
                    continue;
                };
                let cond = tok + 1..else_tok;
                if cond.is_empty() {
                    continue;
                }
                if let Some(left) = self.probe_ternary_left(all.start, tok, bracket) {
                    probes.push(BranchProbe {
                        conditions: vec![cond.clone()],
                        token: Some(left),
                        has_import: false,
                    });
                }
                if let Some(right) = self.probe_ternary_right(else_tok + 1, all.end, bracket) {
                    probes.push(BranchProbe {
                        conditions: vec![cond],
                        token: Some(right),
                        has_import: false,
                    });
                }
            }
        }
        probes
    }

    /// Expands `(scope, name)` targets in this file by up to 2 hops over in-scope simple assignments (`x = y`,
    /// `x = f(...)`). When `include_annotations` is true, also includes parameter type annotations (`def f(x: T)`).
    pub fn expand_targets(
        &self,
        initial: &[(Option<usize>, String)],
        include_annotations: bool,
    ) -> Vec<(Option<usize>, String)> {
        let mut wanted: HashMap<Option<usize>, HashSet<String>> = HashMap::new();
        for (scope, name) in initial {
            wanted.entry(*scope).or_default().insert(name.clone());
            wanted.entry(None).or_default().insert(name.clone());
        }
        // Include type-annotation names of parameters in `wanted` (e.g. `def f(x: T): x.close()`).
        if include_annotations {
            let defs: Vec<usize> = wanted.keys().flatten().copied().collect();
            for def in defs {
                let Some(colon) = self.top_colon(def) else {
                    continue;
                };
                let Some(open) = (def..colon).find(|at| self.is(*at, "(")) else {
                    continue;
                };
                let scope_names = wanted.get(&Some(def)).cloned().unwrap_or_default();
                for at in open + 1..colon {
                    if self.role_of(at) == Role::Parameter
                        && scope_names.contains(self.text(at))
                        && self.is(at + 1, ":")
                    {
                        let mut cur = at + 2;
                        while cur < colon {
                            if self.bracket(cur) == Some(open)
                                && matches!(self.text(cur), "," | "=" | ")")
                            {
                                break;
                            }
                            if self.is_probe_name(cur) {
                                let ann = self.text(cur).to_owned();
                                wanted.entry(None).or_default().insert(ann.clone());
                                wanted.entry(Some(def)).or_default().insert(ann);
                            }
                            cur += 1;
                        }
                    }
                }
            }
        }
        // Up to 2 hops over in-scope assignments `target = other` / `target = fn(...)` / `self.target = ...`.
        for _ in 0..2 {
            let mut added: Vec<(Option<usize>, String)> = Vec::new();
            let mut def_stack: Vec<(u32, usize)> = Vec::new();
            let mut at = 0;
            while at < self.len() {
                if self.kind(at) == Some(Kind::End) {
                    at += 1;
                    continue;
                }
                let stmt_end = self.around(at).end;
                let col = self.column(at);
                while def_stack.last().is_some_and(|&(dcol, _)| col <= dcol) {
                    def_stack.pop();
                }
                let scope = def_stack.last().map(|&(_, def)| def);
                if self.is(at, "def") || (self.is(at, "async") && self.is(at + 1, "def")) {
                    def_stack.push((col, at));
                    at = stmt_end + 1;
                    continue;
                }
                if let Some(names) = wanted.get(&scope)
                    && let Some((lhs, rhs_start)) = self.assigned_target(at, stmt_end)
                    && names.contains(lhs)
                    && let Some(rhs_name) = self.rhs_origin_name(rhs_start, stmt_end)
                    && !names.contains(rhs_name)
                {
                    added.push((scope, rhs_name.to_owned()));
                }
                at = stmt_end + 1;
            }
            if added.is_empty() {
                break;
            }
            for (scope, name) in added {
                wanted.entry(scope).or_default().insert(name.clone());
                wanted.entry(None).or_default().insert(name);
            }
        }
        let mut out = Vec::new();
        for (scope, names) in wanted {
            for name in names {
                out.push((scope, name));
            }
        }
        out
    }

    /// Branches in this file that could supply a value, return, or import for one of `targets` (already expanded via
    /// [`expand_targets`](Self::expand_targets)). Ordinary `if` statements and live `if TYPE_CHECKING:` blocks are
    /// skipped completely without probing `ty`.
    pub fn relevant_branch_probes(&self, targets: &[(Option<usize>, String)]) -> Vec<BranchProbe> {
        if targets.is_empty() {
            return Vec::new();
        }
        let mut wanted: HashMap<Option<usize>, HashSet<&str>> = HashMap::new();
        for (scope, name) in targets {
            wanted.entry(*scope).or_default().insert(name.as_str());
            wanted.entry(None).or_default().insert(name.as_str());
        }
        let mut probes = Vec::new();
        let mut def_stack: Vec<(u32, usize, bool)> = Vec::new();
        let mut at = 0;
        while at < self.len() {
            if self.kind(at) == Some(Kind::End) {
                at += 1;
                continue;
            }
            let stmt_end = self.around(at).end;
            let col = self.column(at);
            while def_stack.last().is_some_and(|&(dcol, _, _)| col <= dcol) {
                def_stack.pop();
            }
            let scope = def_stack.last().map(|&(_, def, _)| def);
            let in_wanted_def = def_stack.last().is_some_and(|&(_, _, is_wanted)| is_wanted);
            if self.is(at, "def") || (self.is(at, "async") && self.is(at + 1, "def")) {
                let name_tok = if self.is(at, "async") { at + 2 } else { at + 1 };
                let fn_name = self.text(name_tok);
                let is_wanted = wanted
                    .get(&scope)
                    .is_some_and(|names| names.contains(fn_name))
                    || wanted
                        .get(&None)
                        .is_some_and(|names| names.contains(fn_name));
                def_stack.push((col, at, is_wanted));
                at = stmt_end + 1;
                continue;
            }
            let names = wanted.get(&scope);
            if names.is_none() && !in_wanted_def {
                at = stmt_end + 1;
                continue;
            }
            let word = self.text(at);
            if matches!(word, "if" | "elif" | "else" | "while")
                && let Some(colon) = self.top_colon(at)
            {
                let conditions = self.immediate_conditions(at);
                if !conditions.is_empty()
                    && let Some(body) = self.branch_body(at, colon)
                    && self.body_affects(body.clone(), names, in_wanted_def)
                {
                    let (token, has_import) = self.probe_in_body(body);
                    let import_only =
                        token.is_none() && has_import && !self.is_live_type_checking(at, colon);
                    if token.is_some() || import_only {
                        probes.push(BranchProbe {
                            conditions,
                            token,
                            has_import: import_only,
                        });
                    }
                }
            }
            // Check ternary expressions on statements that assign to a wanted name or return from a wanted def.
            let affects_stmt = (in_wanted_def && (at..stmt_end).any(|t| self.is(t, "return")))
                || names.is_some_and(|names| {
                    self.assigned_target(at, stmt_end)
                        .is_some_and(|(lhs, _)| names.contains(lhs))
                });
            if affects_stmt {
                for tok in at + 1..stmt_end {
                    if !self.is(tok, "if") {
                        continue;
                    }
                    let bracket = self.bracket(tok);
                    let Some(else_tok) = (tok + 1..stmt_end)
                        .find(|other| self.is(*other, "else") && self.bracket(*other) == bracket)
                    else {
                        continue;
                    };
                    let cond = tok + 1..else_tok;
                    if cond.is_empty() {
                        continue;
                    }
                    if let Some(left) = self.probe_ternary_left(at, tok, bracket) {
                        probes.push(BranchProbe {
                            conditions: vec![cond.clone()],
                            token: Some(left),
                            has_import: false,
                        });
                    }
                    if let Some(right) = self.probe_ternary_right(else_tok + 1, stmt_end, bracket) {
                        probes.push(BranchProbe {
                            conditions: vec![cond],
                            token: Some(right),
                            has_import: false,
                        });
                    }
                }
            }
            at = stmt_end + 1;
        }
        probes
    }

    fn is_live_type_checking(&self, header: usize, colon: usize) -> bool {
        if !self.is(header, "if") || colon <= header + 1 {
            return false;
        }
        let (key, negated) = self.condition_key(header + 1..colon);
        !negated && key == ["TYPE_CHECKING"]
    }

    /// Is `token` directly inside a live `if TYPE_CHECKING:` block (which `ty` always evaluates as true)?
    pub fn in_live_type_checking(&self, token: usize) -> bool {
        self.above(token).any(|header| {
            self.top_colon(header)
                .is_some_and(|colon| self.is_live_type_checking(header, colon))
        })
    }

    /// If `stmt_start..stmt_end` is an assignment to `name` or `self.name`, returns `(name, rhs_start)`.
    fn assigned_target(&self, stmt_start: usize, stmt_end: usize) -> Option<(&str, usize)> {
        let sign = (stmt_start..stmt_end).find(|at| {
            self.bracket(*at).is_none()
                && self.kind(*at) == Some(Kind::Sign)
                && self.text(*at).ends_with('=')
                && !matches!(self.text(*at), "==" | "!=" | "<=" | ">=" | ":=" | "->")
        })?;
        if sign <= stmt_start || sign + 1 >= stmt_end {
            return None;
        }
        // `name = ...` or `name: T = ...`
        if self.is_name(stmt_start) && (stmt_start + 1 == sign || self.is(stmt_start + 1, ":")) {
            return Some((self.text(stmt_start), sign + 1));
        }
        // `self.name = ...` or `self.name: T = ...`
        if self.is(stmt_start, "self")
            && self.is(stmt_start + 1, ".")
            && self.is_name(stmt_start + 2)
            && (stmt_start + 3 == sign || self.is(stmt_start + 3, ":"))
        {
            return Some((self.text(stmt_start + 2), sign + 1));
        }
        None
    }

    /// For a simple RHS like `other` or `make(...)` or `await make(...)`, returns the leading name.
    fn rhs_origin_name(&self, rhs_start: usize, stmt_end: usize) -> Option<&str> {
        let start = if self.is(rhs_start, "await") {
            rhs_start + 1
        } else {
            rhs_start
        };
        if start >= stmt_end || !self.is_probe_name(start) {
            return None;
        }
        let next = start + 1;
        if next == stmt_end || self.is(next, "(") {
            Some(self.text(start))
        } else {
            None
        }
    }

    /// Does `body` assign to or import a name in `names`, or contain a `return` when `in_wanted_def`?
    /// Skips nested `def`/`class` bodies.
    fn body_affects(
        &self,
        body: Range<usize>,
        names: Option<&HashSet<&str>>,
        in_wanted_def: bool,
    ) -> bool {
        let Some(first) = (body.clone()).find(|at| self.kind(*at) != Some(Kind::End)) else {
            return false;
        };
        let mut skip_col: Option<u32> = None;
        let mut at = first;
        while at < body.end {
            if self.kind(at) == Some(Kind::End) {
                at += 1;
                continue;
            }
            let stmt_end = self.around(at).end.min(body.end);
            let col = self.column(at);
            if let Some(limit) = skip_col {
                if col > limit {
                    at = stmt_end + 1;
                    continue;
                }
                skip_col = None;
            }
            let word = self.text(at);
            if matches!(word, "def" | "class" | "async") {
                skip_col = Some(col);
                at = stmt_end + 1;
                continue;
            }
            if in_wanted_def && (at..stmt_end).any(|t| self.is(t, "return")) {
                return true;
            }
            if let Some(names) = names {
                if let Some(import) = self.import_at(at) {
                    if import.star
                        || import.names.iter().any(|(parts, alias)| {
                            names.contains(self.text(alias.unwrap_or(parts[0])))
                        })
                    {
                        return true;
                    }
                } else if self
                    .assigned_target(at, stmt_end)
                    .is_some_and(|(lhs, _)| names.contains(lhs))
                {
                    return true;
                }
            }
            at = stmt_end + 1;
        }
        false
    }

    fn top_colon(&self, header: usize) -> Option<usize> {
        let bracket = self.bracket(header);
        self.around(header)
            .find(|at| *at > header && self.is(*at, ":") && self.bracket(*at) == bracket)
    }

    /// Conditions of the immediate `if`/`elif`/`else`/`while` chain ending at `header`.
    fn immediate_conditions(&self, header: usize) -> Vec<Range<usize>> {
        let mut all = Vec::new();
        let mut at = header;
        loop {
            if let Some(colon) = self.top_colon(at)
                && matches!(self.text(at), "if" | "elif" | "while")
                && colon > at + 1
            {
                all.push(at + 1..colon);
            }
            let is_other = matches!(self.text(at), "elif" | "else");
            match self.in_front(at).next().filter(|_| is_other) {
                Some(before) => at = before,
                None => break,
            }
        }
        all
    }

    fn branch_body(&self, header: usize, colon: usize) -> Option<Range<usize>> {
        let stmt_end = self.around(header).end;
        if colon + 1 < stmt_end {
            return Some(colon + 1..stmt_end);
        }
        let start = (colon + 1..self.len()).find(|at| self.kind(*at) != Some(Kind::End))?;
        let col = self.column(header);
        if self.column(start) <= col {
            return None;
        }
        let end = (start + 1..self.len())
            .find(|at| {
                self.kind(*at) != Some(Kind::End)
                    && self.kind(*at - 1) == Some(Kind::End)
                    && self.column(*at) <= col
            })
            .unwrap_or(self.len());
        Some(start..end)
    }

    /// Finds an expression token in a branch body to probe for `Type::Never`, and whether the body contains an import.
    /// Descends into `try`/`except`/`finally`/`with`/`for` blocks, but skips nested `if`/`elif`/`else`/`while`/`match`
    /// (which have their own probes) and `def`/`class` bodies.
    fn probe_in_body(&self, body: Range<usize>) -> (Option<usize>, bool) {
        let mut token = None;
        let mut has_import = false;
        let Some(first) = (body.clone()).find(|at| self.kind(*at) != Some(Kind::End)) else {
            return (None, false);
        };
        let body_col = self.column(first);
        let mut skip_col: Option<u32> = None;
        let mut at = first;
        while at < body.end {
            if self.kind(at) == Some(Kind::End) {
                at += 1;
                continue;
            }
            let stmt_end = self.around(at).end.min(body.end);
            let col = self.column(at);
            if let Some(limit) = skip_col {
                if col > limit {
                    at = stmt_end + 1;
                    continue;
                }
                skip_col = None;
            }
            if col >= body_col {
                let word = self.text(at);
                if matches!(
                    word,
                    "if" | "elif" | "else" | "while" | "match" | "def" | "class" | "async"
                ) {
                    skip_col = Some(col);
                } else if self.import_at(at).is_some() {
                    has_import = true;
                } else if token.is_none() && !is_header_keyword(word) {
                    token = self.probe_in_statement(at..stmt_end);
                }
            }
            at = stmt_end + 1;
        }
        (token, has_import)
    }

    fn probe_in_statement(&self, range: Range<usize>) -> Option<usize> {
        let start = range.start;
        // Prefer the RHS of an assignment or the expression behind `return` / `yield`.
        let rhs_start = (range.clone())
            .find(|at| {
                self.bracket(*at).is_none()
                    && (matches!(self.text(*at), "return" | "yield")
                        || (self.kind(*at) == Some(Kind::Sign)
                            && self.text(*at).ends_with('=')
                            && !matches!(self.text(*at), "==" | "!=" | "<=" | ">=" | ":=" | "->")))
            })
            .map(|at| at + 1);
        let search = rhs_start.unwrap_or(start)..range.end;
        search
            .clone()
            .find(|at| self.is_probe_name(*at))
            .or_else(|| (start..range.end).find(|at| self.is_probe_name(*at)))
    }

    fn probe_ternary_left(
        &self,
        stmt_start: usize,
        if_tok: usize,
        bracket: Option<usize>,
    ) -> Option<usize> {
        let mut start = if_tok;
        while start > stmt_start {
            let prev = start - 1;
            if self.bracket(prev) == bracket
                && matches!(
                    self.text(prev),
                    "=" | "return" | "yield" | "," | ":" | "elif" | "if" | "else"
                )
            {
                break;
            }
            if let Some(open) = bracket
                && prev == open
            {
                break;
            }
            start = prev;
        }
        (start..if_tok).find(|at| self.is_probe_name(*at))
    }

    fn probe_ternary_right(
        &self,
        after_else: usize,
        stmt_end: usize,
        bracket: Option<usize>,
    ) -> Option<usize> {
        let mut end = after_else;
        while end < stmt_end {
            if self.bracket(end) == bracket && matches!(self.text(end), "," | ":" | "else") {
                break;
            }
            if let Some(open) = bracket
                && self.bracket(end) == Some(open)
                && matches!(self.text(end), ")" | "]" | "}")
            {
                break;
            }
            end += 1;
        }
        (after_else..end).find(|at| self.is_probe_name(*at))
    }

    fn is_probe_name(&self, token: usize) -> bool {
        self.is_name(token)
            && !matches!(
                self.text(token),
                "and"
                    | "as"
                    | "assert"
                    | "async"
                    | "await"
                    | "break"
                    | "case"
                    | "class"
                    | "continue"
                    | "def"
                    | "del"
                    | "elif"
                    | "else"
                    | "except"
                    | "False"
                    | "finally"
                    | "for"
                    | "from"
                    | "global"
                    | "if"
                    | "import"
                    | "in"
                    | "is"
                    | "lambda"
                    | "match"
                    | "None"
                    | "nonlocal"
                    | "not"
                    | "or"
                    | "pass"
                    | "raise"
                    | "return"
                    | "True"
                    | "try"
                    | "while"
                    | "with"
                    | "yield"
            )
    }

    /// `(condition_range, is_matcher, is_ternary, statement_start)` for every condition slot in the file.
    fn decision_slots(&self) -> Vec<(Range<usize>, bool, bool, usize)> {
        let mut slots = Vec::new();
        for at in 0..self.len() {
            if self.kind(at) == Some(Kind::End) || (at > 0 && self.kind(at - 1) != Some(Kind::End))
            {
                continue;
            }
            let word = self.text(at);
            if matches!(word, "if" | "elif" | "while" | "match")
                && let Some(colon) = self.top_colon(at)
                && colon > at + 1
            {
                slots.push((at + 1..colon, word == "match", false, at));
            }
            let all = self.around(at);
            for tok in all.clone() {
                if tok == at || !self.is(tok, "if") {
                    continue;
                }
                let bracket = self.bracket(tok);
                if let Some(other) = (tok + 1..all.end)
                    .find(|other| self.is(*other, "else") && self.bracket(*other) == bracket)
                    && other > tok + 1
                {
                    slots.push((tok + 1..other, false, true, at));
                }
            }
        }
        slots
    }

    /// Is this the name of what a statement calls that does nothing else: `exit` in `sys.exit(1)`?
    fn is_only_call(&self, name: usize) -> bool {
        let open = name + 1;
        // `find()(1)` and `all[0](1)` have no such name.
        if !self.is_name(name) || !self.is(open, "(") || !self.is_behind_value(open) {
            return false;
        }
        let start = self.value(open);
        let start = start - usize::from(self.before(start) == "await");
        let is_begin = self.before(start).is_empty() || self.before(start) == ":";
        let mut behind = open + 1..self.len();
        let close = behind.find(|at| self.bracket(*at) == Some(open) && self.is(*at, ")"));
        is_begin
            && close.is_some_and(|close| matches!(self.kind(close + 1), None | Some(Kind::End)))
    }

    /// Is this the whole condition of a loop, as in `while (True):`?
    fn is_endless(&self, condition: usize) -> bool {
        let is_value = match self.kind(condition) {
            Some(Kind::Name | Kind::Text) => !self.is(condition, "not"),
            // Everything else is a sign: `while ():` never runs.
            _ => self
                .text(condition)
                .starts_with(|sign: char| sign.is_ascii_digit()),
        };
        if !is_value {
            return false;
        }
        let mut before = (0..condition).rev();
        let start = before.find(|at| !matches!(self.text(*at), "(" | "not"));
        let mut behind = condition + 1..self.len();
        let end = behind.find(|at| !self.is(*at, ")"));
        start.is_some_and(|at| self.is(at, "while")) && end.is_some_and(|at| self.is(at, ":"))
    }

    /// The conditions that decide whether the program comes to a place: those of the branches and loops around it, and
    /// of the other branches in front of an `elif` or `else`.
    fn conditions(&self, place: usize) -> Vec<Range<usize>> {
        let (branches, matchers) = self.branch_conditions(place);
        branches
            .into_iter()
            .map(|(range, _)| range)
            .chain(matchers)
            .collect()
    }

    /// The signs in the statement of a place that decide which part of a value counts: `and`, `or`, and both words of
    /// `a if b else c`.
    fn choices(&self, place: usize) -> impl Iterator<Item = usize> {
        let all = self.around(place);
        all.clone().skip(1).filter(move |at| match self.text(*at) {
            "and" | "or" | "else" => true,
            "if" => (at + 1..all.end)
                .any(|other| self.is(other, "else") && self.bracket(other) == self.bracket(*at)),
            _ => false,
        })
    }

    /// Does one of these conditions tell what the value is that something is taken from at a place? It does so for `cart` in
    /// `if isinstance(cart, Cart): cart.total`, as long as it gets no new value in between.
    pub fn is_told(&self, place: usize) -> bool {
        let place = self.typed(place);
        let value = self.value(place.saturating_sub(1));
        // Somebody can still be writing the value in front of the dot.
        if self.before(place) != "." || value + 1 >= place {
            return false;
        }
        let text = |start, end| &self.source.as_str()[self.range(start).start..self.range(end).end];
        let own = text(value, place - 2);
        let is_new = |since: usize| {
            let mut front = self.in_front(place).take_while(|at| *at > since);
            front.any(|at| {
                let sign = at + place - 1 - value;
                self.is(sign, "=") && text(at, sign - 1) == own
            })
        };
        let is_class = |name: usize| {
            let mut around = iter::successors(self.bracket(name), |open| self.bracket(*open));
            around.any(|open| {
                matches!(self.before(open), "isinstance" | "issubclass") && name > open + 1
            })
        };
        let mut parts = self.conditions(place);
        if self.choices(place).next().is_some() {
            let all = self.around(place);
            parts.extend([all.start..value, place + 1..all.end]);
        }
        let mut begins = parts.into_iter().flatten();
        begins.any(|begin| {
            if !self.is_name(begin) || self.before(begin) == "." || is_class(begin) {
                return false;
            }
            let mut end = begin;
            while self.is(end + 1, ".") && self.is_name(end + 2) {
                end += 2;
            }
            let rest = own.strip_prefix(text(begin, end));
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[', '(']))
                && !is_new(begin)
        })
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
        if star {
            all.end = at + 1;
        }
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
    sound: bool,
}

/// A name that nobody knows, with so many letters. The spaces behind it change nothing.
fn unknown(length: usize) -> String {
    format!("{:length$}", "O")
}

fn is_header_keyword(word: &str) -> bool {
    matches!(
        word,
        "if" | "elif"
            | "else"
            | "for"
            | "while"
            | "with"
            | "try"
            | "except"
            | "finally"
            | "match"
            | "case"
            | "def"
            | "class"
            | "async"
            | "pass"
    )
}

/// Replaces a condition span with `1`, `0`, or `O` in the same byte length, preserving newlines and brackets.
fn mark(source: &str, span: Range<usize>, truth: Option<bool>) -> String {
    let original = &source[span];
    let is_long = original.contains('\n');
    let mut gone: Vec<u8> = original
        .bytes()
        .map(|byte| if byte == b'\n' { byte } else { b' ' })
        .collect();
    let ch = match truth {
        Some(true) => b'1',
        Some(false) => b'0',
        None => b'O',
    };
    if let [first, middle @ .., last] = &mut gone[..]
        && is_long
        && *first == b' '
        && *last == b' '
        && let Some(slot) = middle.iter_mut().find(|byte| **byte == b' ')
    {
        (*first, *last) = (b'(', b')');
        *slot = ch;
    } else if let Some(slot) = gone.iter_mut().find(|byte| **byte == b' ') {
        *slot = ch;
    }
    String::from_utf8(gone).expect("these are letters")
}

/// `$` and the like belong to no name in Python.
pub fn in_name(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// The name that begins at this place of a text.
pub fn name_at(text: &str, offset: usize) -> &str {
    let mut names = text[offset..].split(|c| !in_name(c));
    names.next().unwrap_or_default()
}

impl<'t> Reader<'t> {
    fn new(text: &'t str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            at: 0,
            all: Vec::new(),
            brackets: Vec::new(),
            frames: Vec::new(),
            sound: true,
        }
    }

    /// Every line with the word `import`, with the lines that brackets and backslashes join to it.
    fn read_imports(&mut self) {
        let text = self.text;
        for (at, word) in text.match_indices("import") {
            let is_part =
                text[..at].ends_with(in_name) || text[at + word.len()..].starts_with(in_name);
            if is_part || at < self.at {
                continue;
            }
            let mut start = at;
            loop {
                start = text[..start].rfind(['\n', '\r']).map_or(0, |end| end + 1);
                let before = text[..start].trim_end_matches(['\n', '\r']);
                if start == 0 || !before.ends_with('\\') {
                    break;
                }
                start = before.len();
            }
            self.at = self.at.max(start);
            while self.at <= at {
                self.statement();
            }
        }
    }

    /// Up to the end of a statement, or to a text: there is none in an import.
    fn statement(&mut self) {
        let before = self.all.len();
        while self.at < self.bytes.len() {
            // The letters of a prefix can stand in front of it.
            let letters = self.name_length();
            if matches!(self.peek(letters), b'"' | b'\'') {
                self.at += letters;
                self.brackets.clear();
                self.push(Kind::End, 1);
            } else {
                self.code();
            }
            if self.all.len() > before
                && self.all.last().is_some_and(|last| last.kind() == Kind::End)
            {
                break;
            }
        }
        self.brackets.clear();
    }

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
        self.sound &= self.frames.is_empty();
    }

    fn peek(&self, ahead: usize) -> u8 {
        self.bytes.get(self.at + ahead).copied().unwrap_or_default()
    }

    fn push(&mut self, kind: Kind, length: usize) {
        let small = |offset: usize| u32::try_from(offset).expect("a text has less than 4 GiB");
        self.all.push(Token::new(
            kind,
            small(self.at),
            small(self.at + length),
            self.brackets.last().copied(),
        ));
        self.at += length;
    }

    /// One token of code, or what stands between two of them.
    fn code(&mut self) {
        let byte = self.peek(0);
        match byte {
            b'\n' | b'\r' | b';' => {
                let ends = self.brackets.is_empty() && !self.all.is_empty();
                if ends && self.all.last().is_some_and(|last| last.kind() != Kind::End) {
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
                self.sound &= matching + 1 == self.brackets.len();
                let bracket = self.brackets[matching];
                self.brackets.truncate(matching + 1);
                // The closing one knows its counterpart.
                self.push(Kind::Sign, 1);
                self.brackets.truncate(matching);
                if field == Some(bracket) {
                    self.frames.pop();
                }
            }
            None => {
                self.sound = false;
                self.push(Kind::Sign, 1);
            }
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
                Some(b'\n' | b'\r') if !long => {
                    self.sound = false;
                    break;
                }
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
                None => {
                    self.sound = false;
                    break;
                }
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
            (b'\n' | b'\r', _) if !long => {
                self.sound = false;
                self.frames.pop();
            }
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
        self.sound = false;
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
    fn token_kinds_and_enclosing_brackets_fit_in_one_word() {
        assert_eq!(std::mem::size_of::<Token>(), 12);
        let end = 512 * 1024 * 1024;
        for kind in [Kind::Name, Kind::Text, Kind::Sign, Kind::End] {
            for bracket in [None, Some(0), Some(end - 2)] {
                let token = Token::new(kind, end - 1, end, bracket);
                assert_eq!(token.kind(), kind);
                assert_eq!(token.within(), bracket.map(|at| at as usize));
            }
        }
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
        for text in ["a = 'b\nc", "'''a\n", "'\\"] {
            assert!(!Tokens::of(text).is_sound(), "{text}");
        }
        assert_eq!(tokens("'\\\n' \"\\é\""), ["'\\\n'", "\"\\é\""]);
        assert!(Tokens::of("'\\\n' \"\\é\"").is_sound());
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
        for text in [r#"f"{a}""#, "f'{a=}'", "f'{a:{b}}'", "F'''{a}'''"] {
            assert!(Tokens::of(text).is_sound(), "{text}");
        }
    }

    #[test]
    fn a_template_that_is_not_closed() {
        for text in ["f'{a:x'\nb", "f'{a:x\nb", "f'a\nb"] {
            let tokens = Tokens::of(text);
            assert!(!tokens.is_sound(), "{text}");
            assert_eq!(tokens.text(tokens.len() - 1), "b", "{text}");
            assert_eq!(tokens.bracket(tokens.len() - 1), None, "{text}");
        }
        assert!(!Tokens::of("f'{a'").is_sound());
        assert!(!Tokens::of("f'{(a}' + b").is_sound());
        assert_eq!(tokens("f'{(a}' + b").join(" "), "{ ( a } + b");
    }

    #[test]
    fn brackets_that_do_not_match() {
        for text in ["([a) b", "a) b", "(a]) b"] {
            let tokens = Tokens::of(text);
            assert!(!tokens.is_sound(), "{text}");
            assert_eq!(tokens.bracket(tokens.len() - 1), None, "{text}");
        }
        assert!(!Tokens::of("f(a").is_sound());
        assert!(Tokens::of("f(a)[b]").is_sound());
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
            roles("def total(*total: *total, **a: total): ..."),
            [Declared, Parameter, Name, Name]
        );
        assert_eq!(
            roles("f(lambda a, total=1, *b: total, total=2)"),
            [Name, Name, Argument]
        );
        assert_eq!(
            roles("f(lambda a=lambda: 1, total=2: total, total=3)"),
            [Name, Name, Argument]
        );
        assert_eq!(
            roles("def f(a: int = lambda b, total: total, total=1): ..."),
            [Name, Name, Parameter]
        );
        assert_eq!(
            roles("def f(a=lambda b=lambda: 1, **total: total, *total: int): ..."),
            [Name, Name, Parameter]
        );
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

    /// For each `total` behind the import: does the file bind the name at another place as well?
    #[test]
    fn names_that_are_bound_once_more() {
        for (text, expected) in [
            ("total()", vec![false, false]),
            ("if b: from c import d as total\ntotal()", vec![true; 3]),
            ("def total(): ...\ntotal()", vec![true, false, true]),
            ("total = total", vec![true, false, true]),
            ("total: int", vec![true, false]),
            ("total = 1\ntotal = 2", vec![true; 3]),
            // An argument, an attribute, a key, and types.
            ("f(total=total)\nx.total = {total: 1}", vec![false; 5]),
            ("x: total = 1\ndef f(x: total = 1): ...", vec![false; 3]),
        ] {
            let text = format!("from a import total\n{text}");
            let tokens = Tokens::of(&text);
            let bound = tokens.bound("total");
            let places = text.match_indices("total");
            let is_elsewhere = places.map(|(at, _)| bound.is_elsewhere(tokens.at(at).unwrap()));
            assert_eq!(Vec::from_iter(is_elsewhere), expected, "{text}");
        }
        let tokens = Tokens::of("total = 1\ntotal = 2");
        assert!(!tokens.bound("total").is_elsewhere(0), "no import");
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

    /// The imports of a text as they are written.
    fn written(tokens: &Tokens) -> Vec<&str> {
        let text = tokens.source().as_str();
        let imports = tokens.imports().iter().map(|import| {
            let last = tokens.range(import.all.end - 1);
            &text[tokens.range(import.all.start).start..last.end]
        });
        imports.collect()
    }

    /// A quick look sees every import, and in a text it can see one where there is none.
    #[test]
    fn only_the_imports() {
        for (text, imports) in [
            (
                "import a\nb = 1\nfrom c import d",
                &["import a", "from c import d"][..],
            ),
            (
                "x = 1; import a; y = 2\r\n  import b",
                &["import a", "import b"],
            ),
            (
                "if a: from . import b\nelse: import c",
                &["from . import b", "import c"],
            ),
            (
                "from a import (  # it's one\n    b as c,\n    d,\n)\nimport e",
                &[
                    "from a import (  # it's one\n    b as c,\n    d",
                    "import e",
                ],
            ),
            (
                "from a \\\n  import b, \\\n  c\nimport d",
                &["from a \\\n  import b, \\\n  c", "import d"],
            ),
            (
                "'''a'''; import b\nx = rb'''c\n'''; import d",
                &["import b", "import d"],
            ),
            ("f(a, 'b'); import c", &["import c"]),
            ("reimport = a.imports\nimportant = 1", &[]),
            ("'''\nimport a from b\n'''", &["import a"]),
        ] {
            let source = Arc::new(SourceText::new(text));
            assert_eq!(written(&Tokens::of_imports(&source)), imports, "{text}");
        }
    }

    #[test]
    fn the_names_in_front_of_a_name() {
        let chain = |text: &str| {
            let tokens = Tokens::of(text);
            let chain = tokens.chain(tokens.len() - 2);
            let chain: Vec<_> = chain.iter().map(|name| tokens.text(*name)).collect();
            chain.join(" ")
        };
        assert_eq!(chain("x = a.b.c.total"), "c b a");
        assert_eq!(chain("a.total"), "a");
        assert_eq!(chain("a().b.total"), "");
        assert_eq!(chain("'a'.total"), "");
        assert_eq!(chain("a[0].total"), "");
    }

    /// The token that the first text `total` in this code belongs to.
    fn total(tokens: &Tokens) -> usize {
        let offset = tokens.source().as_str().find("total").unwrap();
        tokens.at(offset).unwrap()
    }

    #[test]
    fn what_gets_an_argument() {
        for (text, called, in_pattern) in [
            ("pool.submit(make, total=1)", "submit", false),
            ("Box[int](total=1)", "Box", false),
            ("make()(total=1)", "", false),
            ("case Cart(total=1): ...", "Cart", true),
            ("case [a.Cart(total=1), *_] if b: ...", "Cart", true),
            ("case _ if make(total=1): ...", "make", false),
            ("case Cart(): make(total=1)", "make", false),
            ("case(total=1)", "case", false),
            ("case(total=1) if a else b", "case", false),
            ("case = Cart(total=1)", "Cart", false),
            ("case = Cart(total=1) if a else b", "Cart", false),
            ("case: Cart = Cart(total=1)", "Cart", false),
            ("case.run(total=1)", "run", false),
        ] {
            let tokens = Tokens::of(text);
            let token = total(&tokens);
            let name = tokens.called(token).map_or("", |name| tokens.text(name));
            assert_eq!(
                (name, tokens.in_pattern(token)),
                (called, in_pattern),
                "{text}"
            );
        }
    }

    #[test]
    fn the_value_that_something_is_taken_from() {
        for (text, value) in [
            ("a.cart.total", "cart"),
            ("cart().total", ""),
            ("a.cart['total']", "cart"),
            ("cart()['total']", ""),
            ("a, ['total']", ""),
            ("a.cart.get('total')", "cart"),
            ("cart().get('total')", ""),
            ("getattr(a.cart, 'total', None)", "cart"),
            ("getattr(cart(), 'total')", ""),
            ("replace(cart, size=2, total=1)", "cart"),
            ("replace(a + cart, total=1)", ""),
            ("attrgetter('total')", ""),
            ("operator.attrgetter('total')(cart)", ""),
            ("operator.attrgetter(first, 'total')(cart)", ""),
            ("operator.methodcaller('total')(cart)", ""),
            ("{'total': 1}", ""),
        ] {
            let tokens = Tokens::of(text);
            let subject = tokens.subject(total(&tokens));
            assert_eq!(
                subject.map_or("", |name| tokens.text(name)),
                value,
                "{text}"
            );
        }
    }

    #[test]
    fn what_is_around_a_place() {
        let text = "@first(1)\n@second\nasync def a(\n  one,\n): ...\n\
                    class B[T](Base, two=2):\n  if x:\n    @third\n    def c(self):\n      three\n\
                    \x20   four\n  class D:\n    def e(self): five\n  six\nseven(eight=8)\n";
        let tokens = Tokens::of(text);
        let at = |name: &str| tokens.at(text.find(name).unwrap()).unwrap();
        let class = |name| {
            let class = tokens.class_around(at(name));
            class.map_or("", |class| tokens.text(class))
        };
        assert_eq!(
            ["one", "B[", "three", "four", "five", "six", "seven"].map(class),
            ["", "", "B", "B", "D", "B", ""]
        );
        let decorators = |name| {
            let all = tokens.decorators(at(name)).filter(|at| tokens.is_name(*at));
            all.map(|at| tokens.text(at)).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(
            ["a(", "c(", "D:"].map(decorators),
            ["first second", "third", ""]
        );
        let has_bases = |name| tokens.has_bases(tokens.bracket(at(name)).unwrap());
        assert_eq!(
            ["one", "two", "self", "eight"].map(has_bases),
            [false, true, false, false]
        );
        assert_eq!(tokens.text(tokens.statement(at("one"))), "async");
    }

    #[test]
    fn what_a_class_is_made_from() {
        for (text, expected) in [
            ("class A: x = B(C)", ""),
            ("class A(): ...", ""),
            ("class A(\n  B,  # C\n  c.D\n): ...", "B D"),
            ("class A[T: (int, str)](B[T], c.D[int, T],): ...", "B D"),
            ("class A(B, metaclass=c.D, total=False, **more): ...", "B"),
            (
                "class A(make(B), *all, B if c else D, b[0].C, B): ...",
                "? ? ? ? B",
            ),
        ] {
            let tokens = Tokens::of(text);
            let bases = tokens.bases(1).into_iter();
            let bases: Vec<_> = bases
                .map(|name| name.map_or("?", |name| tokens.text(name)))
                .collect();
            assert_eq!(bases.join(" "), expected, "{text}");
        }
    }

    #[test]
    fn a_class_with_everything_in_it() {
        let text = "@first\nclass A(\n  one,\n):\n  '''\ntwo\n'''\n# three\n  four; five\n\n  class B: six\n\n\
                    \x20 seven\neight\nclass C: nine; ten\n";
        for text in [text.to_owned(), text.replace('\n', "\r\n")] {
            let tokens = Tokens::of(&text);
            let (a, b, c) = ("class A(", "class B", "class C");
            let at = |name: &str| text.find(name).unwrap();
            for (name, begin, end) in [
                (a, at(a), at("eight")),
                (b, at("  class B"), at("  seven")),
                (c, at(c), text.len()),
            ] {
                let token = tokens.at(at(name) + "class ".len()).unwrap();
                assert_eq!(tokens.block(token), &text[begin..end]);
            }
        }
    }

    #[test]
    fn plugins_of_pytest() {
        for (text, plugins) in [
            ("pytest_plugins = 'a.b'\n", vec![vec!["a", "b"]]),
            (
                "pytest_plugins = 'a, b.c'\n",
                vec![vec!["a"], vec!["b", "c"]],
            ),
            (
                "import a\npytest_plugins: list[str] = [\n    'a.b',  # one\n    \"c\",\n]\nd = 'e'\n",
                vec![vec!["a", "b"], vec!["c"]],
            ),
            ("a = pytest_plugins\nb = 'c'\n", vec![]),
        ] {
            assert_eq!(Tokens::of(text).plugins(), plugins, "{text}");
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

    /// Where the first of these names stands.
    fn first(tokens: &Tokens, name: &str) -> usize {
        let mut all = 0..tokens.len();
        all.find(|at| tokens.is(*at, name)).unwrap()
    }

    #[test]
    fn code_that_runs_to_its_end() {
        let text = "def f(a):\n  if a: return\n  assert a, 'b'\n  raise A(a) from a\n  raise\n\
                    \x20 for b in a: continue; return a\n  from a import returned\n  yield from a\n\
                    \x20 while True: a(); break\n  while (not 1): await a.b(c())\n\
                    \x20 while a > 1: a.b(1).c\n  a(b, last=1)\n";
        let expected = "def f(a):\n  if a: pass  \n  __ =   a, 'b'\n  __ =  A(a) or   a\n  pass \n\
                        \x20 for b in a: pass    ; __ =   a\n  from a import returned\n  yield from a\n\
                        \x20 while O   : O(); pass \n  while (not O): await a.O(c())\n\
                        \x20 while a > 1: a.b(1).c\n  a(b, last=1)\n";
        let tokens = Tokens::of(text);
        assert_eq!(
            tokens.without_exits(text, &[first(&tokens, "last")]),
            expected
        );
        // There is no name for what is called, and an empty tuple is no endless loop.
        for text in [
            "a()(1)\nlast",
            "a[0](1)\nlast",
            "(a)(1)\nlast",
            "'a'(1)\nlast",
            "while ():\n  a\nlast",
            "while not ():\n  a\nlast",
            "while :\n  a\nlast",
        ] {
            let tokens = Tokens::of(text);
            assert_eq!(tokens.without_exits(text, &[first(&tokens, "last")]), text);
        }
    }

    #[test]
    fn control_flow_headers_are_not_type_annotations() {
        let check = |body: &str, expected: bool| {
            let text = format!(
                "from __future__ import annotations\ntotal = 1\nclass Cart:\n{body}\n    total = 2\n"
            );
            let tokens = Tokens::of(&text);
            let class_start = text.find("class Cart:").unwrap();
            let used_offset = class_start + text[class_start..].find("total").unwrap();
            let defined_offset = text.rfind("total = 2").unwrap();
            let used = tokens.at(used_offset).unwrap();
            let defined = tokens.at(defined_offset).unwrap();
            assert_eq!(tokens.is_of_module(used, &[defined]), expected, "{body}");
        };
        for line in [
            "    if flag: print(total)",
            "    if a:\n        pass\n    elif flag: print(total)",
            "    if a:\n        pass\n    else: print(total)",
            "    for x in items: print(total)",
            "    while flag: print(total)",
            "    with ctx: print(total)",
            "    try: print(total)\n    except Exception: pass",
            "    try: pass\n    except Exception: print(total)",
            "    try: pass\n    finally: print(total)",
            "    f = lambda x: total",
        ] {
            check(line, true);
        }
        // Genuine annotations in a class body are deferred under `from __future__ import annotations`.
        for line in [
            "    x: total",
            "    x: list[total] = []",
            "    if flag: x: total",
        ] {
            check(line, false);
        }
    }

    /// Nobody comes to what stands there, as long as nobody asks for it.
    #[test]
    fn code_behind_an_exit() {
        let text =
            "with a:\n  return\n  b = 1\nwith a:\n  exit(1)\n  c = 1\nwith a:\n  exit(1)\nd\n";
        let tokens = Tokens::of(text);
        let behind_all = text.replace("exit(1)\nd", "O   (1)\nd");
        assert_eq!(
            tokens.without_exits(text, &[first(&tokens, "d")]),
            behind_all
        );
        let both = behind_all.replace("return", "pass  ");
        let places = ["b", "d"].map(|name| first(&tokens, name));
        assert_eq!(tokens.without_exits(text, &places), both);
    }

    #[test]
    fn code_without_its_conditions() {
        let text = "if a: b\nif a:\n  b\nelif (a and\n  b):\n  c\nelse:\n  while a > 1:\n    \
                    match a, b:\n      case 1: a.last if a else b or c\n";
        let expected = "if 0: b\nif 0:\n  b\nelif (0    \n   ):\n  c\nelse:\n  while 1    :\n    \
                        match O   :\n      case 1: a.last |  a |    b |  c\n";
        let tokens = Tokens::of(text);
        assert_eq!(
            tokens.without_conditions(text, &[first(&tokens, "last")], &[]),
            expected
        );
        for text in [
            "if : a.last",
            "while :\n  a.last",
            "match :\n  case 1: a.last",
            "if :\n  b\nelif :\n  a.last",
        ] {
            let tokens = Tokens::of(text);
            assert_eq!(
                tokens.without_conditions(text, &[first(&tokens, "last")], &[]),
                text
            );
        }
    }

    #[test]
    fn values_that_a_condition_tells_about() {
        let is_told = |text: &str| {
            let tokens = Tokens::of(text);
            tokens.is_told(first(&tokens, "last"))
        };
        for text in [
            "if a: a.last",
            "if b(a, 1):\n  if c: a.last",
            "if a is None:\n  b\nelse:\n  a.last",
            "if a.b: a.b[0].last",
            "a and a.last",
            "a.last if a else b",
            "if a: a.b(last=1)",
            "if isinstance(a, B):\n  if b:\n    a = B()\n  a.last",
        ] {
            assert!(is_told(text), "{text}");
        }
        for text in [
            "if a: b\na.last",
            "if b: a.last",
            "if b.a: a.last",
            "if a.b: a.last",
            "if ab: a.last",
            "if isinstance(b, (a, c)): a().last",
            "if a.b is None:\n  a.b = B()\n  if c: a.b.last",
            "if a: last",
            ".last",
            "if a: .last",
            "if a: a..last",
            "if : a.last",
        ] {
            assert!(!is_told(text), "{text}");
        }
    }

    /// Somebody can be in the middle of writing it. Then every line and every asked name still stays where it is, and
    /// brackets that match do so afterwards.
    #[test]
    fn broken_code_that_runs_to_its_end() {
        const WORDS: [&str; 6] = ["if", "elif", "else", "while", "not", "return"];
        let signs = [
            "exit", ".", ":", "(", ")", "()", "[", "]", "'a'", "\n", "\n  ",
        ];
        let mut texts = vec![String::new()];
        for _ in 0..4 {
            let pieces = signs.iter().copied().chain(WORDS);
            let pieces: Vec<_> = pieces.map(|piece| format!("{piece} ")).collect();
            let longer = texts
                .iter()
                .flat_map(|text| pieces.iter().map(move |piece| format!("{text}{piece}")));
            texts = longer.collect();
        }
        for text in texts {
            let tokens = Tokens::of(&text);
            let lines = |text: &str| Vec::from_iter(text.match_indices('\n').map(|(at, _)| at));
            for place in 0..tokens.len() {
                tokens.is_told(place);
                let is_asked = !WORDS.contains(&tokens.text(place));
                for other in [
                    tokens.without_exits(&text, &[place]),
                    tokens.without_conditions(&text, &[place], &[]),
                ] {
                    assert_eq!(other.len(), text.len(), "{text:?} {place}");
                    assert_eq!(lines(&other), lines(&text), "{text:?} {place}");
                    let name = &other[tokens.range(place)];
                    assert!(
                        !is_asked || name == &text[tokens.range(place)],
                        "{text:?} {place}"
                    );
                    let is_sound = Tokens::of(&other).is_sound();
                    assert!(!tokens.is_sound() || is_sound, "{text:?} {place}");
                }
            }
        }
    }

    /// Ordinary `if` statements and live `if TYPE_CHECKING:` blocks produce no relevant probes for unrelated receivers.
    #[test]
    fn relevant_probes_skip_ordinary_code_and_live_type_checking() {
        let text = "\
from typing import TYPE_CHECKING
if TYPE_CHECKING:
    from shop import Cart

def unrelated(flag):
    if flag:
        x = 1
    else:
        x = 2
    return x

def handler(data, flag):
    if flag:
        y = 1
    return data.get('k')
";
        let tokens = Tokens::of(text);
        let data = first(&tokens, "data");
        let scope = tokens.enclosing_def(data);
        let expanded = tokens.expand_targets(&[(scope, "data".to_owned())], true);
        assert!(tokens.relevant_branch_probes(&expanded).is_empty());
        assert!(tokens.branch_probes().iter().all(|p| !p.has_import));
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
}
