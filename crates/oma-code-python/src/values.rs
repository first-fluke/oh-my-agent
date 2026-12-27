//! What a value is, as far as the text says it plainly.
//!
//! In a method `self` is an object of the class around it, `Cart()` gives a `Cart`, and a type can stand beside a variable, a
//! parameter or a function. Where the way of the program decides what a value is, nothing is told.

mod given;
mod members;
mod natures;
mod parents;
mod types;

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashMap as HashMap;

use self::members::{Line, Own};
pub use self::natures::Nature;
use self::natures::View;
use self::types::text_of;
use crate::influence::is_builtin;
use crate::origins::{Origin, Origins, Read};
use crate::quoted::typing;
use crate::scopes::Scope;
use crate::stubs::Stubs;
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::Spot;

/// What a value is. A class and a function are known by the places of their names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// An object of this class.
    Object(Spot),
    /// The class itself.
    Class(Spot),
    /// What `super()` gives in this class.
    Super(Spot),
    /// A function, and the class of the object that a method was taken from.
    Function(Spot, Option<Spot>),
    /// A module of the project, by its path without an ending.
    Module(String),
    /// The callable inspected by `inspect.signature`.
    Signature(Box<Value>),
    /// Something in a package as it is there, by its whole name.
    Foreign(String),
    /// An object of a class of Python, by the whole name of the class.
    Outside(String),
    /// The same for one that everybody knows, like a text or a list.
    Builtin(Inside),
    /// It gives this one behind `with`.
    Manager(Box<Value>),
    /// It gives this one when it is called.
    Method(Box<Value>),
}

/// What an object of Python itself holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inside {
    Unknown,
    /// It gives these one after the other, as a list does.
    Each(Box<Value>),
    /// It has these behind its keys, as a dictionary does.
    Keyed(Box<Value>),
}

/// So many values lead from one to the next at most.
const DEPTH: usize = 50;
/// So many places of one name are compared at most.
const PLACES: usize = 8;

/// Decorators that leave what a function gives as it is.
const PLAIN: [&str; 10] = [
    "abc.abstractmethod",
    "builtins.classmethod",
    "builtins.staticmethod",
    "functools.cache",
    "functools.lru_cache",
    "functools.lru_cache()",
    "typing.final",
    "typing.override",
    "typing_extensions.final",
    "typing_extensions.override",
];
/// Decorators of functions that stand behind `with`.
const ENTERED: [&str; 2] = [
    "contextlib.asynccontextmanager",
    "contextlib.contextmanager",
];

/// The method that this is the first parameter of, and whether it stands for the class and not for an object of it. Nothing
/// for every other parameter.
fn receives_class(tokens: &Tokens, name: usize) -> Option<(usize, bool)> {
    let open = tokens.bracket(name)?;
    let function = tokens.function(open)?;
    let has = |name: &str| tokens.decorators(function).any(|at| tokens.is(at, name));
    if name != open + 1 || has("staticmethod") {
        return None;
    }
    let of_class = ["__class_getitem__", "__init_subclass__", "__new__"];
    let is_class = has("classmethod") || of_class.contains(&tokens.text(function));
    Some((function, is_class))
}

/// Does this decorator leave what a function takes and gives as the text says it?
pub fn is_plain(decorator: &str) -> bool {
    PLAIN.contains(&decorator) || ENTERED.contains(&decorator)
}

/// What a file does with its values that can make something else of them.
#[derive(Default)]
struct Changes {
    /// Names that it looks at more closely.
    narrowed: HashMap<String, Vec<usize>>,
    /// Where an attribute with a name gets a value: `cart` in `shop.cart = Cart()`.
    set: HashMap<String, Vec<usize>>,
    /// Names that can stand for the same as another one: `cart` in `if cart is shop.cart`.
    compared: HashMap<String, Vec<usize>>,
}

type Members = HashMap<(Spot, String), Option<Rc<Own>>>;

pub struct Values<'o, 'f> {
    origins: &'o Origins<'f>,
    changes: RefCell<HashMap<ProjectPath, Rc<Changes>>>,
    /// What names get at their places, for who reads them from far and for the others.
    known: RefCell<HashMap<(Spot, bool), Option<Value>>>,
    lines: RefCell<HashMap<Spot, Option<Line>>>,
    /// The classes in the brackets behind others.
    parents: RefCell<HashMap<Spot, Rc<Vec<Spot>>>>,
    owns: RefCell<Members>,
    /// What names get at their places, and what stands for a type there.
    natures: RefCell<HashMap<(Spot, View), Option<Nature>>>,
    depth: Cell<usize>,
}

impl<'o, 'f> Values<'o, 'f> {
    pub fn new(origins: &'o Origins<'f>) -> Self {
        Self {
            origins,
            changes: RefCell::default(),
            known: RefCell::default(),
            lines: RefCell::default(),
            parents: RefCell::default(),
            owns: RefCell::default(),
            natures: RefCell::default(),
            depth: Cell::default(),
        }
    }

    fn stubs(&self) -> &Stubs {
        self.origins.stubs()
    }

    /// The value that ends in front of a token, like that of `cart.total` in front of its dot. Nothing when more than the
    /// text decides what it is.
    pub fn before(&self, read: &Read, end: usize) -> Option<Value> {
        self.limited(|| self.ending(read, end))
    }

    /// Type arguments, nested expressions and base classes can all refer to one another.
    fn limited<T>(&self, read: impl FnOnce() -> Option<T>) -> Option<T> {
        let depth = self.depth.get();
        if depth == DEPTH {
            return None;
        }
        self.depth.set(depth + 1);
        let value = read();
        self.depth.set(depth);
        value
    }

    fn ending(&self, read: &Read, end: usize) -> Option<Value> {
        let tokens = &read.tokens;
        let last = end.checked_sub(1)?;
        if tokens.kind(last) == Some(Kind::Name) {
            return self.named(read, last);
        }
        let open = tokens.bracket(last)?;
        match tokens.text(last) {
            // `(cart or Cart()).total`
            ")" if !tokens.is_behind_value(open) => self.expression(read, open + 1..last),
            ")" if tokens.before(open) == "super" => {
                if self.origins.at(read, open - 1) != Origin::Foreign("builtins.super".to_owned()) {
                    return None;
                }
                let class = tokens.super_of(end + 1)?;
                // A class local to a function can hide a base of the same name.
                if !read.functions(class).is_empty() {
                    return None;
                }
                Some(Value::Super(self.spot(read, class)))
            }
            ")" => self.called(read, open, false),
            "]" if tokens.is_behind_value(open) => {
                let mut own = (open + 1..last).filter(|at| tokens.bracket(*at) == Some(open));
                let is_part = own.any(|at| tokens.is(at, ":"));
                match self.before(read, open)? {
                    of @ Value::Builtin(Inside::Each(_)) if is_part => Some(of),
                    Value::Builtin(Inside::Each(one) | Inside::Keyed(one)) => Some(*one),
                    // `Box[Cart]()`
                    of @ Value::Class(_) => Some(of),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// What a call gives, by the bracket with its arguments.
    fn called(&self, read: &Read, open: usize, is_awaited: bool) -> Option<Value> {
        let given = self.by_function(read, open).filter(|_| !is_awaited);
        given.or_else(|| {
            let called = self.before(read, open)?;
            if !is_awaited && matches!(&called, Value::Foreign(name) if name == "inspect.signature")
            {
                let end = read.tokens.end_of_part(open + 1, &[",", ")"])?;
                let inspected = self.expression(read, open + 1..end)?;
                match &inspected {
                    Value::Function(at, _) => {
                        let there = self.origins.read(&at.path)?;
                        let function = there.tokens.at(at.offset)?;
                        if !there.tokens.decorators(function).is_empty() {
                            return None;
                        }
                    }
                    Value::Class(_) => {}
                    _ => return None,
                }
                return Some(Value::Signature(Box::new(inspected)));
            }
            // A mapping may return the caller's default instead of a stored value.
            if matches!(called, Value::Method(_)) {
                let end = read.tokens.end_of_part(open + 1, &[",", ")"])?;
                if matches!(read.tokens.text(open + 1), "*" | "**")
                    || read.tokens.is(end, ",") && !read.tokens.is(end + 1, ")")
                {
                    return None;
                }
            }
            self.result(&called, is_awaited)
        })
    }

    /// What a function of Python itself gives, by its first argument.
    fn by_function(&self, read: &Read, open: usize) -> Option<Value> {
        let tokens = &read.tokens;
        let name = open.checked_sub(1)?;
        let text = tokens.text(name);
        if !matches!(text, "cast" | "copy" | "deepcopy") && !is_builtin(text) {
            return None;
        }
        let Origin::Foreign(name) = self.origins.at(read, name) else {
            return None;
        };
        let first = open + 1..tokens.end_of_part(open + 1, &[",", ")"])?;
        let unknown = Value::Builtin(Inside::Unknown);
        match &*name {
            "typing.cast" => self.typed(read, first.start, text_of(tokens, &first)?, None),
            "copy.copy" | "copy.deepcopy" => self.expression(read, first),
            "builtins.frozenset" | "builtins.iter" | "builtins.list" | "builtins.reversed"
            | "builtins.set" | "builtins.sorted" | "builtins.tuple" => {
                let given = self.expression(read, first);
                let is_list = |given: &Value| matches!(given, Value::Builtin(Inside::Each(_)));
                Some(given.filter(is_list).unwrap_or(unknown))
            }
            // `next(carts, None)`
            "builtins.next" => {
                let end = first.end;
                let is_one =
                    tokens.is(end, ")") || tokens.is(end + 1, "None") && tokens.is(end + 2, ")");
                is_one.then(|| self.expression(read, first)?.each())?
            }
            "builtins.bytes" | "builtins.dict" | "builtins.float" | "builtins.int"
            | "builtins.len" | "builtins.range" | "builtins.repr" | "builtins.str" => Some(unknown),
            _ => None,
        }
    }

    /// What stands behind a name, with everything in front of it: `shop.cart.Cart`, `self.cart`.
    pub fn named(&self, read: &Read, token: usize) -> Option<Value> {
        let tokens = &read.tokens;
        let name = tokens.text(token);
        let changes = self.changes(read);
        let origin = self.origins.at(read, token);
        // No check makes something else of a class or a function.
        let is_fixed =
            matches!(&origin, Origin::Made(path, name) if self.origins.is_declared(path, name));
        if !is_fixed && changes.is_narrowed(read, token) {
            return None;
        }
        match origin {
            Origin::Made(path, name) => {
                let there = self.origins.read(&path)?;
                let is_far = path != read.path || !read.functions(token).is_empty();
                if path != read.path && self.origins.depends_on_order(&there) {
                    return None;
                }
                return self.joined(&there, &there.made(&name), is_far);
            }
            Origin::Module(there) => return Some(Value::Module(there)),
            Origin::Foreign(name) => {
                let builtin = name.strip_prefix("builtins.");
                // A number and a name that nobody knows are nothing of Python.
                return builtin
                    .is_none_or(is_builtin)
                    .then_some(Value::Foreign(name));
            }
            Origin::Inner | Origin::Value | Origin::Unclear => {}
        }
        if tokens.before(token) != "." {
            let owners = read.owners(name)?;
            let made: Vec<_> = owners.made_by(owners.at(token)?.by).collect();
            return self.joined(read, &made, false);
        }
        let of = self.before(read, token - 1)?;
        let declared = self.declaration(&of, name);
        // Behind `shop.cart = LargeCart()` it can be an object of a lower class.
        let functions = read.functions(token);
        let is_changed = changes.set.get(name).is_some_and(|set| {
            set.iter().any(|at| {
                let is_here = match read.functions(*at)[..] {
                    [inner, ..] => functions.contains(&inner),
                    [] => functions.is_empty(),
                };
                is_here && declared.as_ref() != Some(&self.spot(read, *at))
            })
        });
        self.member(&of, name).filter(|_| !is_changed)
    }

    /// The value that something gets at all of these places. Some can say that there is none yet: `cart = None`. Who reads it
    /// from far sees nothing but the type, if one stands there.
    fn joined(&self, read: &Read, places: &[usize], is_far: bool) -> Option<Value> {
        let tokens = &read.tokens;
        if is_far {
            let mut typed = places.iter().filter(|at| tokens.has_type(**at));
            if let Some(first) = typed.next() {
                let first = typed.next().is_none().then_some(*first);
                return self.made(read, first?, true);
            }
        }
        let is_nothing = |at: &usize| {
            let is_none = tokens.is(at + 1, "=") && tokens.is(at + 2, "None");
            is_none && tokens.around(*at).end == at + 3
        };
        let places = places.iter().copied().filter(|at| !is_nothing(at));
        let places: Vec<_> = places.take(PLACES + 1).collect();
        if places.len() > PLACES {
            return None;
        }
        same(places.into_iter().map(|at| self.made(read, at, is_far)))
    }

    /// The value that a name or an attribute gets at a place.
    fn made(&self, read: &Read, name: usize, is_far: bool) -> Option<Value> {
        let key = (self.spot(read, name), is_far);
        if let Some(known) = self.known.borrow().get(&key) {
            return known.clone();
        }
        // Until more is known, so that a circle ends.
        self.known.borrow_mut().insert(key.clone(), None);
        let value = self.gets(read, name, is_far);
        self.known.borrow_mut().insert(key, value.clone());
        value
    }

    fn gets(&self, read: &Read, name: usize, is_far: bool) -> Option<Value> {
        let tokens = &read.tokens;
        let begin = crate::scopes::simple(tokens, &tokens.around(name), name);
        match tokens.role_of(name) {
            Role::Declared if tokens.before(name) == "class" => {
                // A decorator may replace the class with an unrelated one.
                for decorator in self.decorators(read, name)? {
                    if !matches!(
                        decorator.as_str(),
                        "dataclasses.dataclass"
                            | "dataclasses.dataclass()"
                            | "typing.final"
                            | "typing_extensions.final"
                            | "enum.unique"
                    ) {
                        return None;
                    }
                }
                return Some(Value::Class(self.spot(read, name)));
            }
            Role::Declared => return Some(Value::Function(self.spot(read, name), None)),
            Role::Parameter => return self.parameter(read, name),
            Role::Name if name == begin => return self.assigned(read, name, is_far),
            Role::Attribute if name == begin + 2 => return self.assigned(read, name, is_far),
            Role::Name if tokens.is(name + 1, "in") => return self.looped(read, name),
            Role::Name if tokens.before(name) == "as" => {}
            _ => return None,
        }
        let value = tokens.value(name - 1);
        let is_async = tokens.is(begin, "async");
        let given = self.expression(read, value..name - 1)?;
        let word = tokens.text(begin + usize::from(is_async));
        match (word, tokens.before(value), given) {
            ("with", "with" | "," | "(", given) => self.entered(&given, is_async),
            ("except", "except", Value::Class(class)) => Some(Value::Object(class)),
            _ => None,
        }
    }

    /// The value of a name in a loop: `cart` in `for cart in carts`, `for at, cart in enumerate(carts)` and
    /// `for name, cart in carts.items()`.
    fn looped(&self, read: &Read, name: usize) -> Option<Value> {
        let tokens = &read.tokens;
        let ends: &[&str] = match tokens.bracket(name) {
            Some(_) => &["if", "for", "async", ")", "]", "}"],
            None => &[":"],
        };
        let all = name + 2..tokens.end_of_part(name, ends)?;
        if tokens.before(name) == "for" {
            return self.expression(read, all)?.each();
        }
        let is_second = name > 2 && tokens.before(name) == "," && tokens.before(name - 2) == "for";
        let last = all.end - 1;
        let open = tokens.bracket(last).filter(|_| tokens.is(last, ")"))?;
        let enumerate = Origin::Foreign("builtins.enumerate".to_owned());
        if !is_second || tokens.value(all.end) != all.start {
            None
        } else if self.origins.at(read, open - 1) == enumerate {
            self.expression(read, open + 1..last)?.each()
        } else if tokens.is(open - 1, "items") && open + 1 == last && open >= all.start + 3 {
            match self.before(read, open - 2)? {
                Value::Builtin(Inside::Keyed(one)) => Some(*one),
                _ => None,
            }
        } else {
            None
        }
    }

    /// What stands behind a name that gets a value: `= Cart()`, `: Cart`, `: Cart = make()`.
    fn assigned(&self, read: &Read, name: usize, is_far: bool) -> Option<Value> {
        let tokens = &read.tokens;
        let all = tokens.around(name);
        let own = crate::scopes::simple(tokens, &all, name)..name + 1;
        let behind = name + 1..all.end;
        let mut signs = behind.clone().filter(|at| tokens.bracket(*at).is_none());
        let sign = signs.find(|at| tokens.is(*at, "="));
        let value = sign.map(|sign| {
            let mut parts = parts(tokens, sign + 1..behind.end);
            // `cart = cart or Cart()` says nothing new with the first one.
            parts.retain(|part| {
                let mut both = own.clone().zip(part.clone());
                own.len() != part.len() || both.any(|(a, b)| !tokens.is(a, tokens.text(b)))
            });
            parts
        });
        let given = |value: Vec<Range<usize>>| {
            let values = value.into_iter();
            same(values.map(|part| self.expression(read, part)))
        };
        if sign == Some(behind.start) {
            return given(value?);
        }
        if !tokens.is(behind.start, ":") {
            return None;
        }
        let types = behind.start + 1..sign.unwrap_or(behind.end);
        // `carts: Final = Cart()`
        if types.len() == 1 && typing(&self.origins.at(read, types.start)) == Some("Final") {
            return given(value?);
        }
        let class = tokens.class_around(name);
        let itself = class.map(|class| Value::Object(self.spot(read, class)));
        let text = text_of(tokens, &types)?;
        let typed = self.typed(read, types.start, text, itself.as_ref())?;
        // The value can belong to a class that is made from this one.
        let is_same = is_far
            || matches!(typed, Value::Builtin(_))
            || value.is_none_or(|value| value.is_empty() || given(value).as_ref() == Some(&typed));
        is_same.then_some(typed)
    }

    fn parameter(&self, read: &Read, name: usize) -> Option<Value> {
        let tokens = &read.tokens;
        let open = tokens.bracket(name)?;
        let function = tokens.function(open)?;
        if matches!(tokens.before(name), "*" | "**") {
            return None;
        }
        let class = match read.around(function)[0] {
            Scope::Class(class) => Some(self.spot(read, class + 1)),
            _ => None,
        };
        if tokens.is(name + 1, ":") {
            let types = name + 2..tokens.end_of_part(name + 2, &[",", "=", ")"])?;
            let text = text_of(tokens, &types)?;
            let itself = class.map(Value::Object);
            return self.typed(read, types.start, text, itself.as_ref());
        }
        let (_, is_class) = receives_class(tokens, name)?;
        Some(if is_class {
            Value::Class(class?)
        } else {
            Value::Object(class?)
        })
    }

    /// What an expression gives when nothing but names, dots, calls and simple values stand in it. All that `a or b` and
    /// `a if c else b` can give have to be the same.
    fn expression(&self, read: &Read, all: Range<usize>) -> Option<Value> {
        let tokens = &read.tokens;
        let parts = parts(tokens, all.clone());
        match &parts[..] {
            [part] if *part == all => {}
            _ => return same(parts.into_iter().map(|part| self.expression(read, part))),
        }
        let (first, last) = (all.start, all.end - 1);
        let text = tokens.text(first);
        let is_plain = tokens.kind(first) == Some(Kind::Text)
            || matches!(text, "True" | "False")
            || text.starts_with(|c: char| c.is_ascii_digit());
        if first == last && is_plain {
            return Some(Value::Builtin(Inside::Unknown));
        }
        if matches!(text, "[" | "{") && tokens.bracket(last) == Some(first) {
            return Some(Value::Builtin(self.display(read, first, last)));
        }
        let is_awaited = text == "await";
        let begin = first + usize::from(is_awaited);
        if begin > last || tokens.value(all.end) != begin {
            return None;
        }
        if !is_awaited {
            return self.before(read, all.end);
        }
        let open = tokens.bracket(last).filter(|_| tokens.is(last, ")"))?;
        self.called(read, open, true)
    }

    /// What `[Cart(), Cart()]` and `[Cart(one) for one in all]` hold.
    fn display(&self, read: &Read, open: usize, close: usize) -> Inside {
        let tokens = &read.tokens;
        let mut begin = open + 1;
        let mut each = Vec::new();
        while tokens.is(open, "[") && begin < close {
            let end = tokens.end_of_part(begin, &[",", "for", "async", "]"]);
            let end = end.unwrap_or(close);
            each.push(begin..end);
            begin = if tokens.is(end, ",") { end + 1 } else { close };
        }
        if each.len() > PLACES {
            return Inside::Unknown;
        }
        let each = each.into_iter().map(|one| self.expression(read, one));
        same(each).map_or(Inside::Unknown, |one| Inside::Each(Box::new(one)))
    }

    /// What a call of this gives.
    fn result(&self, called: &Value, is_awaited: bool) -> Option<Value> {
        let (function, of) = match called {
            Value::Method(given) => return (!is_awaited).then(|| (**given).clone()),
            Value::Class(class) => {
                let is_itself = !is_awaited && self.makes_itself(class);
                return is_itself.then(|| Value::Object(class.clone()));
            }
            Value::Function(function, of) => (function, of),
            Value::Foreign(whole) => return same(self.forms(whole, is_awaited).into_iter()),
            _ => return None,
        };
        let read = self.origins.read(&function.path)?;
        let tokens = &read.tokens;
        let name = tokens.at(function.offset)?;
        let decorators = self.decorators(&read, name)?;
        let is_manager = decorators.iter().any(|one| ENTERED.contains(&&**one));
        if !decorators.iter().all(|one| is_plain(one)) {
            return None;
        }
        let itself = of.clone().map(Value::Object);
        let given = self.written(&read, name, itself.as_ref())?;
        if is_manager {
            let one = Box::new(given.each()?);
            return (!is_awaited).then_some(Value::Manager(one));
        }
        let is_async = tokens.is(tokens.statement(name), "async");
        (is_async == is_awaited).then_some(given)
    }

    /// What a function or a class of Python gives when it is called, in each of its forms.
    fn forms(&self, whole: &str, is_awaited: bool) -> Vec<Option<Value>> {
        let Some(there) = self.stubs().find(whole) else {
            return vec![None];
        };
        if there.is_class() {
            let is_itself = !is_awaited && self.stubs().makes_itself(&there);
            return vec![is_itself.then(|| Value::Outside(whole.to_owned()))];
        }
        let class = whole.rsplit_once('.');
        let itself = class.map(|(class, _)| Value::Outside(class.to_owned()));
        let tokens = &there.read.tokens;
        let forms = there.places.iter().map(|at| {
            let is_async = tokens.is(tokens.statement(*at), "async");
            let given = self.written(&there.read, *at, itself.as_ref())?;
            if there.is_manager(*at) {
                let one = Box::new(given.each()?);
                return (!is_awaited).then_some(Value::Manager(one));
            }
            (is_async == is_awaited).then_some(given)
        });
        forms.collect()
    }

    /// The whole names of the decorators of a function or a method, with `()` behind those that are called. Nothing when
    /// nobody can tell them.
    pub fn decorators(&self, read: &Read, name: usize) -> Option<Vec<String>> {
        let tokens = &read.tokens;
        let all = tokens.decorators(name);
        let mut names = Vec::new();
        for begin in all.filter(|at| tokens.is(*at, "@") && tokens.statement(*at) == *at) {
            let end = tokens.around(begin).end;
            let call = tokens.bracket(end - 1);
            let call = call.filter(|_| tokens.is(end - 1, ")"));
            let end = call.unwrap_or(end);
            if tokens.chain(end).last() != Some(&(begin + 1)) {
                return None;
            }
            let Origin::Foreign(name) = self.origins.at(read, end - 1) else {
                return None;
            };
            names.push(if call.is_some() { name + "()" } else { name });
        }
        Some(names)
    }

    /// What `with` gives from this value.
    fn entered(&self, given: &Value, is_async: bool) -> Option<Value> {
        let name = if is_async { "__aenter__" } else { "__enter__" };
        let class = match given {
            Value::Manager(one) => return Some((**one).clone()),
            Value::Object(class) => class,
            Value::Outside(class) => {
                let forms = self.forms(&format!("{class}.{name}"), is_async);
                return same(forms.into_iter());
            }
            _ => return None,
        };
        let (place, own) = self.places(given, name)?;
        let [function] = own.declared[..] else {
            return None;
        };
        let read = self.origins.read(&place.path)?;
        let tokens = &read.tokens;
        if tokens.around(function).any(|at| tokens.is(at, "->")) {
            let function = Value::Function(self.spot(&read, function), Some(class.clone()));
            return self.result(&function, is_async);
        }
        // Most of them say nothing and give the object itself.
        let all = tokens.inside(function);
        let gives: Vec<_> = all
            .filter(|at| matches!(tokens.text(*at), "return" | "yield"))
            .collect();
        let is_self = |at: &usize| {
            let is_end = tokens.around(*at).end == at + 2;
            is_end && tokens.is(*at, "return") && tokens.is(at + 1, "self")
        };
        (!gives.is_empty() && gives.iter().all(is_self)).then(|| given.clone())
    }

    fn changes(&self, read: &Read) -> Rc<Changes> {
        let known = self.changes.borrow().get(&read.path).cloned();
        known.unwrap_or_else(|| {
            let changes = Rc::new(Changes::of(&read.tokens));
            let mut known = self.changes.borrow_mut();
            known.insert(read.path.clone(), Rc::clone(&changes));
            changes
        })
    }

    fn spot(&self, read: &Read, token: usize) -> Spot {
        Spot::new(&read.path, read.tokens.range(token).start)
    }
}

impl Value {
    /// What it gives one after the other.
    fn each(self) -> Option<Self> {
        match self {
            Self::Builtin(Inside::Each(one)) => Some(*one),
            _ => None,
        }
    }
}

impl Changes {
    /// A check on one local variable cannot narrow another function's variable
    /// with the same spelling. A closure can still see the very same binding.
    fn is_narrowed(&self, read: &Read, token: usize) -> bool {
        let name = read.tokens.text(token);
        let Some(checks) = self.narrowed.get(name) else {
            return false;
        };
        let owners = read.owners(name);
        let by = |at| Some(owners.as_ref()?.at(at)?.by);
        let here = by(token);
        let Some(Scope::Function(function)) = here else {
            return true;
        };
        let tokens = &read.tokens;
        let statement = tokens.around(token);
        let mut later = false;
        for &at in checks {
            match by(at) {
                Some(Scope::Function(other)) if other != function => continue,
                Some(Scope::Function(_)) if at >= statement.end => later = true,
                _ => return true,
            }
        }
        // A statement directly in the function runs before the next one.
        // A loop can come back here. Closures, generators and type aliases can run later.
        later
            && (tokens.above(token).next() != Some(function)
                || statement.clone().any(|at| match tokens.text(at) {
                    "def" | "class" | "while" | "lambda" | "type" => true,
                    "for" => at != statement.start,
                    _ => false,
                }))
    }

    fn record(&mut self, tokens: &Tokens, at: usize) {
        self.narrowed
            .entry(tokens.text(at).to_owned())
            .or_default()
            .push(at);
    }

    /// A check or assignment can narrow one element. Leave its container to
    /// `ty` as well, including nested subscripts.
    fn narrow(&mut self, tokens: &Tokens, mut end: usize) {
        while tokens.before(end) == "]" {
            let Some(open) = tokens.bracket(end - 1) else {
                return;
            };
            end = open;
        }
        if let Some(at) = end
            .checked_sub(1)
            .filter(|at| tokens.kind(*at) == Some(Kind::Name))
        {
            self.record(tokens, at);
        }
    }

    /// Both names of `cart is shop.cart`. With `None` nobody learns what the other one is.
    fn compare(&mut self, tokens: &Tokens, sign: usize) {
        let mut behind = sign + 1 + usize::from(tokens.is(sign + 1, "not"));
        if matches!(tokens.text(behind), "None" | "True" | "False") {
            return;
        }
        while tokens.is(behind + 1, ".") {
            behind += 2;
        }
        let before = sign.saturating_sub(1);
        // `(cart := make()) is shop.cart`
        let open = tokens.bracket(before).filter(|_| tokens.is(before, ")"));
        for name in [open.map_or(before, |open| open + 1), behind] {
            if tokens.kind(name) == Some(Kind::Name) {
                let known = self.compared.entry(tokens.text(name).to_owned());
                known.or_default().push(name);
            }
        }
    }

    fn of(tokens: &Tokens) -> Self {
        let mut all = Self::default();
        for at in 0..tokens.len() {
            if tokens.is(at, "]") && tokens.is(at + 1, "=") {
                all.narrow(tokens, at + 1);
            }
            if tokens.kind(at) != Some(Kind::Name) {
                continue;
            }
            let word = tokens.text(at);
            if word == "is" {
                all.compare(tokens, at);
                continue;
            }
            if word == "__class__" && tokens.before(at) == "." {
                all.narrow(tokens, at - 1);
            }
            match tokens.text(at + 1) {
                "=" if tokens.before(at) == "." => {
                    all.set.entry(word.to_owned()).or_default().push(at);
                }
                "(" if tokens.before(at) != "def" => {
                    // `isinstance(cart, Order)`, `type(cart) is Order`, `if is_order(cart):`
                    let Some(end) = tokens.end_of_part(at + 2, &[",", ")"]) else {
                        continue;
                    };
                    let is_question = match word {
                        "isinstance" | "issubclass" => true,
                        "type" => {
                            let signs = ["is", "==", "!=", "in", "not"];
                            signs.contains(&tokens.text(end + 1))
                                || signs.contains(&tokens.before(at))
                        }
                        _ => !is_builtin(word) && is_in_condition(tokens, at),
                    };
                    if is_question {
                        all.narrow(tokens, end);
                    }
                }
                _ if word == "match" && tokens.statement(at) == at => {
                    for token in at + 1..tokens.around(at).end {
                        if tokens.kind(token) == Some(Kind::Name) {
                            all.record(tokens, token);
                        }
                    }
                }
                _ => {}
            }
        }
        all
    }
}

/// Can what this function says decide which way the program goes?
fn is_in_condition(tokens: &Tokens, name: usize) -> bool {
    let words = ["if", "elif", "while", "assert", "and", "or", "not"];
    (tokens.statement(name)..name).any(|at| words.contains(&tokens.text(at)))
}

/// The one value that all of these are.
fn same(values: impl Iterator<Item = Option<Value>>) -> Option<Value> {
    let mut known = None;
    for value in values {
        let value = value?;
        known = Some(match known {
            None => value,
            Some(known) if known == value => value,
            Some(Value::Builtin(_)) if matches!(value, Value::Builtin(_)) => {
                Value::Builtin(Inside::Unknown)
            }
            Some(_) => return None,
        });
    }
    known
}

/// What an expression can give: `a` and `b` in `a or b` and in `a if c else b`, without `None`.
fn parts(tokens: &Tokens, all: Range<usize>) -> Vec<Range<usize>> {
    if all.is_empty() {
        return vec![];
    }
    let around = tokens.bracket(all.start);
    let mut parts = Vec::new();
    let mut begin = Some(all.start);
    for at in all.clone().filter(|at| tokens.bracket(*at) == around) {
        let word = tokens.text(at);
        match word {
            // What stands behind it belongs to it.
            "lambda" => return vec![all],
            "or" | "if" | "else" => {
                parts.extend(begin.map(|begin| begin..at));
                begin = (word != "if").then_some(at + 1);
            }
            _ => {}
        }
    }
    parts.extend(begin.map(|begin| begin..all.end));
    parts.retain(|part| !part.is_empty() && !(part.len() == 1 && tokens.is(part.start, "None")));
    parts
}
