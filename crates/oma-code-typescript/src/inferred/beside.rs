//! What the values of a call ask of each other.
//!
//! In `run(show, { total: 1 })` the compiler can make `A` from the object for `run<A>(by: (cart: A) => void, cart: A)`, and
//! then `show` has to take it. So each parameter, as this call has it, stands beside what is given for it, and both are gone
//! through side by side. What comes out holds for every object in the call, and there can be very many. So it is found once,
//! for the keys of all of them.

use std::collections::VecDeque;
use std::iter::successors;
use std::rc::Rc;
use std::slice::from_ref;

use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{Same, all, has_parts, is_beside, is_open, name_of};
use crate::doubt::{is_function, is_missing};
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Signature, Symbol, Type};
use crate::tree::Node;
use crate::walk::{Step, given};

/// So many pairs of types are looked at for one call, or as many as it has nodes.
const MOST_SIDES: usize = 1000;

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
    /// Nobody can say everything.
    pub is_cut: bool,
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
}

/// Two types that stand side by side, and what is around them.
#[derive(Clone, Copy)]
struct Pair<'p> {
    one: &'p Type,
    other: &'p Type,
    /// See [`Facing::is_taken`].
    is_taken: bool,
    /// The name for which the types in it stand: the `N` in `{ [N in keyof T]: Show<T[N]> }`.
    name: Option<&'p str>,
    around: Option<&'p Pair<'p>>,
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
    most: usize,
    asks: Asks,
    /// See [`Asks::same`].
    links: Vec<[Handle; 2]>,
    /// Two types that were compared, with [`Facing::is_taken`] and [`Facing::is_loose`]. Was it [certain](Facing::is_certain)?
    pairs: HashMap<([Type; 2], [bool; 2]), bool>,
    /// Can one of the objects stand in this type?
    holding: HashMap<Type, bool>,
    /// What the call has put into this part of a bound.
    put: HashMap<Type, Vec<Type>>,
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
        }
    }

    /// The side that says what has to fit: the type of the call, or what is given for it.
    fn taker(&self) -> usize {
        if self.is_taken { 1 } else { 2 }
    }
}

impl<'p> Pair<'p> {
    /// These two, and all that are around them.
    fn above(one: Option<&'p Self>) -> impl Iterator<Item = &'p Self> {
        successors(one, |pair| pair.around)
    }
}

/// Does it stand in itself again and again, each time as a newer one, like `interface Row<T> { of: T; next: Row<T[]> }`? For the
/// compiler three times are enough.
fn leads_to_itself<'t>(of: &'t Type, above: impl Iterator<Item = &'t Type>) -> bool {
    let mut last = of;
    let forms = above.filter(|one| one.repeats(of)).filter(|one| {
        let is_newer = !last.is_older_than(one);
        last = one;
        is_newer
    });
    forms.take(2).count() == 2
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
            let [parameters, given] = self.filled_in(called)?;
            let filled = parameters.into_iter().zip(given).collect();
            Search::new(*self, file, entry, call, filled).in_call(call, called)
        })
    }

    /// What is asked of the objects in a value, by what is expected of it.
    pub(super) fn asks_of(&self, file: &File, entry: Node, value: Node) -> Reply<Rc<Asks>> {
        self.asks_at((file, value), About::Value, &name_of(entry), || {
            let expected = match self.has_everything() {
                true => self.each_expected_at(file, value)?,
                false => Vec::from_iter(self.expected_at(file, value)?),
            };
            self.fitting(file, entry, value, expected, false)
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
            self.fitting(file, entry, value, self.kept(file, value, whole)?, true)
        })
    }

    /// What each of these types asks of the objects in a value that has to fit it.
    fn fitting(
        &self,
        file: &File,
        entry: Node,
        value: Node,
        each: Vec<Type>,
        is_kept: bool,
    ) -> Reply<Asks> {
        let made = self.type_at(file, value)?;
        let result = |other| Facing {
            is_taken: false,
            ..Facing::new([None, made.clone(), Some(other)])
        };
        let found: Vec<_> = each.into_iter().map(result).collect();
        let search = Search::new(*self, file, entry, value, Vec::new());
        Search { is_kept, ..search }.all(&found)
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
            most: MOST_SIDES.max(call.below().count()),
            asks: Asks::default(),
            links: Vec::new(),
            pairs: HashMap::default(),
            holding: HashMap::default(),
            put: HashMap::default(),
        }
    }

    fn in_call(mut self, call: Node, called: &Signature) -> Reply<Asks> {
        let checker = self.checker;
        let mut found = self.bounds()?;
        let written = called.written();
        let this = call.child(Part::Expression).child(Part::Expression);
        if !this.is_missing() {
            let given = checker.type_at(self.file, this)?;
            let sides = [checker.this(&written)?, checker.this(called)?, given];
            found.push(Facing::new(sides));
        }
        let taken = |place| {
            let both = [&written, called].map(|form| checker.taken_at(form, place));
            let [written, made] = both;
            Ok([Some(written?), Some(made?), None])
        };
        let given = given(call);
        let is_tag = !call.child(Part::TagName).is_missing();
        let placed = checker.placed(self.file, given.iter().map(|one| one.value))?;
        for (one, placed) in given.iter().zip(placed) {
            let place = if is_tag { 0 } else { placed.first };
            if placed.is_open && !checker.takes_a_list(called, place)? {
                // Nobody knows which parameter gets this, and what stands behind it.
                self.asks.is_cut = checker.takes_at(called, place)?;
                break;
            }
            let parts = match placed.parts.filter(|_| !placed.is_open) {
                Some(parts) => parts,
                None => Vec::from_iter(checker.type_at(self.file, one.value)?),
            };
            for (place, part) in (place..).zip(parts) {
                let mut taken = taken(place)?;
                if let Some(name) = &one.name {
                    taken = each(&taken, |one| checker.type_in(one, name))?;
                }
                let [written, made, _] = taken;
                // An object can stand in what the call has made, and in the value itself.
                let turned = Facing {
                    is_taken: false,
                    ..Facing::new([None, Some(part.clone()), made.clone()])
                };
                found.extend([turned, Facing::new([written, made, Some(part)])]);
            }
        }
        self.all(&found)
    }

    /// Everything that is asked where any of these types stand side by side.
    fn all(mut self, found: &[Facing]) -> Reply<Asks> {
        for one in found {
            self.facing(one, None)?;
        }
        self.asks.is_cut |= self.pairs.len() > self.most;
        self.asks.same = joined(self.links);
        Ok(self.asks)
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
        if at.is_bound
            && let Some(filled) = self.put_in(made, around)?
        {
            // One of them has to fit the other one, and the object can stand in either.
            let new = |one: &Type, other: &Type, is_taken| Facing {
                sides: [Some(made.clone()), Some(one.clone()), Some(other.clone())],
                is_bound: false,
                is_taken,
                ..*at
            };
            self.facing(&new(&filled, given, at.is_taken), around)?;
            return self.facing(&new(given, &filled, !at.is_taken), around);
        }
        if at.is_bound && made.flags.has(types::INTERSECTION) {
            // What fits `A & B` fits each of them. For what fits something itself, one of them is enough.
            for part in self.checker.parts(made)? {
                let part = Facing {
                    sides: [None, Some(part), Some(given.clone())],
                    is_certain: at.is_certain && at.is_taken,
                    ..*at
                };
                self.facing(&part, around)?;
            }
            return Ok(());
        }
        if !self.counts(at)? {
            return Ok(());
        }
        if at.is_bound {
            if self.checker.is_undecided(made) {
                // `T extends string ? Show<T> : never`: nobody but the compiler can tell what this call makes of it.
                self.asks.is_cut = true;
                return Ok(());
            }
            if self.put_into(made)?.is_empty() {
                // The call has nothing in this part of the bound, so the object can only be on the other side.
                let turned = Facing {
                    sides: [None, Some(given.clone()), Some(made.clone())],
                    is_bound: false,
                    is_taken: !at.is_taken,
                    ..*at
                };
                return self.facing(&turned, around);
            }
        }
        let is_same = written.as_ref() == Some(made) || made == given;
        if is_same || !has_parts(made) || made.is_plain() || is_nothing(given) {
            return Ok(());
        }
        if given.is_left_to_calls() {
            // A function around the call says what it is at least: `<C extends Cart>(by: (cart: C) => void)`.
            let bound = self.checker.at_least(given)?;
            let bound = bound.filter(|bound| !bound.is_left_to_calls());
            let sides = [written.clone(), Some(made.clone()), bound];
            return self.facing(&Facing { sides, ..*at }, around);
        }
        // The compiler goes no deeper either when both types lead to themselves again and again. It counts what has to fit
        // and what takes it apart from each other, and for what a function takes both change places.
        let above = || Pair::above(around).filter(|pair| pair.is_taken == at.is_taken);
        let is_endless = leads_to_itself(made, above().map(|pair| pair.one))
            && leads_to_itself(given, above().map(|pair| pair.other));
        let both = ([made.clone(), given.clone()], [at.is_taken, at.is_loose]);
        let is_known = |was: &bool| *was || !at.is_certain;
        if is_endless || self.pairs.len() > self.most || self.pairs.get(&both).is_some_and(is_known)
        {
            return Ok(());
        }
        self.pairs.insert(both, at.is_certain);
        if !at.is_bound {
            self.ask(made, given, at)?;
        }
        let pair = Pair {
            one: made,
            other: given,
            is_taken: at.is_taken,
            name: None,
            around,
        };
        for one in self.parted(at, &pair)? {
            self.facing(&one, Some(&pair))?;
        }
        if at.is_bound
            && let [names, each] = &self.checker.mapped(made)?[..]
        {
            let new = |made: &Type, given| Facing {
                sides: [None, Some(made.clone()), given],
                ..*at
            };
            // `Partial<T>` has the names of the `T`.
            if let Some(owner) = self.checker.named_by(names) {
                let owner = Facing {
                    is_certain: false,
                    ..new(&owner, Some(given.clone()))
                };
                self.facing(&owner, Some(&pair))?;
            }
            for one in self.checker.properties(given)? {
                let each = new(each, self.checker.type_of(&one)?);
                let name = Some(&*one.name);
                self.facing(&each, Some(&Pair { name, ..pair }))?;
            }
        }
        Ok(())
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
        let mut types = sides.iter().flatten();
        if types.any(|one| one.flags.has(types::UNION)) {
            return self.parts(at);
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
        let taken = checker.properties(taker)?.into_iter();
        let taken: HashMap<_, _> = taken.map(|one| (one.name, one.declarations)).collect();
        let signatures = checker.indexes(taker)?.len();
        // What a class has from its base `Type<T>` always fits a `Type<any>`.
        let [.., filled] = &lists;
        let is_anything = filled
            .as_ref()
            .is_some_and(|(_, all)| all.iter().all(is_open));
        for one in checker.properties(value)? {
            let declared = taken.get(&one.name);
            let is_from_base = is_anything && declared == Some(&one.declarations);
            if signatures == 0 && declared.is_none() || is_from_base {
                continue;
            }
            let both = new(each(sides, |of| checker.type_in(of, &one.name))?);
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
        let has_to_fit = !at.is_taken && !at.is_loose;
        let mut found = Vec::new();
        for (place, part) in asked.iter().enumerate() {
            // `Promise<Cart | Order> & Promise<Cart>` asks for nothing but a cart.
            if has_to_fit && checker.is_fit_by(part, &asked)? {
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
    /// When it has several forms itself, the compiler goes by the last one.
    fn by_forms(&mut self, at: &Facing, pair: &Pair, with_new: bool) -> Reply<Vec<Facing>> {
        let (checker, taker) = (self.checker, at.taker());
        let forms = |one: &Type| checker.signatures(one, with_new).map(Some);
        let forms = each(&at.sides, forms)?.map(Option::unwrap_or_default);
        let has_one = |side: usize| forms[side].len() == 1;
        let is_only = has_one(3 - taker) || !at.is_taken && has_one(taker);
        let is_same = forms[0].len() == forms[taker].len();
        let has_to_fit = !at.is_taken && !at.is_loose && has_one(3 - taker);
        let results = all(forms[taker].iter().map(|form| checker.said(form)))?;
        let results: Vec<_> = results.into_iter().flatten().collect();
        let mut found = Vec::new();
        for place in 0..forms[taker].len() {
            let form = |side: usize| match side == taker || at.is_taken && side == 0 && is_same {
                true => forms[side].get(place).cloned(),
                false => forms[side].last().cloned(),
            };
            let form = [form(0), form(1), form(2)];
            let [_, Some(made), Some(given)] = &form else {
                continue;
            };
            let places = [made, given].map(|form| {
                checker.places(form, |rest| {
                    Ok(self.put_in(&rest, Some(pair))?.unwrap_or(rest))
                })
            });
            let [made, given] = places;
            let mut all = vec![(each(&form, |one| checker.this(one))?, true)];
            for place in 0..made?.max(given?) {
                let taken = each(&form, |one| checker.taken_at(one, place).map(Some))?;
                all.push((taken, true));
            }
            let said = each(&form, |one| checker.said(one))?;
            // `(() => Cart | Order) & (() => Cart)` asks for nothing but a cart.
            let is_needless = |of: &Type| Ok(has_to_fit && checker.is_fit_by(of, &results)?);
            if !said[taker].as_ref().map_or(Ok(false), is_needless)? {
                all.push((said, false));
            }
            let declared = form[1..].iter().flatten();
            let declared = declared.filter_map(|form| form.declaration.clone());
            let taking: Vec<_> = declared.map(Step::Parameters).collect();
            for (sides, is_turned) in all {
                let both = Facing {
                    sides,
                    is_certain: at.is_certain && is_only,
                    is_taken: at.is_taken != is_turned,
                    is_loose: at.is_loose || is_turned && !at.is_taken,
                    ..*at
                };
                if is_turned && self.counts(&both)? {
                    self.asks.steps.extend(taking.iter().cloned());
                }
                found.push(both);
            }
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
        let has_to_fit = !at.is_taken && !at.is_loose;
        let all = Vec::from_iter(both.sides[taker].iter().chain(&more).cloned());
        let mut found = Vec::new();
        for one in &all {
            if has_to_fit && checker.is_fit_by(one, &all)? {
                continue;
            }
            let mut sides = both.sides.clone();
            if more.contains(one) {
                sides[taker] = Some(one.clone());
                if at.is_taken {
                    sides[0] = written(one);
                }
            }
            found.push(Facing { sides, ..*at });
        }
        Ok(found)
    }

    /// The parts of unions, each with each. Two of them are left out when what has to fit is taken by another part, and not by
    /// this one. When several take it, nobody knows by which of them the compiler goes.
    fn parts(&mut self, at: &Facing) -> Reply<Vec<Facing>> {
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
            let has_own = own.contains(&true);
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
                    // To fit a bound the compiler can leave out some parts of what it makes from an expected result.
                    false => !at.is_bound || !is_union(2) && !is_choice,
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

    /// What this call puts in the place of a type parameter, also for `A | B`, `T[K]` and `T[number]`.
    fn put_in(&self, of: &Type, around: Option<&Pair>) -> Reply<Option<Type>> {
        if of.flags.has(types::UNION) {
            let parts = self.checker.parts(of)?;
            let parts = all(parts.iter().map(|part| self.put_in(part, around)))?;
            let parts: Option<Vec<_>> = parts.into_iter().collect();
            return parts.map_or(Ok(None), |parts| self.checker.either(&parts));
        }
        let put = |of: &Type| {
            let mut all = self.filled.iter();
            all.find(|(one, _)| one == of).map(|(_, it)| it.clone())
        };
        let Some([owner, key]) = self.checker.indexed(of) else {
            return Ok(put(of));
        };
        let Some(owner) = put(&owner) else {
            return Ok(None);
        };
        let key = put(&key).unwrap_or(key);
        let name = Pair::above(around).find_map(|pair| pair.name);
        let property = match (self.checker.is_name(&key), name) {
            (true, _) => self.checker.property_by(&owner, &key)?,
            (_, Some(name)) => self.checker.property(&owner, name)?,
            _ => {
                let mut indexes = self.checker.indexes(&owner)?.into_iter();
                let index = indexes.find(|index| index.key_type == key);
                return Ok(index.map(|index| index.value_type));
            }
        };
        property.map_or(Ok(None), |property| self.checker.type_of(&property))
    }

    /// What this call puts into a part of a bound: the cart for the `A` in `(one: A) => void`.
    fn put_into(&mut self, of: &Type) -> Reply<Vec<Type>> {
        if let Some(put) = self.put.get(of) {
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
            if checker.is_undecided(&one) || seen.len() > MOST_SIDES {
                // Nobody but the compiler knows it.
                put = self.filled.iter().map(|(_, given)| given.clone()).collect();
                break;
            }
            next.extend(checker.indexed(&one).into_iter().flatten());
            next.extend(checker.named_by(&one));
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
            next.extend(checker.mapped(&one)?);
            let (properties, others) = checker.inside(&one)?;
            for property in &properties {
                next.extend(checker.type_of(property)?);
            }
            next.extend(others);
        }
        self.put.insert(of.clone(), put.clone());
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

    /// Can an object with the property stand somewhere in one of these types? Not in one that somebody has written down
    /// elsewhere, and in which no call has put anything.
    fn any_holds(&mut self, all: &[Type]) -> Reply<bool> {
        for of in all {
            let (mut seen, mut next) = (HashSet::default(), VecDeque::from([of.clone()]));
            let mut found = false;
            while let Some(one) = next.pop_front().filter(|_| !found) {
                if let Some(holds) = self.holding.get(&one) {
                    found = *holds;
                    continue;
                }
                if !has_parts(&one) || one.is_plain() || !seen.insert(one.clone()) {
                    // Nobody knows yet what stands in a type whose file is not loaded.
                    found = is_missing(&one) && !self.checker.has_everything();
                    continue;
                }
                // It can stand behind all the others, too. There are more and more of them in `Row<T>`.
                found = seen.len() > MOST_SIDES;
                let written = self.checker.written_as(&one)?;
                let is_here = |written: &Handle| written.file() == self.file.key;
                if !written.is_empty() && !written.iter().any(is_here) {
                    continue;
                }
                let (properties, others) = self.checker.inside(&one)?;
                for property in &properties {
                    let mut declared = property.declarations.iter();
                    found |= property.name == self.name
                        && declared.any(|one| is_beside(self.file, self.entry, one));
                    next.extend(self.checker.type_of(property)?);
                }
                next.extend(others);
            }
            if found {
                self.holding.insert(of.clone(), true);
                return Ok(true);
            }
            self.holding
                .extend(seen.into_iter().map(|one| (one, false)));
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
