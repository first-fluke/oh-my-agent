//! What the values of a call ask of each other.
//!
//! In `run(show, { total: 1 })` the compiler can make `A` from the object for `run<A>(by: (cart: A) => void, cart: A)`, and
//! then `show` has to take it. So each parameter, as this call has it, stands beside what is given for it, and both are gone
//! through side by side. What comes out holds for every object in the call, and there can be very many. So it is found once,
//! for the keys of all of them.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::iter::successors;
use std::rc::Rc;
use std::slice::from_ref;

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::places::{List, Place, fitting, only};
use super::{CALLS, MOST_NESTED, Placed, Same, all, has_parts, is_beside, is_open, name_of};
use crate::doubt::{is_element, is_function, is_missing};
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Mapped, Reply, Signature, Symbol, Type};
use crate::tree::Node;
use crate::walk::{Step, called as function, given};

/// So many pairs of types are looked at for one call, or as many as it has nodes. A form of react-hook-form has 1,113 of them.
const MOST_PAIRS: usize = 5000;
/// So many types are looked at to find an object in them.
const MOST_TYPES: usize = 1000;
/// A key like `Exclude<keyof T, "id">` is taken apart in so many steps. A condition can lead to itself without an end.
const MOST_KEYS: usize = 100;

/// So many pairs of types are compared to see whether a form only fits as long as a member has its name.
const MOST_INNER: usize = 100;

/// The type of one of these is made from several values.
const MIXED: [Kind; 4] = [
    Kind::ARRAY_LITERAL_EXPRESSION,
    Kind::BINARY_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::OBJECT_LITERAL_EXPRESSION,
];

/// What stands beside each other.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum About {
    /// The values of a call, and what the call makes of its parameters.
    Call,
    /// A value, and what is expected of it.
    Value,
    /// A value, and what the compiler makes of it in the type of what is around it.
    Part,
}

/// A type that the compiler has made from an object, and another one beside it, each with the property that is asked for.
pub struct Ask {
    pub made: (Type, Symbol),
    pub given: (Type, Symbol),
    /// Does the compiler go by nothing else there?
    pub is_certain: bool,
    /// Has the object to fit the other type, and not only the other way around?
    pub is_fitting: bool,
}

/// Everything that is asked of one property of the objects in a call.
#[derive(Default)]
pub struct Asks {
    all: Vec<Ask>,
    /// The places in `all` of those that ask something of this key.
    keys: HashMap<Handle, Vec<usize>>,
    /// Of `gather({ total: 1 }, { total: 2 })` one object has to fit the other one. So the keys get another name together,
    /// whichever of them somebody asks for.
    pub same: HashMap<Handle, Rc<Same>>,
    /// The keys in what goes into something that nobody finds, as in `run({ total: 1 }, take)` with a `take` from a package that
    /// is not installed.
    pub lost: HashSet<Handle>,
    /// Nobody can say everything.
    pub is_cut: bool,
    /// Only the compiler can say everything: see [`Checker::is_led`].
    pub is_led: bool,
    /// Where the types come from that stood side by side. As long as a file with a part of them is not loaded, nothing says what
    /// is asked there.
    pub steps: HashSet<Step>,
}

/// A type as a function was written with it, as a call has it, and what is given for it. Where the first two are the same
/// nothing of the call stands in them. None where nobody knows.
type Sides<T = Type> = [Option<T>; 3];

/// What stands side by side, and what else is known about it.
struct Facing {
    sides: Sides,
    /// Does the compiler go by nothing else? What is given can have more than one form.
    is_certain: bool,
    /// The second type is a bound, as somebody has written it: `(one: A) => void`. Only what stands for the `A` is made for
    /// this call.
    is_bound: bool,
    /// Has what is given to fit the type of the call, like a value the parameter that takes it? For the result of a call it
    /// is the other way around, and for what a function takes, too.
    is_taken: bool,
    /// Can it be the other way around as well? For what a method takes one of both is enough, and for `Show<Cart>` only the
    /// members say it.
    is_loose: bool,
    /// Does the compiler only come here when it looks for the types? See [`Self::unsure`].
    is_unsure: bool,
}

/// Two types that stand side by side, and what is around them.
#[derive(Clone, Copy)]
struct Pair<'p> {
    one: &'p Type,
    other: &'p Type,
    /// See [`Facing::is_taken`].
    is_taken: bool,
    around: Option<&'p Pair<'p>>,
}

/// Two forms of a function that stand side by side.
struct Form {
    sides: Sides<Signature>,
    /// What both take, which is turned around, and what they give back.
    all: Vec<(Place, bool)>,
    /// Can the form that is there stand for the one that is asked for?
    is_fitting: bool,
    /// Does the compiler put them side by side when it makes its types?
    is_paired: bool,
}

struct Search<'s> {
    checker: Checker<'s>,
    file: &'s File,
    /// The entry of one of the objects. What is beside it is beside all the others, too.
    entry: Node<'s>,
    name: String,
    /// The type parameters of the function that is called, each with what this call puts in its place.
    filled: Vec<(Type, Type)>,
    /// Does what is given hold the object, as the compiler has kept it? See [`Checker::kept`].
    is_kept: bool,
    /// See [`Self::inner`].
    is_inner: bool,
    /// Remaining budget for inner searches in this call.
    inner_left: usize,
    most: usize,
    asks: Asks,
    /// See [`Asks::same`].
    links: Vec<[Handle; 2]>,
    /// Two types that were compared, with [`Facing::is_taken`] and [`Facing::is_loose`]. Was it [certain](Facing::is_certain)?
    pairs: HashMap<([Type; 2], [bool; 2]), bool>,
    /// Can one of the objects stand in this type? And does one do so for certain?
    holding: [HashMap<Type, bool>; 2],
    /// The types in which the keys for [`Asks::lost`] were looked for.
    looked: HashSet<Type>,
    /// What the call has put into this part of a bound.
    put: RefCell<HashMap<Type, Vec<Type>>>,
    /// The type parameters of a function, like the `K` of `<K extends keyof T>(key: K) => T[K]`.
    own: HashMap<Type, Vec<Type>>,
    /// Only what is asked of these counts: see [`Self::beside_kept`].
    only: Option<HashSet<Type>>,
}

impl Asks {
    pub fn of(&self, key: &Handle) -> impl Iterator<Item = &Ask> {
        let places = self.keys.get(key).into_iter().flatten();
        places.map(|place| &self.all[*place])
    }
}

impl Facing {
    fn new(sides: Sides) -> Self {
        Self {
            sides,
            is_certain: true,
            is_bound: false,
            is_taken: true,
            is_loose: false,
            is_unsure: false,
        }
    }

    /// Two other types at the same place, of which nobody knows if the compiler goes by them.
    fn unsure(&self, made: &Type, given: &Type) -> Self {
        Self {
            sides: [None, Some(made.clone()), Some(given.clone())],
            is_certain: false,
            is_unsure: true,
            ..*self
        }
    }

    /// The side that says what has to fit: the type of the call, or what is given for it.
    fn taker(&self) -> usize {
        if self.is_taken { 1 } else { 2 }
    }
}

impl Form {
    /// Do these two types stand side by side here, too, and that for certain? It is the same whichever of them has to fit the
    /// other one.
    fn has(&self, (place, _): &(Place, bool)) -> bool {
        let mut all = self.all.iter();
        all.any(|(one, _)| one.is_certain && one.sides[1..] == place.sides[1..])
    }
}

impl<'p> Pair<'p> {
    /// These two, and all that are around them.
    fn above(one: Option<&'p Self>) -> impl Iterator<Item = &'p Self> + Clone {
        successors(one, |pair| pair.around)
    }
}

/// The same question about each of them.
fn each<T, U>(sides: &Sides<T>, ask: impl Fn(&T) -> Reply<Option<U>>) -> Reply<Sides<U>> {
    let found = sides.each_ref();
    let [written, made, given] = found.map(|one| one.as_ref().map_or(Ok(None), &ask));
    Ok([written?, made?, given?])
}

impl Checker<'_> {
    /// What the values of a call ask of the objects in it. `entry` belongs to one of them.
    pub(super) fn asks_in(
        &self,
        file: &File,
        entry: Node,
        call: Node,
        called: &Signature,
    ) -> Reply<Rc<Asks>> {
        self.asks_at((file, call), About::Call, &name_of(entry), || {
            Search::new(*self, file, entry, call, self.put_by(called)?).in_call(call, called)
        })
    }

    /// The type parameters of a function that is called, each with what this call puts in its place.
    fn put_by(&self, called: &Signature) -> Reply<Vec<(Type, Type)>> {
        let [parameters, given] = self.filled_in(called)?;
        Ok(parameters.into_iter().zip(given).collect())
    }

    /// What is asked of the objects in a value, by what is expected of it.
    pub(super) fn asks_of(&self, file: &File, entry: Node, value: Node) -> Reply<Rc<Asks>> {
        self.asks_at((file, value), About::Value, &name_of(entry), || {
            let expected = match self.has_everything() {
                true => self.each_expected_at(file, value)?,
                false => Vec::from_iter(self.expected_at(file, value)?),
            };
            let is_lost = self.is_lost_around(file, value)?;
            self.fitting(file, entry, value, expected, [false, is_lost])
        })
    }

    /// The same by the type of what is around the value. Of `[{ total: 1 }, { total: 2 }]` the compiler keeps only the type of
    /// the first object, because the second one fits it.
    pub(super) fn asks_within(
        &self,
        file: &File,
        entry: Node,
        value: Node,
        whole: Node,
    ) -> Reply<Rc<Asks>> {
        self.asks_at((file, value), About::Part, &name_of(entry), || {
            let kept = self.kept(file, value, whole)?;
            self.fitting(file, entry, value, kept, [true, false])
        })
    }

    /// What each of these types asks of the objects in a value that has to fit it. `is_lost`: does nobody find what else it has to
    /// fit?
    fn fitting(
        &self,
        file: &File,
        entry: Node,
        value: Node,
        each: Vec<Type>,
        [is_kept, is_lost]: [bool; 2],
    ) -> Reply<Asks> {
        let made = self.type_at(file, value)?;
        let called = match CALLS.contains(&value.kind()) {
            true => self.called_at(file, value)?,
            false => None,
        };
        let filled = called.map_or(Ok(Vec::new()), |called| self.put_by(&called))?;
        let result = |other| Facing {
            is_taken: false,
            ..Facing::new([None, made.clone(), Some(other)])
        };
        let found: Vec<_> = each.into_iter().map(result).collect();
        let mut search = Search::new(*self, file, entry, value, filled);
        search.is_kept = is_kept;
        if is_lost {
            search.lose(made.as_slice())?;
        }
        search.all(&found, &[])
    }

    /// What stands for this value in the type of what is around it. Where that is made of nothing else, there is nothing to say.
    fn kept(&self, file: &File, value: Node, whole: Node) -> Reply<Vec<Type>> {
        let of = match MIXED.contains(&whole.kind()) || is_function(whole) {
            true => self.type_at(file, whole)?,
            false => None,
        };
        let Some(of) = of else {
            return Ok(Vec::new());
        };
        Ok(match whole.kind() {
            Kind::BINARY_EXPRESSION | Kind::CONDITIONAL_EXPRESSION | Kind::GET_ACCESSOR => vec![of],
            Kind::ARRAY_LITERAL_EXPRESSION => {
                Vec::from_iter(self.in_list(&of, file, whole, value)?)
            }
            // `{ [name]: { total: 1 }, [more]: { total: 2 } }`
            Kind::OBJECT_LITERAL_EXPRESSION => {
                let indexes = self.indexes(&of)?.into_iter();
                indexes.map(|index| index.value_type).collect()
            }
            _ => {
                let Some(result) = self.given_back(&of)? else {
                    return Ok(Vec::new());
                };
                let inside = self.arguments(&result)?;
                let has_star = |node: Node| !node.child(Part::AsteriskToken).is_missing();
                let by = value.parent();
                match by.kind() {
                    // `Generator<Cart, Order>` has the cart for `yield` and the order for `return`.
                    Kind::YIELD_EXPRESSION if !has_star(by) => {
                        Vec::from_iter(inside.first().cloned())
                    }
                    Kind::RETURN_STATEMENT if has_star(whole) => {
                        Vec::from_iter(inside.get(1).cloned())
                    }
                    // Also the cart in `Promise<Cart>`.
                    _ => [vec![result], inside].concat(),
                }
            }
        })
    }

    /// The properties of a type, and the other types that stand in it. Of a class or an interface only what stands in its
    /// brackets: nobody puts anything else into it.
    fn inside(&self, of: &Type) -> Reply<(Vec<Symbol>, Vec<Type>)> {
        if of.flags.has(types::UNION) || of.flags.has(types::INTERSECTION) {
            return Ok((Vec::new(), self.parts(of)?));
        }
        if of.is_named() {
            return Ok((Vec::new(), self.arguments(of)?));
        }
        let mut found = Vec::new();
        for with_new in [false, true] {
            for form in self.signatures(of, with_new)? {
                found.extend(self.this(&form)?);
                found.extend(self.said(&form)?);
                let taken = self.parameters(&form)?;
                let taken = all(taken.iter().map(|one| self.type_of(one)))?;
                found.extend(taken.into_iter().flatten());
            }
        }
        let indexes = self.indexes(of)?.into_iter();
        found.extend(indexes.map(|index| index.value_type));
        Ok((self.properties(of)?, found))
    }

    /// What a function gives back, or the cart that it knows: `(one: unknown) => one is Cart`.
    fn said(&self, function: &Signature) -> Reply<Option<Type>> {
        match self.predicate(function)? {
            None => self.result(function),
            known => Ok(known),
        }
    }

    /// The type of what stands behind this name, also in `{ [name: string]: Cart }`.
    fn type_in(&self, of: &Type, name: &str) -> Reply<Option<Type>> {
        match self.property(of, name)? {
            Some(property) => self.type_of(&property),
            None => self.in_object(of, name),
        }
    }

    /// What a type has for a name that nobody has written: the cart in `{ [name: string]: Cart }` and `{ [N in K]: Cart }`.
    fn for_any_name(&self, of: &Type) -> Reply<Vec<Type>> {
        if let Some(mapped) = self.mapped(of)? {
            return Ok(vec![mapped.each]);
        }
        let indexes = self.indexes(of)?.into_iter();
        Ok(indexes.map(|index| index.value_type).collect())
    }

    /// The `T` in `T[K]`, and in `NonNullable<T[K]>` and `T[K] | T[L]`.
    fn whose_keys(&self, of: &Type) -> Reply<Vec<Type>> {
        if of.flags.has(types::UNION) || of.flags.has(types::INTERSECTION) {
            let parts = self.parts(of)?;
            return Ok(all(parts.iter().map(|part| self.whose_keys(part)))?.concat());
        }
        Ok(Vec::from_iter(self.indexed(of).map(|[owner, _]| owner)))
    }

    /// The places of those forms that can stand for one like that. When none can, somebody is still writing there, and those
    /// count that come nearest.
    fn standing_for(
        &self,
        like: &Signature,
        forms: &[Signature],
        known: &impl Fn(&Type) -> Reply<Option<Type>>,
    ) -> Reply<Vec<usize>> {
        if forms.len() == 1 {
            return Ok(vec![0]);
        }
        let fits = |one| self.can_stand_for(one, like, known);
        let fits = all(forms.iter().map(fits))?;
        let best = fits.iter().max();
        let places = 0..forms.len();
        Ok(places.filter(|place| fits.get(*place) == best).collect())
    }

    /// Can the form be called like that, and does it give back what is asked for? One that needs two values cannot stand where
    /// only one is passed, nor one that takes a number where a cart is. `known`: what a type is in this call. When nobody can say
    /// it, everything can stand there.
    fn can_stand_for(
        &self,
        one: &Signature,
        like: &Signature,
        known: &impl Fn(&Type) -> Reply<Option<Type>>,
    ) -> Reply<[bool; 2]> {
        let put = |of: Type| Ok(known(&of)?.unwrap_or(of));
        if !self.takes_as_many(one, like, &put)? {
            return Ok([false; 2]);
        }
        // For the compiler each type parameter of their own is `any`.
        if !self.type_parameters(one).is_empty() || !self.type_parameters(like).is_empty() {
            return Ok([true; 2]);
        }
        let known_both = |[mine, theirs]: [&Option<Type>; 2]| {
            let known = |one: &Option<Type>| one.as_ref().map_or(Ok(None), known);
            Ok(known(mine)?.zip(known(theirs)?))
        };
        for place in self.places([None, Some(one), Some(like)], 2, true, put)? {
            let [_, mine, theirs] = &place.sides;
            if let Some((mine, theirs)) = known_both([mine, theirs])?
                && !place.is_hidden
                && !self.is_assignable(&theirs, &mine)?
                && !self.is_assignable(&mine, &theirs)?
            {
                return Ok([false; 2]);
            }
        }
        let results = known_both([&self.result(one)?, &self.result(like)?])?;
        let fits = results.map_or(Ok(true), |(mine, theirs)| {
            Ok(theirs.is_void() || self.is_assignable(&mine, &theirs)?)
        });
        Ok([true, fits?])
    }

    /// Does it stand in itself again and again, each time as a newer one, like `interface Row<T> { of: T; next: Row<T[]> }`? For
    /// the compiler three times are enough, and of `A & B` one of the parts.
    fn leads_to_itself<'t>(
        &self,
        of: &'t Type,
        above: impl Iterator<Item = &'t Type> + Clone,
    ) -> Reply<bool> {
        for part in self.each_of(of)? {
            let (mut last, mut times) = (of, 1);
            for one in above.clone() {
                if self.each_of(one)?.iter().any(|one| one.repeats(&part)) {
                    times += usize::from(!last.is_older_than(one));
                    last = one;
                }
            }
            if times > 2 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Does a function take the same from this place on, as with `...all: T[]`? A tuple can have something else at each.
    fn takes_a_list(&self, function: &Signature, place: usize) -> Reply<bool> {
        let parameters = self.parameters(function)?;
        let last = parameters.last();
        let last = last.filter(|_| function.has_rest() && place + 1 >= parameters.len());
        let all = last.map_or(Ok(None), |last| self.type_of(last))?;
        all.map_or(Ok(false), |all| self.is_list(&all))
    }
}

impl<'s> Search<'s> {
    fn new(
        checker: Checker<'s>,
        file: &'s File,
        entry: Node<'s>,
        call: Node,
        filled: Vec<(Type, Type)>,
    ) -> Self {
        Self {
            checker,
            file,
            entry,
            name: name_of(entry).into_owned(),
            filled,
            is_kept: false,
            is_inner: false,
            inner_left: MOST_INNER,
            most: MOST_PAIRS.max(call.below().count()),
            asks: Asks::default(),
            links: Vec::new(),
            pairs: HashMap::default(),
            holding: Default::default(),
            looked: HashSet::default(),
            put: RefCell::default(),
            own: HashMap::default(),
            only: None,
        }
    }

    fn in_call(mut self, call: Node, called: &Signature) -> Reply<Asks> {
        let checker = self.checker;
        let (mut found, mut others) = (self.bounds()?, Vec::new());
        let written = called.written();
        let this = function(call).child(Part::Expression);
        if !this.is_missing() {
            let given = checker.type_at(self.file, this)?;
            let sides = [checker.this(&written)?, checker.this(called)?, given];
            let left_out = checker.left_out(self.file, this)?;
            others.push((Facing::new(sides.clone()), left_out));
            found.push(Facing::new(sides));
        }
        let given = given(call);
        let is_tag = !call.child(Part::TagName).is_missing();
        let called_type = checker.type_of_value(self.file, function(call))?;
        if called_type.is_some_and(|of| is_missing(&of)) && !is_element(function(call)) {
            // `take(same({ total: 1 }))`: nobody finds the function that gets it.
            let values = given
                .iter()
                .map(|one| checker.type_at(self.file, one.value));
            self.lose(&Vec::from_iter(all(values)?.into_iter().flatten()))?;
        }
        let placed = checker.placed(self.file, call)?;
        let count = placed.last().map(Placed::next);
        let mut values = Vec::new();
        for (one, placed) in given.iter().zip(placed) {
            let place = if is_tag { 0 } else { placed.first };
            if placed.is_open && !checker.takes_a_list(called, place)? {
                // Nobody knows which parameter gets this, and what stands behind it.
                self.asks.is_cut = checker.takes_at(called, place)?;
                break;
            }
            let (parts, left_out) = match placed.parts.filter(|_| !placed.is_open) {
                Some(parts) => (Vec::from_iter(parts.into_iter().map(Some)), Vec::new()),
                None => (
                    vec![checker.type_of_value(self.file, one.value)?],
                    checker.left_out(self.file, one.value)?,
                ),
            };
            let new = |(place, part)| (place, &one.path[..], part, left_out.clone());
            values.extend((place..).zip(parts).map(new));
        }
        let taken = |list: &List, place: usize, path: &[String]| {
            let mut taken = checker.taken_in(list, place, count)?;
            for name in path {
                taken = taken.map_or(Ok(None), |taken| checker.type_in(&taken, name))?;
            }
            Ok(taken)
        };
        let takes = |list: &List| {
            let fits = |(place, path, part, _): &(_, &[_], Option<_>, _)| {
                let Some(taken) = taken(list, *place, path)? else {
                    return Ok(false);
                };
                // The compiler has no type for the text in `<Rows by="total" />`.
                let part = part.as_ref();
                part.map_or(Ok(true), |part| checker.is_assignable(part, &taken))
            };
            Ok(!all(values.iter().map(fits))?.contains(&false))
        };
        let [own, lists] = [&written, called].map(|form| checker.lists(form, &Ok));
        let (own, lists) = (own?, lists?);
        let taking = fitting(&lists, count, takes)?;
        for (place, path, part, left_out) in &values {
            for list in &taking {
                let written = only(&own).map_or(Ok(None), |own| taken(own, *place, path))?;
                let made = taken(list, *place, path)?;
                let new = |sides, is_taken| Facing {
                    is_certain: taking.len() == 1 || list.is_before(*place),
                    is_taken,
                    ..Facing::new(sides)
                };
                let given = [written, made.clone(), part.clone()];
                others.push((new(given.clone(), true), left_out.clone()));
                // An object can stand in what the call has made, and in the value itself.
                found.extend([new([None, part.clone(), made], false), new(given, true)]);
            }
        }
        self.all(&found, &others)
    }

    /// Everything that is asked where any of these types stand side by side. `others`: see [`Self::beside_kept`].
    fn all(mut self, found: &[Facing], others: &[(Facing, Vec<Type>)]) -> Reply<Asks> {
        for one in found {
            self.facing(one, None)?;
        }
        for (kept, others) in others {
            self.beside_kept(kept, others)?;
        }
        self.asks.is_cut |= self.pairs.len() > self.most;
        self.asks.same = joined(self.links);
        Ok(self.asks)
    }

    /// What the compiler leaves out of a value, next to what it keeps of it: see [`Checker::left_out`]. In `isFull ? add : run`
    /// with a `run(...all: any[]): any` it never looks at `add`, whatever a member is called. So this only counts where what it
    /// keeps asks for something, too.
    fn beside_kept(&mut self, at: &Facing, others: &[Type]) -> Reply<()> {
        if others.is_empty() {
            return Ok(());
        }
        let inner = self.inner(self.file, self.entry);
        let mut kept = Search {
            most: self.most,
            ..inner
        };
        kept.facing(at, None)?;
        let asked = kept.asks.all.into_iter().map(|ask| ask.made.0);
        self.only = Some(asked.collect());
        for other in others {
            let [written, made, _] = at.sides.clone();
            let sides = [written, made, Some(other.clone())];
            self.facing(&Facing { sides, ..*at }, None)?;
        }
        self.only = None;
        Ok(())
    }

    /// What stands for a type parameter has to fit its bound: a cart in `<C extends Box<Cart>>`, and in `<A, F extends (one:
    /// A) => void>` what stands for the `A`.
    fn bounds(&self) -> Reply<Vec<Facing>> {
        let bound = |(parameter, given): &(Type, Type)| {
            let bound = self.checker.constraint(parameter)?;
            Ok(Facing {
                is_bound: true,
                ..Facing::new([None, bound, Some(given.clone())])
            })
        };
        all(self.filled.iter().map(bound))
    }

    /// The same for the types of one place.
    fn facing(&mut self, at: &Facing, around: Option<&Pair>) -> Reply<()> {
        let [written, Some(made), Some(given)] = &at.sides else {
            return Ok(());
        };
        let checker = self.checker;
        let bare = |one: &Type| checker.behind_condition(one).map(|[bare, _]| bare);
        if bare(made).or(bare(given)).is_some() {
            // Of the second `T` in `T extends Cart ? T : never` the compiler knows more, but it is the same one.
            let sides = each(&at.sides, |one| Ok(bare(one).or(Some(one.clone()))))?;
            return self.facing(&Facing { sides, ..*at }, around);
        }
        let both = [made, given];
        let can_ask = |one: &&Type| is_missing(one) || !is_nothing(one);
        if made != given && both.iter().any(|one| is_missing(one)) && both.iter().all(can_ask) {
            // `run({ total: 1 }, take)`, and nobody finds the package from which `take` comes.
            self.lose(&both.map(Type::clone))?;
        }
        if is_nothing(given) && !(around.is_some() && checker.is_undecided(made)) {
            // A text has to fit something in `<K extends Extract<keyof T, string>>`, but no object stands in it.
            return Ok(());
        }
        let is_done = match at.is_bound {
            true => self.in_bound(at, [made, given], around)?,
            false => !self.counts(at)?,
        };
        let is_as_written = written.as_ref() == Some(made) && self.put_into(made)?.is_empty();
        if is_done || made.is_plain() || made == given || is_as_written {
            return Ok(());
        }
        if let Some(left) = self.without_own([made, given], around)? {
            let [made, given] = left.map(Some);
            let sides = [None, made, given];
            return self.facing(&Facing { sides, ..*at }, around);
        }
        self.by_owners(at, [made, given], around)?;
        if made.is_left_to_calls() && !has_parts(made) {
            // A function can have type parameters of its own: `<S extends T>(one: S) => void`.
            let least = match at.is_bound {
                true => checker.constraint(made)?,
                false => checker.at_least(made)?,
            };
            let least = least.filter(|least| at.is_bound || !least.is_left_to_calls());
            let sides = [None, least, Some(given.clone())];
            return self.facing(&Facing { sides, ..*at }, around);
        }
        let condition = checker.condition(made)?;
        if !has_parts(made) && condition.is_none() {
            return Ok(());
        }
        if given.is_left_to_calls() && condition.is_none() {
            // A function around the call says what it is at least: `<C extends Cart>(by: (cart: C) => void)`.
            let least = checker.at_least(given)?;
            let least = least.filter(|least| !least.is_left_to_calls());
            let sides = [written.clone(), Some(made.clone()), least];
            return self.facing(&Facing { sides, ..*at }, around);
        }
        // The compiler goes no deeper either when both types lead to themselves again and again. It counts what has to fit
        // and what takes it apart from each other, and for what a function takes both change places. Where it only looks for
        // the types, each part of `this & Named<S>` has an end of its own.
        let above = || Pair::above(around).filter(|pair| pair.is_taken == at.is_taken);
        let is_joined = [made, given]
            .iter()
            .any(|one| one.flags.has(types::INTERSECTION));
        let is_in_parts = at.is_unsure && is_joined && condition.is_none();
        let is_endless = !is_in_parts
            && checker.leads_to_itself(made, above().map(|pair| pair.one))?
            && checker.leads_to_itself(given, above().map(|pair| pair.other))?;
        let both = ([made.clone(), given.clone()], [at.is_taken, at.is_loose]);
        let is_known = |was: &bool| *was || !at.is_certain;
        if is_endless || self.pairs.len() > self.most || self.pairs.get(&both).is_some_and(is_known)
        {
            return Ok(());
        }
        self.pairs.insert(both, at.is_certain);
        let pair = Pair {
            one: made,
            other: given,
            is_taken: at.is_taken,
            around,
        };
        match condition {
            Some(parts) => self.by_condition(at, parts, &pair)?,
            None if is_in_parts => self.crosswise(at, &pair)?,
            None => self.by_members(at, &pair)?,
        }
        if made.shares_alias(given) {
            self.in_brackets(at, &pair)?;
        }
        Ok(())
    }

    /// What is left of these two when a function around them says what the `K` is in `K`, `T | K` and `T[K]`? For the compiler it is
    /// `any` where both sides have the same function, and where one of them has several forms. `T | any` is `any`, too, but
    /// `{ [name: string]: Cart }[any]` is a cart.
    fn without_own(&mut self, both: [&Type; 2], around: Option<&Pair>) -> Reply<Option<[Type; 2]>> {
        let checker = self.checker;
        let keys = |of: &Type| {
            let keys = match checker.indexed(of) {
                Some([_, key]) => vec![key],
                None if of.flags.has(types::UNION) => checker.parts(of)?,
                None => checker.each_of(of)?,
            };
            let bare = |one: Type| checker.behind_condition(&one).map_or(one, |[bare, _]| bare);
            Ok(Vec::from_iter(keys.into_iter().map(bare)))
        };
        let keys = [keys(both[0])?, keys(both[1])?];
        let is_parameter = |key: &Type| key.flags.has(types::TYPE_PARAMETER);
        if !keys.iter().flatten().any(is_parameter) {
            return Ok(None);
        }
        for pair in Pair::above(around) {
            let is_own = [
                self.has_own(pair.one, &keys[0])?,
                self.has_own(pair.other, &keys[1])?,
            ];
            if !is_own.contains(&true) {
                continue;
            }
            let has_more = |of: &Type| Ok(checker.signatures(of, false)?.len() > 1);
            let is_same = pair.one.shares_origin(pair.other);
            if !is_same && !has_more(pair.one)? && !has_more(pair.other)? {
                return Ok(None);
            }
            let any = checker.any(pair.one)?;
            let left = |side: usize| match checker.indexed(both[side]).filter(|_| is_own[side]) {
                Some([owner, _]) => Ok(checker.access(&owner, &any)?.unwrap_or(any.clone())),
                None if is_own[side] => Ok(any.clone()),
                None => Ok(both[side].clone()),
            };
            return Ok(Some([left(0)?, left(1)?]));
        }
        Ok(None)
    }

    /// Is one of these a type parameter of this very function?
    fn has_own(&mut self, function: &Type, keys: &[Type]) -> Reply<bool> {
        let own = match self.own.get(function) {
            Some(own) => own,
            None => {
                let forms = |with_new| self.checker.all_forms(function, with_new);
                let forms = [forms(false)?, forms(true)?].concat();
                let own = forms.iter().map(|form| self.checker.own_parameters(form));
                let own = own.collect::<Vec<_>>().concat();
                self.own.entry(function.clone()).or_insert(own)
            }
        };
        Ok(keys.iter().any(|key| own.contains(key)))
    }

    /// What the parts and the members of two types ask of each other.
    fn by_members(&mut self, at: &Facing, pair: &Pair) -> Reply<()> {
        let (made, given) = (pair.one, pair.other);
        match at.is_bound {
            // A bound like `Box<T>` has members of its own, and what is given has to have them.
            true => self.ask(given, made, at)?,
            false => self.ask(made, given, at)?,
        }
        // The parts of a union stand at the same place as the union itself.
        let is_union = [made, given].iter().any(|one| one.flags.has(types::UNION));
        for one in self.parted(at, pair)? {
            self.facing(&one, if is_union { pair.around } else { Some(pair) })?;
        }
        self.by_waiting(at, pair)?;
        self.by_any_name(at, pair)?;
        if at.is_bound {
            self.by_names(at, pair)?;
        }
        Ok(())
    }

    /// The same for a bound: what stands for a type parameter there, and what this call has put in its place. Is that all?
    fn in_bound(
        &mut self,
        at: &Facing,
        [made, given]: [&Type; 2],
        around: Option<&Pair>,
    ) -> Reply<bool> {
        if let Some((filled, is_all)) = self.put_in(made)? {
            // One of them has to fit the other one, and the object can stand in either.
            let new = |one: &Type, other: &Type, is_taken| Facing {
                sides: [Some(made.clone()), Some(one.clone()), Some(other.clone())],
                is_certain: at.is_certain && (at.is_taken || is_all),
                is_bound: false,
                is_taken,
                ..*at
            };
            if !is_all {
                self.by_owners(at, [made, given], around)?;
            }
            self.facing(&new(&filled, given, at.is_taken), around)?;
            self.facing(&new(given, &filled, !at.is_taken), around)?;
            return Ok(true);
        }
        if let Some(bounds) = self.opened(made)? {
            let is_only = bounds.len() == 1;
            for (bound, is_all) in bounds {
                let bound = Facing {
                    sides: [None, Some(bound), Some(given.clone())],
                    is_certain: at.is_certain && (at.is_taken || is_only && is_all),
                    ..*at
                };
                self.facing(&bound, around)?;
            }
            return Ok(true);
        }
        if made.flags.has(types::INTERSECTION) {
            // What fits `A & B` fits each of them. For what fits something itself, one of them is enough.
            for part in self.checker.parts(made)? {
                let part = Facing {
                    sides: [None, Some(part), Some(given.clone())],
                    is_certain: at.is_certain && at.is_taken,
                    ..*at
                };
                self.facing(&part, around)?;
            }
            return Ok(true);
        }
        if !self.counts(at)? {
            return Ok(true);
        }
        if let Some([owner, _]) = self.checker.indexed(made) {
            // When the call has said what the `T` in `T[N]` is, it has no such key. For `Parameters<F>[0]` only the compiler
            // can tell what comes out.
            self.asks.is_led |= self.put_in(&owner)?.is_none();
            return Ok(true);
        }
        if self.checker.is_undecided(made) {
            // `T extends string ? Show<T> : never`: nobody but the compiler can tell what this call makes of it.
            self.asks.is_cut = true;
            return Ok(true);
        }
        let is_empty = self.put_into(made)?.is_empty();
        if is_empty {
            // The call has nothing in this part of the bound, so the object can only be on the other side.
            let turned = Facing {
                sides: [None, Some(given.clone()), Some(made.clone())],
                is_bound: false,
                is_taken: !at.is_taken,
                ..*at
            };
            self.facing(&turned, around)?;
        }
        Ok(is_empty)
    }

    /// `<K extends keyof T>(key: K) => T[K]`, given one that reads a cart: only who calls it says the `K`, so the compiler goes by
    /// the `T`.
    fn by_owners(&mut self, at: &Facing, both: [&Type; 2], around: Option<&Pair>) -> Reply<()> {
        for made in self.checker.whose_keys(both[0])? {
            for given in self.checker.whose_keys(both[1])? {
                self.facing(&at.unsure(&made, &given), around)?;
            }
        }
        Ok(())
    }

    /// `<K extends keyof T>(key: K) => T[K] extends string ? never : Show<T[K]>`: only who calls it says which one it is.
    fn by_condition(&mut self, at: &Facing, mine: [Type; 4], pair: &Pair) -> Reply<()> {
        let given = pair.other;
        let both: Vec<_> = match self.checker.condition(given)? {
            Some(theirs) => {
                // Of `any extends T ? A : B` both branches are left, whatever the `T` is.
                let asked = [&mine[0], &theirs[0]];
                let asked = self.without_own(asked, pair.around)?;
                let is_any = asked.is_some_and(|both| both.iter().all(is_nothing));
                let both = mine.into_iter().zip(theirs);
                both.skip(if is_any { 2 } else { 0 }).collect()
            }
            // Whatever comes out has to fit it.
            None => mine[2..]
                .iter()
                .map(|one| (one.clone(), given.clone()))
                .collect(),
        };
        for (made, given) in &both {
            self.facing(&at.unsure(made, given), Some(pair))?;
        }
        Ok(())
    }

    /// `type Keys<T> = (keyof T)[]` says nothing more about the `T`, but the compiler goes by what stands in the brackets.
    fn in_brackets(&mut self, at: &Facing, pair: &Pair) -> Reply<()> {
        let all = each(&at.sides, |one| self.checker.in_brackets(one).map(Some))?;
        for place in 0..all[1].as_ref().map_or(0, Vec::len) {
            let inside = Facing {
                sides: all.each_ref().map(|one| one.as_ref()?.get(place).cloned()),
                is_certain: false,
                is_loose: true,
                ..*at
            };
            self.facing(&inside, Some(pair))?;
        }
        Ok(())
    }

    /// `<S extends object>(more: S) => Omit<T, keyof S> & S`: before somebody says what the `S` is, nobody knows the members of
    /// both together, and each part stands for itself.
    fn by_waiting(&mut self, at: &Facing, pair: &Pair) -> Reply<()> {
        let checker = self.checker;
        let parts = [checker.each_of(pair.one)?, checker.each_of(pair.other)?].concat();
        let is_waiting = |of: &Type| Ok(!checker.waiting(of)?.is_empty());
        if parts.len() > 2 && all(parts.iter().map(is_waiting))?.contains(&true) {
            self.crosswise(at, pair)?;
        }
        Ok(())
    }

    /// Each part of `A & B` for itself. For two of `this & Named<S>` it is known which parts belong together: those that stand
    /// side by side around it already, and those that are written at the same place.
    fn crosswise(&mut self, at: &Facing, pair: &Pair) -> Reply<()> {
        let checker = self.checker;
        let (mine, theirs) = (checker.each_of(pair.one)?, checker.each_of(pair.other)?);
        let is_around = |made: &Type, given: &Type| {
            Pair::above(pair.around).any(|pair| (pair.one, pair.other) == (made, given))
        };
        let is_like =
            |made: &Type, given: &Type| made.shares_origin(given) || is_around(made, given);
        for made in &mine {
            for given in &theirs {
                let is_settled = mine.iter().any(|one| is_like(one, given))
                    && theirs.iter().any(|one| is_like(made, one));
                if is_like(made, given) || !is_settled {
                    self.facing(&at.unsure(made, given), pair.around)?;
                }
            }
        }
        Ok(())
    }

    /// `<K extends keyof T>(...keys: K[]) => Pick<T, K>`: only who calls it says which names there are.
    fn by_any_name(&mut self, at: &Facing, pair: &Pair) -> Reply<()> {
        let (checker, made, given) = (self.checker, pair.one, pair.other);
        let is_mapped = checker.mapped(made)?.is_some();
        let is_like =
            |above: &&Pair| above.one.shares_origin(made) && above.other.shares_origin(given);
        if !is_mapped && checker.mapped(given)?.is_none()
            || Pair::above(pair.around).filter(is_like).count() > 1
        {
            return Ok(());
        }
        for mine in checker.for_any_name(made)? {
            for theirs in checker.for_any_name(given)? {
                self.facing(&at.unsure(&mine, &theirs), Some(pair))?;
            }
        }
        if at.is_bound && is_mapped {
            // The names of `{ [N in keyof T]: Show<T[N]> }` are known.
            return Ok(());
        }
        for one in [checker.properties(made)?, checker.properties(given)?].concat() {
            let named = |of| checker.type_in(of, &one.name);
            if let (Some(mine), Some(theirs)) = (named(made)?, named(given)?) {
                self.facing(&at.unsure(&mine, &theirs), Some(pair))?;
            }
        }
        Ok(())
    }

    /// A bound that has the names of another type, like `{ [N in keyof T]: Show<T[N]> }` and `Pick<T, "total">`.
    fn by_names(&mut self, at: &Facing, pair: &Pair) -> Reply<()> {
        let (checker, given) = (self.checker, pair.other);
        if let Some(owner) = self.picked_from(pair.one)? {
            self.facing(&at.unsure(&owner, given), Some(pair))?;
        }
        let Some(mapped) = checker.mapped(pair.one)? else {
            return Ok(());
        };
        for owner in self.named_like(&mapped)? {
            self.facing(&at.unsure(&owner, given), Some(pair))?;
        }
        let is_kept = match &mapped.renamed {
            Some(renamed) => self.keys_in(renamed)?.iter().all(|one| *one == mapped.own),
            None => true,
        };
        for one in checker.properties(given)? {
            let each = checker.in_object(pair.one, &one.name)?;
            let each = each.or_else(|| (!is_kept).then(|| mapped.each.clone()));
            let sides = [None, each, checker.type_of(&one)?];
            self.facing(&Facing { sides, ..*at }, Some(pair))?;
        }
        Ok(())
    }

    /// The `T` in `Pick<T, "total">` and in `{ [N in "total"]?: T[N] }`: whose `total` is meant there.
    fn picked_from(&self, of: &Type) -> Reply<Option<Type>> {
        let checker = self.checker;
        let Some(property) = checker.property(of, &self.name)? else {
            return Ok(None);
        };
        let each = checker.type_of(&property)?;
        let each = each.map_or(Ok(Vec::new()), |each| checker.something(&each))?;
        let is_meant = |[_, key]: &[Type; 2]| checker.one_name(key).as_ref() == Some(&self.name);
        let mut picked = each.iter().filter_map(|one| checker.indexed(one));
        let Some([owner, _]) = picked.find(is_meant) else {
            return Ok(None);
        };
        // In `{ total: T["total"] }` somebody has declared it anew.
        let theirs = checker.property(&owner, &self.name)?;
        let is_theirs = theirs.is_some_and(|one| one.declarations == property.declarations);
        Ok((is_theirs || property.declarations.is_empty()).then_some(owner))
    }

    /// Keeps the property of both types for the keys that declare it in the first one.
    fn ask(&mut self, made: &Type, given: &Type, at: &Facing) -> Reply<()> {
        if [made, given].iter().any(|one| one.flags.has(types::UNION)) {
            // The parts are asked one by one.
            return Ok(());
        }
        let named = |of: &Type| self.checker.property(of, &self.name);
        let is_own = |key: &Handle| is_beside(self.file, self.entry, key);
        let Some(mine) = named(made)?.filter(|mine| mine.declarations.iter().any(is_own)) else {
            return Ok(());
        };
        let Some(theirs) = named(given)? else {
            return Ok(());
        };
        if self.only.as_ref().is_some_and(|only| !only.contains(made)) {
            return Ok(());
        }
        let is_needed = |of: &Symbol| !of.flags.has(symbols::OPTIONAL);
        if let ([one], [other]) = (&mine.declarations[..], &theirs.declarations[..])
            && at.is_certain
            && is_needed(&mine)
            && is_needed(&theirs)
            && is_own(other)
        {
            self.links.push([one.clone(), other.clone()]);
            return Ok(());
        }
        let is_fitting = !at.is_taken || at.is_loose;
        if !is_fitting && given.is_of_object() && theirs.declarations.iter().all(is_own) {
            // `gather({ total: 1 }, { total: 2 })`: the second object has to fit the first one, and asks nothing of it.
            return Ok(());
        }
        for key in mine.declarations.iter().filter(|key| is_own(key)) {
            let places = self.asks.keys.entry(key.clone()).or_default();
            places.push(self.asks.all.len());
        }
        self.asks.all.push(Ask {
            made: (made.clone(), mine),
            given: (given.clone(), theirs),
            is_certain: at.is_certain,
            is_fitting,
        });
        Ok(())
    }

    /// What stands side by side in these types.
    fn parted(&mut self, at: &Facing, pair: &Pair) -> Reply<Vec<Facing>> {
        let checker = self.checker;
        let is_taken = at.is_taken;
        let new = |sides| Facing { sides, ..*at };
        let sides = &at.sides;
        // `((...all: A) => void) | undefined`
        let is_union = |one: &Type| one.flags.has(types::UNION);
        if sides[1..].iter().flatten().any(is_union) {
            return self.parts(at, pair.around.is_none());
        }
        if let Some(written) = sides[0].as_ref().filter(|one| is_union(one)) {
            // `T & { by?: (one: T) => void }`: only what is written there can be missing.
            let mut parts = checker.something(written)?;
            let only = parts.pop().filter(|_| parts.is_empty());
            return self.parted(&new([only, sides[1].clone(), sides[2].clone()]), pair);
        }
        if let Some(all) = self.each_part(at)? {
            return Ok(all);
        }
        let mut found = self.by_forms(at, pair, false)?;
        found.extend(self.by_forms(at, pair, true)?);
        let [_, Some(made), Some(given)] = sides else {
            return Ok(found);
        };
        let lists = each(sides, |one| {
            let all = checker.arguments(one)?;
            Ok((!all.is_empty()).then(|| (one.clone(), all)))
        })?;
        if checker.are_alike(made, given)?
            && let [_, Some((_, mine)), Some((_, theirs))] = &lists
        {
            let is_loose = at.is_loose || !checker.is_built_in_type(made)?;
            let has_tuple = made.is_tuple() || given.is_tuple();
            let most = if is_taken { theirs } else { mine }.len();
            for place in 0..most {
                // `[string, Cart]` fits `(string | Cart)[]` and `Iterable<string | Cart>`.
                let here = |(of, all): &(Type, Vec<Type>)| {
                    let at = match has_tuple {
                        true => of.place_for(place, most),
                        false => place,
                    };
                    Ok(all.get(at).cloned())
                };
                found.push(Facing {
                    is_loose,
                    ..new(each(&lists, here)?)
                });
            }
            return Ok(found);
        }
        // `{ by: show, all: [{ total: 1 }] }`
        let (value, taker) = match is_taken {
            true => (given, made),
            false => (made, given),
        };
        let (own, asked) = (checker.properties(value)?, checker.properties(taker)?);
        let mut members: Vec<_> = own.iter().map(|one| (one, at.is_certain)).collect();
        if !is_taken && self.is_table(value)? {
            let named: HashSet<_> = own.iter().map(|one| &one.name).collect();
            let others = asked.iter().filter(|one| !named.contains(&one.name));
            members.extend(others.map(|one| (one, false)));
        }
        let taken = asked.iter().map(|one| (&one.name, &one.declarations));
        let taken: HashMap<_, _> = taken.collect();
        let signatures = checker.indexes(taker)?.len();
        // What a class has from its base `Type<T>` always fits a `Type<any>`.
        let [.., filled] = &lists;
        let is_anything = filled
            .as_ref()
            .is_some_and(|(_, all)| all.iter().all(is_open));
        for (one, is_certain) in members {
            let declared = taken.get(&one.name).copied();
            let is_from_base = is_anything && declared == Some(&one.declarations);
            if signatures == 0 && declared.is_none() || is_from_base {
                continue;
            }
            let both = Facing {
                is_certain,
                ..new(each(sides, |of| checker.type_in(of, &one.name))?)
            };
            if self.counts(&both)? {
                let theirs = declared.into_iter().flatten();
                let all = one.declarations.iter().chain(theirs);
                let all = all.filter(|one| !is_beside(self.file, self.entry, one));
                self.asks.steps.extend(all.cloned().map(Step::Declared));
            }
            found.extend(match signatures > usize::from(declared.is_none()) {
                true => self.with_signatures(at, both, &one.name)?,
                false => vec![both],
            });
        }
        let indexes = each(sides, |one| checker.indexes(one).map(Some))?;
        let [written, made, given] = indexes.map(Option::unwrap_or_default);
        let has_to_fit = !is_taken && !at.is_loose;
        for (at, made) in made.iter().enumerate() {
            let met = given.iter().filter(|given| made.meets(given));
            let met: Vec<_> = met.map(|index| index.value_type.clone()).collect();
            for given in &met {
                // For a number `{ [name: string]: Cart | Order; [id: number]: Cart }` asks for nothing but a cart.
                if has_to_fit && checker.is_fit_by(given, &met)? {
                    continue;
                }
                let own = [written.get(at), Some(made)];
                let [written, made] = own.map(|one| one.map(|index| index.value_type.clone()));
                found.push(new([written, made, Some(given.clone())]));
            }
        }
        Ok(found)
    }

    /// Is this a table with any name that a function gives back, like that of `Object.fromEntries`? The compiler does not compare
    /// it with a `{ cart?: Cart }`, but an object in it can be a cart all the same.
    fn is_table(&self, of: &Type) -> Reply<bool> {
        let is_object = |of: Symbol| {
            let mut written = of.declarations.iter();
            written.any(|one| one.kind() == Kind::OBJECT_LITERAL_EXPRESSION)
        };
        let has_any_name = !self.checker.indexes(of)?.is_empty();
        Ok(has_any_name && !self.checker.symbol_of(of)?.is_some_and(is_object))
    }

    /// What has to fit `Promise<Cart> & Promise<Order>` has to fit each of them, and what stands in the brackets says it. Of all
    /// other types it is known what a member means in both together: nothing for them.
    fn each_part(&self, at: &Facing) -> Reply<Option<Vec<Facing>>> {
        let (checker, taker) = (self.checker, at.taker());
        let parts = |of: &Option<Type>| match of {
            Some(of) if of.flags.has(types::INTERSECTION) => checker.parts(of),
            of => Ok(Vec::from_iter(of.clone())),
        };
        let (asked, written) = (parts(&at.sides[taker])?, parts(&at.sides[0])?);
        let Some(value) = at.sides[3 - taker].as_ref().filter(|_| asked.len() > 1) else {
            return Ok(None);
        };
        let is_listed =
            |of: &Type| Ok(checker.is_built_in_type(of)? && !checker.arguments(of)?.is_empty());
        let is_alike = |part: &Type| Ok(is_listed(part)? && checker.are_alike(value, part)?);
        // Where a type parameter is written, it stands at the same place.
        let is_written = at.is_taken && !written.is_empty();
        let is_unlike = is_written && written.len() != asked.len();
        if is_unlike || !is_listed(value)? || !all(asked.iter().map(is_alike))?.contains(&true) {
            return Ok(None);
        }
        let mut found = Vec::new();
        for (place, part) in asked.iter().enumerate() {
            // `Promise<Cart | Order> & Promise<Cart>` asks for nothing but a cart.
            if checker.is_fit_by(part, &asked)? {
                continue;
            }
            let mut sides = at.sides.clone();
            sides[taker] = Some(part.clone());
            if is_written {
                sides[0] = written.get(place).cloned();
            }
            found.push(Facing { sides, ..*at });
        }
        Ok(Some(found))
    }

    /// What stands side by side in two functions. One that is given has to fit each form of `{ (): Cart; (name: string): Order }`.
    /// When it has several forms itself, one of them is enough for each.
    fn by_forms(&mut self, at: &Facing, pair: &Pair, with_new: bool) -> Reply<Vec<Facing>> {
        let (checker, taker) = (self.checker, at.taker());
        let forms = |one: &Type| checker.all_forms(one, with_new).map(Some);
        let forms = each(&at.sides, forms)?.map(Option::unwrap_or_default);
        if forms[1].is_empty() || forms[2].is_empty() {
            return Ok(Vec::new());
        }
        let beside = self.side_by_side(&at.sides, &forms[2], with_new)?;
        let has_to_fit = !at.is_loose && forms[1].len() == 1;
        let results = all(forms[taker].iter().map(|form| checker.said(form)))?;
        let results: Vec<_> = results.into_iter().flatten().collect();
        let mut found = Vec::new();
        for place in 0..forms[taker].len() {
            let each = self.each_form(at, pair, &forms, &beside, place)?;
            // From what is given the compiler makes its types, and for that it goes by the pairs. The others only count when
            // no pair fits, or when it only fits as long as an order is a cart, too.
            let is_by_pairs = at.is_taken && !at.is_bound;
            let has_pair = each.iter().any(|form| form.is_fitting && form.is_paired);
            let has_more = each.iter().any(|form| form.is_fitting && !form.is_paired);
            let is_settled = is_by_pairs && has_pair && has_more && self.all_stay(&each)?;
            let is_enough = |form: &&Form| form.is_paired || !is_settled;
            for form in each.iter().filter(is_enough) {
                let declared = form.sides[1..].iter().flatten();
                let declared = declared.filter_map(|form| form.declaration.clone());
                let taking: Vec<_> = declared.map(Step::Parameters).collect();
                for one in &form.all {
                    let (
                        Place {
                            sides, is_certain, ..
                        },
                        is_turned,
                    ) = one;
                    // `(() => Cart | Order) & (() => Cart)` asks for nothing but a cart.
                    let said = sides[taker].as_ref().filter(|_| has_to_fit && !is_turned);
                    if said.map_or(Ok(false), |said| checker.is_fit_by(said, &results))? {
                        continue;
                    }
                    let mut both = Facing {
                        sides: sides.clone(),
                        is_certain: at.is_certain && *is_certain && (has_pair || !is_by_pairs),
                        is_taken: at.is_taken != *is_turned,
                        is_loose: at.is_loose || *is_turned && !at.is_taken,
                        ..*at
                    };
                    both.is_certain = both.is_certain && self.outlasts(&both, &each, form, one)?;
                    if *is_turned && self.counts(&both)? {
                        self.asks.steps.extend(taking.iter().cloned());
                    }
                    found.push(both);
                }
            }
        }
        Ok(found)
    }

    /// Which form of what a function has written stands beside which one of what is given? The last ones stand side by side, and
    /// then those before them. What is given stands beside each part of `Promise<A> & Promise<B>` anew.
    fn side_by_side(
        &self,
        sides: &Sides<Type>,
        given: &[Signature],
        with_new: bool,
    ) -> Reply<HashSet<(usize, usize)>> {
        let checker = self.checker;
        let [_, made, whole] = sides;
        let parts = all(made.iter().map(|made| checker.each_of(made)))?.concat();
        // See `Checker::all_forms`: as long as two forms are alike, the compiler only has the first one, and always when both say
        // the very same.
        let whole = whole.iter();
        let kept = all(whole.map(|whole| checker.signatures(whole, with_new)))?.concat();
        let place = |one: &Signature| given.iter().position(|form| form == one);
        let kept = Vec::from_iter(kept.iter().filter_map(place));
        let mut later = Vec::new();
        for (place, form) in given.iter().enumerate() {
            let is_same =
                |is_same, one| Ok(is_same || checker.always_does([one, form], MOST_NESTED, false)?);
            if kept.contains(&place) || !given[..place].iter().try_fold(false, is_same)? {
                later.push(place);
            }
        }
        let (mut found, mut before) = (HashSet::default(), 0);
        for part in &parts {
            let count = checker.signatures(part, with_new)?.len();
            for places in [&kept, &later] {
                found.extend((0..count).filter_map(|mine| {
                    let place = (places.len() + mine).saturating_sub(count);
                    Some((before + mine, *places.get(place)?))
                }));
            }
            before += count;
        }
        Ok(found)
    }

    /// Do the pairs that fit do so whatever a member is called? `() => Order` only stands for a `() => Cart` as long as an order
    /// is a cart, too. What the object itself has to fit is seen without that.
    fn all_stay(&mut self, forms: &[Form]) -> Reply<bool> {
        let checker = self.checker;
        let pairs = forms.iter().filter(|form| form.is_paired);
        for form in pairs.filter(|form| form.is_fitting) {
            let mut both = form.sides[1..].iter().flatten();
            // A form with a type of its own can always stand there.
            if both.any(|form| !checker.type_parameters(form).is_empty()) {
                continue;
            }
            for (place, is_turned) in &form.all {
                let [_, Some(made), Some(given)] = &place.sides else {
                    continue;
                };
                if is_nothing(made) || is_nothing(given) || self.any_holds(from_ref(made))? {
                    continue;
                }
                let does_stay = match is_turned {
                    true => checker.is_wider(given, made)?,
                    false => checker.is_wider(made, given)?,
                };
                if !does_stay {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Does every other form that can stand there ask for the same, or fall out as soon as the member has another name? An `(one:
    /// Order) => void` only stands for a `(one: Cart) => void` as long as a cart has what an order needs.
    fn outlasts(
        &mut self,
        at: &Facing,
        forms: &[Form],
        form: &Form,
        one: &(Place, bool),
    ) -> Reply<bool> {
        let others = forms
            .iter()
            .filter(|other| other.is_fitting && !other.has(one));
        let others = Vec::from_iter(others);
        if others.is_empty() || self.is_inner || self.inner_left == 0 || !form.is_fitting {
            return Ok(others.is_empty());
        }
        let mut own = Search {
            filled: self.filled.clone(),
            is_kept: self.is_kept,
            ..self.inner(self.file, self.entry)
        };
        own.facing(at, None)?;
        let used = own.pairs.len() + own.holding[0].len();
        self.inner_left = self.inner_left.saturating_sub(used.max(1));
        let is_cut = own.pairs.len() > own.most;
        let asked = own.asks.all.iter().filter(|ask| ask.is_certain);
        let asked: HashSet<_> = asked.map(|ask| &ask.given.1.declarations).collect();
        if asked.is_empty() || is_cut || self.inner_left == 0 {
            return Ok(false);
        }
        let written = others.iter().flat_map(|other| &other.sides[1..]).flatten();
        let written = written.filter_map(|form| form.declaration.clone());
        let steps = written.flat_map(|form| [Step::Declared(form.clone()), Step::Parameters(form)]);
        self.asks.steps.extend(steps);
        for keys in asked {
            let [member] = &keys[..] else {
                return Ok(false);
            };
            for other in &others {
                if !self.rests_on(other, member, at.is_taken != one.1)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Does this form only fit as long as the member has its name?
    fn rests_on(&mut self, form: &Form, member: &Handle, is_taken: bool) -> Reply<bool> {
        let file = self.checker.file_by(member.file())?;
        let entry = file.node(member);
        let is_needed = |of: &Symbol| !of.flags.has(symbols::OPTIONAL);
        let is_other = |key: &Handle| key != member && !is_beside(self.file, self.entry, key);
        let is_lost = |ask: &Ask| {
            let (mine, theirs) = (&ask.made.1, &ask.given.1);
            let others = &theirs.declarations;
            let is_apart = !others.is_empty() && others.iter().all(is_other);
            ask.is_certain
                && is_apart
                && mine.declarations.len() == 1
                && is_needed(mine)
                && is_needed(theirs)
        };
        for (
            Place {
                sides, is_certain, ..
            },
            is_turned,
        ) in &form.all
        {
            if !is_certain || self.inner_left == 0 {
                continue;
            }
            let [_, made, given] = sides.clone();
            let is_taken = is_taken != *is_turned;
            // The member can stand on either side.
            let turned = [None, given.clone(), made.clone()];
            for (sides, is_taken) in [([None, made, given], is_taken), (turned, !is_taken)] {
                if self.inner_left == 0 {
                    return Ok(false);
                }
                let at = Facing {
                    is_taken,
                    ..Facing::new(sides)
                };
                let mut search = self.inner(&file, entry);
                search.facing(&at, None)?;
                let used = search.pairs.len() + search.holding[0].len();
                self.inner_left = self.inner_left.saturating_sub(used.max(1));
                if search.asks.all.iter().any(is_lost) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// A small search of its own, by another entry or for one place alone.
    fn inner<'f>(&self, file: &'f File, entry: Node<'f>) -> Search<'f>
    where
        's: 'f,
    {
        Search {
            name: self.name.clone(),
            most: self.inner_left,
            is_inner: true,
            inner_left: 0,
            ..Search::new(self.checker, file, entry, entry, Vec::new())
        }
    }

    /// What can stand for the form at this place of the side that takes, and what the compiler puts beside it.
    fn each_form(
        &self,
        at: &Facing,
        pair: &Pair,
        forms: &[Vec<Signature>; 3],
        beside: &HashSet<(usize, usize)>,
        place: usize,
    ) -> Reply<Vec<Form>> {
        let checker = self.checker;
        let standing = &forms[3 - at.taker()];
        // Of `Say<Cart>` and `Say<Order>` the compiler only compares the first ones, the second ones and so on.
        let is_alike = pair.one.shares_origin(pair.other) && forms[1].len() == forms[2].len();
        let known = |of: &Type| match at.is_bound {
            true => self.made_of(of),
            false => Ok(Some(of.clone())),
        };
        let fitting = match is_alike {
            true => vec![place],
            false => checker.standing_for(&forms[at.taker()][place], standing, &known)?,
        };
        let mut found = Vec::new();
        for other in 0..standing.len() {
            let [mine, theirs] = match at.is_taken {
                true => [place, other],
                false => [other, place],
            };
            let is_fitting = fitting.contains(&other);
            // A bound only says what has to fit. The compiler makes no types from it.
            let is_paired = !at.is_bound && beside.contains(&(mine, theirs));
            if !is_fitting && !is_paired {
                continue;
            }
            // Of what somebody has written the call can leave out the first ones.
            let written = (forms[0].len() + mine).saturating_sub(forms[1].len());
            let sides = [(0, written), (1, mine), (2, theirs)];
            let sides = sides.map(|(side, place)| forms[side].get(place).cloned());
            let put = |of: Type| Ok(known(&of)?.unwrap_or(of));
            let both = sides.each_ref().map(Option::as_ref);
            let taken = checker.places(both, at.taker(), is_fitting, put)?;
            // What a function asks for that is given to a call says what the types of the call are, also beside an `any`.
            let is_made = at.is_taken && !at.is_bound;
            let taken = taken
                .into_iter()
                .filter(|place| is_made || !place.is_hidden);
            let new = |sides| Place {
                sides,
                is_certain: true,
                is_hidden: false,
            };
            let mut all = vec![(new(each(&sides, |one| checker.this(one))?), true)];
            all.extend(taken.map(|place| (place, true)));
            all.push((new(each(&sides, |one| checker.said(one))?), false));
            found.push(Form {
                sides,
                all,
                is_fitting,
                is_paired,
            });
        }
        Ok(found)
    }

    /// `{ cart?: object } & { [name: string]: Order }`: what stands behind `cart` has to fit both. `both` are the sides for what
    /// the type says first of this name.
    fn with_signatures(&self, at: &Facing, both: Facing, name: &str) -> Reply<Vec<Facing>> {
        let (checker, taker) = (self.checker, at.taker());
        let more = at.sides[taker].as_ref();
        let more = more.map_or(Ok(Vec::new()), |of| checker.beside(of, name))?;
        if more.is_empty() {
            return Ok(vec![both]);
        }
        // Where a type parameter is written, it stands at the same place.
        let held = |of: &Type| checker.held_for(of, name).map(Some);
        let [written, made, _] = each(&at.sides, held)?.map(Option::unwrap_or_default);
        let is_same = written.len() == made.len();
        let written = |of: &Type| {
            let place = made.iter().position(|one| one == of).filter(|_| is_same)?;
            written.get(place).cloned()
        };
        let all = Vec::from_iter(both.sides[taker].iter().chain(&more).cloned());
        let mut found = Vec::new();
        for one in &all {
            if !at.is_loose && checker.is_fit_by(one, &all)? {
                continue;
            }
            let mut sides = both.sides.clone();
            if more.contains(one) {
                sides[taker] = Some(one.clone());
                if at.is_taken {
                    sides[0] = written(one);
                }
            }
            found.push(Facing { sides, ..both });
        }
        Ok(found)
    }

    /// The parts of unions, each with each. Two of them are left out when what has to fit is taken by another part, and not by
    /// this one. When several take it, nobody knows by which of them the compiler goes.
    fn parts(&mut self, at: &Facing, is_first: bool) -> Reply<Vec<Facing>> {
        let checker = self.checker;
        let is_union = |side: usize| {
            let side = at.sides[side].as_ref();
            side.is_some_and(|one| one.flags.has(types::UNION))
        };
        let [written, made, given] = each(&at.sides, |one| checker.something(one).map(Some))?;
        let [written, made, given] = [written, made, given].map(Option::unwrap_or_default);
        // The type parameter in `pair<T>(one: T, two: T)` can also stand for the whole union that is given.
        let is_object = |one: &Type| one.flags.has(types::OBJECT) && !one.is_left_to_calls();
        let is_whole = written.is_empty() || !written.iter().all(is_object);
        let is_asked = !at.is_bound && (is_union(1) || is_union(2));
        // `<A, B, C extends Box<A> | Box<B>>`
        let is_choice = made.iter().filter(|one| !is_nothing(one)).count() > 1;
        // To fit a bound the compiler can leave out some parts of what it makes from an expected result, and for `C extends T |
        // undefined` it can go down to `undefined`. A member of such a type stays whole.
        let is_left_out = given.len() > 1 || is_first && is_union(1) && is_union(2);
        let by_made = is_asked && (!at.is_taken || at.is_loose || is_whole);
        let by_given = is_asked && (at.is_taken || at.is_loose);
        let takers = |one: &Type, among: &[Type], is_asked: bool, is_taken: bool| {
            // Where there is only one, it has to fit that one: an object that somebody is still writing fits nothing yet.
            let is_only = among.len() == 1 && is_taken == at.is_taken && !at.is_loose;
            // One of them is the same type. Then the compiler does not look at the others, and there can be hundreds.
            let itself = among.iter().position(|other| one.is_same_as(other));
            let takes = |(at, other)| match itself.or(is_only.then_some(0)) {
                Some(only) => Ok(is_asked && at == only),
                None => Ok(is_asked && checker.is_assignable(one, other)?),
            };
            all(among.iter().enumerate().map(takes))
        };
        let taking = all(given.iter().map(|one| takers(one, &made, by_given, true)))?;
        let mut found = Vec::new();
        for (place, one) in made.iter().enumerate() {
            if !at.is_bound && !self.any_holds(from_ref(one))? {
                continue;
            }
            let mut taken = takers(one, &given, by_made, false)?;
            // `Promise.all([{ total: 1 }, { total: 2 }, cart])`: the type of the first object takes the second one, and then
            // nothing asks for a cart.
            let own = given.iter().zip(&taken);
            let own = own.map(|(theirs, takes)| Ok(*takes && self.any_holds(from_ref(theirs))?));
            let own = all(own)?;
            let holding = given.iter().zip(&own).filter(|(_, is_own)| **is_own);
            let holding = Vec::from_iter(holding.map(|(theirs, _)| theirs.clone()));
            let has_own = self.any_has(&holding, true)?;
            // It can go by the cart all the same, unless something asks it of the first object.
            let is_all = !has_own || self.is_kept || own == taken;
            if has_own {
                taken = own;
            }
            for (other, theirs) in given.iter().enumerate() {
                if has_own && !taken[other] {
                    continue;
                }
                let both = [(&taken, other), (&taking[other], place)];
                let is_own = both.iter().any(|(all, at)| all[*at]);
                let is_other = both.iter().any(|(all, at)| {
                    let mut others = all.iter().enumerate().filter(|(one, _)| one != at);
                    others.any(|(_, takes)| *takes)
                });
                if is_asked && is_other && !is_own {
                    continue;
                }
                let is_only = match is_asked {
                    true => is_own && !is_other && is_all,
                    false => !at.is_bound || !is_left_out && !is_choice,
                };
                found.push(Facing {
                    sides: [None, Some(one.clone()), Some(theirs.clone())],
                    is_certain: at.is_certain && is_only,
                    ..*at
                });
            }
        }
        Ok(found)
    }

    /// What this call puts in the place of a type parameter, also for `A | B`, `T[K]` and `T["more"]["cart"]`. And is it certain
    /// that all of that counts? For `T[Exclude<keyof T, "id">]` it does not.
    fn put_in(&self, of: &Type) -> Reply<Option<(Type, bool)>> {
        if of.flags.has(types::UNION) {
            let parts = self.checker.parts(of)?;
            let parts = all(parts.iter().map(|part| self.put_in(part)))?;
            let parts: Option<Vec<_>> = parts.into_iter().collect();
            let (parts, certain): (Vec<_>, Vec<_>) = parts.unwrap_or_default().into_iter().unzip();
            let found = self.checker.either(&parts)?;
            return Ok(found.map(|found| (found, !certain.contains(&false))));
        }
        let Some([owner, key]) = self.checker.indexed(of) else {
            let mut all = self.filled.iter();
            return Ok(all
                .find(|(one, _)| one == of)
                .map(|(_, it)| (it.clone(), true)));
        };
        let Some((owner, is_certain)) = self.put_in(&owner)? else {
            return Ok(None);
        };
        let found = self.behind(&owner, &key)?;
        Ok(found.map(|(found, is_all)| (found, is_certain && is_all)))
    }

    /// What a bound like `Shop[K]` or `Deep<T>[K]` is, once the call has said which key that is. In `(T & Priced)[N]` each of
    /// them says something.
    fn opened(&self, of: &Type) -> Reply<Option<Vec<(Type, bool)>>> {
        let checker = self.checker;
        let Some([owner, key]) = checker.indexed(of) else {
            return Ok(None);
        };
        let mut found = match owner.flags.has(types::INTERSECTION) {
            true => {
                let parts = checker.parts(&owner)?;
                let found = all(parts.iter().map(|part| checker.access(part, &key)))?;
                found.into_iter().flatten().map(|one| (one, true)).collect()
            }
            false => Vec::from_iter(self.behind(&owner, &key)?),
        };
        found.retain(|(found, _)| found != of);
        Ok((!found.is_empty()).then_some(found))
    }

    /// What stands in a type behind this key, or behind all of these: `T["cart"]`, `T[number]`, `T[K]` and `T[keyof T]`.
    fn behind(&self, owner: &Type, key: &Type) -> Reply<Option<(Type, bool)>> {
        let checker = self.checker;
        // `NonNullable<T["cart"]>["total"]`: nobody asks for a key of `undefined`.
        let owner = checker.either(&checker.something(owner)?)?;
        let Some(owner) = &owner else {
            return Ok(None);
        };
        let keys = self.keys_in(key)?;
        let filled = all(keys.iter().map(|one| self.put_in(one)))?;
        let filled = filled.into_iter().flatten().next();
        let found = checker.access(owner, filled.as_ref().map_or(key, |(filled, _)| filled))?;
        let is_unclear = |found: &Type| filled.is_none() && checker.indexed(found).is_some();
        if !found.as_ref().is_some_and(is_unclear) {
            let is_all = filled.is_none_or(|(_, is_all)| is_all);
            return Ok(found.map(|found| (found, is_all)));
        }
        // `Required<T>["cart"]`
        if let Some(name) = checker.one_name(key) {
            let found = checker.in_object(owner, &name)?;
            return Ok(found.map(|found| (found, true)));
        }
        // `T[keyof T]`, and `T[Names<T>]`, which nobody but the compiler can read: one of them all.
        let each = checker.properties(owner)?;
        let mut each = all(each.iter().map(|one| checker.type_of(one)))?;
        let indexes = checker.indexes(owner)?.into_iter();
        each.extend(indexes.map(|index| Some(index.value_type)));
        let found = checker.either(&each.into_iter().flatten().collect::<Vec<_>>())?;
        Ok(found.map(|found| (found, checker.named_by(key).is_some())))
    }

    /// What a key is made of: each part of `K & keyof T`, the `keyof T` in `Extract<keyof T, string>`, and for a `K` what it
    /// extends.
    fn keys_in(&self, key: &Type) -> Reply<Vec<Type>> {
        let checker = self.checker;
        let (mut next, mut found) = (vec![key.clone()], Vec::new());
        for _ in 0..MOST_KEYS {
            let Some(one) = next.pop() else { break };
            if let Some([bare, _]) = checker.behind_condition(&one) {
                next.push(bare);
            } else if let Some([_, _, parts @ ..]) = checker.condition(&one)? {
                let is_there = |one: &Type| !one.flags.has(types::NEVER);
                next.extend(parts.into_iter().filter(is_there));
            } else if one.flags.has(types::INTERSECTION) {
                next.extend(checker.parts(&one)?);
            } else if let Some([owner, _]) = checker.indexed(&one)
                && let Some(of) = checker.mapped(&owner)?
            {
                // `{ [N in keyof T]: undefined extends T[N] ? never : N }[keyof T]`
                next.extend([of.names, of.each]);
            } else {
                if self.filled.iter().any(|(parameter, _)| *parameter == one) {
                    next.extend(checker.constraint(&one)?);
                }
                found.push(one);
            }
        }
        found.extend(next);
        Ok(found)
    }

    /// Whose names a mapped type has: those of the `T` in `Partial<T>`, in `Omit<T, "id">`, in `Record<keyof T | "id", Cart>`,
    /// and in `Record<K, Cart>` for a `K extends keyof T`.
    fn named_like(&self, of: &Mapped) -> Reply<Vec<Type>> {
        let checker = self.checker;
        let names = checker.something(&of.names)?;
        let names = all(names.iter().map(|one| self.keys_in(one)))?.concat();
        let named = names.iter().filter_map(|one| checker.named_by(one));
        let mut found: Vec<_> = named.collect();
        for one in checker.something(&of.each)? {
            if let Some([owner, key]) = checker.indexed(&one)
                && self.keys_in(&key)?.contains(&of.own)
            {
                found.push(owner);
            }
        }
        Ok(found)
    }

    /// What a type of a bound is in this call: the cart for `A`, and also for `A | undefined`. What `Box<A>` is then only the
    /// compiler could say.
    fn made_of(&self, of: &Type) -> Reply<Option<Type>> {
        if of.flags.has(types::UNION) {
            let parts = self.checker.parts(of)?;
            let parts = all(parts.iter().map(|part| self.made_of(part)))?;
            let parts: Option<Vec<_>> = parts.into_iter().collect();
            return parts.map_or(Ok(None), |parts| self.checker.either(&parts));
        }
        match self.put_in(of)? {
            Some((it, is_certain)) => Ok(is_certain.then_some(it)),
            None => Ok(self.put_into(of)?.is_empty().then(|| of.clone())),
        }
    }

    /// What this call puts into a part of a bound: the cart for the `A` in `(one: A) => void`.
    fn put_into(&self, of: &Type) -> Reply<Vec<Type>> {
        if let Some(put) = self.put.borrow().get(of) {
            return Ok(put.clone());
        }
        let checker = self.checker;
        let names = all(self.filled.iter().map(|(one, _)| checker.symbol_of(one)))?;
        let names: HashSet<_> = names.into_iter().flatten().map(|one| one.name).collect();
        let (mut seen, mut next, mut put) = (HashSet::default(), vec![of.clone()], Vec::new());
        while let Some(one) = next.pop() {
            if !seen.insert(one.clone()) {
                continue;
            }
            let mut filled = self.filled.iter();
            if let Some((_, given)) = filled.find(|(parameter, _)| *parameter == one) {
                put.push(given.clone());
                continue;
            }
            if checker.is_undecided(&one) || seen.len() > MOST_TYPES {
                // Nobody but the compiler knows it.
                put = self.filled.iter().map(|(_, given)| given.clone()).collect();
                break;
            }
            next.extend(checker.indexed(&one).into_iter().flatten());
            next.extend(checker.named_by(&one));
            if one.flags.has(types::TYPE_PARAMETER) {
                next.extend(checker.constraint(&one)?);
            }
            if is_missing(&one) {
                // Of a `KitBox<T>` that nobody finds the `T` is still there.
                next.extend(checker.alias_arguments(&one)?);
            }
            if !has_parts(&one) {
                continue;
            }
            let has_name = |written: &Handle| {
                let file = checker.file_by(written.file())?;
                let mut words = file.node(written).below().filter(|node| node.is_word());
                Ok(words.any(|word| names.contains(&*word.text())))
            };
            let written = checker.written_as(&one)?;
            if !written.is_empty() && !all(written.iter().map(has_name))?.contains(&true) {
                continue;
            }
            let mapped = checker.mapped(&one)?.into_iter();
            next.extend(mapped.flat_map(|of| [of.names, of.each]));
            let (properties, others) = checker.inside(&one)?;
            for property in &properties {
                next.extend(checker.type_of(property)?);
            }
            next.extend(others);
        }
        self.put.borrow_mut().insert(of.clone(), put.clone());
        Ok(put)
    }

    /// Can one of the objects stand in what is compared here? Of a bound only what the call puts into it counts.
    fn counts(&mut self, both: &Facing) -> Reply<bool> {
        match &both.sides {
            [_, Some(bound), given] if both.is_bound => {
                let mut inside = self.put_into(bound)?;
                inside.extend(given.clone());
                self.any_holds(&inside)
            }
            [_, made, _] => self.any_holds(made.as_slice()),
        }
    }

    /// Notes the keys in these types, which go into something that nobody finds.
    fn lose(&mut self, of: &[Type]) -> Reply<()> {
        if self.is_inner {
            // That one is only about what two types ask of each other.
            return Ok(());
        }
        // Of a bound like `(one: A) => void` only what the call has put into it holds an object.
        let put = all(of.iter().map(|one| self.put_into(one)))?.concat();
        let mut next = VecDeque::from([of, &put].concat());
        while let Some(one) = next.pop_front() {
            if let Some((keys, inside)) = self.look_into(&one, &self.looked)? {
                self.asks.lost.extend(keys);
                self.looked.insert(one);
                next.extend(inside);
            }
            if self.looked.len() > self.most {
                self.asks.is_cut = true;
                break;
            }
        }
        Ok(())
    }

    /// The keys of the objects that declare the property in this type, and the other types that stand in it. Nothing where there is
    /// nothing new beside those that were `seen`.
    fn look_into(
        &self,
        one: &Type,
        seen: &HashSet<Type>,
    ) -> Reply<Option<(Vec<Handle>, Vec<Type>)>> {
        let mut inside = self.checker.waiting(one)?;
        if is_missing(one) {
            // Nobody finds `KitBox<T>`, but the call has put something into it.
            inside.extend(self.put_into(one)?);
        }
        let is_nothing = inside.is_empty() && !has_parts(one);
        // `type Walk<T, K> = K extends keyof T ? Walk<T[K], K> : T`
        let is_again = self.checker.is_undecided(one)
            && seen.iter().filter(|other| one.repeats(other)).count() > 1;
        if is_nothing || is_again || one.is_plain() || seen.contains(one) {
            return Ok(None);
        }
        let mut keys = Vec::new();
        if !has_parts(one) {
            return Ok(Some((keys, inside)));
        }
        let written = self.checker.written_as(one)?;
        let is_here = |written: &Handle| written.file() == self.file.key;
        if !self.is_inner && !written.is_empty() && !written.iter().any(is_here) {
            return Ok(Some((keys, inside)));
        }
        if self.is_inner {
            let property = self.checker.property(one, &self.name)?;
            keys.extend(property.into_iter().flat_map(|one| one.declarations));
        }
        let (properties, others) = self.checker.inside(one)?;
        for property in properties {
            inside.extend(self.checker.type_of(&property)?);
            if property.name == self.name {
                keys.extend(property.declarations);
            }
        }
        keys.retain(|one| is_beside(self.file, self.entry, one));
        inside.extend(others);
        inside.extend(self.checker.alias_arguments(one)?);
        Ok(Some((keys, inside)))
    }

    /// Can an object with the property stand somewhere in one of these types? Not in one that somebody has written down
    /// elsewhere, and in which no call has put anything.
    fn any_holds(&mut self, all: &[Type]) -> Reply<bool> {
        self.any_has(all, false)
    }

    /// The same, or does it stand there for certain? Nobody knows yet what a type has whose file is not loaded, nor what stands
    /// behind all others in `Row<T>`, of which there are more and more.
    fn any_has(&mut self, all: &[Type], is_certain: bool) -> Reply<bool> {
        let at = usize::from(is_certain);
        for of in all {
            let (mut seen, mut next) = (HashSet::default(), VecDeque::from([of.clone()]));
            let mut found = false;
            while let Some(one) = next.pop_front().filter(|_| !found) {
                if let Some(holds) = self.holding[at].get(&one) {
                    found = *holds;
                    continue;
                }
                found = !is_certain && is_missing(&one) && !self.checker.has_everything();
                if let Some((keys, inside)) = self.look_into(&one, &seen)? {
                    seen.insert(one);
                    if seen.len() > MOST_TYPES.min(self.most) {
                        found = !is_certain;
                        break;
                    }
                    found |= !keys.is_empty();
                    next.extend(inside);
                }
            }
            if found {
                self.holding[at].insert(of.clone(), true);
                return Ok(true);
            }
            self.holding[at].extend(seen.into_iter().map(|one| (one, false)));
        }
        Ok(false)
    }
}

/// Those that belong together, also by way of others.
fn joined(links: Vec<[Handle; 2]>) -> HashMap<Handle, Rc<Same>> {
    let mut next: HashMap<_, Vec<_>> = HashMap::default();
    for [one, other] in links {
        next.entry(one.clone()).or_default().push(other.clone());
        next.entry(other).or_default().push(one);
    }
    let mut found = HashMap::default();
    while let Some(first) = next.keys().next().cloned() {
        let (mut all, mut waiting) = (Vec::new(), vec![first]);
        while let Some(one) = waiting.pop() {
            if let Some(others) = next.remove(&one) {
                waiting.extend(others);
                all.push(one);
            }
        }
        let all = Same::all(all);
        found.extend(all.keys.iter().map(|one| (one.clone(), all.clone())));
    }
    found
}

/// Does it ask for no property at all?
fn is_nothing(of: &Type) -> bool {
    of.is_plain() || is_open(of)
}
