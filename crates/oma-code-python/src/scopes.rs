//! Who knows a name in a file: the module, a class or a function. This goes by the text alone, as in Python, which settles
//! it before it runs a program. What the name stands for is another question.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::influence::KEYWORDS;
use crate::tokens::{Import, Kind, Role, Tokens};

/// Who knows a name. The numbers are those of tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    Module,
    /// By the first token of its statement.
    Class(usize),
    /// The same for a function. For a `lambda` it is this word, and for `x for x in all` the bracket around it.
    Function(usize),
    /// Nobody in the file: Python itself has the name, or a star import gives it.
    Nobody,
    /// A class that perhaps does not have its own yet. Then it is that of the module, as in `total = total`.
    Either(usize),
}

/// A name that stands for itself, and not behind a dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Known {
    pub token: usize,
    pub by: Scope,
    /// Does it get its value here?
    pub is_made: bool,
}

/// The statements of a file, and which `class` and `def` are around them.
#[derive(Debug)]
pub struct Blocks {
    statements: Vec<Statement>,
    all: Vec<Block>,
}

#[derive(Debug)]
struct Statement {
    tokens: Range<usize>,
    /// The number of the block around it.
    around: Option<usize>,
}

/// A `class` or a `def`.
#[derive(Debug)]
struct Block {
    /// The first token of its statement.
    begin: usize,
    /// The colon behind its head.
    colon: usize,
    is_class: bool,
    around: Option<usize>,
}

/// Words that begin a statement in which a colon ends the head.
const HEADS: [&str; 15] = [
    "async", "case", "class", "def", "elif", "else", "except", "finally", "for", "if", "lazy",
    "match", "try", "while", "with",
];
/// Words that are names in most places, and part of the language in some.
const SOFT: [&str; 4] = ["_", "case", "lazy", "match"];

impl Blocks {
    pub fn new(tokens: &Tokens) -> Self {
        let mut statements = Vec::new();
        let mut all = Vec::<Block>::new();
        // The blocks around the next statement, each with the column in which it begins.
        let mut open = Vec::<(u32, usize)>::new();
        let mut begin = 0;
        while begin < tokens.len() {
            if tokens.kind(begin) == Some(Kind::End) {
                begin += 1;
                continue;
            }
            let end = tokens.around(begin).end;
            let column = tokens.column(begin);
            while open.last().is_some_and(|(outer, _)| column <= *outer) {
                open.pop();
            }
            let around = open.last().map(|(_, block)| *block);
            statements.push(Statement {
                tokens: begin..end,
                around,
            });
            let is_class = tokens.is(begin, "class");
            let is_function = tokens.is(begin + usize::from(tokens.is(begin, "async")), "def");
            if (is_class || is_function)
                && let Some(colon) = head(tokens, begin..end)
            {
                open.push((column, all.len()));
                all.push(Block {
                    begin,
                    colon,
                    is_class,
                    around,
                });
            }
            begin = end + 1;
        }
        Self { statements, all }
    }

    /// The statement around a token, and the block in which the token stands. The head of a function or a class belongs to
    /// what is around it.
    fn at(&self, token: usize) -> (Range<usize>, Option<usize>) {
        let behind = self
            .statements
            .partition_point(|statement| statement.tokens.start <= token);
        let Some(at) = behind.checked_sub(1) else {
            return (0..0, None);
        };
        let Statement { tokens, around } = &self.statements[at];
        let own = self.all.partition_point(|one| one.begin < tokens.start);
        let block = self.all.get(own);
        let is_inside = block.is_some_and(|one| one.begin == tokens.start && token > one.colon);
        (tokens.clone(), if is_inside { Some(own) } else { *around })
    }

    fn scope(&self, block: usize) -> Scope {
        let Block {
            begin, is_class, ..
        } = self.all[block];
        if is_class {
            Scope::Class(begin)
        } else {
            Scope::Function(begin)
        }
    }

    /// Who can know a name at a token, from the inside to the outside. The bracket of a loop and a `lambda` are left out.
    pub fn around(&self, token: usize) -> Vec<Scope> {
        self.above(self.at(token).1)
    }

    /// Who can know a name in a block, from the inside to the outside.
    fn above(&self, mut block: Option<usize>) -> Vec<Scope> {
        let mut scopes = Vec::new();
        while let Some(inner) = block {
            scopes.push(self.scope(inner));
            block = self.all[inner].around;
        }
        scopes.push(Scope::Module);
        scopes
    }
}

/// Where the simple statement begins that a token belongs to: behind the head in `if a: total = 1`.
pub fn simple(tokens: &Tokens, statement: &Range<usize>, token: usize) -> usize {
    let begin = statement.start;
    let is_head = HEADS.contains(&tokens.text(begin));
    let colon = is_head.then(|| head(tokens, statement.clone()));
    let colon = colon.flatten().filter(|colon| *colon < token);
    colon.map_or(begin, |colon| colon + 1)
}

/// The colon at the end of the head of a statement, as in `if a: b`.
fn head(tokens: &Tokens, statement: Range<usize>) -> Option<usize> {
    let mut lambdas = 0;
    let mut own = statement.filter(|at| tokens.bracket(*at).is_none());
    own.find(|at| {
        match tokens.text(*at) {
            "lambda" => lambdas += 1,
            ":" if lambdas == 0 => return true,
            ":" => lambdas -= 1,
            _ => {}
        }
        false
    })
}

/// Does this attribute of `self` get a value of its own here, as in `self.total = 1` and `self.total: int`? Nothing when it
/// is one of several that get one.
pub fn is_set(tokens: &Tokens, name: usize) -> Option<bool> {
    let object = name.checked_sub(2)?;
    let all = tokens.around(name);
    let next = tokens.text(name + 1);
    if object == simple(tokens, &all, name) && matches!(next, "=" | ":") {
        return Some(true);
    }
    // `self.total.size = 1`, `self.carts[self.total] = 1`
    let open = tokens.bracket(name);
    if matches!(next, "." | "(" | "[") || open.is_some_and(|open| tokens.is_behind_value(open)) {
        return Some(false);
    }
    let word = tokens.text(all.start + usize::from(tokens.is(all.start, "async")));
    let mut behind = (name + 1..all.end).filter(|at| tokens.bracket(*at).is_none());
    let is_target = matches!(tokens.before(object), "as" | "for" | "del")
        || behind.any(|at| tokens.is(at, "=") || word == "for" && tokens.is(at, "in"));
    (!is_target).then_some(false)
}

/// The body of a function that keeps for itself what an import in it gives. It says what it returns, and sets nothing that
/// others see. Behind `import shop.cart` the whole file finds `cart` in `shop`.
pub fn keeping(tokens: &Tokens, import: usize) -> Option<Range<usize>> {
    let is_wide = |import: &Import| {
        let mut names = import.names.iter();
        import.star || names.any(|(parts, _)| parts.len() > 1)
    };
    if tokens.import_at(import).is_some_and(is_wide) {
        return None;
    }
    let is_typed = |begin: &usize| {
        let is_function = tokens.is(begin + usize::from(tokens.is(*begin, "async")), "def");
        is_function && tokens.end_of_part(*begin, &["->"]).is_some()
    };
    let is_seen = |at: usize| match tokens.text(at) {
        "global" | "nonlocal" => true,
        _ => {
            tokens.role_of(at) == Role::Attribute
                && (tokens.is_update(at + 1) || is_set(tokens, at) != Some(false))
        }
    };
    let mut functions = tokens.above(import).filter(is_typed);
    functions.find_map(|begin| {
        let all = tokens.inside(begin);
        let body = tokens.around(begin).end..all.end;
        let mut names = all.filter(|at| tokens.kind(*at) == Some(Kind::Name));
        (!names.any(is_seen)).then_some(body)
    })
}

/// Who knows one name of a file.
#[derive(Debug)]
pub struct Owners {
    /// Every place where it stands for itself.
    pub places: Vec<Known>,
    /// Who has one of its own.
    all: HashSet<Scope>,
    /// The functions that leave it to somebody else, and whether that is the module: `global` and `nonlocal`.
    sent: HashMap<Scope, bool>,
}

impl Owners {
    /// Nothing when the text alone does not tell it.
    pub fn new(tokens: &Tokens, blocks: &Blocks, name: &str) -> Option<Self> {
        // Python calls `__total` in a class `Cart` `_Cart__total`.
        let is_changed = name.starts_with("__") && !name.ends_with("__");
        if !tokens.is_sound() || is_changed || SOFT.contains(&name) {
            return None;
        }
        let reader = Reader::new(tokens, blocks);
        let mut owners = Self {
            places: Vec::new(),
            all: HashSet::default(),
            sent: HashMap::default(),
        };
        let mut places = Vec::new();
        for token in 0..tokens.len() {
            if !tokens.is(token, name) || tokens.kind(token) != Some(Kind::Name) {
                continue;
            }
            // In `type Alias = ...` the first word is a keyword. In `type[Cart]` it is a name,
            // which may also be shadowed by an ordinary binding.
            if name == "type" && tokens.kind(token + 1) == Some(Kind::Name) {
                return None;
            }
            let (statement, block) = blocks.at(token);
            let outer = |is_made| Place {
                token,
                is_made,
                scopes: blocks.above(block),
            };
            places.push(match tokens.role_of(token) {
                Role::Attribute | Role::Argument => continue,
                Role::Import if is_given(tokens, token) => outer(true),
                Role::Import => continue,
                Role::Declared => outer(true),
                Role::Parameter => Place {
                    token,
                    is_made: true,
                    scopes: vec![Scope::Function(statement.start)],
                },
                _ => {
                    let word = tokens.text(simple(tokens, &statement, token));
                    if matches!(word, "global" | "nonlocal") {
                        let scope = block.map_or(Scope::Module, |block| blocks.scope(block));
                        if matches!(scope, Scope::Class(_)) {
                            return None;
                        }
                        owners.sent.insert(scope, word == "global");
                        outer(false)
                    } else {
                        reader.place(token)?
                    }
                }
            });
        }
        for place in places.iter().filter(|place| place.is_made) {
            let scope = place.scopes[0];
            match owners.sent.get(&scope) {
                Some(true) => owners.all.insert(Scope::Module),
                // It is one of those around it, which have made it as well.
                Some(false) => false,
                None => owners.all.insert(scope),
            };
        }
        let places = places.into_iter().map(|place| Known {
            token: place.token,
            by: owners.find(&place),
            is_made: place.is_made,
        });
        owners.places = places.collect();
        Some(owners)
    }

    /// Who knows the name in a text with a type, like `Cart` in `def make() -> "Cart"`. The token is that of the text.
    pub fn in_text(&self, tokens: &Tokens, blocks: &Blocks, text: usize) -> Option<Scope> {
        let place = Reader::new(tokens, blocks).place(text)?;
        Some(self.find(&place))
    }

    /// The places where this one gives the name a value.
    pub fn made_by(&self, scope: Scope) -> impl Iterator<Item = usize> {
        let places = self.places.iter();
        let made = places.filter(move |known| known.is_made && known.by == scope);
        made.map(|known| known.token)
    }

    pub fn at(&self, token: usize) -> Option<&Known> {
        let at = self.places.binary_search_by_key(&token, |one| one.token);
        Some(&self.places[at.ok()?])
    }

    fn find(&self, place: &Place) -> Scope {
        for (at, scope) in place.scopes.iter().enumerate() {
            let is_class = matches!(scope, Scope::Class(_));
            match self.sent.get(scope) {
                Some(true) if self.all.contains(&Scope::Module) => return Scope::Module,
                Some(true) => return Scope::Nobody,
                Some(false) => {}
                // The functions of a class do not see what it knows.
                None if !self.all.contains(scope) || is_class && at > 0 => {}
                None => {
                    return match *scope {
                        Scope::Class(class) if !place.is_made => Scope::Either(class),
                        scope => scope,
                    };
                }
            }
        }
        Scope::Nobody
    }
}

/// Does an import give this name to the file?
fn is_given(tokens: &Tokens, token: usize) -> bool {
    tokens.import_at(token).is_some_and(|import| {
        let mut names = import.names.iter();
        names.any(|(parts, alias)| alias.unwrap_or(parts[0]) == token)
    })
}

struct Place {
    token: usize,
    is_made: bool,
    /// Who can know the name there, from the inside to the outside.
    scopes: Vec<Scope>,
}

/// What stands directly in a bracket, or in a statement outside of its brackets.
struct Level {
    end: usize,
    /// Each `lambda` with its colon and the end of what it gives.
    lambdas: Vec<(usize, usize, usize)>,
    /// Is it `x for x in all`? Then these are the tokens of `all`. A second loop behind it belongs to the first.
    all: Option<Range<usize>>,
}

/// By the bracket, or the first token of the statement.
type Levels = HashMap<(Option<usize>, usize), Rc<Level>>;

struct Reader<'t> {
    tokens: &'t Tokens,
    blocks: &'t Blocks,
    /// A table with thousands of lines is read only once.
    levels: RefCell<Levels>,
}

impl<'t> Reader<'t> {
    fn new(tokens: &'t Tokens, blocks: &'t Blocks) -> Self {
        Self {
            tokens,
            blocks,
            levels: RefCell::default(),
        }
    }

    /// A name that is neither declared nor imported here, or a text with one.
    fn place(&self, token: usize) -> Option<Place> {
        let tokens = self.tokens;
        let (statement, block) = self.blocks.at(token);
        if self.is_type_parameter(statement.start, token) {
            return None;
        }
        let mut scopes = Vec::new();
        let mut is_made = false;
        let mut can_be_target = true;
        // From the bracket around the name to the statement.
        let mut at = token;
        loop {
            let bracket = tokens.bracket(at);
            let level = self.level(bracket, &statement);
            let lambdas = level.lambdas.iter().rev();
            for (lambda, colon, _) in lambdas.filter(|(from, _, to)| (*from..*to).contains(&at)) {
                if at > *colon {
                    scopes.push(Scope::Function(*lambda));
                    continue;
                }
                let is_first = |sign: &str| matches!(sign, "lambda" | ",");
                let before = tokens.before(at);
                if at == token
                    && (is_first(before)
                        || matches!(before, "*" | "**") && is_first(tokens.before(at - 1)))
                {
                    let scopes = vec![Scope::Function(*lambda)];
                    return Some(Place {
                        token,
                        is_made: true,
                        scopes,
                    });
                }
                can_be_target = false;
            }
            if can_be_target {
                is_made = self.is_target(token, at, &statement);
                // `(a, b) = c`, but neither `(a, b[0]) = c` nor `(a, b).c = d`.
                can_be_target = !is_made
                    && !self.is_used(at)
                    && bracket.is_some_and(|open| self.is_display(open, &statement));
            }
            let Some(open) = bracket else { break };
            // What the first loop goes over is known outside of it.
            if level.all.as_ref().is_some_and(|all| !all.contains(&at)) {
                scopes.push(Scope::Function(open));
            }
            at = open;
        }
        if tokens.is(token + 1, ":=") {
            is_made = true;
            // It is known outside of a loop in brackets.
            let is_loop =
                |scope: &Scope| matches!(scope, Scope::Function(at) if !tokens.is(*at, "lambda"));
            let loops = scopes.iter().take_while(|scope| is_loop(scope)).count();
            scopes.drain(..loops);
        }
        scopes.extend(self.blocks.above(block));
        Some(Place {
            token,
            is_made,
            scopes,
        })
    }

    fn level(&self, bracket: Option<usize>, statement: &Range<usize>) -> Rc<Level> {
        let key = (bracket, statement.start);
        if let Some(known) = self.levels.borrow().get(&key) {
            return Rc::clone(known);
        }
        let level = Rc::new(self.read(bracket, statement));
        let mut known = self.levels.borrow_mut();
        known.insert(key, Rc::clone(&level));
        level
    }

    fn read(&self, bracket: Option<usize>, statement: &Range<usize>) -> Level {
        let tokens = self.tokens;
        let begin = bracket.map_or(statement.start, |open| open + 1);
        let mut end = statement.end;
        let mut lambdas = Vec::<(usize, usize, usize)>::new();
        // The lambdas whose end is still to come, and whether each has its colon.
        let mut open = Vec::<(usize, bool)>::new();
        let mut loops = Vec::new();
        for at in (begin..statement.end).filter(|at| tokens.bracket(*at) == bracket) {
            let text = tokens.text(at);
            if matches!(text, ":" | "," | "for" | "async") {
                while let Some((lambda, true)) = open.last() {
                    lambdas[*lambda].2 = at;
                    open.pop();
                }
            }
            match text {
                "lambda" => {
                    open.push((lambdas.len(), false));
                    lambdas.push((at, at, at));
                }
                ":" => {
                    if let Some((lambda, has_colon)) = open.last_mut() {
                        lambdas[*lambda].1 = at;
                        *has_colon = true;
                    }
                }
                "for" | "in" | "if" | "async" => loops.push(at),
                ")" | "]" | "}" if bracket.is_some() => {
                    end = at;
                    break;
                }
                _ => {}
            }
        }
        for (lambda, _) in open {
            lambdas[lambda].2 = end;
        }
        let mut loops = loops.into_iter();
        let all = loops.find(|at| tokens.is(*at, "for")).and_then(|_| {
            let from = loops.find(|at| tokens.is(*at, "in"))?;
            Some(from..loops.next().unwrap_or(end))
        });
        Level {
            end,
            lambdas,
            all: all.filter(|_| bracket.is_some()),
        }
    }

    /// The last token of a name or a bracket.
    fn last(&self, at: usize, statement: &Range<usize>) -> usize {
        if matches!(self.tokens.text(at), "(" | "[" | "{") {
            self.level(Some(at), statement).end
        } else {
            at
        }
    }

    /// Does a dot, a call or an index take the value of this name or bracket?
    fn is_used(&self, at: usize) -> bool {
        let (statement, _) = self.blocks.at(at);
        let behind = self.last(at, &statement) + 1;
        matches!(self.tokens.text(behind), "." | "(" | "[")
    }

    /// Can what stands in this bracket get values, as in `(a, b) = c`? Not in a call, or in the index of something.
    fn is_display(&self, open: usize, statement: &Range<usize>) -> bool {
        let before = ["(", "[", ",", "=", "*", "for", "as", "del"];
        matches!(self.tokens.text(open), "(" | "[")
            && (open == simple(self.tokens, statement, open)
                || before.contains(&self.tokens.before(open)))
    }

    /// Does the name in `token` get a value, when it or a bracket around it stands at `at`?
    fn is_target(&self, token: usize, at: usize, statement: &Range<usize>) -> bool {
        let tokens = self.tokens;
        let bracket = tokens.bracket(at);
        let behind = self.last(at, statement) + 1;
        if self.is_used(at) {
            // `type Pair[T] = tuple[T, T]`
            let is_type = tokens.is(statement.start, "type") && at == statement.start + 1;
            return is_type && tokens.is(behind, "[") && bracket.is_none();
        }
        if tokens.before(at) == "as" || at == token && self.is_captured(token, statement) {
            return true;
        }
        let is_name =
            |at: usize| tokens.kind(at) == Some(Kind::Name) && !KEYWORDS.contains(&tokens.text(at));
        // What can stand beside it in `a, *b, c.d[0] = e`.
        let is_part =
            |at: &usize| is_name(*at) || matches!(tokens.text(*at), "," | "*" | "." | "(" | "[");
        let first = bracket.map_or_else(|| simple(self.tokens, statement, at), |open| open + 1);
        let mut before = (first..at)
            .rev()
            .filter(|before| tokens.bracket(*before) == bracket);
        let other = before.find(|before| !is_part(before));
        match other.map(|other| tokens.text(other)) {
            Some("for") => return true,
            Some("del") if bracket.is_none() => return true,
            None | Some("=") if bracket.is_none() => {}
            _ => return false,
        }
        let mut behind = (behind..statement.end).filter(|behind| tokens.bracket(*behind).is_none());
        let Some(sign) = behind.find(|behind| !is_part(behind)) else {
            return false;
        };
        match tokens.text(sign) {
            "=" => true,
            // `total: int`
            ":" => at == first,
            // `total //= 2` has two tokens there.
            _ => tokens.is_update(sign),
        }
    }

    /// Does a pattern give the name a value, as in `case [first, *rest]`?
    fn is_captured(&self, token: usize, statement: &Range<usize>) -> bool {
        let tokens = self.tokens;
        let next = tokens.text(statement.start + 1);
        // It can be a variable or a function as well: `case = Cart(total)`.
        if !tokens.is(statement.start, "case") || next.ends_with('=') || matches!(next, "." | ",") {
            return false;
        }
        let mut own = statement.clone().filter(|at| tokens.bracket(*at).is_none());
        let end = own.find(|at| matches!(tokens.text(*at), "if" | ":"));
        // `case(total) if a else b` has no colon.
        end.is_some_and(|end| token < end) && head(tokens, statement.clone()).is_some()
    }

    /// `T` in `def first[T](all: list[T])`
    fn is_type_parameter(&self, begin: usize, token: usize) -> bool {
        let tokens = self.tokens;
        let word = begin + usize::from(tokens.is(begin, "async"));
        let open = word + 2;
        let is_declared = matches!(tokens.text(word), "def" | "class" | "type");
        is_declared && tokens.is(open, "[") && {
            let mut around = Some(token);
            while around.is_some_and(|at| at != open) {
                around = around.and_then(|at| tokens.bracket(at));
            }
            around.is_some()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a name stands in a text, with a `+` where it gets a value, and who knows it there: `2+ def make`.
    fn shown(text: &str, name: &str) -> Vec<String> {
        let tokens = Tokens::of(text);
        let owners = Owners::new(&tokens, &Blocks::new(&tokens), name).expect("the text tells it");
        let line = |token| tokens.source().position(tokens.range(token).start).line();
        let shown = owners.places.iter().map(|known| {
            let by = match known.by {
                Scope::Module => "module".to_owned(),
                Scope::Class(at) => format!("class {}", tokens.text(at + 1)),
                Scope::Function(at) => {
                    let at = at + usize::from(tokens.is(at, "async"));
                    let name = if tokens.is(at, "def") { at + 1 } else { at };
                    tokens.text(name).to_owned()
                }
                Scope::Nobody => "nobody".to_owned(),
                Scope::Either(_) => "either".to_owned(),
            };
            let sign = if known.is_made { "+" } else { "" };
            format!("{}{sign} {by}", line(known.token))
        });
        shown.collect()
    }

    fn is_unclear(text: &str, name: &str) -> bool {
        let tokens = Tokens::of(text);
        Owners::new(&tokens, &Blocks::new(&tokens), name).is_none()
    }

    #[test]
    fn functions_and_classes() {
        let text = "\
total = 1
def first(total): return total
async def second(other=total, *rest: total) -> total:
    print(total, other.total, f(total=2))
    def inner():
        total = 3
        return total
class Cart(total):
    total = 4
    def price(self): return total
    class Item: size = total
";
        let shown = shown(text, "total");
        let expected = [
            "1+ module",
            "2+ first",
            "2 first",
            "3 module",
            "3 module",
            "3 module",
            "4 module",
            "6+ inner",
            "7 inner",
            "8 module",
            "9+ class Cart",
            "10 module",
            "11 module",
        ];
        assert_eq!(shown, expected);
    }

    #[test]
    fn global_and_nonlocal() {
        let text = "\
def outer():
    total = 1
    def inner():
        nonlocal total
        total += 1
    def other():
        global total
        total = 2
    return total
print(total)
def unknown():
    global missing
    return missing
";
        let expected = [
            "2+ outer",
            "4 outer",
            "5+ outer",
            "7 module",
            "8+ module",
            "9 outer",
            "10 module",
        ];
        assert_eq!(shown(text, "total"), expected);
        assert_eq!(shown(text, "missing"), ["12 nobody", "13 nobody"]);
    }

    #[test]
    fn imports() {
        let text = "\
from shop import total, cart as total
import total.a, b.total
def late():
    from shop import total
    total()
total()
";
        let expected = [
            "1+ module",
            "1+ module",
            "2+ module",
            "4+ late",
            "5 late",
            "6 module",
        ];
        assert_eq!(shown(text, "total"), expected);
        assert_eq!(shown(text, "cart"), Vec::<String>::new());
    }

    /// Everything on the left side of these gets a value.
    #[test]
    fn values() {
        let made = [
            "x = 1",
            "x: int = 1",
            "x: int",
            "a = x = 1",
            "a, x = 1, 2",
            "*x, a = b",
            "(a, [x, b]) = c",
            "(x) = 1",
            "a.b, x = c",
            "a[0], x = c",
            "x += 1",
            "x //= 2",
            "x <<= 2",
            "x **= 2",
            "x @= y",
            "for x in a: pass",
            "for a, (b, x) in c: pass",
            "with a as x: pass",
            "with a as (b, x): pass",
            "with (a as x, b): pass",
            "try: a\nexcept b as x: pass",
            "import x",
            "import a as x",
            "from a import x",
            "del x",
            "del a, x",
            "if a: x = 1",
            "if a: b; x = 1",
            "else: x = 1",
            "if (x := a): pass",
            "type x = int",
            "type x[T] = list[T]",
            "match a:\n  case x: pass",
            "match a:\n  case [b, *x]: pass",
            "match a:\n  case B(c=x) if d: pass",
            "match a:\n  case {'b': x, **c}: pass",
            "match a:\n  case b | [x]: pass",
            "match a:\n  case 1 as x: pass",
            "[a for b in c if (x := b)]",
            "case = 1; x = case",
        ];
        for text in made {
            let last = shown(text, "x").pop().unwrap();
            assert!(last.ends_with("+ module"), "{text}: {last}");
        }
        let used = [
            "x.a = 1",
            "x[0] = 1",
            "x().a = 1",
            "(a, x.b) = c",
            "(a, x[0]) = c",
            "[x[0]] = a",
            "x[a] = b",
            "a[x] = 1",
            "match[x] = 1",
            "a[b(x)] = c",
            "a = x",
            "a == x",
            "x == a",
            "x <= a",
            "x != a",
            "a: x",
            "a: x = 1",
            "for a in x: pass",
            "for a[x] in b: pass",
            "with x: pass",
            "with x as a: pass",
            "del x.a",
            "del a[x]",
            "return x",
            "assert x, a",
            "if x: a = 1",
            "while x: pass",
            "print(x)",
            "print(a, x)",
            "a = (x, b)",
            "a = [x]",
            "a = {x: b}",
            "a = b if x else c",
            "match x:\n  case 1: pass",
            "match a:\n  case x.b: pass",
            "match a:\n  case x(): pass",
            "match a:\n  case b if x: pass",
            "case(x) if a else b",
            "case.a = x",
            "except_ = x",
            "a = b, x",
        ];
        for text in used {
            let all = shown(&format!("{text}\nx = 0"), "x");
            assert_eq!(all.len(), 2, "{text}");
            assert!(
                all[0].ends_with(" module") && !all[0].contains('+'),
                "{text}: {all:?}"
            );
        }
    }

    /// `lambda` and a loop in brackets have names of their own.
    #[test]
    fn inside_of_a_statement() {
        let name = |text: &str| shown(&format!("x = 0\n{text}"), "x")[1..].join(", ");
        for (text, expected) in [
            ("lambda x: x", "2+ lambda, 2 lambda"),
            (
                "f(lambda a, x=x: x, x)",
                "2+ lambda, 2 module, 2 lambda, 2 module",
            ),
            ("f(lambda a, *x: x)", "2+ lambda, 2 lambda"),
            ("lambda a=b*x: x", "2 module, 2 module"),
            ("lambda: lambda x: x", "2+ lambda, 2 lambda"),
            ("lambda a=lambda x: x: x", "2+ lambda, 2 lambda, 2 module"),
            (
                "{x: lambda x: x, 1: x}",
                "2 module, 2+ lambda, 2 lambda, 2 module",
            ),
            ("lambda x: [x for a in x]", "2+ lambda, 2 lambda, 2 lambda"),
            ("[x for x in x]", "2 [, 2+ [, 2 module"),
            (
                "[x for a in x if x for x in x]",
                "2 [, 2 module, 2 [, 2+ [, 2 [",
            ),
            ("sum(x for x, a in b)", "2 (, 2+ ("),
            ("{x: a for a, x in b.items()}", "2 {, 2+ {"),
            ("[a for a in b if (lambda x: x)(a)]", "2+ lambda, 2 lambda"),
            ("[(x := a) for a in b]", "2+ module"),
            ("lambda: (x := 1)", "2+ lambda"),
            ("[lambda: x for x in a]", "2 [, 2+ ["),
            ("f(lambda x: x, x=x)", "2+ lambda, 2 lambda, 2 module"),
            ("if (lambda x: x)(1): x", "2+ lambda, 2 lambda, 2 module"),
        ] {
            assert_eq!(name(text), expected, "{text}");
        }
    }

    /// Who knows it depends on what the program has done before, or on more than names.
    #[test]
    fn what_the_text_does_not_tell() {
        let text = "total = 1\nclass Cart:\n    total = total\n    size = total\n";
        let expected = ["1+ module", "3+ class Cart", "3 either", "4 either"];
        assert_eq!(shown(text, "total"), expected);
        assert!(is_unclear(
            "class Cart:\n    global total\n    total = 1\n",
            "total"
        ));
        assert!(is_unclear("def first[T](all: list[T]) -> T: ...\n", "T"));
        assert!(is_unclear("__total = 1\n", "__total"));
        assert!(is_unclear("match = 1\n", "match"));
        assert!(is_unclear("total = (1\n", "total"));
        assert!(!is_unclear("__all__ = []\n", "__all__"));
    }

    #[test]
    fn a_type_in_a_text() {
        let text = "\
class Cart:
    def join(self, other: 'Cart') -> 'list[Cart]': ...
def make():
    class Cart: ...
    all: 'Cart' = [a for a in 'Cart']
";
        let tokens = Tokens::of(text);
        let blocks = Blocks::new(&tokens);
        let owners = Owners::new(&tokens, &blocks, "Cart").unwrap();
        let texts = (0..tokens.len()).filter(|at| tokens.kind(*at) == Some(Kind::Text));
        let by: Vec<_> = texts
            .map(|text| owners.in_text(&tokens, &blocks, text).unwrap())
            .collect();
        let make = (0..tokens.len()).filter(|at| tokens.is(*at, "def")).nth(1);
        let make = Scope::Function(make.unwrap());
        assert_eq!(by, [Scope::Module, Scope::Module, make, make]);
    }
}
