//! What in a file depends on some of its imports, as far as the text tells it.
//!
//! A value has its type from the statement that gives it its name, and that one has it from others. So a name is in
//! doubt when a statement that gives it has one in doubt, wherever both of them stand. Conditions count as well: they
//! narrow types, and decide which of two statements holds. A function with a declared return type can keep an import
//! local. Otherwise even two names in different functions can count for each other.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::iter;
use std::ops::Range;
use std::rc::Rc;
use std::sync::LazyLock;

use oma_code_core::{ProjectPath, Unread};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::files::Files;
use crate::fixtures::asking;
use crate::scopes::keeping;
use crate::tokens::{Import, Kind, Role, Tokens, in_name};
use crate::ty::Spot;
use crate::walk::{Reason, Unsure};

/// What is in doubt in some files.
pub struct Doubts(HashMap<ProjectPath, (Rc<Tokens>, Influence)>);

impl Doubts {
    pub fn new(files: &Files, unsure: &HashMap<ProjectPath, Unsure>) -> Result<Self, Unread> {
        let all = unsure.iter().map(|(path, unsure)| {
            let tokens = files.tokens(path)?;
            let influence = Influence::new(&tokens, unsure);
            Ok((path.clone(), (tokens, influence)))
        });
        Ok(Self(all.collect::<Result<_, _>>()?))
    }

    /// Why the name at this place can mean something else than `ty` says.
    pub fn at(&self, spot: &Spot) -> Option<&Reason> {
        let (tokens, influence) = self.0.get(&spot.path)?;
        influence.at(tokens, tokens.at(spot.offset)?)
    }
}

#[derive(Debug, Default)]
struct Influence {
    /// Why something is in doubt.
    why: Vec<Reason>,
    /// The number of the reason for what pytest gives to a test or a fixture.
    fixtures: Option<usize>,
    /// The same for the imports, by their first tokens, and for the names that they give.
    imports: HashMap<usize, usize>,
    given: HashMap<String, usize>,
    /// And for every name that can stand for a value with such a type, also behind a dot.
    names: HashMap<String, usize>,
    /// Classes with a base in doubt: whatever comes from `self` is in doubt there.
    classes: Vec<(Range<usize>, usize)>,
    /// Where the first star import stands, and what is in doubt as long as the program has not come to it.
    before: Option<(usize, Box<Self>)>,
    /// Functions that keep for themselves what an import in them gives, and what is in doubt in there.
    kept: Vec<(Range<usize>, Self)>,
}

/// Without the brackets around it, a part of the file up to the end of a line or to `;`.
struct Statement<'t> {
    tokens: Range<usize>,
    /// The first word, without `async`.
    first: &'t str,
    /// How far to the right it begins, and the number of the one in whose block it stands.
    column: u32,
    around: Option<usize>,
    /// The words in it, also those in short texts.
    words: HashSet<&'t str>,
}

pub const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];
/// Every file has them without an import.
static BUILTINS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    "ArithmeticError AssertionError AttributeError BaseException BaseExceptionGroup \
    BlockingIOError BrokenPipeError BufferError BytesWarning ChildProcessError \
    ConnectionAbortedError ConnectionError ConnectionRefusedError ConnectionResetError \
    DeprecationWarning EOFError Ellipsis EncodingWarning EnvironmentError Exception \
    ExceptionGroup FileExistsError FileNotFoundError FloatingPointError FutureWarning \
    GeneratorExit IOError ImportError ImportWarning IndentationError IndexError InterruptedError \
    IsADirectoryError KeyError KeyboardInterrupt LookupError MemoryError ModuleNotFoundError \
    NameError NotADirectoryError NotImplemented NotImplementedError OSError OverflowError \
    PendingDeprecationWarning PermissionError ProcessLookupError PythonFinalizationError \
    RecursionError ReferenceError ResourceWarning RuntimeError RuntimeWarning StopAsyncIteration \
    StopIteration SyntaxError SyntaxWarning SystemError SystemExit TabError TimeoutError \
    TypeError UnboundLocalError UnicodeDecodeError UnicodeEncodeError UnicodeError \
    UnicodeTranslateError UnicodeWarning UserWarning ValueError Warning WindowsError \
    ZeroDivisionError abs aiter all anext any ascii bin bool breakpoint bytearray bytes callable \
    chr classmethod compile complex copyright credits delattr dict dir divmod enumerate eval exec \
    exit filter float format frozenset getattr globals hasattr hash help hex id input int \
    isinstance issubclass iter len license list locals map max memoryview min next object oct \
    open ord pow print property quit range repr reversed round set setattr slice sorted \
    staticmethod str sum super tuple type vars zip"
        .split(' ')
        .collect()
});
/// Does every file have this name without an import?
pub fn is_builtin(name: &str) -> bool {
    BUILTINS.contains(name)
}

/// They begin a line that goes on behind a colon.
const HEADS: [&str; 14] = [
    "if", "elif", "else", "while", "for", "with", "try", "except", "finally", "def", "class",
    "match", "case", "lambda",
];
/// What stands in their lines says more about the type of its names.
const CONDITIONS: [&str; 6] = ["if", "elif", "while", "assert", "match", "case"];
const SELF: [&str; 3] = ["self", "cls", "super"];
/// A longer text is no type and names no attribute.
const LONG: usize = 200;

/// The names that an import gives.
fn given<'t>(tokens: &'t Tokens, import: &Import) -> impl Iterator<Item = &'t str> {
    let names = import.names.iter();
    names.map(|(parts, alias)| tokens.text(alias.unwrap_or(parts[0])))
}

/// The words of a text that can be names.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| !in_name(c)).filter(|word| !word.is_empty())
}

/// The word of a token, or those of a text that can be a type or name an attribute.
fn known_words(tokens: &Tokens, token: usize) -> Vec<&str> {
    match tokens.kind(token) {
        Some(Kind::Name) => vec![tokens.text(token)],
        Some(Kind::Text) => {
            let content = &tokens.source().as_str()[tokens.content(token)];
            words(content).filter(|_| content.len() < LONG).collect()
        }
        _ => vec![],
    }
}

fn is_parameter(tokens: &Tokens, token: usize) -> bool {
    tokens.kind(token) == Some(Kind::Name) && tokens.role_of(token) == Role::Parameter
}

/// Does pytest give this parameter its value?
fn is_request(tokens: &Tokens, token: usize) -> bool {
    is_parameter(tokens, token) && asking(tokens, token).is_some()
}

impl Influence {
    fn new(tokens: &Tokens, unsure: &Unsure) -> Self {
        let reader = OnceCell::new();
        let of = |unsure: &Unsure, inside| Self::of(tokens, unsure, &reader, &inside);
        let (mut others, mut kept) = (Unsure::new(), BTreeMap::<_, (_, Unsure)>::new());
        for (begin, why) in unsure {
            let import = begin.and_then(|begin| tokens.at(begin));
            let all = match import.and_then(|import| keeping(tokens, import)) {
                Some(body) => &mut kept.entry(body.start).or_insert((body.end, vec![])).1,
                None => &mut others,
            };
            all.push((*begin, why.clone()));
        }
        let unsure = &others;
        let mut all = of(unsure, 0..tokens.len());
        let kept = kept.into_iter();
        let kept = kept.map(|(start, (end, unsure))| (start..end, of(&unsure, start..end)));
        all.kept.extend(kept);
        let import = |begin: Option<usize>| tokens.import_from(begin?);
        let is_star = |begin: &Option<usize>| import(*begin).is_some_and(|import| import.star);
        let stars = unsure.iter().filter(|(begin, _)| is_star(begin));
        let first = stars
            .filter_map(|(begin, _)| Some(import(*begin)?.all.start))
            .min();
        // In a loop it comes back to what stands above.
        let is_loop = |at: usize| ["for", "while"].contains(&tokens.text(at));
        if let Some(star) = first.filter(|star| !tokens.above(*star).any(is_loop)) {
            let others = unsure.iter().filter(|(begin, _)| !is_star(begin));
            let others = of(&others.cloned().collect(), 0..tokens.len());
            all.before = Some((star, Box::new(others)));
        }
        all
    }

    /// The same as far as a part of the file says it.
    fn of<'t>(
        tokens: &'t Tokens,
        unsure: &Unsure,
        reader: &OnceCell<Reader<'t>>,
        inside: &Range<usize>,
    ) -> Self {
        let mut all = Self::default();
        let mut loaded = Vec::new();
        for (number, (begin, why)) in unsure.iter().enumerate() {
            all.why.push(why.clone());
            let Some(begin) = *begin else {
                all.fixtures.get_or_insert(number);
                continue;
            };
            // Some are only words in a text. Others are the argument of a call that gives back the module.
            let Some(import) = tokens.import_from(begin) else {
                if tokens.is_import(begin) {
                    let names = tokens.loaders().into_iter();
                    loaded.extend(names.map(|name| (name.to_owned(), number)));
                }
                continue;
            };
            all.imports.entry(import.all.start).or_insert(number);
            let names = if import.star {
                let reader = reader.get_or_init(|| Reader::new(tokens));
                reader.starred(import)
            } else {
                given(tokens, import).collect()
            };
            for name in names {
                all.given.entry(name.to_owned()).or_insert(number);
            }
        }
        if let Some(number) = all.fixtures {
            for token in (0..tokens.len()).filter(|token| is_request(tokens, *token)) {
                let name = tokens.text(token).to_owned();
                all.given.entry(name).or_insert(number);
            }
        }
        if !all.given.is_empty() || !loaded.is_empty() {
            let reader = reader.get_or_init(|| Reader::new(tokens));
            reader.spread(&mut all, loaded, inside);
        }
        all
    }

    /// Why this can mean something else.
    fn at(&self, tokens: &Tokens, token: usize) -> Option<&Reason> {
        let own = match &self.before {
            Some((star, before)) if token < *star && tokens.runs_at_once(token) => {
                before.at(tokens, token)
            }
            _ => self.on(tokens, token).map(|number| &self.why[number]),
        };
        let mut kept = self
            .kept
            .iter()
            .filter(|(function, _)| function.contains(&token));
        own.or_else(|| kept.find_map(|(_, kept)| kept.at(tokens, token)))
    }

    /// The number of the reason for it.
    fn on(&self, tokens: &Tokens, token: usize) -> Option<usize> {
        if let Some(import) = tokens.import_at(token) {
            return self.imports.get(&import.all.start).copied();
        }
        if tokens.kind(token) == Some(Kind::Text) {
            let content = &tokens.source().as_str()[tokens.content(token)];
            let given = words(content).find_map(|word| self.given.get(word));
            return given
                .copied()
                .or(self.fixtures)
                .or_else(|| self.among(tokens, tokens.around(token), token));
        }
        match tokens.role_of(token) {
            // A call also leads to what makes the object.
            Role::Name if tokens.is(token + 1, "(") => self.among(tokens, token..token + 1, token),
            Role::Name => self.given.get(tokens.text(token)).copied(),
            Role::Attribute => {
                let value = tokens.value(token - 1)..token - 1;
                self.among(tokens, value, token)
            }
            Role::Argument => {
                let bracket = tokens.bracket(token)?;
                self.among(tokens, tokens.value(bracket)..bracket, token)
            }
            Role::Parameter => self.fixtures.filter(|_| is_request(tokens, token)),
            Role::Declared | Role::Import | Role::Text | Role::Comment => None,
        }
    }

    /// The reason for one of these tokens, from the place of another one.
    fn among(&self, tokens: &Tokens, some: Range<usize>, at: usize) -> Option<usize> {
        let class = self.classes.iter().find(|(class, _)| class.contains(&at));
        some.into_iter().find_map(|token| {
            let word = tokens.text(token);
            let class = class.filter(|_| SELF.contains(&word));
            self.names
                .get(word)
                .copied()
                .or(class.map(|(_, number)| *number))
        })
    }
}

/// Goes from the names in doubt to those that they reach.
struct Reader<'t> {
    tokens: &'t Tokens,
    statements: Vec<Statement<'t>>,
    /// The statements with a word.
    with: HashMap<&'t str, Vec<usize>>,
    /// Every name that the file gives a value itself. A builtin is always the same.
    own: HashSet<&'t str>,
}

impl<'t> Reader<'t> {
    fn new(tokens: &'t Tokens) -> Self {
        let mut statements = Vec::<Statement>::new();
        let mut start = 0;
        let mut open: Vec<usize> = Vec::new();
        for end in 0..=tokens.len() {
            if end < tokens.len() && tokens.kind(end) != Some(Kind::End) {
                continue;
            }
            let all = start..end;
            start = end + 1;
            if all.is_empty() {
                continue;
            }
            let column = tokens.column(all.start);
            while open
                .last()
                .is_some_and(|outer| statements[*outer].column >= column)
            {
                open.pop();
            }
            let is_async = tokens.is(all.start, "async");
            statements.push(Statement {
                first: tokens.text(all.start + usize::from(is_async)),
                column,
                around: open.last().copied(),
                words: all
                    .clone()
                    .flat_map(|token| known_words(tokens, token))
                    .collect(),
                tokens: all,
            });
            open.push(statements.len() - 1);
        }
        let mut with = HashMap::<_, Vec<_>>::default();
        for (number, statement) in statements.iter().enumerate() {
            for word in &statement.words {
                with.entry(*word).or_default().push(number);
            }
        }
        let mut reader = Self {
            tokens,
            statements,
            with,
            own: HashSet::default(),
        };
        let statements = 0..reader.statements.len();
        let mut own: HashSet<_> = statements.flat_map(|number| reader.given(number)).collect();
        let is_declared = |token: &usize| {
            let is_name = tokens.kind(*token) == Some(Kind::Name);
            is_name && matches!(tokens.role_of(*token), Role::Declared | Role::Parameter)
        };
        own.extend(
            (0..tokens.len())
                .filter(is_declared)
                .map(|token| tokens.text(token)),
        );
        own.extend(
            tokens
                .imports()
                .iter()
                .flat_map(|import| given(tokens, import)),
        );
        reader.own = own;
        reader
    }

    /// The names that a star import can give: all that the file uses and has from nowhere else for sure. One that it binds
    /// behind the import, whatever happens, is its own from there on.
    fn starred(&self, import: &Import) -> Vec<&'t str> {
        let tokens = self.tokens;
        let is_star = |statement: &Statement| statement.tokens.contains(&import.all.start);
        let star = self.statements.iter().position(is_star);
        let star = star.unwrap_or_default();
        let (mut others, mut certain) = (HashSet::default(), HashSet::default());
        let mut seen = HashSet::default();
        for (number, statement) in self.statements.iter().enumerate() {
            let mut around = iter::successors(statement.around, |at| self.statements[*at].around);
            if around.any(|at| matches!(self.statements[at].first, "def" | "class")) {
                // What is bound in here only counts in here. A name can be used before its binding all the same.
                seen.extend(statement.words.iter().filter(|_| number > star).copied());
                continue;
            }
            let imports = tokens.import_from(tokens.range(statement.tokens.start).start);
            let imports = imports.into_iter().flat_map(|import| given(tokens, import));
            let bound = self.given(number).into_iter().chain(self.declared(number));
            let bound: Vec<_> = bound.chain(imports).collect();
            let is_head =
                HEADS.contains(&statement.first) && !matches!(statement.first, "def" | "class");
            for name in bound {
                if number > star && statement.around.is_none() && !is_head && !seen.contains(name) {
                    certain.insert(name);
                } else {
                    others.insert(name);
                }
            }
            seen.extend(statement.words.iter().filter(|_| number > star).copied());
        }
        // A text can be a type.
        let used = (0..tokens.len()).filter(|token| tokens.role_of(*token) == Role::Name);
        let used = used.flat_map(|token| known_words(tokens, token));
        let used: HashSet<_> = used.filter(|name| !KEYWORDS.contains(name)).collect();
        let is_open = |name: &&str| {
            !certain.contains(name)
                && (others.contains(name) || BUILTINS.contains(name) || !self.own.contains(name))
        };
        let mut names: Vec<_> = used.into_iter().filter(is_open).collect();
        names.sort_unstable();
        names
    }

    fn spread(&self, all: &mut Influence, mut next: Vec<(String, usize)>, inside: &Range<usize>) {
        next.extend(all.given.clone());
        // Which of several reasons is said must not change from one run to the next.
        next.sort();
        while let Some((name, why)) = next.pop() {
            if all.names.contains_key(&name) {
                continue;
            }
            all.names.insert(name.clone(), why);
            let mut statements = self.with.get(&*name).cloned().unwrap_or_default();
            while let Some(number) = statements.pop() {
                if !inside.contains(&self.statements[number].tokens.start) {
                    continue;
                }
                let (names, others) = self.touch(number, all, why);
                let new = names
                    .into_iter()
                    .filter(|name| !all.names.contains_key(*name));
                next.extend(new.map(|name| (name.to_owned(), why)));
                statements.extend(others);
            }
        }
    }

    /// The names that are in doubt as soon as a word of this statement is, and other statements that are then in
    /// doubt as well.
    fn touch(&self, number: usize, all: &mut Influence, why: usize) -> (Vec<&'t str>, Vec<usize>) {
        let statement = &self.statements[number];
        let mut others = Vec::new();
        let mut names = match statement.first {
            // What they give has its own reason.
            "import" | "from" => return (vec![], vec![]),
            "def" => {
                let parameters = self.parameters(number).into_iter();
                let parameters = parameters.filter(|(_, type_)| {
                    let mut words = type_
                        .clone()
                        .flat_map(|token| known_words(self.tokens, token));
                    words.any(|word| all.names.contains_key(word))
                });
                let names = parameters.map(|(name, _)| name);
                names.chain(self.function(number)).collect()
            }
            "class" => {
                let block = self.block(number);
                let mut known = all.classes.iter();
                if !known.any(|(class, _)| class.start == block.start) {
                    let inside = (number + 1..self.statements.len())
                        .take_while(|inner| self.statements[*inner].tokens.start < block.end);
                    others.extend(inside.filter(|inner| {
                        let words = &self.statements[*inner].words;
                        SELF.iter().any(|word| words.contains(word))
                    }));
                    all.classes.push((block, why));
                }
                self.declared(number).into_iter().collect()
            }
            // What pytest does with a function changes nothing about what that gives.
            "@" if self.tokens.is(statement.tokens.start + 1, "pytest") => vec![],
            "@" => {
                let mut below = number + 1..self.statements.len();
                others.extend(below.find(|below| self.statements[*below].first != "@"));
                vec![]
            }
            "match" => {
                let inside = number + 1..self.statements.len();
                others
                    .extend(inside.filter(|inner| self.statements[*inner].around == Some(number)));
                self.given(number)
            }
            _ => self.given(number),
        };
        names.extend(self.narrowed(number));
        names.extend(self.around(number));
        let decided = self.decided(number);
        for name in &decided {
            // Another statement with this name can be the one that holds.
            all.given.entry((*name).to_owned()).or_insert(why);
        }
        names.extend(decided);
        (names, others)
    }

    /// The function that gives back what a statement says, or the class that has it as a field.
    fn around(&self, number: usize) -> Vec<&'t str> {
        let statement = &self.statements[number];
        let outer = |number: &usize| self.statements[*number].around;
        let is = |number: &usize, first| self.statements[*number].first == first;
        if matches!(statement.first, "def" | "class" | "@") {
            return vec![];
        }
        let class = statement.around.filter(|outer| is(outer, "class"));
        let mut names = Vec::from_iter(class.and_then(|class| self.declared(class)));
        let mut returns = ["return", "yield"].iter();
        if CONDITIONS.contains(&statement.first)
            || returns.any(|word| statement.words.contains(word))
        {
            let mut all = iter::successors(statement.around, outer);
            let function = all.find(|number| is(number, "def"));
            names.extend(
                function
                    .into_iter()
                    .flat_map(|function| self.function(function)),
            );
        }
        names
    }

    /// The names for what a function gives back. That of `__call__` and the like comes from the object itself.
    fn function(&self, number: usize) -> impl Iterator<Item = &'t str> {
        let name = self.declared(number);
        let is_hidden = name.is_some_and(|name| name.starts_with("__") && name != "__init__");
        let class = self.statements[number]
            .around
            .filter(|outer| is_hidden && self.statements[*outer].first == "class");
        name.into_iter()
            .chain(class.and_then(|class| self.declared(class)))
    }

    /// The names that something below a condition gives, also where it does not hold. When the condition is known
    /// before, only one part counts.
    fn decided(&self, number: usize) -> Vec<&'t str> {
        let condition = &self.statements[number];
        if !matches!(condition.first, "if" | "elif" | "while" | "case") {
            return vec![];
        }
        let below = (number + 1..self.statements.len()).take_while(|other| {
            let other = &self.statements[*other];
            let is_other_part = matches!(other.first, "elif" | "else" | "case");
            other.column > condition.column || other.column == condition.column && is_other_part
        });
        let mut end = condition.tokens.end;
        let mut names = Vec::new();
        for inner in below {
            end = self.statements[inner].tokens.end;
            names.extend(self.given(inner));
            names.extend(self.declared(inner));
        }
        let imports = self.tokens.imports().iter();
        let imports =
            imports.filter(|import| (condition.tokens.start..end).contains(&import.all.start));
        names.extend(imports.flat_map(|import| given(self.tokens, import)));
        names
    }

    /// All tokens of a class with what stands in it.
    fn block(&self, number: usize) -> Range<usize> {
        let class = &self.statements[number];
        let below = self.statements[number + 1..].iter();
        let inside = below.take_while(|inner| inner.column > class.column);
        let last = inside.last().unwrap_or(class);
        class.tokens.start..last.tokens.end
    }

    /// The name behind `def` or `class`.
    fn declared(&self, number: usize) -> Option<&'t str> {
        let mut tokens = self.statements[number].tokens.clone();
        let keyword = tokens.find(|token| matches!(self.tokens.text(*token), "def" | "class"))?;
        Some(self.tokens.text(keyword + 1))
    }

    /// The parameters of a function, each with what is said about its type.
    fn parameters(&self, number: usize) -> Vec<(&'t str, Range<usize>)> {
        let tokens = self.tokens;
        let all = &self.statements[number].tokens;
        let parameters = all.clone().filter(|token| is_parameter(tokens, *token));
        let parameters = parameters.map(|name| {
            let bracket = tokens.bracket(name);
            let mut behind = name + 1..all.end;
            let end = behind.find(|token| {
                let is_same = tokens.bracket(*token) == bracket;
                is_same && matches!(tokens.text(*token), "," | ")")
            });
            (tokens.text(name), name + 1..end.unwrap_or(all.end))
        });
        parameters.collect()
    }

    /// The names that a statement gives a value or a type: `a` and `b` in `a, x.b = c`, and those behind `for`, `as`
    /// and `lambda` and in front of `:=`.
    fn given(&self, number: usize) -> Vec<&'t str> {
        let tokens = self.tokens;
        let statement = &self.statements[number];
        let all = statement.tokens.clone();
        let on_top = |token: &usize| tokens.bracket(*token).is_none();
        let mut parts = Vec::new();
        if statement.first == "type" && tokens.kind(all.start + 1) == Some(Kind::Name) {
            parts.push(all.start + 1..all.start + 2);
        } else {
            let is_head = HEADS.contains(&statement.first);
            let sets = all.clone().filter(on_top);
            let mut sets = sets.filter(|token| {
                let sign = tokens.text(*token);
                let is_test = matches!(sign, "==" | "!=" | "<=" | ">=" | ":=");
                sign.ends_with('=') && !is_test && tokens.kind(*token) == Some(Kind::Sign)
            });
            let colons = all.clone().filter(on_top);
            let colons: Vec<_> = colons.filter(|token| tokens.is(*token, ":")).collect();
            let end = sets.next_back();
            let start = match colons
                .iter()
                .rfind(|colon| end.is_some_and(|end| **colon < end))
            {
                Some(colon) if is_head => colon + 1,
                _ => all.start,
            };
            // `total: int = 1`
            let colon = colons.first().copied().filter(|_| !is_head);
            let end = match (colon, end) {
                (Some(colon), Some(end)) => Some(colon.min(end)),
                (colon, end) => colon.or(end),
            };
            parts.extend(end.map(|end| start..end));
        }
        for token in all.clone() {
            let bracket = tokens.bracket(token);
            let up_to = |ends: &[&str]| {
                let mut behind = token + 1..all.end;
                let end = behind.find(|at| {
                    let is_same = tokens.bracket(*at) == bracket;
                    is_same && ends.contains(&tokens.text(*at))
                });
                token + 1..end.unwrap_or(all.end)
            };
            match tokens.text(token) {
                "for" => parts.push(up_to(&["in"])),
                "as" => parts.push(up_to(&[",", ":", ")", "]", "|", "if"])),
                "lambda" => parts.push(up_to(&[":"])),
                ":=" => parts.push(token - 1..token),
                _ => {}
            }
        }
        let names = parts.into_iter().flat_map(|part| {
            let start = part.start;
            part.filter(move |token| {
                // `a[b].c = d` gives neither `a` nor `b`.
                let mut around = tokens.bracket(*token).filter(|bracket| *bracket >= start);
                let mut is_target = !matches!(tokens.text(token + 1), "." | "(" | "[");
                while let Some(bracket) = around.filter(|_| is_target) {
                    is_target = !tokens.is_behind_value(bracket);
                    around = tokens.bracket(bracket).filter(|bracket| *bracket >= start);
                }
                is_target
            })
        });
        let is_in_pattern = |token: &usize| {
            let ends = matches!(tokens.text(*token), ":" | "if");
            statement.first == "case" && !(ends && on_top(token))
        };
        // A pattern gives all its names, but those of a class, its fields and constants.
        let captured = all.take_while(is_in_pattern).filter(|token| {
            let behind = tokens.text(token + 1);
            tokens.before(*token) != "." && !matches!(behind, "." | "(" | "=")
        });
        self.names(names.chain(captured))
    }

    /// The names whose types a condition can narrow.
    fn narrowed(&self, number: usize) -> Vec<&'t str> {
        let tokens = self.tokens;
        let statement = &self.statements[number];
        let all = &statement.tokens;
        // Nothing is learned about what is called.
        let names =
            |part: Range<usize>| self.names(part.filter(|token| !tokens.is(token + 1, "(")));
        if CONDITIONS.contains(&statement.first) {
            let mut found = names(all.clone());
            if let ("case", Some(subject)) = (statement.first, statement.around) {
                found.extend(names(self.statements[subject].tokens.clone()));
            }
            return found;
        }
        let mut found = Vec::new();
        for token in all.clone() {
            let bracket = tokens.bracket(token);
            let is_same = |at: &usize| tokens.bracket(*at) == bracket;
            let part = match tokens.text(token) {
                "if" => {
                    let mut behind = token + 1..all.end;
                    let end = behind.find(|at| {
                        is_same(at) && matches!(tokens.text(*at), "else" | "for" | ")" | "]" | "}")
                    });
                    token + 1..end.unwrap_or(all.end)
                }
                "and" | "or" => {
                    let is_end = |at: &usize| {
                        is_same(at) && matches!(tokens.text(*at), "," | "=" | ":" | "return")
                    };
                    let start = (bracket.map_or(all.start, |bracket| bracket + 1)..token)
                        .rfind(is_end)
                        .map_or(bracket.map_or(all.start, |bracket| bracket + 1), |at| {
                            at + 1
                        });
                    let mut behind = token + 1..all.end;
                    let end = behind.find(|at| {
                        is_end(at) || is_same(at) && matches!(tokens.text(*at), ")" | "]" | "}")
                    });
                    start..end.unwrap_or(all.end)
                }
                _ => continue,
            };
            found.extend(names(part));
        }
        found
    }

    /// Those of these tokens that are names of this file.
    fn names(&self, some: impl Iterator<Item = usize>) -> Vec<&'t str> {
        let tokens = self.tokens;
        let names = some.filter(|token| tokens.kind(*token) == Some(Kind::Name));
        let names = names.filter(|token| {
            let name = tokens.text(*token);
            let is_own = self.own.is_empty() || self.own.contains(name);
            let is_chained = SELF.contains(&name) && tokens.is(token + 1, ".");
            !KEYWORDS.contains(&name) && !is_chained && (is_own || tokens.before(*token) == ".")
        });
        names.map(|token| tokens.text(token)).collect()
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::Why;

    use super::*;

    /// An import is in doubt, that of a star or else the first one, or what pytest gives. So must be every `total` in a
    /// line that says it.
    fn check(is_import: bool, text: &str) {
        let tokens = Tokens::of(text);
        let mut imports = tokens.imports().iter();
        let star = imports.clone().find(|import| import.star);
        let import = star.or(imports.next()).filter(|_| is_import);
        let import = import.map(|import| tokens.range(import.all.start).start);
        let why = (Why::Undecided, "why".to_owned());
        let influence = Influence::new(&tokens, &vec![(import, why)]);
        let line = |token: usize| tokens.source().position(tokens.range(token).start).line();
        let places = (0..tokens.len()).filter(|token| tokens.text(*token).contains("total"));
        let (doubted, sure): (Vec<_>, Vec<_>) =
            places.partition(|token| influence.at(&tokens, *token).is_some());
        for (number, text) in (1..).zip(text.lines()) {
            let is_doubted = doubted.iter().any(|token| line(*token) == number);
            let is_sure = sure.iter().any(|token| line(*token) == number);
            assert!(!(is_doubted && is_sure), "both in {text}");
            assert_eq!(is_doubted, text.ends_with("# doubt"), "{text}");
        }
    }

    #[test]
    fn what_a_name_gets() {
        check(
            true,
            r"
from near import total, make as new, Base as B  # doubt
from far import other, total

new().total  # doubt
other().total
total(other)  # doubt

cart = other(new())
cart.total  # doubt
cart.items[0].total  # doubt
cart[other.total]
(first, *second), third = other, (new(), 1)
second.total + third.total  # doubt
other.fourth = new()
other.fourth.total  # doubt
other.total

fifth: B = other()
fifth.total  # doubt
sixth: list[other] = []
sixth.total
seventh = first or new()
seventh.total  # doubt
eighth += new()
eighth.total  # doubt
type Ninth = B
other(Ninth)
other(1).total
def tenth() -> Ninth: ...
tenth().total  # doubt
",
        );
    }

    #[test]
    fn what_a_block_gets() {
        check(
            true,
            r#"
from near import make, Base
from far import other

for first in make(): first.total  # doubt
with other(make) as (second, third): third.total  # doubt
[fourth.total for fourth in make()]  # doubt
(lambda fifth: fifth.total)(make())  # doubt
if (sixth := make()) is None: pass
sixth.total  # doubt
if other(seventh := other): seventh.total
match make():
    case [eighth, Color.RED, *_] if eighth:
        eighth.total  # doubt
for ninth in other: ninth.total
"#,
        );
    }

    #[test]
    fn what_a_condition_says() {
        check(
            true,
            r#"
from near import make, Base, FAST
from far import other, first, third, fourth, fifth

if isinstance(first, Base):
    first.total  # doubt
second = third if make() else other
third.total
second.total  # doubt
while other(fourth, make()):
    fourth.total  # doubt
match fifth:
    case Base():
        fifth.total  # doubt
        other.total

if FAST:
    from fast import read
    sixth = other
elif other.total:
    def seventh(): ...
else:
    class Eighth: ...
    ninth = other
read().total  # doubt
sixth.total + seventh().total + Eighth().total  # doubt
ninth.total  # doubt
if other:
    tenth = other
tenth.total
"#,
        );
    }

    #[test]
    fn what_a_function_and_a_class_get() {
        check(
            true,
            r#"
from near import Base, make
from far import other

def first(cart: "Base", item: other, size=make):
    cart.total  # doubt
    item.total
    size.total  # doubt
async def second():
    def third(): return make()
    make()
    return other
second().total
third().total  # doubt

@make
@other()
def fourth(): ...
fourth().total  # doubt

class Near(Base):
    def run(self):
        self.total  # doubt
        super().total  # doubt
        self.items = [other]
        other.total
Near().total  # doubt

class Far(other):
    def __init__(self, cart):
        self.cart = make()
        self.total
        if cart is make: self.cart.total  # doubt
    def make(self): ...
Far().total
Far().cart.total  # doubt

class Called:
    def __call__(self): return make()
Called()().total  # doubt
class Pair(NamedTuple):
    first: Base
one, two = Pair(other, other)
one.total  # doubt
"#,
        );
    }

    /// Nobody else sees anything of an import in a function that says what it returns.
    #[test]
    fn what_a_function_keeps() {
        check(
            true,
            r"
def first(total: other) -> other:
    from near import total  # doubt
    one = total()  # doubt
    one.total  # doubt
    def inner(): return one.total  # doubt
    inner().total  # doubt
    other.total
    return one
first().total
one.total
total.total
def second():
    one = other()
    one.total
",
        );
        for line in [
            "return one",
            "global one",
            "one.two = one",
            "one.two += one",
            "for one.two in one: ...",
        ] {
            let text = format!(
                "
class First:
    def first(self) -> other:
        from near import total  # doubt
        one = total()  # doubt
        {line}
one.total  # doubt
"
            );
            let is_kept = line == "return one";
            check(
                true,
                &text.replace(
                    "one.total  # doubt",
                    match is_kept {
                        true => "one.total",
                        false => "one.total  # doubt",
                    },
                ),
            );
        }
    }

    #[test]
    fn what_has_the_name_itself() {
        check(
            true,
            r#"
from near import Base, make
from far import other

make(total=1)  # doubt
other(total=1)
other(make, total=1)
def total(total): ...
cart: "Base.total"  # doubt
print("total of all")
"#,
        );
    }

    /// It is clear what the name stands for, but not what is called there.
    #[test]
    fn what_is_called() {
        let text = "from near import make\ntotal = make\nprint(total)\ntotal()  # doubt\n";
        check(true, text);
        let text = "from near import Base\nclass Near(Base):\n  def f(cls):\n    cls\n    cls()\n";
        let tokens = Tokens::of(text);
        let why = (Why::Undecided, "why".to_owned());
        let influence = Influence::new(&tokens, &vec![(Some(0), why)]);
        let places = (0..tokens.len()).filter(|token| tokens.is(*token, "cls"));
        let doubted = places.map(|token| influence.at(&tokens, token).is_some());
        assert_eq!(doubted.collect::<Vec<_>>(), [false, false, true]);
    }

    /// The parameters of a test come from a `conftest.py`.
    #[test]
    fn what_pytest_gives() {
        check(
            false,
            r#"
from far import other

def test_cart(cart, total):  # doubt
    cart.total  # doubt
    other.total
    item = other(cart)
    item.total  # doubt
def make(size, total):
    size.total
@pytest.fixture
def fixed(shop, total):  # doubt
    shop.total  # doubt
@pytest.mark.usefixtures("total")  # doubt
class TestCart: ...
"#,
        );
    }

    /// Nobody knows which names it gives. Those of the file count where they are bound behind it, whatever happens.
    #[test]
    fn what_a_star_import_gives() {
        check(
            true,
            r#"
from near import *  # and no doubt
from far import after, other
other.total
after().total
gone.total  # doubt
def own(size):
    size.total
    max(size).total  # doubt
    for low in size: low.total
own.total
if True: early = 1
early.total  # doubt
late.total  # doubt
late = 1
cart: "Cart" = other
cart.total  # doubt
"#,
        );
        check(
            true,
            "\
before = 1; other = 1; import json
before.total + json.total
def late(): before.total  # doubt
later = lambda: before.total  # doubt
class At:
    once = before.total
    async def late(self):
        return before.total  # doubt
from near import *  # and no doubt
before.total  # doubt
json.total  # doubt
other = 2
other.total
",
        );
        check(
            true,
            "before = 1
while before:
    before.total  # doubt
    from near import *  # and no doubt
",
        );
    }
}
