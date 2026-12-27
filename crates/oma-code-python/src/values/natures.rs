//! Can a value be a module?
//!
//! What a module makes is taken from the module, or from what stands for it. An object of a class is no module, whatever the
//! program does, and neither is a class, a function or what an operator gives. So often nobody has to know what it is.

use std::ops::Range;

use oma_code_core::ProjectPath;

use super::members::Base;
use super::types::{split, text_of};
use super::{ENTERED, Inside, Value, Values, is_plain};
use crate::influence::is_builtin;
use crate::origins::{Origin, Read};
use crate::quoted::typing;
use crate::scopes::{Scope, simple};
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::Spot;

/// What the text says about a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    /// It is something else than a module.
    Thing,
    /// Nobody says what it is, like a parameter without a type and all that is taken from it.
    Unknown,
    /// More than the text decides it.
    Unclear,
}

/// How somebody looks at a name that gets a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum View {
    /// In the same function, where the value counts that it has got.
    Near,
    /// From another one, where only its type counts, if one stands there.
    Far,
    /// As a type, like `Carts` in `Carts = list[Cart]`.
    Type,
    /// As a function, for what a call of it gives.
    Call,
}

/// Decorators that make a value of a method.
const PROPERTIES: [&str; 2] = ["builtins.property", "functools.cached_property"];
/// Functions of Python that can give more than their types say.
const GETTERS: [&str; 1] = ["builtins.getattr"];
/// With one of these methods an object can have every name.
const ANSWERING: [&str; 2] = ["__getattr__", "__getattribute__"];

/// All of these can be the value.
fn joined(natures: impl IntoIterator<Item = Nature>) -> Option<Nature> {
    let mut all = natures.into_iter();
    let first = all.next()?;
    let is_same = first != Nature::Unclear && all.all(|one| one == first);
    Some(if is_same { first } else { Nature::Unclear })
}

impl Values<'_, '_> {
    /// The nature of the value that ends in front of a token, like that of `cart` in front of the dot of `cart.total`.
    pub fn nature(&self, read: &Read, end: usize) -> Nature {
        let nature = self.limited(|| self.ends(read, end));
        nature.unwrap_or(Nature::Unclear)
    }

    fn ends(&self, read: &Read, end: usize) -> Option<Nature> {
        let tokens = &read.tokens;
        let last = end.checked_sub(1)?;
        if let Some(value) = self.before(read, end) {
            return self.of_value(&value);
        }
        if tokens.kind(last) == Some(Kind::Name) {
            return self.of_name(read, last);
        }
        let open = match tokens.text(last) {
            ")" | "]" | "}" => tokens.bracket(last)?,
            // A text or a number
            _ => return Some(Nature::Thing),
        };
        match (tokens.text(last), tokens.is_behind_value(open)) {
            ("]" | "}", false) => Some(Nature::Thing),
            (")", false) => self.of_expression(read, open + 1..last),
            (")", true) => self.of_call(read, open, false),
            // What is taken from something unknown is as unknown.
            _ => self.taken_from(read, open),
        }
    }

    fn of_value(&self, value: &Value) -> Option<Nature> {
        match value {
            // It can answer to every name.
            Value::Object(class) | Value::Super(class) => {
                // `class Lazy(ModuleType)`
                let bases = self.line(class);
                let mut bases = bases.iter().flat_map(|line| line.iter());
                let is_module = |base: &Base| matches!(base, Base::Foreign(whole) if self.of_python(whole) != Some(Nature::Thing));
                if bases.any(is_module) {
                    return None;
                }
                let line = self.ancestors(class);
                let mut line = line.iter().chain([class]);
                let answers = |class: &Spot| {
                    ANSWERING.iter().any(|name| {
                        let own = self.own(class, name);
                        own.is_none_or(|own| !own.declared.is_empty())
                    })
                };
                (!line.any(answers)).then_some(Nature::Thing)
            }
            Value::Outside(class) => self.of_python(class),
            Value::Module(_) => None,
            Value::Foreign(whole) => self.of_foreign(whole),
            Value::Function(function, _) => self.of_function(function),
            Value::Class(_)
            | Value::Signature(_)
            | Value::Builtin(_)
            | Value::Manager(_)
            | Value::Method(_) => Some(Nature::Thing),
        }
    }

    /// What an object of a class of Python can be.
    fn of_python(&self, class: &str) -> Option<Nature> {
        // It stands for something else, and that can be a module. What it notes about its calls is no mock.
        if class.starts_with("unittest.mock.") && class.ends_with("Mock") {
            return Some(Nature::Unknown);
        }
        // `SimpleNamespace(total=total)`
        let answers = ANSWERING.iter().any(|name| self.stubs().has(class, name));
        (class != "types.ModuleType" && !answers).then_some(Nature::Thing)
    }

    /// A function itself. A decorator can make anything of it.
    fn of_function(&self, function: &Spot) -> Option<Nature> {
        let read = self.origins.read(&function.path)?;
        let decorators = self.decorators(&read, read.tokens.at(function.offset)?)?;
        let mut decorators = decorators.iter();
        decorators.all(|one| is_plain(one)).then_some(Nature::Thing)
    }

    /// Something in a package as it is there.
    fn of_foreign(&self, whole: &str) -> Option<Nature> {
        let there = self.stubs().find(whole)?;
        let tokens = &there.read.tokens;
        let class = whole.rsplit_once('.');
        let itself = class.map(|(class, _)| Value::Outside(class.to_owned()));
        let of_place = |at: &usize| match tokens.before(*at) {
            "class" => Some(Nature::Thing),
            "def" if !there.is_value() => Some(Nature::Thing),
            "def" => self.of_form(&there.read, *at, itself.as_ref()),
            _ if tokens.has_type(*at) => {
                let end = tokens.end_of_part(at + 2, &["="]);
                let types = at + 2..end.unwrap_or(tokens.around(*at).end);
                let text = text_of(tokens, &types)?;
                self.of_type(&there.read, types.start, text, itself.as_ref())
            }
            _ => None,
        };
        let all = there.places.iter().map(of_place);
        joined(all.map(|one| one.unwrap_or(Nature::Unclear)))
    }

    /// What is taken from the value in front of a token, or what a call of it gives. Of something unknown nobody knows that
    /// either.
    fn taken_from(&self, read: &Read, end: usize) -> Option<Nature> {
        let of = self.nature(read, end);
        (of == Nature::Unknown).then_some(of)
    }

    /// What an expression can give.
    fn of_expression(&self, read: &Read, all: Range<usize>) -> Option<Nature> {
        let tokens = &read.tokens;
        // What `yield` gives comes from whoever goes on with the generator.
        if all.is_empty() || tokens.is(all.start, "yield") {
            return None;
        }
        let around = tokens.bracket(all.start);
        let mut own = all.clone().filter(|at| tokens.bracket(*at) == around);
        // `(one, other)` and `(one for one in all)`
        if own.any(|at| matches!(tokens.text(at), "," | "for")) {
            return Some(Nature::Thing);
        }
        let parts = choices(tokens, all)?.into_iter();
        let parts = parts.filter(|part| !(part.len() == 1 && tokens.is(part.start, "None")));
        let parts = parts.map(|part| self.of_part(read, part).unwrap_or(Nature::Unclear));
        // Without others it is `None`.
        Some(joined(parts).unwrap_or(Nature::Thing))
    }

    fn of_part(&self, read: &Read, part: Range<usize>) -> Option<Nature> {
        let tokens = &read.tokens;
        let first = part.start;
        match tokens.text(first) {
            "lambda" => return Some(Nature::Thing),
            "" | "yield" | "*" => return None,
            _ if tokens.is(first + 1, ":=") => {
                return self.of_expression(read, first + 2..part.end);
            }
            _ => {}
        }
        let sign = operators(tokens, &part).next();
        if let Some(sign) = sign {
            // Whatever is checked, the answer is `True` or `False`.
            let is_check = |at| matches!(tokens.text(at), "in" | "is" | "not");
            let is_checked = operators(tokens, &part).any(is_check);
            return if is_checked {
                Some(Nature::Thing)
            } else {
                self.of_operator(read, part, sign)
            };
        }
        if tokens.is(first, "await") {
            return self.awaited(read, first + 1..part.end);
        }
        (tokens.value(part.end) == first).then(|| self.nature(read, part.end))
    }

    /// What an operator gives, by the first of its operands. Those of Python's own classes never give a module.
    fn of_operator(&self, read: &Read, all: Range<usize>, sign: usize) -> Option<Nature> {
        let tokens = &read.tokens;
        let first = if sign == all.start {
            sign + 1..all.end
        } else {
            all.start..sign
        };
        let last = first
            .end
            .checked_sub(1)
            .filter(|last| *last >= first.start)?;
        // `(now - day) - day`
        let inside = first.start + 1..last;
        let is_inside = tokens.is(last, ")") && tokens.bracket(last) == Some(first.start);
        let first = if is_inside { inside } else { first };
        let sign = operators(tokens, &first).next();
        if let Some(sign) = sign {
            return self.of_operator(read, first, sign);
        }
        match self.expression(read, first.clone()) {
            Some(Value::Outside(class)) => self.of_python(&class),
            Some(Value::Builtin(_)) => Some(Nature::Thing),
            Some(_) => None,
            None => self
                .of_expression(read, first)
                .filter(|one| *one == Nature::Unknown),
        }
    }

    /// What `await` gives.
    fn awaited(&self, read: &Read, all: Range<usize>) -> Option<Nature> {
        let tokens = &read.tokens;
        let last = all.end.checked_sub(1)?;
        if tokens.value(all.end) != all.start {
            return None;
        }
        let open = tokens
            .bracket(last)
            .filter(|open| tokens.is(last, ")") && tokens.is_behind_value(*open));
        open.map_or_else(
            || self.taken_from(read, all.end),
            |open| self.of_call(read, open, true),
        )
    }

    fn of_call(&self, read: &Read, open: usize, is_awaited: bool) -> Option<Nature> {
        match self.before(read, open) {
            Some(Value::Function(function, of)) => {
                self.of_result(&function, of.as_ref(), is_awaited)
            }
            Some(Value::Foreign(whole)) => self.of_foreign_result(&whole, is_awaited),
            Some(_) => None,
            None => self.taken_from(read, open),
        }
    }

    /// What a function of the project gives.
    fn of_result(&self, function: &Spot, of: Option<&Spot>, is_awaited: bool) -> Option<Nature> {
        let read = self.origins.read(&function.path)?;
        let tokens = &read.tokens;
        let name = tokens.at(function.offset)?;
        let decorators = self.decorators(&read, name)?;
        let is_known = |one: &String| is_plain(one) || PROPERTIES.contains(&&**one);
        if !decorators.iter().all(is_known) {
            return None;
        }
        let begin = tokens.statement(name);
        let is_async = tokens.is(begin, "async");
        let is_manager = decorators.iter().any(|one| ENTERED.contains(&&**one));
        if is_manager || is_async && !is_awaited {
            return (!is_awaited).then_some(Nature::Thing);
        }
        if !is_async && is_awaited {
            return None;
        }
        if let Some(arrow) = tokens.end_of_part(begin, &["->"]) {
            let types = arrow + 1..tokens.end_of_part(arrow, &[":"])?;
            let itself = of.map(|class| Value::Object(class.clone()));
            return self.of_type(
                &read,
                types.start,
                text_of(tokens, &types)?,
                itself.as_ref(),
            );
        }
        self.kept(function.clone(), View::Call, || {
            let is_own = |at: &usize| read.functions(*at).first() == Some(&begin);
            let inside = tokens.inside(name);
            let words = inside.filter(|at| matches!(tokens.text(*at), "return" | "yield"));
            let words: Vec<_> = words.filter(is_own).collect();
            if words.iter().any(|at| tokens.is(*at, "yield")) {
                return Some(Nature::Thing);
            }
            let given = words.into_iter().map(|at| at + 1..tokens.around(at).end);
            let given = given.filter(|given| !given.is_empty());
            let given = given.map(|given| self.of_expression(&read, given));
            let given = joined(given.map(|one| one.unwrap_or(Nature::Unclear)));
            // A method without a value can be there to be overridden.
            given.or_else(|| of.is_none().then_some(Nature::Thing))
        })
    }

    /// The same for a function of Python.
    fn of_foreign_result(&self, whole: &str, is_awaited: bool) -> Option<Nature> {
        let there = self
            .stubs()
            .find(whole)
            .filter(|_| !GETTERS.contains(&whole))?;
        let tokens = &there.read.tokens;
        if there.is_class() {
            return if is_awaited {
                None
            } else {
                self.of_value(&Value::Outside(whole.to_owned()))
            };
        }
        let class = whole.rsplit_once('.');
        let itself = class.map(|(class, _)| Value::Outside(class.to_owned()));
        let given = there.places.iter().map(|at| {
            let is_async = tokens.is(tokens.statement(*at), "async");
            if !is_awaited && (is_async || there.is_manager(*at)) {
                return Some(Nature::Thing);
            }
            let given = self.of_form(&there.read, *at, itself.as_ref());
            given.filter(|_| is_async == is_awaited)
        });
        joined(given.map(|one| one.unwrap_or(Nature::Unclear)))
    }

    /// What a function of Python gives, as it is written behind `->`.
    fn of_form(&self, read: &Read, name: usize, itself: Option<&Value>) -> Option<Nature> {
        let tokens = &read.tokens;
        let arrow = tokens.end_of_part(tokens.statement(name), &["->"])?;
        let types = arrow + 1..tokens.end_of_part(arrow, &[":"])?;
        self.of_type(read, types.start, text_of(tokens, &types)?, itself)
    }

    fn of_name(&self, read: &Read, token: usize) -> Option<Nature> {
        let tokens = &read.tokens;
        let name = tokens.text(token);
        let nature = match tokens.role_of(token) {
            Role::Attribute => self.of_member(read, token)?,
            Role::Name if matches!(name, "True" | "False" | "None") => Nature::Thing,
            Role::Name => match self.origins.at(read, token) {
                Origin::Made(path, own) => {
                    let is_far = path != read.path || !read.functions(token).is_empty();
                    self.of_made(read, &path, &own, is_far)?
                }
                Origin::Foreign(whole) => self.of_foreign(&whole)?,
                Origin::Module(_) => return None,
                Origin::Inner | Origin::Value | Origin::Unclear => {
                    let owners = read.owners(name)?;
                    let by = owners.at(token)?.by;
                    if by == Scope::Module && tokens.imports().iter().any(|import| import.star) {
                        return None;
                    }
                    self.of_places(read, owners.made_by(by).collect(), false)?
                }
            },
            _ => return None,
        };
        let changes = self.changes(read);
        let functions = read.functions(token);
        let mut checks = changes.compared.get(name).into_iter().flatten();
        // `if cart is shop.cart`, `if isinstance(cart, Cart)`
        let is_told = checks.any(|at| is_around(read, *at, &functions))
            || nature == Nature::Unknown && changes.is_narrowed(read, token);
        (!is_told).then_some(nature)
    }

    /// All that a name gets at these places.
    fn of_places(&self, read: &Read, places: Vec<usize>, is_far: bool) -> Option<Nature> {
        // `total += 1` makes the value from what it was.
        let is_update = |at: &usize| read.tokens.is_update(at + 1);
        let (updates, made): (Vec<_>, Vec<_>) = places.into_iter().partition(is_update);
        let nature = joined(made.iter().map(|at| self.of_place(read, *at, is_far)))?;
        let is_of_python = || {
            let value = self.joined(read, &made, is_far);
            matches!(value, Some(Value::Builtin(_) | Value::Outside(_)))
        };
        let is_known = updates.is_empty() || nature == Nature::Unknown || is_of_python();
        is_known.then_some(nature)
    }

    /// What a module makes under a name, as a file sees it.
    fn of_made(&self, read: &Read, path: &ProjectPath, name: &str, is_far: bool) -> Option<Nature> {
        let there = self.origins.read(path)?;
        if *path != read.path && self.origins.depends_on_order(&there) {
            return None;
        }
        self.of_places(&there, there.made(name), is_far)
    }

    fn of_member(&self, read: &Read, token: usize) -> Option<Nature> {
        let tokens = &read.tokens;
        let name = tokens.text(token);
        let functions = read.functions(token);
        let changes = self.changes(read);
        let set = changes.set.get(name).into_iter().flatten();
        // `shop.cart = Cart()` counts for what comes behind it.
        let set = set.filter(|at| is_around(read, **at, &functions));
        let set: Vec<_> = set.map(|at| self.of_place(read, *at, false)).collect();
        let own = match self.before(read, token - 1) {
            Some(Value::Module(there)) => {
                match self.origins.member(&Origin::Module(there), name)? {
                    Origin::Made(path, own) => self.of_made(read, &path, &own, true),
                    Origin::Foreign(whole) => self.of_foreign(&whole),
                    _ => None,
                }
            }
            Some(of @ (Value::Object(_) | Value::Class(_) | Value::Super(_))) => {
                self.of_own_member(&of, name)
            }
            Some(Value::Builtin(_)) => Some(Nature::Thing),
            Some(Value::Foreign(whole) | Value::Outside(whole)) => {
                let own = self.of_foreign(&format!("{whole}.{name}"));
                own.or_else(|| self.taken_from(read, token - 1))
            }
            Some(_) => None,
            None => self.taken_from(read, token - 1),
        };
        joined(set.into_iter().chain([own.unwrap_or(Nature::Unclear)]))
    }

    /// A member of a class of the project: what its body says, or all that its methods put there.
    fn of_own_member(&self, value: &Value, name: &str) -> Option<Nature> {
        let (class, first) = match value {
            Value::Object(class) | Value::Class(class) => (class, 0),
            Value::Super(class) => (class, 1),
            _ => return None,
        };
        let line = self.line(class)?;
        let (mut natures, mut is_foreign) = (Vec::new(), false);
        for one in line.iter().skip(first) {
            let Base::Own(class) = one else {
                is_foreign = true;
                continue;
            };
            let own = self.own(class, name)?;
            if own.set.is_empty() && own.declared.is_empty() {
                continue;
            }
            if is_foreign {
                return None;
            }
            let read = self.origins.read(&class.path)?;
            natures.extend(own.set.iter().map(|at| self.of_place(&read, *at, true)));
            for at in &own.declared {
                let is_function = read.tokens.before(*at) == "def";
                natures.push(if is_function {
                    let given = self.of_property(&read, *at, class);
                    given.unwrap_or(Nature::Unclear)
                } else {
                    self.of_place(&read, *at, true)
                });
            }
            if !own.declared.is_empty() {
                break;
            }
        }
        let nature = joined(natures)?;
        // A class of a package can say more about it.
        (nature != Nature::Unknown || !is_foreign).then_some(nature)
    }

    /// What a method gives when it is no call: itself, or its result when a decorator makes a value of it.
    fn of_property(&self, read: &Read, function: usize, class: &Spot) -> Option<Nature> {
        let spot = self.spot(read, function);
        let decorators = self.decorators(read, function)?;
        if decorators.iter().any(|one| PROPERTIES.contains(&&**one)) {
            return self.of_result(&spot, Some(class), false);
        }
        self.of_function(&spot)
    }

    /// What a name or an attribute gets at a place.
    fn of_place(&self, read: &Read, name: usize, is_far: bool) -> Nature {
        let view = if is_far { View::Far } else { View::Near };
        let find = || self.gets_nature(read, name, is_far);
        let nature = self.kept(self.spot(read, name), view, find);
        nature.unwrap_or(Nature::Unclear)
    }

    /// Finds it out only once. Until then it is unclear, so that a circle ends.
    fn kept(
        &self,
        spot: Spot,
        view: View,
        find: impl FnOnce() -> Option<Nature>,
    ) -> Option<Nature> {
        let key = (spot, view);
        if let Some(known) = self.natures.borrow().get(&key) {
            return *known;
        }
        self.natures.borrow_mut().insert(key.clone(), None);
        let nature = self.limited(find);
        self.natures.borrow_mut().insert(key, nature);
        nature
    }

    fn gets_nature(&self, read: &Read, name: usize, is_far: bool) -> Option<Nature> {
        let tokens = &read.tokens;
        match tokens.role_of(name) {
            Role::Declared => return self.of_value(&self.made(read, name, is_far)?),
            Role::Parameter => return self.of_parameter(read, name),
            Role::Import => {
                return match self.origins.at(read, name) {
                    Origin::Made(path, own) => self.of_made(read, &path, &own, true),
                    Origin::Foreign(whole) => self.of_foreign(&whole),
                    _ => None,
                };
            }
            Role::Name | Role::Attribute => {}
            _ => return None,
        }
        let all = tokens.around(name);
        let begin = simple(tokens, &all, name);
        // `self` in `self.cart = Cart()`
        let first = tokens.value(name + 1);
        let is_alone = tokens.bracket(name).is_none();
        match tokens.text(name + 1) {
            ":=" => {
                let end = tokens.end_of_part(name + 2, &[",", ")", "]", "}", ":"]);
                return self.of_expression(read, name + 2..end.unwrap_or(all.end));
            }
            ":" if is_alone && first == begin => {
                return self.of_written(read, name, all.end, is_far);
            }
            "=" if is_alone && (first == begin || tokens.before(first) == "=") => {
                let mut signs = (name + 1..all.end).filter(|at| tokens.bracket(*at).is_none());
                let last = signs.rfind(|at| tokens.is(*at, "="))?;
                return self.of_expression(read, last + 1..all.end);
            }
            _ => {}
        }
        let word = tokens.text(begin + usize::from(tokens.is(begin, "async")));
        match (word, tokens.before(first)) {
            // An error is always an object.
            ("except", "as") => Some(Nature::Thing),
            ("with", "as") => {
                let is_async = tokens.is(begin, "async");
                self.entered_nature(read, tokens.value(first - 1)..first - 1, is_async)
            }
            _ if tokens.before(name) == "*" => Some(Nature::Thing),
            _ => {
                if let Some(each) = looped(tokens, name) {
                    return self.each_nature(read, name, each);
                }
                // `cart, total = order`
                let mut signs = (name + 1..all.end).filter(|at| tokens.bracket(*at).is_none());
                let sign = signs.rfind(|at| tokens.is(*at, "="))?;
                let given = self.of_expression(read, sign + 1..all.end);
                given.filter(|one| *one == Nature::Unknown)
            }
        }
    }

    /// What `with` gives.
    fn entered_nature(&self, read: &Read, all: Range<usize>, is_async: bool) -> Option<Nature> {
        let end = all.end;
        if let Some(given) = self.expression(read, all) {
            let given = self.entered(&given, is_async)?;
            return self.of_value(&given);
        }
        let tokens = &read.tokens;
        let open = tokens.bracket(end - 1).filter(|_| tokens.is(end - 1, ")"));
        if let Some(open) = open
            && let Some(Value::Foreign(whole)) = self.before(read, open)
        {
            // `open()` gives one of several.
            let forms = self.forms(&whole, false).into_iter();
            let given = forms.map(|one| self.of_value(&self.entered(&one?, is_async)?));
            return joined(given.map(|one| one.unwrap_or(Nature::Unclear)));
        }
        Some(self.nature(read, end)).filter(|one| *one == Nature::Unknown)
    }

    /// What stands behind `:`, as in `cart: Cart = make()`.
    fn of_written(&self, read: &Read, name: usize, end: usize, is_far: bool) -> Option<Nature> {
        let tokens = &read.tokens;
        let sign = tokens
            .end_of_part(name + 2, &["="])
            .filter(|sign| *sign < end);
        let types = name + 2..sign.unwrap_or(end);
        let given = || sign.map(|sign| self.of_expression(read, sign + 1..end));
        // `cart: Final = Cart()`
        if types.len() == 1 && typing(&self.origins.at(read, types.start)) == Some("Final") {
            return given()?;
        }
        let class = tokens
            .class_around(name)
            .map(|class| Value::Object(self.spot(read, class)));
        let typed = self.of_type(read, types.start, text_of(tokens, &types)?, class.as_ref())?;
        // The initializer can narrow a broad annotation like object or Any, even for a member
        // read in another scope. Leave the receiver to ty in that case.
        if typed == Nature::Unknown
            && let Some(sign) = sign
        {
            let is_none = sign + 2 == end && tokens.is(sign + 1, "None");
            return is_none.then_some(typed);
        }
        let is_clear = |given: Option<Nature>| given.is_some_and(|one| one != Nature::Unclear);
        (is_far || given().is_none_or(is_clear)).then_some(typed)
    }

    /// One of all that a loop goes through, or a part of it: `cart` in `for at, cart in carts`.
    fn each_nature(&self, read: &Read, name: usize, all: Range<usize>) -> Option<Nature> {
        let tokens = &read.tokens;
        let is_whole = tokens.before(name) == "for" && tokens.is(name + 1, "in");
        match self.expression(read, all.clone()) {
            Some(Value::Builtin(Inside::Each(one))) if is_whole => self.of_value(&one),
            _ => self
                .of_expression(read, all)
                .filter(|one| *one == Nature::Unknown),
        }
    }

    fn of_parameter(&self, read: &Read, name: usize) -> Option<Nature> {
        let tokens = &read.tokens;
        let open = tokens.bracket(name)?;
        let function = tokens.function(open)?;
        if matches!(tokens.before(name), "*" | "**") {
            return Some(Nature::Thing);
        }
        let class = match read.around(function)[0] {
            Scope::Class(class) => Some(Value::Object(self.spot(read, class + 1))),
            _ => None,
        };
        if tokens.is(name + 1, ":") {
            let types = name + 2..tokens.end_of_part(name + 2, &[",", "=", ")"])?;
            let text = text_of(tokens, &types)?;
            return self.of_type(read, types.start, text, class.as_ref());
        }
        let is_static = tokens
            .decorators(function)
            .any(|at| tokens.is(at, "staticmethod"));
        if name == open + 1
            && !is_static
            && let Some(class) = class
        {
            return self.of_value(&class);
        }
        // Another value beside the name says something, and nobody knows whether it is all.
        let is_none = tokens.is(name + 2, "None") && matches!(tokens.text(name + 3), "," | ")");
        (!tokens.is(name + 1, "=") || is_none).then_some(Nature::Unknown)
    }

    /// What has this type.
    fn of_type(
        &self,
        read: &Read,
        at: usize,
        text: &str,
        itself: Option<&Value>,
    ) -> Option<Nature> {
        // Python's own types say `MaybeNone` where nobody checks for `None`.
        let is_none =
            |part: &&str| *part == "None" || read.module.is_some() && *part == "MaybeNone";
        let parts = split(text, '|').into_iter().filter(|part| !is_none(part));
        let parts = parts.map(|part| self.limited(|| self.of_one_type(read, at, part, itself)));
        let parts = parts.map(|one| one.unwrap_or(Nature::Unclear));
        Some(joined(parts).unwrap_or(Nature::Thing))
    }

    fn of_one_type(
        &self,
        read: &Read,
        at: usize,
        part: &str,
        itself: Option<&Value>,
    ) -> Option<Nature> {
        let inner = |text: &str| self.of_type(read, at, text, itself);
        for quote in ['"', '\''] {
            let quoted = part.strip_prefix(quote);
            if let Some(quoted) = quoted.and_then(|part| part.strip_suffix(quote)) {
                return inner(quoted).filter(|_| !quoted.contains(['"', '\'', '\\']));
            }
        }
        if let Some(value) = self.typed(read, at, part, itself) {
            return self.of_value(&value);
        }
        let (name, inside) = match part.split_once('[') {
            Some((name, inside)) => (name, split(inside.strip_suffix(']')?, ',')),
            None => (part, vec![]),
        };
        let names: Vec<_> = name.split('.').map(str::trim).collect();
        let whole = match self.meant(read, at, &names) {
            Origin::Foreign(whole) => whole,
            Origin::Made(path, name) => return self.of_alias(&path, &name),
            _ => return None,
        };
        let (module, name) = whole.rsplit_once('.')?;
        let is_typing = matches!(module, "typing" | "typing_extensions");
        match (name, &inside[..]) {
            ("Any", _) if is_typing => Some(Nature::Unknown),
            ("object", _) if module == "builtins" => Some(Nature::Unknown),
            // `dict` and `slice` without what they hold
            (name, _) if module == "builtins" && is_builtin(name) => Some(Nature::Thing),
            ("Self", _) if is_typing => self.of_value(itself?),
            (
                "Annotated" | "ClassVar" | "Final" | "NotRequired" | "Optional" | "ReadOnly"
                | "Required",
                [one, ..],
            ) if is_typing => inner(one),
            ("Union", all) if is_typing => {
                let all = all.iter().map(|one| inner(one).unwrap_or(Nature::Unclear));
                joined(all)
            }
            ("AnyStr" | "Callable" | "Literal" | "LiteralString" | "Tuple" | "Type", _)
                if is_typing =>
            {
                Some(Nature::Thing)
            }
            _ => self.of_stub_type(&whole),
        }
    }

    /// What has a type with this name of the project: a class, or what stands for a type.
    fn of_alias(&self, path: &ProjectPath, name: &str) -> Option<Nature> {
        let there = self.origins.read(path)?;
        let tokens = &there.tokens;
        let of_place = |at: usize| {
            if tokens.before(at) == "class" {
                return self.of_value(&Value::Object(self.spot(&there, at)));
            }
            self.of_alias_at(&there, at)
        };
        let all = there.made(name).into_iter().map(of_place);
        joined(all.map(|one| one.unwrap_or(Nature::Unclear)))
    }

    /// `Carts = list[Cart]`, `type Carts = list[Cart]`
    fn of_alias_at(&self, there: &Read, at: usize) -> Option<Nature> {
        let spot = self.spot(there, at);
        self.kept(spot, View::Type, || self.of_alias_there(there, at))
    }

    fn of_alias_there(&self, there: &Read, at: usize) -> Option<Nature> {
        let tokens = &there.tokens;
        let end = tokens.around(at).end;
        let sign = tokens.end_of_part(at, &["="])?;
        let open = end - 1;
        if tokens.is(open, ")") {
            let open = tokens.bracket(open)?;
            let called = self.meant_at(there, open - 1)?;
            let (_, called) = called.rsplit_once('.')?;
            return match called {
                "NamedTuple" | "NewType" | "TypedDict" | "namedtuple" => Some(Nature::Thing),
                "TypeVar" => {
                    let bound =
                        (open..end).find(|at| tokens.is(*at, "bound") && tokens.is(at + 1, "="))?;
                    let types = bound + 2..tokens.end_of_part(bound + 2, &[",", ")"])?;
                    self.of_type(there, types.start, text_of(tokens, &types)?, None)
                }
                _ => None,
            };
        }
        let types = sign + 1..end;
        self.of_type(there, types.start, text_of(tokens, &types)?, None)
    }

    /// What has a type of Python by its whole name.
    fn of_stub_type(&self, whole: &str) -> Option<Nature> {
        let there = self.stubs().find(whole)?;
        if there.is_class() {
            return self.of_value(&Value::Outside(whole.to_owned()));
        }
        let all = there
            .places
            .iter()
            .map(|at| self.of_alias_at(&there.read, *at));
        joined(all.map(|one| one.unwrap_or(Nature::Unclear)))
    }

    /// The whole name of something foreign at a place.
    fn meant_at(&self, read: &Read, token: usize) -> Option<String> {
        let tokens = &read.tokens;
        let names = tokens.chain(token + 1).into_iter().rev();
        let names: Vec<_> = names.map(|name| tokens.text(name)).collect();
        if names.is_empty() {
            return None;
        }
        match self.meant(read, token, &names) {
            Origin::Foreign(whole) => Some(whole),
            _ => None,
        }
    }
}

/// Does a place belong to one of these functions? Without any it has to stand in none.
fn is_around(read: &Read, at: usize, functions: &[usize]) -> bool {
    match read.functions(at)[..] {
        [inner, ..] => functions.contains(&inner),
        [] => functions.is_empty(),
    }
}

/// `a` and `b` in `a or b`, `a and b` and `a if c else b`. Nothing when nobody can tell them.
fn choices(tokens: &Tokens, all: Range<usize>) -> Option<Vec<Range<usize>>> {
    let (mut parts, mut begin, mut is_condition) = (Vec::new(), all.start, false);
    if all.is_empty() {
        return None;
    }
    let around = tokens.bracket(all.start);
    for at in all.clone().filter(|at| tokens.bracket(*at) == around) {
        match tokens.text(at) {
            // All that stands behind it belongs to it.
            "lambda" if is_condition => return None,
            "lambda" => break,
            word @ ("and" | "else" | "if" | "or") => {
                if !is_condition {
                    parts.push(begin..at);
                }
                is_condition = word == "if" || is_condition && word != "else";
                begin = at + 1;
            }
            _ => {}
        }
    }
    parts.push(begin..all.end);
    Some(parts)
}

/// The operators of an expression, without those in its brackets.
fn operators(tokens: &Tokens, all: &Range<usize>) -> impl Iterator<Item = usize> {
    let around = tokens.bracket(all.start);
    let own = all.clone().filter(move |at| tokens.bracket(*at) == around);
    own.filter(|at| {
        let word = tokens.text(*at);
        match tokens.kind(*at) {
            Some(Kind::Name) => matches!(word, "in" | "is" | "not"),
            Some(Kind::Sign) => {
                let signs = [
                    '+', '-', '*', '/', '%', '@', '&', '|', '^', '~', '<', '>', '!',
                ];
                word == "==" || word.starts_with(signs)
            }
            _ => false,
        }
    })
}

/// What a loop goes through that gives this name its value.
fn looped(tokens: &Tokens, name: usize) -> Option<Range<usize>> {
    let mut at = name;
    loop {
        let is_part = |one: usize| {
            let is_name = tokens.kind(one) == Some(Kind::Name);
            matches!(tokens.text(one), "," | "*" | "(" | "[")
                || is_name && !matches!(tokens.text(one), "for" | "in")
        };
        let word = tokens.beside(at).find(|one| !is_part(*one));
        let Some(word) = word else {
            at = tokens.bracket(at)?;
            continue;
        };
        if !tokens.is(word, "for") {
            return None;
        }
        let sign = tokens.end_of_part(word, &["in"])?;
        let ends: &[&str] = match tokens.bracket(word) {
            Some(_) => &["if", "for", "async", ")", "]", "}"],
            None => &[":"],
        };
        return Some(sign + 1..tokens.end_of_part(sign + 1, ends)?);
    }
}
