//! Which part of a union is a value?
//!
//! Behind `if (cart.kind === FULL)` and behind `cart = load()` the compiler leaves out each part that does not go
//! with the other side. When it does not know a type there, it leaves out none, and when it does not know what a
//! type extends, it can leave out one too many. It says neither.

use std::slice;

use super::{Look, is_single, plain};
use crate::pinned::{Kind, Part, types};
use crate::program::{Reply, Type};
use crate::tree::Node;
use crate::walk::compare::is_known;
use crate::walk::guards::{ASSIGNING, By, Test, asserting, is_assigning, root, way};
use crate::walk::{Choice, Lack, Step, guards};

impl<'l> Look<'l, '_> {
    /// Goes on at a value when something in front of it can say which part of a union it is.
    pub fn pick(&mut self, value: Node<'l>) {
        let is_picked = |way: String| {
            let mut picking = self.file.guards().picking(&way, value.end() - 1);
            picking.next().is_some()
        };
        if way(value).is_some_and(is_picked) {
            self.go(Step::Picked, value);
        }
    }

    pub fn picked(&mut self, value: Node<'l>) -> Reply<()> {
        self.seen.is_typed = true;
        let Some(way) = way(value) else {
            return Ok(());
        };
        let declared = match self.symbol(plain(value))? {
            Some(symbol) => self.checker.type_of(&symbol)?,
            None => None,
        };
        // `let cart; cart = load();`: here it has the types of what is assigned to it.
        let is_any = |type_: &Type| type_.flags.has(types::ANY);
        let is_untold = declared.as_ref().is_some_and(is_any);
        let declared = match declared.filter(|_| !is_untold) {
            Some(declared) => Some(declared),
            None => self.checker.type_at(self.file, value)?,
        };
        let is_union = self.is_union(declared.as_ref())?;
        let (guards, tree) = (self.file.guards(), &self.file.tree);
        let mut tests: Vec<_> = guards.picking(&way, value.end() - 1).collect();
        tests.retain(|test| is_union || guards.is_told(tree, test, &way));
        if tests.is_empty() {
            return Ok(());
        }
        let variable = self.variable(root(value))?;
        let tests = self.same(tests.iter().collect(), variable.as_ref())?;
        // All of them are asked at once.
        let looks = tests.into_iter().map(|test| {
            let is_new = is_untold && is_assigning(tree.node(test.node));
            if is_new || self.picked_by(test, &way, value, declared.as_ref())? {
                self.ends(test, value, variable.as_ref());
            }
            Ok(())
        });
        let looks: Vec<_> = looks.collect();
        looks.into_iter().collect()
    }

    fn is_union(&self, type_: Option<&Type>) -> Reply<bool> {
        let parts = type_.map(|type_| self.checker.with_members(slice::from_ref(type_)));
        Ok(parts.transpose()?.is_some_and(|parts| parts.len() > 1))
    }

    /// The union of which a test picks a part. A test in front of it can have made another one of the value than that
    /// which is declared: `isCase(cart) && cart.kind === FULL`.
    fn union(
        &self,
        test: &Test,
        way: &str,
        value: Node<'l>,
        declared: Option<&Type>,
    ) -> Reply<Option<Type>> {
        let tree = &self.file.tree;
        let mut types = Vec::new();
        if self.file.guards().is_told(tree, test, way) {
            // Both are asked at once.
            let places = [test.value(tree, way), value];
            for found in places.map(|place| self.checker.type_at(self.file, place)) {
                types.extend(found?);
            }
        }
        for one in types.into_iter().chain(declared.cloned()) {
            if self.is_union(Some(&one))? {
                return Ok(Some(one));
            }
        }
        Ok(None)
    }

    /// Goes on at what decides which parts of a union go with a test, or with what is assigned. Does it say anything
    /// about them? `way`: the one to this value. `declared`: what the value is without a test.
    pub fn picked_by(
        &mut self,
        test: &Test,
        way: &str,
        value: Node<'l>,
        declared: Option<&Type>,
    ) -> Reply<bool> {
        let by = self.file.tree.node(test.node);
        let Some(whole) = self.union(test, way, value, declared)? else {
            // As soon as somebody knows what the tests in front of it say, it can have parts.
            for other in self.file.guards().about(way, by.begin()) {
                self.by_test(other, way);
            }
            return Ok(false);
        };
        // `ok(cart.kind === FULL);`
        let conditions = self.file.guards().conditions(&self.file.tree, by);
        for call in conditions.into_iter().filter_map(asserting) {
            self.by(call, By::Given);
        }
        let (outer, left) = (by.parent(), by.child(Part::Left));
        let is_whole = |side: Node| guards::way(side).is_some_and(|one| one == way);
        let is_in =
            |kinds: &[Kind]| kinds.contains(&outer.kind()) && outer.child(Part::Expression) == by;
        let is_assigned = ASSIGNING.contains(&by.child(Part::OperatorToken).kind());
        let sides = match by.kind() {
            // `switch (cart.kind) { case FULL: … }`
            _ if is_in(&[Kind::CASE_CLAUSE]) => {
                vec![outer.parent().parent().child(Part::Expression), by]
            }
            // `for (cart of carts)`, `[cart] = carts`
            _ if is_in(&[Kind::FOR_OF_STATEMENT, Kind::FOR_IN_STATEMENT])
                || is_assigned && !is_whole(left) =>
            {
                self.seen.lacks.push(Lack::Unknown);
                return Ok(true);
            }
            // `check(cart.kind);`: also the type of `kind` in each part decides.
            Kind::CALL_EXPRESSION => {
                self.by(by, By::Given);
                self.given(by, by.missing());
                return Ok(true);
            }
            Kind::VARIABLE_DECLARATION => vec![by.child(Part::Initializer), by.child(Part::Name)],
            Kind::BINARY_EXPRESSION => vec![by.child(Part::Right), left],
            // `if (cart.error)`
            _ => vec![by],
        };
        let sides: Vec<_> = sides.into_iter().map(plain).collect();
        let member = |side: Node<'l>| {
            // Also in `typeof cart.kind`.
            let mut inner = [side, plain(side.child(Part::Expression))].into_iter();
            inner.find(|side| is_whole(side.child(Part::Expression)))
        };
        if let Some(member) = sides.iter().copied().find_map(member) {
            // `cart.id === other.id` says nothing about the cart when both parts have the same.
            let name = member.child(Part::Name).text();
            let found = self.checker.declared_in(Some(whole.clone()), &name)?;
            if is_single(&found) && self.is_shared_in(&whole, &name)? {
                return Ok(false);
            }
        }
        let types = sides.iter().map(|side| match is_whole(*side) {
            true => Ok(Some(whole.clone())),
            false => self.checker.type_at(self.file, *side),
        });
        let types: Vec<_> = types.collect();
        // Also a type that is known can be a wrong one: `keyof Cart` is any name when nobody knows the cart.
        self.choose(Choice::Here);
        let mut known = Vec::new();
        for (side, type_) in sides.iter().zip(types) {
            let type_ = type_?;
            if !is_known(type_.as_ref()) {
                self.seen.guess();
            }
            if !is_whole(*side) {
                self.names(*side);
            }
            known.push(Vec::from_iter(type_));
        }
        self.based(&known.concat())?;
        if let Ok(known) = <[_; 2]>::try_from(known) {
            self.compare(vec![known], &sides);
        }
        Ok(true)
    }

    /// Goes on at what these types extend.
    pub(super) fn based(&mut self, all: &[Type]) -> Reply<()> {
        let all = self.checker.with_members(all)?;
        let symbols = all.iter().map(|one| self.checker.symbol_of(one));
        let symbols: Vec<_> = symbols.collect();
        for symbol in symbols {
            for one in symbol?.into_iter().flat_map(|symbol| symbol.declarations) {
                let has_bases = [
                    Kind::CLASS_DECLARATION,
                    Kind::CLASS_EXPRESSION,
                    Kind::INTERFACE_DECLARATION,
                ];
                if has_bases.contains(&one.kind()) && !self.checker.is_library(one.file()) {
                    self.seen.next.push(Step::Based(one));
                }
            }
        }
        Ok(())
    }
}
