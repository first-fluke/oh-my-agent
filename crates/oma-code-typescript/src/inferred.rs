//! What a key has to fit when the compiler makes the type of its object from the object itself.
//!
//! In `const cart: Cart = freeze({ total: 1 })` it expects of the object just what stands there, and then the key is the
//! only declaration of its property. What it has to be, only the calls around the object say: each of them has a
//! parameter, like `cart: C` with `C extends Cart`, and something can be expected of its result. The compiler says all
//! these types, and which of them go together. Here they are only gone through side by side, on the way that the code
//! shows: through lists, functions and other keys to the one in question.

use std::borrow::Cow;
use std::iter::successors;

use crate::definition::made::{Unseen, Unseens};
use crate::doubt::is_function;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Signature, Symbol, Type};
use crate::role::{Role, bare_key};
use crate::tree::Node;
use crate::walk::{is_const, parameters};

/// What gives a value a name, so that others can say `typeof cart`.
const NAMED: [Kind; 5] = [
    Kind::VARIABLE_DECLARATION,
    Kind::FUNCTION_DECLARATION,
    Kind::CLASS_DECLARATION,
    Kind::PROPERTY_DECLARATION,
    Kind::PARAMETER,
];

/// The type of one of these is made from what stands in it.
const THROUGH: [Kind; 7] = [
    Kind::ARRAY_LITERAL_EXPRESSION,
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
}

/// How a key stands in a value.
#[derive(Clone, Copy)]
struct Way<'w> {
    file: &'w File,
    /// The entries of objects that lead to it, its own one first.
    entries: &'w [Node<'w>],
    /// So many functions on the way give back what stands in them.
    functions: usize,
    /// The two types from which the ones come that are compared now.
    from: Option<&'w Pair<'w>>,
    unseens: Option<&'w Unseens>,
}

/// Two types that are compared, and what is left of the way there.
struct Pair<'w> {
    one: &'w Type,
    other: &'w Type,
    way: Way<'w>,
}

impl<'w> Way<'w> {
    fn with(self, entries: &'w [Node<'w>], functions: usize) -> Self {
        Self {
            entries,
            functions,
            ..self
        }
    }

    /// Were these two compared before on this way? `interface Tree { [name: string]: Tree }` leads to itself.
    fn has(&self, one: &Type, other: &Type) -> bool {
        let left = |way: &Way| (way.entries.len(), way.functions);
        let mut above = successors(self.from, |pair| pair.way.from);
        above.any(|pair| pair.one == one && pair.other == other && left(&pair.way) == left(self))
    }
}

impl Checker<'_> {
    /// Everything that the key of this entry has to fit. None when it is certain that nothing asks for anything, as in
    /// `expect(cart).toEqual({ total: 1 });`. `expected`: what the compiler expects of the object itself. Without
    /// `unseens` nobody wants to know [`Fit::unseen`].
    pub fn fits(
        &self,
        file: &File,
        entry: Node,
        expected: Option<&Type>,
        unseens: Option<&Unseens>,
    ) -> Reply<Option<Vec<Fit>>> {
        // The compiler expects something of `...[{ total: 1 }]`, but it does not say so to the list in there.
        let mut is_expected = expected.is_some_and(|expected| !is_open(expected))
            || entry
                .above()
                .any(|outer| outer.kind() == Kind::SPREAD_ELEMENT);
        let (mut entries, mut functions) = (vec![entry], 0);
        let mut inner = entry.parent();
        let mut has_spread = spreads(inner) > 0;
        let mut found = Vec::new();
        let start = Way {
            file,
            entries: &[],
            functions,
            from: None,
            unseens,
        };
        loop {
            let mut outer = inner.parent();
            match outer.kind() {
                kind if THROUGH.contains(&kind) => {}
                Kind::SPREAD_ELEMENT => {
                    let way = start.with(&entries, functions);
                    found.push(self.wanted(outer, way));
                }
                Kind::AS_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION
                    if is_const(outer.child(Part::Type)) => {}
                // It gives back the object with its own type, whatever it asks for.
                Kind::SATISFIES_EXPRESSION => is_expected = true,
                Kind::ARROW_FUNCTION => functions += 1,
                Kind::RETURN_STATEMENT | Kind::YIELD_EXPRESSION => {
                    let function = outer.above().find(|at| is_function(*at));
                    outer = function.unwrap_or(outer.missing());
                    let is_own = outer.parent().kind() == Kind::OBJECT_LITERAL_EXPRESSION;
                    match outer.kind() {
                        Kind::ARROW_FUNCTION | Kind::FUNCTION_EXPRESSION => functions += 1,
                        Kind::METHOD_DECLARATION | Kind::GET_ACCESSOR if is_own => {
                            functions += usize::from(outer.kind() == Kind::METHOD_DECLARATION);
                            entries.push(outer);
                            outer = outer.parent();
                            // Nothing is expected of what a `get` gives back, but of the object around it.
                            is_expected = true;
                            let way = start.with(&entries, functions);
                            found.push(self.wanted(outer, way));
                        }
                        _ => break,
                    }
                }
                Kind::PROPERTY_ASSIGNMENT | Kind::JSX_ATTRIBUTE => {
                    entries.push(outer);
                    outer = outer.parent();
                }
                kind if SPREADS.contains(&kind) => {
                    outer = outer.parent();
                    is_expected = true;
                    has_spread |= entries.len() == 1 && spreads(outer) > 1;
                }
                // Nobody knows the function.
                kind if CALLS.contains(&kind) && !is_expected => break,
                Kind::CALL_EXPRESSION | Kind::NEW_EXPRESSION => {
                    let way = start.with(&entries, functions);
                    found.extend([self.taken(outer, inner, way), self.wanted(outer, way)]);
                }
                Kind::JSX_SELF_CLOSING_ELEMENT | Kind::JSX_OPENING_ELEMENT => {
                    let way = start.with(&entries, functions);
                    found.push(self.taken(outer, inner, way));
                    break;
                }
                _ => break,
            }
            inner = outer;
        }
        let found = all(found)?;
        if !found.is_empty() && found.iter().all(Option::is_none) {
            return Ok(None);
        }
        let mut found: Vec<_> = found.into_iter().flatten().flatten().collect();
        for fit in &mut found {
            fit.is_certain &= !has_spread;
        }
        Ok(Some(found))
    }

    /// What a call takes for this value, or a tag for its attributes. As the function was written the type still names its
    /// type parameters. None when it takes everything, and is the only form of the function.
    fn taken(&self, call: Node, value: Node, way: Way) -> Reply<Option<Vec<Fit>>> {
        let is_tag = value.kind() == Kind::JSX_ATTRIBUTES;
        let arguments: Vec<_> = call.child(Part::Arguments).children().collect();
        let position = match is_tag {
            true => Some(0),
            false => arguments.iter().position(|one| *one == value),
        };
        let nobody_knows = || Ok(Some(Vec::new()));
        let Some(position) = position else {
            return nobody_knows();
        };
        let Some(called) = self.called_at(way.file, call)? else {
            return nobody_knows();
        };
        // Behind `...carts` nobody knows which parameter gets the value.
        let mut before = arguments.iter().take(position + 1);
        let is_counted = before.all(|one| one.kind() != Kind::SPREAD_ELEMENT);
        if let Some(declared) = called.declaration.as_ref().filter(|_| is_counted) {
            let file = self.file_by(declared.file())?;
            let function = file.node(declared);
            if takes_everything(function, position) && self.forms(way.file, call)? == 1 {
                return Ok(None);
            }
        }
        let parameters = self.written_parameters(&called)?;
        let Some(parameter) = parameters.get(position).or(parameters.last()) else {
            return nobody_knows();
        };
        let given = match is_tag {
            true => self.expected_at(way.file, value),
            false => self.type_at(way.file, value),
        };
        let (Some(given), Some(taken)) = (given?, self.type_of(parameter)?) else {
            return nobody_knows();
        };
        let mut spreads = arguments
            .iter()
            .filter(|one| one.kind() == Kind::SPREAD_ELEMENT);
        let mut found = match spreads.next() == Some(&value) {
            true => self.taken_apart_from(&called, (value, position), way)?,
            false => Vec::new(),
        };
        if found.is_empty() {
            found = self.compared(&given, &taken, way)?;
        }
        if found.is_empty() {
            // `...carts: C[]`
            let parts = self.arguments(&taken)?;
            let parts = parts.iter().map(|part| self.compared(&given, part, way));
            found = all(parts)?.concat();
        }
        if found.is_empty() && is_counted && taken.flags.has(types::TYPE_PARAMETER) {
            // `...all: A`: the compiler makes a list of all values, and only a function beside them says what it has to be.
            let first = parameters.len() - 1;
            let at = position.checked_sub(first).filter(|_| called.has_rest());
            let beside = at.map(|at| self.taken_beside(way.file, call, &called, (&taken, at)));
            for (one, is_only) in beside.unwrap_or(Ok(Vec::new()))? {
                for mut fit in self.compared(&given, &one, way)? {
                    fit.is_certain &= is_only;
                    found.push(fit);
                }
            }
        }
        if found.iter().any(|fit| fit.is_certain) {
            // Another form of the function can take the object with every key.
            let is_only = self.forms(way.file, call)? == 1;
            for fit in &mut found {
                fit.is_certain &= is_only;
            }
        }
        Ok(Some(found))
    }

    /// `both(...([cart, tax] as const))`: each part of such a list goes to a parameter of its own. Nothing when the list can
    /// have any length.
    fn taken_apart_from(
        &self,
        called: &Signature,
        (list, first): (Node, usize),
        way: Way,
    ) -> Reply<Vec<Fit>> {
        let list = self.type_at(way.file, list.child(Part::Expression))?;
        let parts = list.map_or(Ok(None), |list| self.each_place(&list))?;
        let parts = (first..).zip(parts.into_iter().flatten());
        let written = called.written();
        let found =
            parts.map(|(place, part)| self.compared(&part, &self.taken_at(&written, place)?, way));
        Ok(all(found)?.concat())
    }

    /// `run<A extends unknown[]>(by: (...all: A) => void, ...all: A)`: what the function that is given as `by` takes at this
    /// place in `all`. Also for `show.call(shop, cart)`, where it is `this`. And has the function only one form?
    fn taken_beside(
        &self,
        file: &File,
        call: Node,
        called: &Signature,
        (all, at): (&Type, usize),
    ) -> Reply<Vec<(Type, bool)>> {
        let this = call.child(Part::Expression).child(Part::Expression);
        let this = self.written_this(called).map(|written| (written, this));
        let this = this.filter(|(_, value)| !value.is_missing());
        let values = call.child(Part::Arguments).children();
        let values = self.written_parameters(called)?.into_iter().zip(values);
        let mut found = Vec::new();
        for (parameter, value) in this.into_iter().chain(values) {
            let (written, given) = (self.type_of(&parameter)?, self.type_at(file, value)?);
            let Some((written, given)) = written.zip(given) else {
                continue;
            };
            for with_new in [false, true] {
                let written = self.signatures(&written, with_new)?.pop();
                let given = self.signatures(&given, with_new)?;
                // The compiler goes by the last form.
                if let Some((written, form)) = written.zip(given.last())
                    && let Some(first) = self.begins_with(&written, all)?
                {
                    found.push((self.taken_at(form, first + at)?, given.len() == 1));
                }
            }
        }
        Ok(found)
    }

    /// The number of the last parameter when it is `...all: A`. In `...all: [...A, ...B]` the `A` comes first, too.
    fn begins_with(&self, function: &Signature, all: &Type) -> Reply<Option<usize>> {
        let parameters = self.parameters(function)?;
        let last = parameters.last().filter(|_| function.has_rest());
        let Some(last) = last.map_or(Ok(None), |last| self.type_of(last))? else {
            return Ok(None);
        };
        let is_it = self.arguments(&last)?.first().unwrap_or(&last) == all;
        Ok(is_it.then_some(parameters.len() - 1))
    }

    /// So many forms has the function that is called here.
    fn forms(&self, file: &File, call: Node) -> Reply<usize> {
        let (name, with_new) = match call.kind() {
            Kind::CALL_EXPRESSION => (Part::Expression, &[false][..]),
            Kind::NEW_EXPRESSION => (Part::Expression, &[true][..]),
            _ => (Part::TagName, &[false, true][..]),
        };
        let Some(function) = self.type_at(file, call.child(name))? else {
            return Ok(0);
        };
        let forms = with_new.iter().map(|one| self.signatures(&function, *one));
        Ok(all(forms)?.concat().len())
    }

    /// What is expected of a value in which the object is. None when nobody gets it, as in `await save({ total: 1 });`.
    fn wanted(&self, value: Node, way: Way) -> Reply<Option<Vec<Fit>>> {
        let mut around = value.above().map(Node::kind);
        let outer = around.find(|kind| *kind != Kind::AWAIT_EXPRESSION);
        if outer == Some(Kind::EXPRESSION_STATEMENT) {
            return Ok(None);
        }
        let expected = self.expected_at(way.file, value)?;
        let Some(expected) = expected.filter(|expected| !is_open(expected)) else {
            return Ok(Some(Vec::new()));
        };
        match self.type_at(way.file, value)? {
            Some(made) => self.compared(&made, &expected, way).map(Some),
            None => Ok(Some(Vec::new())),
        }
    }

    /// Goes through two types side by side: `one` is made from the object, and has to fit the other one.
    fn compared(&self, one: &Type, other: &Type, way: Way) -> Reply<Vec<Fit>> {
        let made = [types::OBJECT, types::INTERSECTION, types::UNION];
        let is_made = made.iter().any(|kind| one.flags.has(*kind));
        if !is_made || is_open(other) || way.has(one, other) {
            return Ok(Vec::new());
        }
        let pair = Pair { one, other, way };
        let from = Some(&pair);
        let way = Way { from, ..way };
        if other.flags.has(types::TYPE_PARAMETER) {
            let Some(bound) = self.constraint(other)? else {
                return Ok(Vec::new());
            };
            let found = self.compared(one, &bound, way)?;
            if !found.is_empty() {
                return Ok(found);
            }
            // `...carts: P` with `P extends [Cart, Cart]`
            let mut parts = self.arguments(&bound)?;
            parts.retain(|part| !part.flags.has(types::TYPE_PARAMETER));
            let parts = parts.iter().map(|part| self.compared(one, part, way));
            return Ok(all(parts)?.concat());
        }
        if one.flags.has(types::UNION) {
            let mut parts = self.parts(one)?;
            // A list can have hundreds of objects, and the key stands in one of them.
            if let Some(entry) = way.entries.last()
                && let Some(own) = self.type_at(way.file, entry.parent())?
                && parts.iter().any(|part| part.shares_origin(&own))
            {
                parts.retain(|part| part.shares_origin(&own));
            }
            let parts = parts.iter().map(|part| self.compared(part, other, way));
            return Ok(all(parts)?.concat());
        }
        if other.flags.has(types::UNION) {
            return self.compared_with_parts(one, other, way);
        }
        if way.functions > 0 {
            let (made, expected) = (self.given_back(one), self.given_back(other));
            if let (Some(made), Some(expected)) = (made?, expected?) {
                let functions = way.functions - 1;
                return self.compared(&made, &expected, Way { functions, ..way });
            }
        }
        // `Cart[]`, `Promise<Cart>`, `[Cart, string]`
        let (made, expected) = (self.arguments(one)?, self.arguments(other)?);
        let pairs = made.iter().enumerate().filter_map(|(at, one)| {
            let other = expected.get(at).or(expected.last())?;
            Some(self.compared(one, other, way))
        });
        let found = all(pairs)?.concat();
        if !found.is_empty() {
            return Ok(found);
        }

        let Some((entry, inner)) = way.entries.split_last() else {
            return Ok(Vec::new());
        };
        let name = bare_key(*entry);
        let name = match Role::of(name) {
            // `{ [name]: cart }`
            Role::Name | Role::Value | Role::Told(_) => Cow::default(),
            _ => name.text(),
        };
        let (mine, theirs) = (self.property(one, &name), self.property(other, &name));
        let (mine, theirs) = (mine?, theirs?);
        let Some(mine) = mine else {
            // `Record<string, Cart>`, made from an object like that or from a list.
            let (made, expected) = (self.indexes(one)?, self.indexes(other)?);
            let through = |entries| {
                let way = Way { entries, ..way };
                let pairs = made.iter().flat_map(|one| {
                    let met = expected.iter().filter(|other| one.meets(other));
                    met.map(move |other| (&one.value_type, &other.value_type))
                });
                all(pairs.map(|(one, other)| self.compared(one, other, way)))
            };
            let found = through(way.entries)?.concat();
            return Ok(match found.is_empty() {
                true => through(inner)?.concat(),
                false => found,
            });
        };
        if inner.is_empty() {
            let fit = match theirs {
                Some(theirs) => self.fit(*entry, way, (one, mine), (other, theirs))?,
                None => None,
            };
            return Ok(fit.into_iter().collect());
        }
        let expected = match theirs {
            Some(theirs) => self.type_of(&theirs)?,
            // `[name: string]: Cart`
            None => self
                .indexes(other)?
                .into_iter()
                .next()
                .map(|index| index.value_type),
        };
        let entries = inner;
        match self.type_of(&mine)?.zip(expected) {
            Some((made, expected)) => self.compared(&made, &expected, Way { entries, ..way }),
            None => Ok(Vec::new()),
        }
    }

    /// The same with a union. Only the parts count that take the object, and all of them have to ask for the same
    /// property: `Cart | object` takes every key.
    fn compared_with_parts(&self, one: &Type, other: &Type, way: Way) -> Reply<Vec<Fit>> {
        let mut parts = self.parts(other)?;
        let is_nothing = |of: &Type| of.flags.has(types::UNDEFINED) || of.flags.has(types::NULL);
        parts.retain(|part| !is_nothing(part));
        if let [part] = &parts[..] {
            return self.compared(one, part, way);
        }
        let takes = parts.iter().map(|part| {
            // What stands for `C extends Cart` is not known, but it has to be a cart.
            let bound = match part.flags.has(types::TYPE_PARAMETER) {
                true => self.constraint(part)?,
                false => Some(part.clone()),
            };
            bound.map_or(Ok(true), |bound| self.is_assignable(one, &bound))
        });
        let takes = all(takes)?;
        let is_taken = takes.contains(&true);
        let takers = parts.iter().zip(takes);
        let takers = takers.filter(|(_, takes)| *takes || !is_taken);
        let found = all(takers.map(|(part, _)| self.compared(one, part, way)))?;
        let mut is_certain = is_taken;
        for fits in &found {
            is_certain &= !fits.is_empty() && fits.iter().all(|fit| fit.is_certain);
        }
        let mut found = found.concat();
        let declared = |fit: &Fit| fit.property.declarations.clone();
        is_certain &= found
            .windows(2)
            .all(|pair| declared(&pair[0]) == declared(&pair[1]));
        for fit in &mut found {
            fit.is_certain = is_certain;
        }
        Ok(found)
    }

    /// The key as the property `mine` of what is made from the object, and as `theirs` of what that has to fit.
    fn fit(
        &self,
        entry: Node,
        way: Way,
        (one, mine): (&Type, Symbol),
        (other, mut theirs): (&Type, Symbol),
    ) -> Reply<Option<Fit>> {
        let is_own = |declared: &Handle| is_beside(way.file, entry, declared);
        let unseen = match way.unseens.filter(|_| theirs.is_combined()) {
            Some(unseens) => unseens.why(*self, &theirs.name, other)?,
            None => None,
        };
        theirs.declarations.retain(|declared| !is_own(declared));
        let is_nothing = theirs.declarations.is_empty() && unseen.is_none();
        if !mine.declarations.iter().any(is_own) || is_nothing {
            return Ok(None);
        }
        let mut is_certain = mine.declarations.iter().all(is_own);
        if is_certain && theirs.flags.has(symbols::OPTIONAL) {
            // When everything can be missing, the compiler refuses an object that has nothing of it.
            let (own, all) = (self.properties(one), self.properties(other));
            let (own, all, indexes) = (own?, all?, self.indexes(other)?);
            let is_there = |name: &str| own.iter().any(|one| one.name == name);
            is_certain = indexes.is_empty()
                && all.iter().all(|one| {
                    one.flags.has(symbols::OPTIONAL)
                        && (one.name == theirs.name || !is_there(&one.name))
                });
        }
        Ok(Some(Fit {
            property: theirs,
            is_certain,
            unseen,
        }))
    }

    /// What a function gives back.
    pub fn given_back(&self, function: &Type) -> Reply<Option<Type>> {
        match self.signatures(function, false)?.first() {
            Some(form) => self.result(form),
            None => Ok(None),
        }
    }
}

/// All of them are asked at once.
fn all<T>(replies: impl IntoIterator<Item = Reply<T>>) -> Reply<Vec<T>> {
    let replies: Vec<_> = replies.into_iter().collect();
    replies.into_iter().collect()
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
    if key.parent().kind() != Kind::OBJECT_LITERAL_EXPRESSION {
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
