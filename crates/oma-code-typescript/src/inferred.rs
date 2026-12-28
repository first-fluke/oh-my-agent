//! What a key has to fit when the compiler makes the type of its object from the object itself.
//!
//! In `const cart: Cart = freeze({ total: 1 })` it expects of the object just what stands there, and then the key is the
//! only declaration of its property. What it has to be, only the calls around the object say: each of them has a
//! parameter, like `cart: C` with `C extends Cart`, and something can be expected of its result. The compiler says all
//! these types, and which of them go together. [`beside`] goes through them side by side, for all objects in a call at
//! once. Here is the way from one key to the calls around it: through lists, functions and other objects.

mod beside;

use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use rustc_hash::FxHashSet as HashSet;

use self::beside::Ask;
pub use self::beside::{About, Asks};
use crate::definition::made::{Unseen, Unseens};
use crate::doubt::is_function;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Signature, Symbol, Type};
use crate::role::{Role, bare_key};
use crate::tree::Node;
use crate::walk::{Step, is_const, parameters};

/// What gives a value a name, so that others can say `typeof cart`.
const NAMED: [Kind; 5] = [
    Kind::VARIABLE_DECLARATION,
    Kind::FUNCTION_DECLARATION,
    Kind::CLASS_DECLARATION,
    Kind::PROPERTY_DECLARATION,
    Kind::PARAMETER,
];

/// The type of one of these is made from what stands in it.
const THROUGH: [Kind; 8] = [
    Kind::ARRAY_LITERAL_EXPRESSION,
    Kind::ARROW_FUNCTION,
    Kind::AWAIT_EXPRESSION,
    Kind::BINARY_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::JSX_EXPRESSION,
    Kind::NON_NULL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
];

const CALLS: [Kind; 4] = [
    Kind::CALL_EXPRESSION,
    Kind::NEW_EXPRESSION,
    Kind::JSX_OPENING_ELEMENT,
    Kind::JSX_SELF_CLOSING_ELEMENT,
];

const SPREADS: [Kind; 2] = [Kind::SPREAD_ASSIGNMENT, Kind::JSX_SPREAD_ATTRIBUTE];

/// A property that a key has to fit.
#[derive(Debug, Clone)]
pub struct Fit {
    pub property: Symbol,
    /// Does the compiler refuse the object when only this property gets another name? It takes one that lacks a property,
    /// when that can be missing or can come from somewhere else.
    pub is_certain: bool,
    /// `Pick<Gone, "total">` asks for a property that something else declares, and nobody sees what.
    pub unseen: Option<Unseen>,
    /// The type of the object, and a union of which it fits several parts. One of them is enough.
    among: Option<[Type; 2]>,
    /// Does only such a union ask for it, and is another part of that settled?
    pub is_needless: bool,
}

/// Everything that a key has to fit.
pub struct Fits {
    /// None when it is certain that nothing asks for anything, as in `expect(cart).toEqual({ total: 1 });`.
    pub all: Option<Vec<Fit>>,
    /// Everything that decides that, see [`Asks::steps`]. Also what in the end asks for nothing.
    pub steps: HashSet<Step>,
}

/// The entry with the key whose meaning somebody asks for.
#[derive(Clone, Copy)]
struct Own<'o> {
    file: &'o File,
    entry: Node<'o>,
    unseens: Option<&'o Unseens>,
    /// See [`Fits::steps`].
    steps: &'o RefCell<HashSet<Step>>,
}

/// The own key, and behind it others that stand for it: of `[{ total: 1 }, { total: 2 }]` the compiler keeps only the type of
/// the first object. Is that certain? Where the object has to fit one of several, nobody knows which of them it is.
type Keys = Vec<(Rc<Same>, bool)>;

/// Keys that get another name together.
#[derive(Default)]
pub struct Same {
    keys: Vec<Handle>,
    /// What is asked of them before one call gets all these objects, without and with [`Fit::unseen`].
    before: [OnceCell<Before>; 2],
}

/// The same as in [`Fits`].
type Before = (Vec<Fit>, HashSet<Step>);

/// Where a value goes that a call gives to its function.
#[derive(Default)]
struct Placed<'n> {
    value: Option<Node<'n>>,
    /// The number of the first parameter that can get it.
    first: usize,
    /// It is `...carts`, or stands behind that. Nobody knows how many carts there are.
    is_open: bool,
    /// The parts of a tuple that is spread, as in `...pair(cart, order)`. Each goes to a place of its own.
    parts: Option<Vec<Type>>,
}

impl Checker<'_> {
    /// Everything that the key of this entry has to fit. `expected`: what the compiler expects of the object itself. Without
    /// `unseens` nobody wants to know [`Fit::unseen`].
    pub fn fits(
        &self,
        file: &File,
        entry: Node,
        expected: Option<&Type>,
        unseens: Option<&Unseens>,
    ) -> Reply<Fits> {
        let steps = RefCell::default();
        let own = Own {
            file,
            entry,
            unseens,
            steps: &steps,
        };
        let found = self.outwards(own, expected, None)?;
        let is_free = !found.is_empty() && found.iter().all(Option::is_none);
        let found = found.into_iter().flatten().flatten();
        Ok(Fits {
            all: (!is_free).then(|| found.collect()),
            steps: steps.take(),
        })
    }

    /// The same for each step outwards, but for no call around `until`.
    fn outwards(
        &self,
        own: Own,
        expected: Option<&Type>,
        until: Option<Node>,
    ) -> Reply<Vec<Option<Vec<Fit>>>> {
        let entry = own.entry;
        // The compiler expects something of `...[{ total: 1 }]`, but it does not say so to the list in there.
        let mut is_expected = expected.is_some_and(|expected| !is_open(expected))
            || entry
                .above()
                .any(|outer| outer.kind() == Kind::SPREAD_ELEMENT);
        let mut inner = entry.parent();
        let mut keys = vec![(Same::of(Handle::new(own.file, entry)), true)];
        // `{ ...{ total: 1 }, ...cart }`: the property can come from somewhere else.
        let (mut has_spread, mut is_entry) = (spreads(inner) > 0, true);
        // The values on the way, each with what has a type that is made from it, and perhaps from others.
        let mut values = Vec::new();
        let mut found = Vec::new();
        loop {
            let mut outer = inner.parent();
            let mut whole = outer;
            // Does the compiler say what it expects here, and not to the value inside?
            let mut is_asked = false;
            match outer.kind() {
                Kind::SPREAD_ELEMENT => is_asked = true,
                kind if THROUGH.contains(&kind) => {}
                Kind::AS_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION
                    if is_const(outer.child(Part::Type)) => {}
                // It gives back the object with its own type, whatever it asks for.
                Kind::SATISFIES_EXPRESSION => is_expected = true,
                Kind::RETURN_STATEMENT | Kind::YIELD_EXPRESSION => {
                    let function = outer.above().find(|at| is_function(*at));
                    outer = function.unwrap_or(outer.missing());
                    whole = outer;
                    let is_own = outer.parent().kind() == Kind::OBJECT_LITERAL_EXPRESSION;
                    match outer.kind() {
                        Kind::ARROW_FUNCTION | Kind::FUNCTION_EXPRESSION => {}
                        Kind::METHOD_DECLARATION | Kind::GET_ACCESSOR if is_own => {
                            outer = outer.parent();
                            is_entry = false;
                            // Nothing is expected of what a `get` gives back, but of the object around it.
                            is_expected = true;
                            is_asked = true;
                        }
                        _ => break,
                    }
                }
                Kind::PROPERTY_ASSIGNMENT | Kind::JSX_ATTRIBUTE => {
                    outer = outer.parent();
                    whole = outer;
                    is_entry = false;
                }
                kind if SPREADS.contains(&kind) => {
                    outer = outer.parent();
                    is_expected = true;
                    has_spread |= is_entry && spreads(outer) > 1;
                }
                _ if until == Some(outer) => break,
                // Nobody knows the function.
                kind if CALLS.contains(&kind) && !is_expected => break,
                kind if CALLS.contains(&kind) => is_asked = true,
                _ => break,
            }
            values.push((inner, whole));
            if is_asked {
                for (value, whole) in values.drain(..) {
                    let beyond = self.standing(whole, value, own, &mut keys)?;
                    found.extend(beyond.map(|beyond| Some(vec![beyond])));
                }
                if CALLS.contains(&outer.kind()) {
                    found.push(self.taken(outer, inner, own, &mut keys)?);
                }
                if inner.kind() == Kind::JSX_ATTRIBUTES {
                    break;
                }
                found.push(self.wanted(outer, own, &mut keys)?);
            }
            inner = outer;
        }
        for fit in found.iter_mut().flatten().flatten() {
            fit.is_certain &= !has_spread;
        }
        self.settle(&name_of(entry), &mut found)?;
        Ok(found)
    }

    /// `Cart | Order` asks nothing more of an object that has to be a cart anyway.
    fn settle(&self, name: &str, found: &mut [Option<Vec<Fit>>]) -> Reply<()> {
        let fits = || found.iter().flatten().flatten();
        let certain = fits().filter(|fit| fit.is_certain);
        let certain = certain.flat_map(|fit| fit.property.declarations.iter().cloned());
        let certain: HashSet<_> = certain.collect();
        let mut unions: HashSet<_> = fits().filter_map(|fit| fit.among.clone()).collect();
        if certain.is_empty() || unions.is_empty() {
            return Ok(());
        }
        for both in std::mem::take(&mut unions) {
            let [object, union] = &both;
            let is_enough = |part: &Type| {
                let property = self.property(part, name)?;
                let mut declared = property.iter().flat_map(|one| &one.declarations);
                let is_meant = declared.any(|one| certain.contains(one));
                Ok(is_meant && self.is_assignable(object, part)?)
            };
            if all(self.parts(union)?.iter().map(is_enough))?.contains(&true) {
                unions.insert(both);
            }
        }
        for fit in found.iter_mut().flatten().flatten() {
            let among = fit.among.as_ref();
            fit.is_needless |= among.is_some_and(|both| unions.contains(both));
        }
        Ok(())
    }

    /// What a call asks of this value, or a tag of its attributes. None when it takes everything, and is the only form of the
    /// function.
    fn taken(&self, call: Node, value: Node, own: Own, keys: &mut Keys) -> Reply<Option<Vec<Fit>>> {
        let file = own.file;
        let is_tag = value.kind() == Kind::JSX_ATTRIBUTES;
        let arguments = call.child(Part::Arguments).children();
        let mut placed = self.placed(file, arguments)?.into_iter();
        let placed = match is_tag {
            true => Some(Placed::default()),
            false => placed.find(|one| one.value == Some(value)),
        };
        let (Some(placed), Some(called)) = (placed, self.called_at(file, call)?) else {
            // Nobody knows the function.
            return Ok(Some(Vec::new()));
        };
        let place = placed.first;
        if let Some(declared) = called.declaration.as_ref()
            && !placed.is_open
            && placed.parts.is_none()
        {
            let written = self.file_by(declared.file())?;
            let takes_all = takes_everything(written.node(declared), place);
            if takes_all && self.forms(file, call, place)? == 1 {
                return Ok(None);
            }
        }
        let asks = self.asks_in(file, own.entry, call, &called)?;
        let mut found = self.asked(&asks, own, keys, Some(call))?;
        if found.iter().any(|fit| fit.is_certain) {
            // Another form of the function can take the object with every key.
            let is_only = self.forms(file, call, place)? == 1;
            for fit in &mut found {
                fit.is_certain &= is_only;
            }
        }
        Ok(Some(found))
    }

    /// Where the values of a call go.
    fn placed<'n>(
        &self,
        file: &File,
        values: impl Iterator<Item = Node<'n>>,
    ) -> Reply<Vec<Placed<'n>>> {
        let (mut first, mut is_open, mut found) = (0, false, Vec::new());
        for value in values {
            let is_spread = value.kind() == Kind::SPREAD_ELEMENT;
            let whole = match is_spread {
                true => self.type_at(file, value.child(Part::Expression))?,
                false => None,
            };
            let parts = whole.map_or(Ok(None), |whole| self.each_place(&whole))?;
            is_open |= is_spread && parts.is_none();
            let count = parts.as_ref().map_or(1, Vec::len);
            found.push(Placed {
                value: Some(value),
                first,
                is_open,
                parts,
            });
            first += if is_open { 0 } else { count };
        }
        Ok(found)
    }

    /// What is asked of the key, and of those that stand for it. When it has to fit another object, the key of that one stands
    /// for it from there on.
    fn asked(&self, asks: &Asks, own: Own, keys: &mut Keys, call: Option<Node>) -> Reply<Vec<Fit>> {
        let note = |steps: &HashSet<Step>| own.steps.borrow_mut().extend(steps.iter().cloned());
        note(&asks.steps);
        let (mut found, mut at) = (Vec::new(), 0);
        while let Some((all, is_certain)) = keys.get(at).cloned() {
            let mut add = |others: Rc<Same>, is_certain: bool| {
                let is_known = |(known, was): &(Rc<Same>, bool)| {
                    let is_in = |key| known.keys.contains(key);
                    let is_same = Rc::ptr_eq(known, &others);
                    (*was || !is_certain)
                        && (is_same || others.keys.len() == 1 && is_in(&others.keys[0]))
                };
                if !keys.iter().any(is_known) {
                    keys.push((others, is_certain));
                }
            };
            for key in &all.keys {
                if let Some(same) = asks.same.get(key) {
                    add(same.clone(), is_certain);
                }
                for ask in asks.of(key) {
                    let (mut fit, others) = self.fit(ask, own)?;
                    fit.is_certain &= is_certain;
                    for key in others {
                        add(Same::of(key), fit.is_certain);
                    }
                    if !fit.property.declarations.is_empty() || fit.unseen.is_some() {
                        found.push(fit);
                    }
                }
            }
            let is_here = asks
                .same
                .get(&all.keys[0])
                .is_some_and(|same| Rc::ptr_eq(same, &all));
            if let Some(call) = call.filter(|_| is_here) {
                let (before, steps) = self.before(&all, own, call)?;
                note(steps);
                found.extend(before.iter().cloned().map(|fit| Fit {
                    is_certain: fit.is_certain && is_certain,
                    ..fit
                }));
            }
            at += 1;
        }
        if asks.is_cut {
            found.extend(self.beyond(own)?);
        }
        Ok(found)
    }

    /// What other calls ask of these objects, before this one gets them: `gather({ total: 1 }, checked({ total: 2 }, show))`.
    fn before<'s>(&self, same: &'s Same, own: Own, call: Node) -> Reply<&'s Before> {
        let known = &same.before[usize::from(own.unseens.is_some())];
        if let Some(known) = known.get() {
            return Ok(known);
        }
        let (mut found, steps) = (Vec::<Fit>::new(), RefCell::default());
        for key in &same.keys {
            let entry = own.file.node(key);
            let expected = self.expected_at(own.file, entry.parent())?;
            let own = Own {
                entry,
                steps: &steps,
                ..own
            };
            let fits = self.outwards(own, expected.as_ref(), Some(call))?;
            for fit in fits.into_iter().flatten().flatten() {
                let is_same = |known: &Fit| {
                    known.property.declarations == fit.property.declarations
                        && (known.is_certain, known.unseen) == (fit.is_certain, fit.unseen)
                        && known.among == fit.among
                };
                if !found.iter().any(is_same) {
                    found.push(fit);
                }
            }
        }
        Ok(known.get_or_init(|| (found, steps.take())))
    }

    /// Nobody can say everything that is asked of the key.
    fn beyond(&self, own: Own) -> Reply<Option<Fit>> {
        let key = bare_key(own.entry);
        let property = self.symbol_at(own.file, key.end() - 1)?;
        Ok(property.map(|property| Fit {
            property,
            is_certain: false,
            unseen: Some(Unseen::Beyond),
            among: None,
            is_needless: false,
        }))
    }

    /// Do the types in the brackets of both mean the same? For `Show<Cart>` and `Pair<Order, Cart>` only the members say it.
    /// The types of TypeScript itself have the same name for it then, like `Set<T>` and `Iterable<T>`. A `Map<K, V>` gives
    /// pairs.
    fn are_alike(&self, one: &Type, other: &Type) -> Reply<bool> {
        if one.shares_origin(other) {
            return Ok(true);
        }
        if !self.is_built_in_type(one)? || !self.is_built_in_type(other)? {
            return Ok(false);
        }
        let name = |of| match self.written_for(of).first() {
            Some(first) => Ok(self.symbol_of(first)?.map(|first| first.name)),
            None => Ok(None),
        };
        let [one, other] = [name(one)?, name(other)?];
        // A tuple has none.
        Ok(one.is_none() || other.is_none() || one == other)
    }

    fn is_built_in_type(&self, of: &Type) -> Reply<bool> {
        let symbol = self.symbol_of(of)?;
        // A tuple has none.
        Ok(symbol.is_none_or(|symbol| {
            let mut files = symbol.declarations.iter().map(Handle::file);
            files.any(|file| self.is_built_in(file))
        }))
    }

    /// The parts of a type that are neither `undefined` nor `null`.
    fn something(&self, of: &Type) -> Reply<Vec<Type>> {
        if !of.flags.has(types::UNION) {
            return Ok(vec![of.clone()]);
        }
        let mut parts = self.parts(of)?;
        parts.retain(|part| !part.flags.has(types::UNDEFINED) && !part.flags.has(types::NULL));
        Ok(parts)
    }

    /// At so many places a function takes something, also behind `...all: [string, Cart]`. `put`: what a call makes of the type
    /// of this last one.
    fn places(&self, function: &Signature, put: impl FnOnce(Type) -> Reply<Type>) -> Reply<usize> {
        let parameters = self.parameters(function)?;
        let last = parameters.last().filter(|_| function.has_rest());
        let Some(rest) = last.map_or(Ok(None), |last| self.type_of(last))? else {
            return Ok(parameters.len());
        };
        // It can be one of several tuples.
        let lists = self.something(&put(rest)?)?;
        let lists = all(lists.iter().map(|list| self.arguments(list)))?;
        let most = lists.iter().map(Vec::len).max();
        Ok(parameters.len() - 1 + most.unwrap_or(0))
    }

    /// So many forms of the function that is called here take something at this place.
    fn forms(&self, file: &File, call: Node, place: usize) -> Reply<usize> {
        let (name, with_new) = match call.kind() {
            Kind::CALL_EXPRESSION => (Part::Expression, &[false][..]),
            Kind::NEW_EXPRESSION => (Part::Expression, &[true][..]),
            _ => (Part::TagName, &[false, true][..]),
        };
        let Some(function) = self.type_at(file, call.child(name))? else {
            return Ok(0);
        };
        let forms = with_new.iter().map(|one| self.signatures(&function, *one));
        let forms = all(forms)?.concat().into_iter();
        let takes = all(forms.map(|form| self.takes_at(&form, place)))?;
        Ok(takes.into_iter().filter(|takes| *takes).count())
    }

    /// Does a function take something at this place?
    fn takes_at(&self, function: &Signature, place: usize) -> Reply<bool> {
        Ok(function.has_rest() || self.parameters(function)?.len() > place)
    }

    /// What is expected of a value in which the object is. None when nobody gets the value, as in `await save({ total: 1 });`.
    fn wanted(&self, value: Node, own: Own, keys: &mut Keys) -> Reply<Option<Vec<Fit>>> {
        let mut around = value.above().map(Node::kind);
        let outer = around.find(|kind| *kind != Kind::AWAIT_EXPRESSION);
        if outer == Some(Kind::EXPRESSION_STATEMENT) {
            return Ok(None);
        }
        let asks = self.asks_of(own.file, own.entry, value)?;
        self.asked(&asks, own, keys, None).map(Some)
    }

    /// Which keys stand for the own one in the type of what is around the value? That type asks for nothing itself.
    fn standing(&self, whole: Node, value: Node, own: Own, keys: &mut Keys) -> Reply<Option<Fit>> {
        let asks = self.asks_within(own.file, own.entry, value, whole)?;
        let mut found = self.asked(&asks, own, keys, None)?.into_iter();
        Ok(found.find(|fit| fit.unseen == Some(Unseen::Beyond)))
    }

    /// What this asks of the key, and the keys of other objects that stand for it there.
    fn fit(&self, ask: &Ask, own: Own) -> Reply<(Fit, Vec<Handle>)> {
        let ((made, mine), (given, theirs)) = (&ask.made, &ask.given);
        let unseen = match own.unseens.filter(|_| theirs.is_combined()) {
            Some(unseens) => unseens.why(*self, &theirs.name, given)?,
            None => None,
        };
        let mut theirs = theirs.clone();
        let is_own = |declared: &Handle| is_beside(own.file, own.entry, declared);
        let declared = std::mem::take(&mut theirs.declarations).into_iter();
        let (mut others, declared): (Vec<_>, _) = declared.partition(is_own);
        if !ask.is_fitting {
            others.clear();
        }
        theirs.declarations = declared;
        // `Object.assign({ total: 1 }, cart)` has the property from the cart as well.
        let mut mine = mine.declarations.iter();
        let mut is_certain = ask.is_certain && !mine.any(|one| theirs.declarations.contains(one));
        if is_certain && theirs.flags.has(symbols::OPTIONAL) {
            // When everything can be missing, the compiler refuses an object that has nothing of it. Each is compared on its own,
            // also when another one stands for it.
            let object = self.type_at(own.file, own.entry.parent())?;
            let mine = [Some(made), object.as_ref()].into_iter().flatten();
            let mine = all(mine.map(|one| self.properties(one)))?.concat();
            let is_there = |name: &str| mine.iter().any(|one| one.name == name);
            let each = self.properties(given)?;
            is_certain = self.indexes(given)?.is_empty()
                && each.iter().all(|one| {
                    one.flags.has(symbols::OPTIONAL)
                        && (one.name == theirs.name || !is_there(&one.name))
                });
        }
        let fit = Fit {
            property: theirs,
            is_certain,
            unseen,
            among: ask.among.clone().map(|union| [made.clone(), union]),
            is_needless: false,
        };
        Ok((fit, others))
    }

    /// Does a function make this object for the next one, as in `load().then((cart) => ({ total: cart.sum }))`? For the
    /// `R` in `then<R = Cart>` the compiler proposes a `Cart`, but whatever the function gives back stands for it. So
    /// what the promise had before says nothing about the object.
    pub fn is_next(&self, file: &File, object: Node) -> Reply<bool> {
        let through = [
            Kind::ARRAY_LITERAL_EXPRESSION,
            Kind::BINARY_EXPRESSION,
            Kind::CONDITIONAL_EXPRESSION,
            Kind::OBJECT_LITERAL_EXPRESSION,
            Kind::PARENTHESIZED_EXPRESSION,
            Kind::PROPERTY_ASSIGNMENT,
        ];
        let mut above = object.above();
        let outer = above.find(|outer| !through.contains(&outer.kind()));
        let function = match outer.map(Node::kind) {
            Some(Kind::ARROW_FUNCTION) => outer,
            Some(Kind::RETURN_STATEMENT) => above.find(|outer| is_function(*outer)),
            _ => None,
        };
        let Some(call) = function.map(Node::parent) else {
            return Ok(false);
        };
        let called = call.child(Part::Expression);
        let is_then = call.kind() == Kind::CALL_EXPRESSION
            && called.kind() == Kind::PROPERTY_ACCESS_EXPRESSION
            && ["then", "catch"].contains(&&*called.child(Part::Name).text());
        if !is_then {
            return Ok(false);
        }
        let called = self.called_at(file, call)?;
        let declared = called.and_then(|called| called.declaration);
        Ok(declared.is_some_and(|one| self.is_built_in(one.file())))
    }

    /// What a function gives back.
    pub fn given_back(&self, function: &Type) -> Reply<Option<Type>> {
        match self.signatures(function, false)?.first() {
            Some(form) => self.result(form),
            None => Ok(None),
        }
    }
}

impl Same {
    fn of(key: Handle) -> Rc<Self> {
        Self::all(vec![key])
    }

    fn all(keys: Vec<Handle>) -> Rc<Self> {
        Rc::new(Self {
            keys,
            ..Self::default()
        })
    }
}

/// All of them are asked at once.
fn all<T>(replies: impl IntoIterator<Item = Reply<T>>) -> Reply<Vec<T>> {
    let replies: Vec<_> = replies.into_iter().collect();
    replies.into_iter().collect()
}

/// The name that everybody sees. `{ [name]: cart }` has none.
fn name_of(entry: Node) -> Cow<str> {
    let name = bare_key(entry);
    match Role::of(name) {
        Role::Name | Role::Value | Role::Told(_) => Cow::default(),
        _ => name.text(),
    }
}

/// Can an object stand in it?
fn has_parts(of: &Type) -> bool {
    let kinds = [types::OBJECT, types::INTERSECTION, types::UNION];
    kinds.iter().any(|kind| of.flags.has(*kind))
}

/// Does it take everything?
fn is_open(of: &Type) -> bool {
    of.flags.has(types::ANY) || of.flags.has(types::UNKNOWN)
}

/// Does a function take everything at this position? Then nothing else that it takes speaks of the type there:
/// `toEqual<E>(expected: E)`, `assign<T extends {}, U>(target: T, source: U)`.
fn takes_everything(function: Node, position: usize) -> bool {
    let parameter = parameters(function).nth(position);
    let type_ = parameter.map(|one| one.child(Part::Type));
    let type_ = type_.filter(|one| one.kind() == Kind::TYPE_REFERENCE);
    let Some(name) = type_.and_then(|one| one.below().next()) else {
        return false;
    };
    let is_it = |word: &Node| word.is_word() && word.text() == name.text();
    let takes = [Kind::TYPE_PARAMETER, Kind::PARAMETER];
    let parts = function.children();
    let parts: Vec<_> = parts.filter(|one| takes.contains(&one.kind())).collect();
    let is_free = |one: &Node| {
        one.kind() == Kind::TYPE_PARAMETER
            && is_it(&one.child(Part::Name))
            && one.child(Part::Constraint).is_missing()
    };
    let speaking = parts.iter().flat_map(|one| one.below()).filter(is_it);
    parts.iter().any(is_free) && speaking.count() == 2
}

fn spreads(object: Node) -> usize {
    let mut entries = object.children().map(Node::kind).collect::<Vec<_>>();
    entries.retain(|kind| SPREADS.contains(kind));
    entries.len()
}

/// Is it the key of this entry, or one of an object beside its own one? In `make(() => is_full ? { total: 1 } :
/// { total: 2 })` the type can be made from both, but none of them says what the other one means.
pub fn is_beside(file: &File, entry: Node, declared: &Handle) -> bool {
    if declared.file() != file.key {
        return false;
    }
    if *declared == Handle::new(file, entry) {
        return true;
    }
    let key = file.node(declared);
    let objects = [Kind::OBJECT_LITERAL_EXPRESSION, Kind::JSX_ATTRIBUTES];
    if !objects.contains(&key.parent().kind()) {
        return false;
    }
    let is_around = |outer: &Node| entry.parent().above().any(|above| above == *outer);
    let mut between = key.above().take_while(|outer| !is_around(outer));
    between.all(|outer| !NAMED.contains(&outer.kind()))
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::testing::file;

    #[test]
    fn is_beside_rejects_handles_from_other_files() {
        let text = "({ one: 1, two: 2 });";
        let (own, other) = (file("/shop/a.ts", text), file("/shop/b.ts", text));
        let entry = |file: &Rc<File>, number| {
            let all = file.tree.root().below();
            let mut all = all.filter(|node| node.kind() == Kind::PROPERTY_ASSIGNMENT);
            Handle::new(file, all.nth(number).unwrap_or(file.tree.node(None)))
        };
        let same = entry(&own, 0);
        let node = own.node(&same);
        assert!(is_beside(&own, node, &same));
        assert!(is_beside(&own, node, &entry(&own, 1)));
        for number in 0..3 {
            assert!(!is_beside(&own, node, &entry(&other, number)), "{number}");
        }
    }
}
