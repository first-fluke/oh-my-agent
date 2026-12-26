//! Which class has a member of a value.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::LazyLock;

use super::{Inside, Value, Values};
use crate::origins::{Origin, Read};
use crate::scopes::Scope;
use crate::tokens::{Role, Tokens};
use crate::ty::Spot;

/// A class that another one is made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Base {
    Own(Spot),
    /// One of a package, by its whole name.
    Foreign(String),
}

/// A class and all that it is made from, in the order in which Python looks for a member.
pub(super) type Line = Rc<Vec<Base>>;

/// Where a class has a member.
#[derive(Debug, Default)]
pub(super) struct Own {
    /// In its body.
    pub declared: Vec<usize>,
    /// Behind `self` in its methods.
    pub set: Vec<usize>,
}

/// What texts, numbers, lists and other objects of Python itself have.
static BUILTIN: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    "aclose add append appendleft as_integer_ratio asend athrow bit_count bit_length capitalize \
    casefold cast center clear close conjugate copy count decode default_factory denominator \
    difference difference_update discard encode endswith expandtabs extend extendleft find format \
    format_map from_bytes from_number fromhex fromkeys get hex imag index insert intersection \
    intersection_update is_integer isalnum isalpha isascii isdecimal isdigit isdisjoint \
    isidentifier islower isnumeric isprintable isspace issubset issuperset istitle isupper items \
    join keys ljust lower lstrip maketrans maxlen move_to_end numerator partition pop popitem \
    popleft real remove removeprefix removesuffix replace reverse rfind rindex rjust rotate \
    rpartition rsplit rstrip send setdefault sort split splitlines start startswith step stop \
    strip swapcase symmetric_difference symmetric_difference_update throw title to_bytes \
    translate union update upper values zfill"
        .split(' ')
        .collect()
});
/// Classes that have no member that somebody would ask for.
const EMPTY: [&str; 6] = [
    "abc.ABC",
    "builtins.object",
    "typing.Generic",
    "typing.Protocol",
    "typing_extensions.Generic",
    "typing_extensions.Protocol",
];
/// Classes whose values are objects of the class itself.
const ENUMS: [&str; 5] = [
    "enum.Enum",
    "enum.Flag",
    "enum.IntEnum",
    "enum.IntFlag",
    "enum.StrEnum",
];
/// Decorators that make a value of a method.
const PROPERTIES: [&str; 3] = [
    "abc.abstractproperty",
    "builtins.property",
    "functools.cached_property",
];

impl Values<'_, '_> {
    /// Does this member of a value belong to the owner? Nothing when nobody can tell.
    pub fn is_of(
        &self,
        value: &Value,
        name: &str,
        is_owner: impl Fn(&Spot) -> bool,
    ) -> Option<bool> {
        let (class, is_class) = match value {
            Value::Module => return Some(false),
            Value::Foreign(whole) => return (!can_be_object(whole)).then_some(false),
            Value::Builtin(_) => return BUILTIN.contains(name).then_some(false),
            Value::Signature(_) | Value::Function(..) | Value::Manager(_) | Value::Method(_) => {
                return None;
            }
            Value::Class(class) => (class, true),
            Value::Object(class) | Value::Super(class) => (class, false),
        };
        let Some(line) = self.line(class) else {
            // A declaration here wins before any of the bases, even when
            // one of them is made by a function. Only super skips it.
            let here =
                !matches!(value, Value::Super(_)) && !self.own(class, name)?.declared.is_empty();
            return here.then(|| is_owner(class));
        };
        let first = usize::from(matches!(value, Value::Super(_)));
        let (mut is_set, mut can_be_foreign) = (false, false);
        for class in line.iter().skip(first) {
            let Base::Own(class) = class else {
                can_be_foreign = true;
                continue;
            };
            let own = self.own(class, name)?;
            if is_owner(class) {
                // What a method sets only an object has.
                let has_it = !is_class || !own.declared.is_empty();
                return (has_it && !can_be_foreign).then_some(true);
            }
            // A missing base may supply the name before this class does.
            if !can_be_foreign && !own.declared.is_empty() {
                return Some(false);
            }
            is_set |= !can_be_foreign && !own.set.is_empty();
        }
        // An object has one attribute with this name. So it is the inherited one if there is any.
        (is_set && !is_class).then_some(false)
    }

    /// For the comparison with ty, point to the actual assignment and stop
    /// at the first base whose members we cannot inspect.
    #[cfg(test)]
    pub fn assignment(&self, class: &Spot, name: &str) -> Option<Spot> {
        for base in self.line(class)?.iter() {
            let Base::Own(base) = base else {
                return None;
            };
            let own = self.own(base, name)?;
            if !own.declared.is_empty() {
                return None;
            }
            if let [at] = own.set[..] {
                return Some(self.spot(&*self.origins.read(&base.path)?, at));
            }
            if !own.set.is_empty() {
                return None;
            }
        }
        None
    }

    /// Signature.bind and bind_partial take the keywords of the inspected callable.
    pub fn inspected(&self, read: &Read, called: usize) -> Option<Value> {
        let method = read.tokens.text(called);
        if !matches!(method, "bind" | "bind_partial") || read.tokens.before(called) != "." {
            return None;
        }
        let changes = self.changes(read);
        if changes.set.contains_key(method)
            || changes.set.contains_key("signature")
            || changes.set.contains_key("__signature__")
        {
            return None;
        }
        let Value::Signature(callable) = self.before(read, called - 1)? else {
            return None;
        };
        Some(*callable)
    }

    /// Does a call set this member of the owner by the name of an argument, as in `Cart(total=1)`? Nothing when nobody can tell.
    pub fn is_set_by(
        &self,
        read: &Read,
        called: usize,
        name: &str,
        is_owner: impl Fn(&Spot) -> bool,
    ) -> Option<bool> {
        // It can also be one of all the others that a function takes.
        let takes = |read: &Read, function: usize| {
            let mut all = read.tokens.with_parameter(name);
            let mut own = all.by_ref().filter(|(of, _)| *of == function);
            let is_one = own.any(|(_, at)| !matches!(read.tokens.before(at), "*" | "**"));
            is_one.then_some(false)
        };
        let callable = self
            .inspected(read, called)
            .or_else(|| self.named(read, called))?;
        let class = match callable {
            Value::Function(function, _) => {
                let there = self.origins.read(&function.path)?;
                return takes(&there, there.tokens.at(function.offset)?);
            }
            Value::Class(class) => class,
            _ => return None,
        };
        for class in self.line(&class)?.iter() {
            let Base::Own(class) = class else {
                return None;
            };
            for constructor in ["__init__", "__new__"] {
                match self.own(class, constructor)?.declared[..] {
                    [] => {}
                    [function] => return takes(&*self.origins.read(&class.path)?, function),
                    _ => return None,
                }
            }
            if is_owner(class) {
                return Some(true);
            }
            if !self.own(class, name)?.declared.is_empty() {
                return Some(false);
            }
        }
        None
    }

    /// A keyword of a generated dataclass constructor leads to the field itself.
    pub fn constructor_field(&self, read: &Read, argument: usize) -> Option<Spot> {
        let name = read.tokens.text(argument);
        let called = read.tokens.called(argument)?;
        if !read.tokens.is(called + 1, "(") {
            return None;
        }
        let Origin::Made(path, class) = self.origins.at(read, called) else {
            return None;
        };
        let there = self.origins.read(&path)?;
        let tokens = &there.tokens;
        let [class] = there.made(&class)[..] else {
            return None;
        };
        // No bases, metaclass or custom constructor.
        if tokens.before(class) != "class" || !tokens.is(class + 1, ":") {
            return None;
        }
        let decorators = self.decorators(&there, class)?;
        let [one] = &decorators[..] else { return None };
        let is_dataclass = matches!(
            one.as_str(),
            "dataclasses.dataclass" | "dataclasses.dataclass()"
        );
        if !is_dataclass
            || tokens
                .decorators(class)
                .any(|at| matches!(tokens.text(at), "init" | "**"))
        {
            return None;
        }
        let scope = Scope::Class(tokens.statement(class));
        for special in ["__init__", "__new__"] {
            if there.owners(special)?.made_by(scope).next().is_some() {
                return None;
            }
        }
        let owners = there.owners(name)?;
        let mut fields = owners.made_by(scope);
        let field = fields.next()?;
        if fields.next().is_some()
            || tokens.above(field).next() != Some(tokens.statement(class))
            || !tokens.is(field + 1, ":")
        {
            return None;
        }
        self.plain_field(&there, field)
    }

    /// Direct types and unions of them exclude ClassVar and KW_ONLY, even under aliases.
    fn plain_field(&self, read: &Read, field: usize) -> Option<Spot> {
        let tokens = &read.tokens;
        let end = tokens.around(field).end;
        let mut ty = field + 2;
        let after = loop {
            if !tokens.is(ty, "None") {
                match self.named(read, ty)? {
                    Value::Class(_) => {}
                    Value::Foreign(name) if name.starts_with("builtins.") => {}
                    _ => return None,
                }
            }
            if !tokens.is(ty + 1, "|") {
                break ty + 1;
            }
            ty += 2;
        };
        // A default may be a call of field(init=False).
        if after != end
            && (!tokens.is(after, "=")
                || !tokens.is(after + 2, "(")
                || self.origins.at(read, after + 1)
                    != Origin::Foreign("dataclasses.field".to_owned())
                || !tokens.is(end - 1, ")")
                || tokens.bracket(end - 1) != Some(after + 2)
                || (after..end).any(|at| matches!(tokens.text(at), "init" | "**")))
        {
            return None;
        }
        Some(self.spot(read, field))
    }

    /// The place that declares this member, when there is only one. What the body of a class makes counts more than what its
    /// methods set, and of these the first one counts.
    pub fn declaration(&self, value: &Value, name: &str) -> Option<Spot> {
        let (class, first) = match value {
            Value::Object(class) | Value::Class(class) => (class, 0),
            Value::Super(class) => (class, 1),
            _ => return None,
        };
        // The receiver comes first even if the bases cannot be put in order.
        // Only super starts above it. Stop at the first unknown base.
        let line = self.line(class);
        let bases = line.iter().flat_map(|line| line.iter().skip(1));
        let bases = bases.map_while(|base| match base {
            Base::Own(class) => Some(class),
            Base::Foreign(_) => None,
        });
        let receiver = class;
        for class in std::iter::once(receiver).chain(bases).skip(first) {
            let own = self.own(class, name)?;
            let read = self.origins.read(&class.path)?;
            let mut places = own.declared.clone();
            if places.is_empty() && !own.set.is_empty() {
                // The receiver may have its own assignments through another name for self.
                if receiver != class || matches!(value, Value::Class(_)) {
                    return None;
                }
                let method = |at: &usize| match read.around(*at)[..] {
                    [Scope::Function(method), Scope::Class(_), ..] => Some(method),
                    _ => None,
                };
                let first = own.set.iter().find_map(method)?;
                if line.is_none() {
                    // For an unknown hierarchy require one assignment in a
                    // plain constructor, with its original first parameter.
                    let tokens = &read.tokens;
                    let owners = read.owners("self")?;
                    let plain = own.set.len() == 1
                        && tokens.is(first + 1, "__init__")
                        && tokens.decorators(first + 1).is_empty()
                        && owners.made_by(Scope::Function(first)).eq([first + 3])
                        && !is_changed(tokens, tokens.at(class.offset)?, name);
                    return plain.then(|| self.spot(&read, own.set[0]));
                }
                if is_changed(&read.tokens, first, name) {
                    return None;
                }
                places.extend(own.set.iter().filter(|at| method(at) == Some(first)));
            }
            match places[..] {
                [] => {}
                // An import binds a member but its definition is in another module.
                [place] if read.tokens.role_of(place) == Role::Import => return None,
                [place] => return Some(self.spot(&read, place)),
                _ => return None,
            }
        }
        None
    }

    /// The value of a member.
    pub(super) fn member(&self, value: &Value, name: &str) -> Option<Value> {
        let class = match value {
            Value::Foreign(whole) => return Some(Value::Foreign(format!("{whole}.{name}"))),
            Value::Builtin(inside) => {
                let given = match (inside, name) {
                    (Inside::Each(one), "pop" | "popleft") => (**one).clone(),
                    (Inside::Each(_), "copy") => value.clone(),
                    (Inside::Keyed(one), "get" | "pop" | "setdefault") => (**one).clone(),
                    (Inside::Keyed(one), "values") => Value::Builtin(Inside::Each(one.clone())),
                    _ => return None,
                };
                return Some(Value::Method(Box::new(given)));
            }
            Value::Object(class) | Value::Class(class) | Value::Super(class) => class,
            _ => return None,
        };
        let (place, own) = self.places(value, name)?;
        let read = self.origins.read(&place.path)?;
        let tokens = &read.tokens;
        let first = *own.declared.first().or(own.set.first())?;
        if tokens.role_of(first) == Role::Name && self.is_enum(&place) {
            return Some(Value::Object(place));
        }
        if tokens.before(first) != "def" {
            let places = [&own.declared[..], &own.set].concat();
            let given = self.joined(&read, &places, true)?;
            // A descriptor can return something unrelated to its own type.
            if !own.declared.is_empty()
                && let Value::Object(class) = &given
            {
                for base in self.line(class)?.iter() {
                    let Base::Own(base) = base else { return None };
                    if !self.own(base, "__get__")?.declared.is_empty() {
                        return None;
                    }
                }
            }
            return Some(given);
        }
        let decorators = self.decorators(&read, first)?;
        let is_property = |one: &String| PROPERTIES.contains(&&**one);
        if !decorators.iter().any(is_property) {
            let is_one = own.declared.len() == 1 && own.set.is_empty();
            let function = self.spot(&read, first);
            return is_one.then(|| Value::Function(function, Some(class.clone())));
        }
        if matches!(value, Value::Class(_)) {
            // A property needs an instance to produce its annotated value.
            return None;
        }
        // `@total.setter`
        let is_setter = |at: &usize| {
            let begin = tokens.decorators(*at).start;
            tokens.before(*at) == "def" && tokens.is(begin + 1, name) && tokens.is(begin + 2, ".")
        };
        let is_plain = decorators.len() == 1 && own.declared[1..].iter().all(is_setter);
        let given = self.written(&read, first, Some(class));
        given.filter(|_| is_plain)
    }

    /// The first class that has a member, and where. Nothing when one above it has it as well, and this one only sets it.
    pub(super) fn places(&self, value: &Value, name: &str) -> Option<(Spot, Rc<Own>)> {
        let (class, is_class) = match value {
            Value::Class(class) => (class, true),
            Value::Object(class) | Value::Super(class) => (class, false),
            _ => return None,
        };
        let line = self.line(class)?;
        let first = usize::from(matches!(value, Value::Super(_)));
        let mut found = None;
        for class in line.iter().skip(first) {
            let Base::Own(class) = class else {
                return None;
            };
            let own = self.own(class, name)?;
            match (own.declared.is_empty(), own.set.is_empty()) {
                (true, true) => {}
                (false, _) if found.is_none() => return Some((class.clone(), own)),
                (true, false) if found.is_none() && !is_class => {
                    found = Some((class.clone(), own));
                }
                _ => return None,
            }
        }
        found
    }

    /// Does a call of this class give one of its objects? A class above it can say something else.
    pub(super) fn makes_itself(&self, class: &Spot) -> bool {
        let is_plain = |class: &Spot| {
            let read = self.origins.read(&class.path)?;
            let head = read.tokens.head(read.tokens.at(class.offset)?)?;
            let has_other = read.tokens.source().as_str()[head].contains("metaclass");
            Some(!has_other && self.own(class, "__new__")?.declared.is_empty())
        };
        let is_plain = |one: &Base| match one {
            Base::Own(class) => is_plain(class) == Some(true),
            Base::Foreign(_) => true,
        };
        let line = self.line(class);
        line.is_some_and(|line| line.iter().all(is_plain))
    }

    fn is_enum(&self, class: &Spot) -> bool {
        let is_one = |base: &Base| matches!(base, Base::Foreign(name) if ENUMS.contains(&&**name));
        let line = self.line(class);
        line.is_some_and(|line| line.iter().any(is_one))
    }

    /// Where a class has a member itself.
    fn own(&self, class: &Spot, name: &str) -> Option<Rc<Own>> {
        let key = (class.clone(), name.to_owned());
        if let Some(known) = self.owns.borrow().get(&key) {
            return known.clone();
        }
        let own = self.find(class, name).map(Rc::new);
        self.owns.borrow_mut().insert(key, own.clone());
        own
    }

    fn find(&self, class: &Spot, name: &str) -> Option<Own> {
        let read = self.origins.read(&class.path)?;
        let tokens = &read.tokens;
        let class = tokens.at(class.offset)?;
        let own = Scope::Class(tokens.statement(class));
        let declared = read.owners(name)?.made_by(own).collect();
        let mut set = Vec::new();
        let members = tokens
            .inside(class)
            .filter(|at| tokens.is(*at, name) && tokens.before(*at) == ".");
        for token in members {
            let around = read.around(token);
            let mut classes = around.iter().filter(|at| matches!(at, Scope::Class(_)));
            // `self` can be that of a class inside of this one.
            let is_own = classes.next() == Some(&own) && around[0] != own;
            if is_own && is_set(tokens, token)? {
                // A method may call its first parameter something other than self.
                if !tokens.is_of_self(token) {
                    return None;
                }
                set.push(token);
            }
        }
        Some(Own { declared, set })
    }

    fn line(&self, class: &Spot) -> Option<Line> {
        if let Some(known) = self.lines.borrow().get(class) {
            return known.clone();
        }
        // Until more is known, so that a circle ends.
        self.lines.borrow_mut().insert(class.clone(), None);
        let line = self.limited(|| self.above(class)).map(Rc::new);
        self.lines.borrow_mut().insert(class.clone(), line.clone());
        line
    }

    fn above(&self, class: &Spot) -> Option<Vec<Base>> {
        let read = self.origins.read(&class.path)?;
        let name = read.tokens.at(class.offset)?;
        let mut parents = Vec::new();
        for base in read.tokens.bases(name) {
            let base = base?;
            if let Origin::Foreign(name) = self.origins.at(&read, base) {
                if !EMPTY.contains(&&*name) {
                    parents.push(Rc::new(vec![Base::Foreign(name)]));
                }
                continue;
            }
            let Value::Class(base) = self.named(&read, base)? else {
                return None;
            };
            parents.push(self.line(&base)?);
        }
        // Python's C3 merge preserves both the direct base order and every parent's order.
        // A candidate that occurs later in another list must wait for that list's head.
        let direct: Vec<_> = parents.iter().map(|parent| parent[0].clone()).collect();
        let mut lists: Vec<_> = parents.iter().map(|parent| parent.as_slice()).collect();
        lists.push(&direct);
        let mut line = vec![Base::Own(class.clone())];
        loop {
            lists.retain(|list| !list.is_empty());
            if lists.is_empty() {
                break;
            }
            let mut heads = lists.iter().map(|list| &list[0]);
            let next = heads
                .find(|head| !lists.iter().any(|list| list[1..].contains(head)))?
                .clone();
            for list in &mut lists {
                if list.first() == Some(&next) {
                    *list = &list[1..];
                }
            }
            line.push(next);
        }
        Some(line)
    }
}

/// Can something in a package be an object that is made from a class of this project, as `flask.current_app` can? A module
/// and a class are none.
fn can_be_object(whole: &str) -> bool {
    let (module, name) = whole.rsplit_once('.').unwrap_or_default();
    let is_class = name.starts_with(char::is_uppercase) && name.contains(char::is_lowercase);
    !module.is_empty() && module != "builtins" && !is_class
}

/// Does this attribute of `self` get a value of its own here, as in `self.total = 1` and `self.total: int`? Nothing when it
/// is one of several that get one.
fn is_set(tokens: &Tokens, name: usize) -> Option<bool> {
    let all = tokens.around(name);
    let next = tokens.text(name + 1);
    if name - 2 == crate::scopes::simple(tokens, &all, name) && matches!(next, "=" | ":") {
        return Some(true);
    }
    // `self.total.size = 1`, `self.carts[self.total] = 1`
    let open = tokens.bracket(name);
    if matches!(next, "." | "(" | "[") || open.is_some_and(|open| tokens.is_behind_value(open)) {
        return Some(false);
    }
    let word = tokens.text(all.start + usize::from(tokens.is(all.start, "async")));
    let mut behind = (name + 1..all.end).filter(|at| tokens.bracket(*at).is_none());
    let is_target = matches!(tokens.before(name - 2), "as" | "for" | "del")
        || behind.any(|at| tokens.is(at, "=") || word == "for" && tokens.is(at, "in"));
    (!is_target).then_some(false)
}

/// Does this method make the attribute of `self` from what it was, as in `self.total += 1`?
fn is_changed(tokens: &Tokens, method: usize, name: &str) -> bool {
    tokens
        .of_self(method)
        .any(|at| tokens.is(at, name) && tokens.is_update(at + 1))
}
