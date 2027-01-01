//! What a key has to fit when the compiler makes the type of its object from the object itself.
//!
//! In `const cart: Cart = freeze({ total: 1 })` it expects of the object just what stands there, and then the key is the
//! only declaration of its property. What it has to be, only the calls around the object say: each of them has a
//! parameter, like `cart: C` with `C extends Cart`, and something can be expected of its result. The compiler says all
//! these types, and which of them go together. [`beside`] goes through them side by side, for all objects in a call at
//! once. Here is the way from one key to the calls around it: through lists, functions and other objects.

mod beside;
mod meant;
mod places;

use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use rustc_hash::FxHashSet as HashSet;

use self::beside::Ask;
pub use self::beside::{About, Asks};
use self::meant::Called;
use self::places::Place;
use crate::definition::made::{Unseen, Unseens};
use crate::doubt::{is_function, is_missing};
use crate::expected::is_unsaid;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Signature, Symbol, Type};
use crate::role::{Role, bare_key};
use crate::tree::Node;
use crate::walk::{Step, given, is_const, parameters};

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

const CALLS: [Kind; 5] = [
    Kind::CALL_EXPRESSION,
    Kind::NEW_EXPRESSION,
    Kind::TAGGED_TEMPLATE_EXPRESSION,
    Kind::JSX_OPENING_ELEMENT,
    Kind::JSX_SELF_CLOSING_ELEMENT,
];

/// What stands in front of these comes out, or what stands behind them.
const CHOOSING: [Kind; 3] = [
    Kind::AMPERSAND_AMPERSAND_TOKEN,
    Kind::BAR_BAR_TOKEN,
    Kind::QUESTION_QUESTION_TOKEN,
];

const SPREADS: [Kind; 2] = [Kind::SPREAD_ASSIGNMENT, Kind::JSX_SPREAD_ATTRIBUTE];

/// So deep it is looked which of two types asks for less. `type Tree = Map<string, Tree>` has no end.
const MOST_NESTED: usize = 5;

/// A property that a key has to fit.
#[derive(Debug, Clone)]
pub struct Fit {
    pub property: Symbol,
    /// Does the compiler refuse the object when only this property gets another name? It takes one that lacks a property,
    /// when that can be missing or can come from somewhere else.
    pub is_certain: bool,
    /// `Pick<Gone, "total">` asks for a property that something else declares, and nobody sees what.
    pub unseen: Option<Unseen>,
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
    /// Can only the compiler say everything that is asked? See [`Checker::is_led`].
    is_led: &'o Cell<bool>,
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

impl Placed<'_> {
    /// The number of the parameter behind it.
    fn next(&self) -> usize {
        self.first + self.parts.as_ref().map_or(1, Vec::len)
    }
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
        let (steps, is_led) = (RefCell::default(), Cell::default());
        let own = Own {
            file,
            entry,
            unseens,
            steps: &steps,
            is_led: &is_led,
        };
        let found = self.outwards(own, expected, None)?;
        let is_free = !found.is_empty() && found.iter().all(Option::is_none);
        let mut found: Vec<_> = found.into_iter().flatten().flatten().collect();
        if is_led.get() {
            found.extend(self.alone(own, expected)?);
        }
        Ok(Fits {
            all: (!is_free).then_some(found),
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
            || entry.above().any(is_unsaid)
            || self.has_more_around(own.file, entry)?;
        let mut inner = entry.parent();
        let mut keys = vec![(Same::of(Handle::new(own.file, entry)), true)];
        // `{ ...{ total: 1 }, ...cart }`: the property can come from somewhere else.
        let (mut has_spread, mut is_entry) = (spreads(inner) > 0, true);
        // The values on the way, each with what has a type that is made from it, and perhaps from others.
        let mut values = Vec::new();
        let mut found = Vec::new();
        loop {
            let mut outer = inner.parent();
            let template = outer.parent().parent();
            match outer.kind() {
                // `<List by={show}>{{ total: 1 }}</List>`: the tag gets what stands in it.
                Kind::JSX_ELEMENT => outer = outer.child(Part::OpeningElement),
                // css`${{ total: 1 }}`: and the function in front of a template gets what stands in that.
                Kind::TEMPLATE_SPAN if template.kind() == Kind::TAGGED_TEMPLATE_EXPRESSION => {
                    outer = template;
                }
                _ => {}
            }
            let mut whole = outer;
            // Does the compiler say what it expects here, and not to the value inside?
            let mut is_asked = false;
            match outer.kind() {
                Kind::SPREAD_ELEMENT => is_asked = true,
                kind if THROUGH.contains(&kind) => {}
                Kind::AS_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION
                    if is_const(outer.child(Part::Type)) => {}
                // It gives back the object with its own type, whatever it asks for.
                Kind::SATISFIES_EXPRESSION => {
                    is_expected = true;
                    is_asked = is_unsaid(outer);
                }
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
                    is_asked = is_unsaid(outer);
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
                kind if CALLS.contains(&kind) && !is_expected => {
                    if expected.is_some() {
                        // Nobody knows the function, or it takes everything. But another form of it can be meant.
                        self.called_with(outer, inner, own)?;
                    }
                    break;
                }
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
                if !outer.child(Part::TagName).is_missing() {
                    break;
                }
                found.push(self.wanted(outer, own, &mut keys)?);
            }
            inner = outer;
        }
        for fit in found.iter_mut().flatten().flatten() {
            fit.is_certain &= !has_spread;
        }
        Ok(found)
    }

    /// What a call asks of this value, or a tag of its attributes and of what stands in it. None when it takes everything, and
    /// is the only form of the function.
    fn taken(&self, call: Node, value: Node, own: Own, keys: &mut Keys) -> Reply<Option<Vec<Fit>>> {
        let file = own.file;
        let Some(called) = self.called_with(call, value, own)? else {
            // Nobody knows the function.
            return Ok(Some(Vec::new()));
        };
        let Called {
            form,
            forms,
            placed,
        } = &called;
        if let Some(declared) = form.declaration.as_ref()
            && forms.len() == 1
            && !placed.is_open
            && placed.parts.is_none()
        {
            let written = self.file_by(declared.file())?;
            if takes_everything(written.node(declared), placed.first) {
                return Ok(None);
            }
        }
        let asks = self.asks_in(file, own.entry, call, form)?;
        let mut found = self.asked(&asks, own, keys, Some(call))?;
        for fit in &mut found {
            // Another form of the function can take the object with every key.
            fit.is_certain &= forms.len() == 1;
        }
        Ok(Some(found))
    }

    /// What a call can get for this value as well, although the compiler leaves it out: of the two functions in
    /// `isFull ? add : pay` it only keeps the one that asks for more.
    fn left_out(&self, file: &File, value: Node) -> Reply<Vec<Type>> {
        let sides = self.sides_at(file, value)?;
        if sides.len() < 2 {
            return Ok(Vec::new());
        }
        let parts = |at: &Node| {
            let of = self.type_at(file, *at)?;
            of.map_or(Ok(Vec::new()), |of| self.something(&of))
        };
        let kept = parts(&value)?;
        let mut found = all(sides.iter().map(parts))?.concat();
        found.retain(|one| !one.is_plain() && !kept.contains(one));
        Ok(found)
    }

    /// The values that can come out of `isFull ? add : pay`, `add || pay` and the like. What comes out in front of an `&&` is
    /// always something false.
    fn sides_at<'n>(&self, file: &File, value: Node<'n>) -> Reply<Vec<Node<'n>>> {
        let operator = value.child(Part::OperatorToken).kind();
        let sides: Vec<_> = match value.kind() {
            Kind::PARENTHESIZED_EXPRESSION => vec![value.child(Part::Expression)],
            // What stands behind the `?` and behind the `:`.
            Kind::CONDITIONAL_EXPRESSION => value.children().skip(2).step_by(2).collect(),
            Kind::BINARY_EXPRESSION if CHOOSING.contains(&operator) => {
                let [front, behind] = [Part::Left, Part::Right].map(|side| value.child(side));
                let known = self.type_at(file, front)?;
                let goes_on = known.map_or(Ok(false), |known| self.goes_on(operator, &known))?;
                let has_front = operator != Kind::AMPERSAND_AMPERSAND_TOKEN;
                let sides = [has_front.then_some(front), goes_on.then_some(behind)];
                sides.into_iter().flatten().collect()
            }
            _ => return Ok(vec![value]),
        };
        let sides = sides.into_iter().map(|side| self.sides_at(file, side));
        Ok(all(sides)?.concat())
    }

    /// Where the values of a call go.
    fn placed<'n>(&self, file: &File, call: Node<'n>) -> Reply<Vec<Placed<'n>>> {
        // The texts of a template come first.
        let mut first = usize::from(call.kind() == Kind::TAGGED_TEMPLATE_EXPRESSION);
        let (mut is_open, mut found) = (false, Vec::new());
        for value in given(call).into_iter().map(|one| one.value) {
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
            if all.keys.iter().any(|key| asks.lost.contains(key)) {
                found.extend(self.unseen(own, Unseen::Lost)?);
            }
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
        if asks.is_cut || asks.is_led {
            own.is_led.set(true);
        }
        if asks.is_cut {
            found.extend(self.unseen(own, Unseen::Beyond)?);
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
                };
                if !found.iter().any(is_same) {
                    found.push(fit);
                }
            }
        }
        Ok(known.get_or_init(|| (found, steps.take())))
    }

    /// Nobody can say everything that is asked of the key, and why that is so.
    fn unseen(&self, own: Own, why: Unseen) -> Reply<Option<Fit>> {
        let key = bare_key(own.entry);
        let property = self.symbol_at(own.file, key.end() - 1)?;
        Ok(property.map(|property| Fit {
            property,
            is_certain: false,
            unseen: Some(why),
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
    pub fn something(&self, of: &Type) -> Reply<Vec<Type>> {
        if !of.flags.has(types::UNION) {
            return Ok(vec![of.clone()]);
        }
        let mut parts = self.parts(of)?;
        parts.retain(|part| !part.flags.has(types::UNDEFINED) && !part.flags.has(types::NULL));
        Ok(parts)
    }

    /// What has to fit `A & B` has to fit each of them.
    pub fn each_of(&self, of: &Type) -> Reply<Vec<Type>> {
        match of.flags.has(types::INTERSECTION) {
            true => self.parts(of),
            false => Ok(vec![of.clone()]),
        }
    }

    /// All forms that `(() => Cart) & (() => Order)` has. As long as both types are alike, the compiler only keeps the first one.
    pub fn all_forms(&self, of: &Type, with_new: bool) -> Reply<Vec<Signature>> {
        let parts = self.each_of(of)?;
        let forms = all(parts.iter().map(|part| self.signatures(part, with_new)))?;
        Ok(forms.concat())
    }

    /// Does what has to fit one of the others fit this type anyway, whatever a member is called? A cart fits `Cart | Order`,
    /// and a `Set<Cart>` fits `Set<Cart | Order>`. But of `(() => Cart) | (() => Cart)` nobody knows which one takes a function, so
    /// one with more parts says less. Of two that say the same the first one stays.
    pub fn is_fit_by(&self, of: &Type, others: &[Type]) -> Reply<bool> {
        let parts = |of: &Type| {
            let parts = self.something(of)?;
            Ok(parts.iter().filter(|part| !part.is_plain()).count())
        };
        let own = others.iter().position(|one| one == of);
        for (place, one) in others.iter().enumerate() {
            if own == Some(place) || parts(one)? > parts(of)? || !self.is_wider(of, one)? {
                continue;
            }
            let is_before = own.is_none_or(|own| place < own);
            if is_before || parts(one)? < parts(of)? || !self.is_wider(one, of)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Does all that fits the second type fit the first one anyway? `undefined`, texts and numbers do not count.
    pub fn is_wider(&self, of: &Type, one: &Type) -> Reply<bool> {
        let mut parts = self.something(one)?;
        parts.retain(|part| !part.is_plain());
        parts.iter().try_fold(!parts.is_empty(), |fits, part| {
            Ok(fits && self.always_fits([part, of], MOST_NESTED, false)?)
        })
    }

    /// Is it certain that the first one fits the second one, and that a value that fits the first one fits the second one, too?
    /// Inside of what a function takes it `is_turned`: the first one fits the second one, and that has to fit the value. Next to
    /// the value `any` says nothing, because a cart fits it, and it fits every order. `most` types can stand in each other.
    fn always_fits(&self, [one, of]: [&Type; 2], most: usize, is_turned: bool) -> Reply<bool> {
        let far = if is_turned { one } else { of };
        let is_any = far.flags.has(types::ANY) && !is_missing(far);
        if one == of || is_any || of.flags.has(types::UNKNOWN) {
            return Ok(true);
        }
        if one.flags.has(types::UNION) {
            let mut parts = self.parts(one)?.into_iter();
            return parts.try_fold(true, |fits, part| {
                Ok(fits && self.always_fits([&part, of], most, is_turned)?)
            });
        }
        if of.flags.has(types::UNION) {
            let parts = self.parts(of)?;
            // Of a function that takes `Cart | Order` nobody knows which one it gets, so it says less than one for a cart.
            if is_turned && parts.iter().filter(|part| has_parts(part)).count() > 1 {
                return Ok(false);
            }
            let is_one = parts.contains(one);
            return parts.iter().try_fold(is_one, |fits, part| {
                Ok(fits || self.always_fits([one, part], most, is_turned)?)
            });
        }
        let [mine, theirs] = [self.each_of(one)?, self.each_of(of)?];
        if mine.len() + theirs.len() > 2 {
            // What fits `Cart & { tax?: number }` fits both. But alone the second one takes no object that has nothing of it.
            let is_needed = |property: &Symbol| !property.flags.has(symbols::OPTIONAL);
            let is_weak = theirs.len() == 1
                && !self.has_signatures(of)?
                && !self.properties(of)?.iter().any(is_needed);
            return theirs.iter().try_fold(!is_weak, |fits, of| {
                let mut mine = mine.iter();
                let is_in = |is_in, one| Ok(is_in || self.always_fits([one, of], most, is_turned)?);
                Ok(fits && mine.try_fold(false, is_in)?)
            });
        }
        if most == 0 || one.is_plain() || of.is_plain() {
            return Ok(false);
        }
        if let (Some(mine), Some(theirs)) = (self.only_form(one)?, self.only_form(of)?) {
            return self.always_does([&mine, &theirs], most - 1, is_turned);
        }
        // For a type of one's own only its members say which side has to fit the other one.
        if !one.shares_origin(of) || !self.is_built_in_type(of)? {
            return Ok(false);
        }
        let [mine, theirs] = [self.arguments(one)?, self.arguments(of)?];
        let both = mine.iter().zip(&theirs);
        let fits = all(both.map(|(one, of)| self.always_fits([one, of], most - 1, is_turned)))?;
        Ok(mine.len() == theirs.len() && !fits.is_empty() && !fits.contains(&false))
    }

    /// `() => Cart` can always stand for a `(name: string) => Cart | Order`.
    fn always_does(&self, [one, of]: [&Signature; 2], most: usize, is_turned: bool) -> Reply<bool> {
        let places = self.places([None, Some(one), Some(of)], 2, true, Ok)?;
        let fits = |place: &Place| match &place.sides {
            [_, Some(taken), Some(given)] => self.always_fits([given, taken], most, !is_turned),
            sides => Ok(sides[1..] == [None, None]),
        };
        let takes = all(places.iter().map(fits))?;
        let gives = match (self.result(one)?, self.result(of)?) {
            // What may give back nothing, may give back everything, but not for `() => void | Cart`.
            (Some(mine), Some(theirs))
                if mine != theirs && mine.is_plain() && theirs.flags.has(types::UNION) =>
            {
                false
            }
            (Some(mine), Some(theirs)) => self.always_fits([&mine, &theirs], most, is_turned)?,
            _ => false,
        };
        Ok(gives && !takes.contains(&false))
    }

    /// Is there something in this type that has no name, as in `() => Cart` and `{ [name: string]: Cart }`?
    pub fn has_signatures(&self, of: &Type) -> Reply<bool> {
        Ok(!self.signatures(of, false)?.is_empty()
            || !self.signatures(of, true)?.is_empty()
            || !self.indexes(of)?.is_empty())
    }

    /// The form of a type that is nothing but a function with one form, and nothing depends on who calls it.
    fn only_form(&self, of: &Type) -> Reply<Option<Signature>> {
        let forms = self.signatures(of, false)?;
        let [form] = &forms[..] else {
            return Ok(None);
        };
        let is_more = self.has_properties(of)?
            || !self.indexes(of)?.is_empty()
            || !self.signatures(of, true)?.is_empty()
            || !self.type_parameters(form).is_empty()
            || self.this(form)?.is_some()
            || self.predicate(form)?.is_some();
        Ok((!is_more).then(|| form.clone()))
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
        };
        Ok((fit, others))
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
pub fn all<T>(replies: impl IntoIterator<Item = Reply<T>>) -> Reply<Vec<T>> {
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
pub fn is_open(of: &Type) -> bool {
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
    if !objects.contains(&entry.parent().kind()) || !objects.contains(&key.parent().kind()) {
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
