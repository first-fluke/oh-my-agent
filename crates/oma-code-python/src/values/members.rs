//! Which class has a member of a value.

use std::ops::Range;
use std::rc::Rc;
use std::sync::LazyLock;

use rustc_hash::FxHashSet as HashSet;

use super::types::text_of;
use super::{Inside, Value, Values, is_plain, same};
use crate::origins::{Origin, Read};
use crate::scopes::{Scope, is_set};
use crate::tokens::{Kind, Role, Tokens};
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
/// Classes with a constructor that takes the fields of every class below them.
const MODELS: [&str; 3] = [
    "msgspec.Struct",
    "pydantic.BaseModel",
    "pydantic_settings.BaseSettings",
];
/// Functions that give a field more than its default.
const FIELDS: [&str; 3] = ["dataclasses.field", "msgspec.field", "pydantic.Field"];
/// So many aliases of a type lead from one to the next at most.
const ALIASES: usize = 3;

impl Values<'_, '_> {
    /// Does this member of a value belong to the owner? Nothing when nobody can tell.
    pub fn is_of(
        &self,
        value: &Value,
        name: &str,
        is_owner: impl Fn(&Spot) -> bool,
    ) -> Option<bool> {
        let (class, is_class) = match value {
            Value::Module(_) => return Some(false),
            Value::Foreign(whole) => return (!can_be_object(whole)).then_some(false),
            Value::Outside(class) => return self.stubs().has(class, name).then_some(false),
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
            let parameter = read.tokens.taking(function, name);
            parameter.map(|_| false)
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
        let line = self.line(&class)?;
        for one in line.iter() {
            let Base::Own(one) = one else {
                return None;
            };
            for constructor in ["__init__", "__new__"] {
                let own = self.own(one, constructor)?;
                if !own.declared.is_empty() {
                    // More than one when it has several signatures
                    let read = self.origins.read(&one.path)?;
                    return own.declared.iter().find_map(|at| takes(&read, *at));
                }
            }
            if is_owner(one) {
                return Some(self.hands_on(&class, name) != Some(true));
            }
            if !self.own(one, name)?.declared.is_empty() {
                return Some(false);
            }
        }
        None
    }

    /// Does a keyword in a call of this class lead to a parameter of its constructor, which can be that of a class above it?
    /// Nothing when one of these classes can make another constructor.
    fn hands_on(&self, class: &Spot, name: &str) -> Option<bool> {
        if !self.makes_itself(class) {
            return None;
        }
        let mut is_taken = None;
        for class in self.line(class)?.iter() {
            match class {
                Base::Own(class) if is_taken.is_none() => {
                    let own = self.own(class, "__init__")?;
                    if !own.declared.is_empty() {
                        // More than one when it has several signatures
                        let read = self.origins.read(&class.path)?;
                        let mut own = own.declared.iter();
                        is_taken = Some(own.any(|at| read.tokens.taking(*at, name).is_some()));
                    } else if self.has_fields(class)? {
                        return None;
                    }
                }
                Base::Own(_) => {}
                // `Exception` makes none for the classes in front of it.
                Base::Foreign(whole) if is_taken.is_some() && whole.starts_with("builtins.") => {}
                Base::Foreign(_) => return None,
            }
        }
        is_taken
    }

    /// Where a keyword leads: `total` in `Cart(total=1)` to a parameter, or to a field when the constructor is generated.
    pub fn keyword(&self, read: &Read, argument: usize) -> Option<Spot> {
        let tokens = &read.tokens;
        let name = tokens.text(argument);
        let called = tokens.called(argument)?;
        // `class Order(Cart, total=1)` calls no constructor.
        if !tokens.is(called + 1, "(") || tokens.has_bases(called + 1) {
            return None;
        }
        if tokens.is(called, "__init__") && tokens.before(called) == "." {
            return match self.before(read, called - 1)? {
                Value::Super(class) => self.constructed(&self.line(&class)?[1..], name),
                Value::Object(class) | Value::Class(class) => {
                    self.constructed(&self.line(&class)?, name)
                }
                _ => None,
            };
        }
        match self.named(read, called)? {
            Value::Function(function, _) => self.taken(&function, name),
            Value::Class(class) => {
                // Another class of a package can have a constructor of its own.
                let line = self.line(&class)?;
                let is_known = |base: &Base| matches!(base, Base::Own(_)) || is_model(base);
                let is_all = self.makes_itself(&class) && line.iter().all(is_known);
                is_all.then(|| self.constructed(&line, name))?
            }
            _ => None,
        }
    }

    /// Where the constructor of the first of these classes gets a keyword.
    fn constructed(&self, line: &[Base], name: &str) -> Option<Spot> {
        let mut is_generated = false;
        for class in line {
            let Base::Own(class) = class else {
                return None;
            };
            match self.own(class, "__init__")?.declared[..] {
                [] => {}
                // A constructor that is generated below does not get to this one.
                [function] if !is_generated => {
                    let there = self.origins.read(&class.path)?;
                    return self.taken(&self.spot(&there, function), name);
                }
                _ => return None,
            }
            let has_fields = self.has_fields(class)?;
            match self.own(class, name)?.declared[..] {
                [] => {}
                [field] if has_fields => return self.plain_field(class, field),
                _ => return None,
            }
            is_generated |= has_fields;
        }
        None
    }

    /// The parameter of a function that a keyword leads to. Nothing when a decorator can give another function.
    fn taken(&self, function: &Spot, name: &str) -> Option<Spot> {
        let read = self.origins.read(&function.path)?;
        let tokens = &read.tokens;
        let function = tokens.at(function.offset)?;
        let decorators = self.decorators(&read, function)?;
        if tokens.before(function) != "def" || !decorators.iter().all(|one| is_plain(one)) {
            return None;
        }
        let parameter = tokens.taking(function, name)?;
        Some(self.spot(&read, parameter))
    }

    /// Does this class bring a constructor that takes the names with a type in its body? Nothing when nobody can tell.
    fn has_fields(&self, class: &Spot) -> Option<bool> {
        let read = self.origins.read(&class.path)?;
        let name = read.tokens.at(class.offset)?;
        let decorators = self.decorators(&read, name)?;
        let is_dataclass = |one: &String| one.trim_end_matches("()") == "dataclasses.dataclass";
        if !decorators.iter().any(is_dataclass) {
            return Some(self.line(class)?.iter().any(is_model));
        }
        let mut options = read.tokens.decorators(name);
        let can_be_none = options.any(|at| matches!(read.tokens.text(at), "init" | "**"));
        (!can_be_none).then_some(true)
    }

    /// The place of a field that a constructor takes by its own name. Nothing when its type or its default can say something
    /// else, as in `total: ClassVar[int]` and `total: int = Field(alias="sum")`.
    fn plain_field(&self, class: &Spot, field: usize) -> Option<Spot> {
        let read = self.origins.read(&class.path)?;
        let tokens = &read.tokens;
        let all = tokens.around(field);
        let is_changed = |at| {
            matches!(
                tokens.text(at),
                "alias" | "init" | "validation_alias" | "**"
            )
        };
        if tokens.above(field).next() != Some(tokens.statement(tokens.at(class.offset)?))
            || !tokens.has_type(field)
            || all.clone().any(is_changed)
        {
            return None;
        }
        let default = tokens.end_of_part(field + 2, &["="]).unwrap_or(all.end);
        if self.is_marked(&read, field + 2..default, ALIASES) {
            return None;
        }
        let mut given = default..all.end;
        let is_name = |at| tokens.kind(at) == Some(Kind::Name);
        let is_literal =
            !given.any(|at| is_name(at) && !matches!(tokens.text(at), "None" | "True" | "False"));
        let is_known = || {
            let open = tokens.bracket(all.end - 1)?;
            let is_whole = tokens.chain(open).last() == Some(&(default + 1));
            let Origin::Foreign(called) = self.origins.at(&read, open - 1) else {
                return None;
            };
            Some(is_whole && tokens.is(open, "(") && FIELDS.contains(&&*called))
        };
        (is_literal || is_known() == Some(true)).then(|| self.spot(&read, field))
    }

    /// Can this type say that its name is no field? An alias has the type of what it stands for.
    fn is_marked(&self, read: &Read, mut ty: Range<usize>, aliases: usize) -> bool {
        let tokens = &read.tokens;
        ty.any(|at| match (tokens.kind(at), tokens.role_of(at)) {
            (Some(Kind::Name), Role::Name | Role::Attribute) => match self.origins.at(read, at) {
                Origin::Foreign(whole) => {
                    let name = whole.rsplit('.').next().unwrap_or_default();
                    matches!(name, "ClassVar" | "Final" | "InitVar" | "KW_ONLY")
                }
                Origin::Module(_) => false,
                Origin::Made(path, name) => {
                    let Some(there) = self.origins.read(&path) else {
                        return true;
                    };
                    let mut made = there.made(&name).into_iter();
                    made.any(|at| {
                        let is_class = there.tokens.before(at) == "class";
                        let given = at + 1..there.tokens.around(at).end;
                        !is_class && (aliases == 0 || self.is_marked(&there, given, aliases - 1))
                    })
                }
                Origin::Inner => false,
                Origin::Value | Origin::Unclear => true,
            },
            // A type between quotes can be any of them.
            (Some(Kind::Text), _) => self.origins.is_type(read, at) != Some(false),
            _ => false,
        })
    }

    /// The place that declares this member, when there is only one.
    pub fn declaration(&self, value: &Value, name: &str) -> Option<Spot> {
        let (read, places) = self.declarations(value, name)?;
        let [place] = places[..] else { return None };
        // An import binds a member but its definition is in another module.
        (read.tokens.role_of(place) != Role::Import).then(|| self.spot(&read, place))
    }

    /// The places where the first class that has this member declares it, and the file with them. What the body of a class
    /// makes counts more than what its methods set, and of these the first one counts.
    pub fn declarations(&self, value: &Value, name: &str) -> Option<(Rc<Read>, Vec<usize>)> {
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
                    return plain.then(|| (Rc::clone(&read), own.set.clone()));
                }
                if is_changed(&read.tokens, first, name) {
                    return None;
                }
                places.extend(own.set.iter().filter(|at| method(at) == Some(first)));
            }
            if !places.is_empty() {
                return Some((read, places));
            }
        }
        None
    }

    /// The value of a member.
    pub fn member(&self, value: &Value, name: &str) -> Option<Value> {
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
            Value::Outside(class) => return self.of_outside(class, name),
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
        if tokens.role_of(first) == Role::Import {
            let is_one = own.declared.len() == 1 && own.set.is_empty();
            return self.named(&read, first).filter(|_| is_one);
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
        let itself = Value::Object(class.clone());
        let given = self.written(&read, first, Some(&itself));
        given.filter(|_| is_plain)
    }

    /// What an object of a class of Python has under a name.
    fn of_outside(&self, class: &str, name: &str) -> Option<Value> {
        let whole = format!("{class}.{name}");
        let there = self.stubs().find(&whole)?;
        let (read, tokens) = (&there.read, &there.read.tokens);
        let itself = Value::Outside(class.to_owned());
        let all = there.places.iter().map(|at| {
            if tokens.before(*at) == "def" {
                if there.is_value() {
                    return self.written(read, *at, Some(&itself));
                }
                return Some(Value::Foreign(whole.clone()));
            }
            let types = at + 2
                ..tokens
                    .end_of_part(at + 2, &["="])
                    .unwrap_or(tokens.around(*at).end);
            let text = text_of(tokens, &types).filter(|_| tokens.has_type(*at))?;
            self.typed(read, types.start, text, Some(&itself))
        });
        same(all)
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
    pub(super) fn own(&self, class: &Spot, name: &str) -> Option<Rc<Own>> {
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

    pub(super) fn line(&self, class: &Spot) -> Option<Line> {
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

fn is_model(base: &Base) -> bool {
    matches!(base, Base::Foreign(name) if MODELS.contains(&&**name))
}

/// Can something in a package be an object that is made from a class of this project, as `flask.current_app` can? A module
/// and a class are none.
fn can_be_object(whole: &str) -> bool {
    let (module, name) = whole.rsplit_once('.').unwrap_or_default();
    let is_class = name.starts_with(char::is_uppercase) && name.contains(char::is_lowercase);
    !module.is_empty() && module != "builtins" && !is_class
}

/// Does this method make the attribute of `self` from what it was, as in `self.total += 1`?
fn is_changed(tokens: &Tokens, method: usize, name: &str) -> bool {
    tokens
        .of_self(method)
        .any(|at| tokens.is(at, name) && tokens.is_update(at + 1))
}
