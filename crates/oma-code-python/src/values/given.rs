//! Who gets an argument that has a name, like `total` in `make(total=1)`.
//!
//! A function can take what no parameter of it has, and hand all of it on: `def make(**rest): return Cart(**rest)`. Then
//! `total` is for `Cart`. When it does something else with `rest`, nobody can tell who uses the name.

use rustc_hash::FxHashSet as HashSet;

use super::members::Base;
use super::{Value, Values, is_plain, receives_class};
use crate::origins::{Origin, Read};
use crate::scopes::Known;
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::{Spot, is_stub};

/// The name of an argument, and what somebody asks about it.
struct Given<'g> {
    name: &'g str,
    /// Whether the class has the asked member, given whether the argument came through another function.
    is_owner: &'g dyn Fn(&Spot, bool) -> bool,
    /// The declarations of the asked parameter. Empty for a member.
    parameters: &'g [Spot],
    /// The functions that have got it, each with the class that it was called for.
    seen: HashSet<(Spot, Option<Spot>)>,
}

/// Which function runs in the end.
#[derive(Clone, Copy)]
enum Way<'m> {
    /// This one. It belongs to no class.
    Plain,
    /// This one, for a class with all that it is made from. It belongs to the one with this number.
    Class(&'m [Base], usize),
    /// Perhaps that of a class below.
    Open,
}

/// What a function does with `rest` at one place.
enum Step {
    /// All of it stays there: `rest.get("size")`, `if rest:`.
    Stays,
    /// What stands in front of the brackets gets it: `Cart(**rest)`.
    Goes(usize),
}

/// Functions of Python that show a value, or count what is in it.
const SHOWS: [&str; 5] = ["bool", "len", "print", "repr", "str"];
/// Functions of Python that can read every variable around them.
const READS: [&str; 4] = ["eval", "exec", "locals", "vars"];

impl Values<'_, '_> {
    /// Does this call give the argument to what was asked, as `Cart(total=1)` does to `Cart.total`? Nothing when nobody
    /// can tell.
    pub fn is_given(
        &self,
        read: &Read,
        called: usize,
        name: &str,
        is_owner: impl Fn(&Spot, bool) -> bool,
        parameters: &[Spot],
    ) -> Option<bool> {
        let mut given = Given {
            name,
            is_owner: &is_owner,
            parameters,
            seen: HashSet::default(),
        };
        self.to_call(read, called, &mut given)
    }

    fn to_call(&self, read: &Read, called: usize, given: &mut Given) -> Option<bool> {
        let tokens = &read.tokens;
        let inspected = self.inspected(read, called);
        // `signature(make).bind(total=1)` does not run the function.
        let is_run = inspected.is_none();
        match inspected.or_else(|| self.named(read, called))? {
            Value::Class(class) => {
                let is_exact = is_run && self.is_itself(read, called);
                if !is_exact && !given.seen.is_empty() {
                    // A variable can name a subclass with a different constructor.
                    return None;
                }
                self.to_constructor(&self.line(&class)?, 0, is_exact, given)
            }
            Value::Function(function, of) => {
                let there = self.origins.read(&function.path)?;
                let function = there.tokens.at(function.offset)?;
                let line = of.as_ref().and_then(|class| self.line(class));
                let is_exact = || {
                    called >= 2 && tokens.before(called) == "." && self.is_itself(read, called - 2)
                };
                let way = match &line {
                    _ if !is_run => Way::Open,
                    None if of.is_none() => Way::Plain,
                    Some(line) if is_exact() => self.of_class(&there, function, line),
                    _ => Way::Open,
                };
                self.to_function(&there, function, way, given)
            }
            _ => None,
        }
    }

    /// Does this name stand for the class itself? A parameter and a variable can hold one below it.
    fn is_itself(&self, read: &Read, name: usize) -> bool {
        if read.tokens.kind(name) != Some(Kind::Name) {
            return false;
        }
        match self.origins.at(read, name) {
            Origin::Made(path, name) => self.origins.is_declared(&path, &name),
            Origin::Inner => read.tokens.before(name) != ".",
            _ => false,
        }
    }

    /// The way to a method that is taken from a class, and that gets this class or nothing.
    fn of_class<'m>(&self, read: &Read, function: usize, line: &'m [Base]) -> Way<'m> {
        let decorators = self.decorators(read, function).unwrap_or_default();
        let is_static =
            |one: &String| matches!(&**one, "builtins.classmethod" | "builtins.staticmethod");
        let class = read.tokens.class_around(function);
        let class = class.map(|class| Base::Own(self.spot(read, class)));
        let at = line.iter().position(|base| Some(base) == class.as_ref());
        at.filter(|_| decorators.iter().any(is_static))
            .map_or(Way::Open, |at| Way::Class(line, at))
    }

    /// What the constructor of these classes does with it, from a number on. The first one is made, or perhaps one below it.
    fn to_constructor(
        &self,
        line: &[Base],
        from: usize,
        is_exact: bool,
        given: &mut Given,
    ) -> Option<bool> {
        // Else a class above it, or the class of the class, can run something in front of the constructor.
        let Base::Own(first) = line.get(from)? else {
            return None;
        };
        let is_exact = is_exact && self.makes_itself(first);
        for (at, class) in line.iter().enumerate().skip(from) {
            let Base::Own(class) = class else {
                return None;
            };
            for constructor in ["__init__", "__new__"] {
                match self.own(class, constructor)?.declared.as_slice() {
                    [] => {}
                    [function] => {
                        let there = self.origins.read(&class.path)?;
                        let way = if is_exact {
                            Way::Class(line, at)
                        } else {
                            Way::Open
                        };
                        return self.to_function(&there, *function, way, given);
                    }
                    // One of the signatures can have the parameter.
                    many if given.parameters.is_empty() => {
                        let there = self.origins.read(&class.path)?;
                        let takes = |at: &usize| there.tokens.taking(*at, given.name).is_some();
                        return many.iter().any(takes).then_some(false);
                    }
                    _ => return None,
                }
            }
            if !given.parameters.is_empty() {
                if self.has_fields(class)? {
                    return Some(false);
                }
            } else if (given.is_owner)(class, !given.seen.is_empty()) {
                return Some(self.hands_on(first, given.name) != Some(true));
            } else if !self.own(class, given.name)?.declared.is_empty() {
                return Some(false);
            }
        }
        None
    }

    /// The same for a method.
    fn to_method(&self, line: &[Base], from: usize, name: &str, given: &mut Given) -> Option<bool> {
        for (at, class) in line.iter().enumerate().skip(from) {
            let Base::Own(class) = class else {
                return None;
            };
            let own = self.own(class, name)?;
            match own.declared[..] {
                [] if own.set.is_empty() => {}
                [function] if own.set.is_empty() => {
                    let there = self.origins.read(&class.path)?;
                    let is_method = there.tokens.before(function) == "def";
                    let way = Way::Class(line, at);
                    return is_method.then(|| self.to_function(&there, function, way, given))?;
                }
                _ => return None,
            }
        }
        None
    }

    /// What a function does with it: a parameter has the name, or the function hands it on.
    fn to_function(
        &self,
        read: &Read,
        function: usize,
        way: Way,
        given: &mut Given,
    ) -> Option<bool> {
        let tokens = &read.tokens;
        let is_plain = || {
            let decorators = self.decorators(read, function)?;
            decorators.iter().all(|one| is_plain(one)).then_some(true)
        };
        if let Some(parameter) = tokens.taking(function, given.name) {
            // Leave direct calls of the asked function to the parameter search.
            if !given.parameters.is_empty() && given.seen.is_empty() {
                return None;
            }
            if !given.seen.is_empty() {
                is_plain()?;
            }
            return Some(given.parameters.contains(&self.spot(read, parameter)));
        }
        let class = match way {
            Way::Plain => None,
            Way::Class([Base::Own(class), ..], _) => Some(class.clone()),
            Way::Class(..) | Way::Open => return None,
        };
        is_plain()?;
        // What it does with it was looked at when it got it first.
        let seen = (self.spot(read, function), class);
        if !given.seen.insert(seen) {
            return Some(false);
        }
        let rest = self.rest(read, function)?;
        // In a stub nobody sees what it does.
        if is_stub(&read.path) || !has_body(tokens, function) {
            return None;
        }
        if tokens
            .inside(function)
            .any(|at| READS.contains(&tokens.text(at)))
        {
            return None;
        }
        let owners = read.owners(tokens.text(rest))?;
        let own = owners.at(rest)?.by;
        let places = owners.places.iter();
        let mut all = Vec::new();
        for place in places.filter(|place| place.by == own && place.token != rest) {
            // After something unknown it can be gone, as after `rest.pop(name)`.
            match self.step(read, place, given.name)? {
                Step::Stays => {}
                Step::Goes(called) => all.push(called),
            }
        }
        let mut is_clear = true;
        for called in all {
            match self.limited(|| self.handed(read, (function, called), way, given)) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => is_clear = false,
            }
        }
        is_clear.then_some(false)
    }

    /// Who gets what a function hands on: the class that is made for `cls(**rest)`, and for `super()` the next one in its
    /// line. That is not always one above the class around the function.
    fn handed(
        &self,
        read: &Read,
        (function, called): (usize, usize),
        way: Way,
        given: &mut Given,
    ) -> Option<bool> {
        let tokens = &read.tokens;
        let Way::Class(line, at) = way else {
            return self.to_call(read, called, given);
        };
        let name = tokens.text(called);
        if let Some(class) = tokens.super_of(called) {
            if tokens.class_around(function) != Some(class)
                || !matches!(self.before(read, called - 1), Some(Value::Super(_)))
            {
                return None;
            }
            return match name {
                "__init__" => self.to_constructor(line, at + 1, true, given),
                _ => self.to_method(line, at + 1, name, given),
            };
        }
        // Does this name stand for the first parameter of the method?
        let is_receiver = |token: usize| {
            let owners = read.owners(tokens.text(token));
            let made = owners.and_then(|owners| {
                let mut made = owners.made_by(owners.at(token)?.by);
                let first = made.next()?;
                made.next().is_none().then_some(first)
            });
            let first = made.filter(|_| tokens.before(token) != ".");
            let of = first.and_then(|first| receives_class(tokens, first));
            of.filter(|(method, _)| *method == function)
                .map(|(_, is_class)| is_class)
        };
        if let Some(is_class) = is_receiver(called) {
            if is_class {
                self.to_constructor(line, 0, true, given)
            } else {
                self.to_method(line, 0, "__call__", given)
            }
        } else if called >= 2 && tokens.before(called) == "." && is_receiver(called - 2).is_some() {
            self.to_method(line, 0, name, given)
        } else {
            self.to_call(read, called, given)
        }
    }

    /// What a function does with `rest` at this place. Nothing when it can look at every name in it.
    fn step(&self, read: &Read, place: &Known, name: &str) -> Option<Step> {
        let (tokens, at) = (&read.tokens, place.token);
        let (before, next) = (tokens.before(at), tokens.text(at + 1));
        // A text that is not the name of our argument.
        let is_other = |text: usize| {
            if tokens.kind(text) != Some(Kind::Text) {
                return false;
            }
            let content = &tokens.source().as_str()[tokens.content(text)];
            content != name && !content.contains('\\')
        };
        if place.is_made {
            return None;
        }
        let stays = match (before, next) {
            ("**", "," | ")") if matches!(tokens.before(at - 1), "(" | ",") => {
                let open = tokens.bracket(at)?;
                let is_call = tokens.is(open, "(") && !tokens.has_bases(open);
                return tokens.called(at).filter(|_| is_call).map(Step::Goes);
            }
            (_, "[") => is_other(at + 2) && tokens.is(at + 3, "]"),
            (_, ".") => match tokens.text(at + 2) {
                "get" | "pop" | "setdefault" => {
                    tokens.is(at + 3, "(")
                        && is_other(at + 4)
                        && matches!(tokens.text(at + 5), "," | ")")
                }
                "update" if tokens.is(at + 3, "(") => {
                    // A mapping or another unpacking could replace the key.
                    let end = tokens.end_of_part(at + 4, &[")"])?;
                    let mut keys = (at + 4..end).filter(|key| {
                        tokens.bracket(*key) == Some(at + 3)
                            && matches!(tokens.before(*key), "(" | ",")
                    });
                    keys.all(|key| tokens.role_of(key) == Role::Argument && !tokens.is(key, name))
                }
                _ => false,
            },
            ("in", _) => is_test(tokens, at - 1),
            // `f"{rest}"`
            ("not", _) | ("{", "}") => true,
            ("if" | "elif" | "while", ":" | "and" | "or" | "else") => true,
            ("(", ")") => {
                let shows = at.checked_sub(2)?;
                SHOWS.contains(&tokens.text(shows))
                    && matches!(self.origins.at(read, shows), Origin::Foreign(whole) if whole.starts_with("builtins."))
            }
            _ => false,
        };
        stays.then_some(Step::Stays)
    }

    /// The parameter that takes every argument with a name for which there is no other one. Nothing when its type lists names.
    fn rest(&self, read: &Read, function: usize) -> Option<usize> {
        let tokens = &read.tokens;
        let rest = tokens.around(function).find(|at| {
            let open = tokens.bracket(*at);
            tokens.before(*at) == "**"
                && tokens.role_of(*at) == Role::Parameter
                && open.and_then(|open| tokens.function(open)) == Some(function)
        })?;
        // `**rest: Unpack[Cart]` with a `TypedDict`
        let end = tokens.end_of_part(rest, &[",", ")"])?;
        let is_listed = |at| {
            tokens.kind(at) == Some(Kind::Text)
                || tokens.is(at, "Unpack")
                || tokens.is(at + 1, "[")
                    && tokens.kind(at) == Some(Kind::Name)
                    && crate::quoted::typing(&self.origins.at(read, at)) == Some("Unpack")
        };
        (!(rest..end).any(is_listed)).then_some(rest)
    }
}

/// Is there more than `...` in this function?
fn has_body(tokens: &Tokens, function: usize) -> bool {
    let Some(colon) = tokens.end_of_part(function, &[":"]) else {
        return false;
    };
    let mut body = colon + 1..tokens.inside(function).end;
    body.any(|at| tokens.kind(at) == Some(Kind::Name))
}

/// Does this `in` ask whether something is there? The other one belongs to a loop.
fn is_test(tokens: &Tokens, sign: usize) -> bool {
    let bracket = tokens.bracket(sign);
    let start = bracket.map_or_else(|| tokens.statement(sign), |open| open + 1);
    let own = (start..sign)
        .rev()
        .filter(|at| tokens.bracket(*at) == bracket);
    let mut words = own.map(|at| tokens.text(at));
    let word = words.find(|word| matches!(*word, "and" | "for" | "if" | "in" | "not" | "or"));
    word != Some("for")
}
