//! Values from which the compiler makes one type: `[cart, order]`, `ok ? cart : order`.
//!
//! It drops the type of a value that says nothing new, and for that it compares them.

use super::forms::returned;
use super::{JOINING, Look, plain};
use crate::pinned::{Kind, Part, types};
use crate::program::{Reply, Type};
use crate::role::{Role, key, spelled};
use crate::tree::Node;
use crate::walk::guards::field;
use crate::walk::{Lack, Step};

impl<'l> Look<'l, '_> {
    /// Several values can make the type of this node. Has the compiler to compare them?
    pub fn join(&mut self, node: Node<'l>) {
        let values = self.values(node);
        let others = values.iter().filter(|value| !is_bare(**value));
        let has_several = match others.count() {
            0 => false,
            // The other one is what the pattern takes.
            _ if node.kind() == Kind::BINDING_ELEMENT => true,
            1 if is_alone(node, values.len()) => false,
            _ => !values.iter().all(|value| is_constant(*value)),
        };
        if has_several || is_spread_over(node) {
            self.go(Step::Joined, node);
        }
    }

    /// The values that make the type of a node.
    pub fn values(&self, node: Node<'l>) -> Vec<Node<'l>> {
        let assigned = |way: &str| {
            let values = self.file.guards().assigned(way).iter();
            values.map(|value| self.file.tree.node(*value)).collect()
        };
        let name = node.child(Part::Name);
        let mut values: Vec<_> = match node.kind() {
            Kind::ARRAY_LITERAL_EXPRESSION => node.children().collect(),
            // What stands behind the `?` and behind the `:`.
            Kind::CONDITIONAL_EXPRESSION => node.children().skip(2).step_by(2).collect(),
            Kind::BINARY_EXPRESSION => {
                let operator = node.child(Part::OperatorToken).kind();
                let sides = [Part::Left, Part::Right].map(|side| node.child(side));
                sides
                    .into_iter()
                    .filter(|_| JOINING.contains(&operator))
                    .collect()
            }
            // `{ [first]: cart, [second]: order }`
            Kind::OBJECT_LITERAL_EXPRESSION => {
                let is_computed = |one: &Node| key(*one).kind() == Kind::COMPUTED_PROPERTY_NAME;
                let computed = node.children().filter(is_computed);
                computed.map(|one| one.child(Part::Initializer)).collect()
            }
            Kind::BLOCK => returned(node),
            // `{ cart = order }`
            Kind::BINDING_ELEMENT => vec![node.child(Part::Initializer)],
            Kind::PROPERTY_DECLARATION => field(node).map_or(Vec::new(), |way| assigned(&way)),
            _ => assigned(&name.text()),
        };
        values.retain(|value| !value.is_missing());
        values
    }

    pub fn joined(&mut self, node: Node<'l>) -> Reply<()> {
        self.seen.is_typed = true;
        let values = self.values(node);
        let mut others = values.iter().filter(|value| !is_bare(**value));
        if let (Some(only), None) = (others.next(), others.next())
            && node.kind() != Kind::BINDING_ELEMENT
            && !is_spread_over(node)
        {
            // `ok ? cart : null`: only when the cart is a union by itself the compiler can drop something.
            let only = self.checker.type_at(self.file, *only)?;
            if self.checker.with_members(only.as_slice())?.len() < 2 {
                return Ok(());
            }
        }
        // All of them are asked at once.
        let types = values
            .iter()
            .map(|value| self.checker.type_at(self.file, *value));
        let (types, whole): (Vec<_>, _) = (types.collect(), self.whole(node));
        let mut all = Vec::new();
        for type_ in types {
            all.extend(type_?);
        }
        match node.kind() {
            Kind::OBJECT_LITERAL_EXPRESSION if is_spread_over(node) => self.spread(node)?,
            Kind::BINDING_ELEMENT => {
                let taken = self.checker.type_at(self.file, node.parent())?;
                for property in self.checker.declared_in(taken, &spelled(node))? {
                    all.extend(self.checker.type_of(&property)?);
                }
            }
            _ => {}
        }
        self.dropped(&all, &whole?, &values)
    }

    /// Goes on when the compiler has dropped one of these types from the whole: then it has compared them.
    pub fn dropped(&mut self, all: &[Type], whole: &[Type], values: &[Node<'l>]) -> Reply<()> {
        if all.iter().any(|one| one.flags.has(types::ANY)) {
            // Then the whole is `any`, too, and that shows.
            return Ok(());
        }
        let (all, whole) = (
            self.checker.with_members(all),
            self.checker.with_members(whole),
        );
        let (mut all, whole) = (all?, whole?);
        let gone: Vec<_> = all
            .iter()
            .filter(|one| !whole.contains(one))
            .cloned()
            .collect();
        if gone.is_empty() {
            return Ok(());
        }
        let kept = if whole.is_empty() { &all } else { &whole };
        match self.checker.alike(&gone, kept)? {
            Some(alike) => self.seen.ordered.extend(alike),
            None => self.seen.lacks.push(Lack::Unknown),
        }
        all.extend(whole);
        self.compare(vec![[all.clone(), all]], values);
        Ok(())
    }

    /// What the compiler has made of all values. Nothing when no expression says it.
    fn whole(&self, node: Node<'l>) -> Reply<Vec<Type>> {
        let at = match node.kind() {
            Kind::VARIABLE_DECLARATION | Kind::PROPERTY_DECLARATION => return Ok(Vec::new()),
            Kind::BINDING_ELEMENT => node.child(Part::Name),
            Kind::BLOCK => node.parent(),
            _ => node,
        };
        let Some(whole) = self.checker.type_at(self.file, at)? else {
            return Ok(Vec::new());
        };
        match node.kind() {
            Kind::ARRAY_LITERAL_EXPRESSION => self.checker.arguments(&whole),
            Kind::OBJECT_LITERAL_EXPRESSION => {
                let indexes = self.checker.indexes(&whole)?.into_iter();
                Ok(indexes.map(|one| one.value_type).collect())
            }
            Kind::BLOCK => {
                let functions = self.checker.signatures(&whole, false)?;
                let results = functions.iter().map(|one| self.checker.result(one));
                let results: Vec<_> = results.collect();
                // That of a getter is the type itself.
                let mut all = vec![whole];
                for result in results {
                    all.extend(result?);
                }
                // `Promise<Cart>` for an asynchronous function, `Generator<Cart>` for one that yields.
                let inner = all.iter().map(|one| self.checker.arguments(one));
                let inner: Vec<_> = inner.collect();
                for inner in inner {
                    all.extend(inner?);
                }
                Ok(all)
            }
            _ => Ok(vec![whole]),
        }
    }

    /// `{ ...cart, ...order }`: what an order need not have has the type of both.
    fn spread(&mut self, object: Node<'l>) -> Reply<()> {
        let whole = self.checker.type_at(self.file, object)?;
        let whole = self.checker.with_members(whole.as_slice())?;
        let mut mixed = Vec::new();
        for properties in whole.iter().map(|one| self.checker.properties(one)) {
            let properties = properties?.into_iter();
            mixed.extend(properties.filter(|one| one.declarations.len() > 1));
        }
        if mixed.is_empty() {
            return Ok(());
        }
        let (mut spread, mut own) = (Vec::new(), Vec::new());
        for one in object.children() {
            match one.kind() {
                Kind::SPREAD_ASSIGNMENT => {
                    let from = one.children().next().unwrap_or(one);
                    spread.extend(self.checker.type_at(self.file, from)?);
                }
                _ => own.push(one),
            }
        }
        for property in &mixed {
            let mut all = Vec::new();
            for one in &spread {
                for from in self
                    .checker
                    .declared_in(Some(one.clone()), &property.name)?
                {
                    all.extend(self.checker.type_of(&from)?);
                }
            }
            for one in own.iter().filter(|one| spelled(**one) == property.name) {
                all.extend(self.checker.type_at(self.file, key(*one))?);
            }
            let whole = self.checker.type_of(property)?;
            self.dropped(&all, whole.as_slice(), &[object])?;
        }
        Ok(())
    }
}

/// `{ ...cart, ...order }`, `{ total: 1, ...cart }`
fn is_spread_over(object: Node) -> bool {
    let mut behind = object.children().skip(1);
    object.kind() == Kind::OBJECT_LITERAL_EXPRESSION
        && behind.any(|one| one.kind() == Kind::SPREAD_ASSIGNMENT)
}

/// Can nothing else come out than the only one of so many values that has members? A block can also end without
/// a value.
fn is_alone(node: Node, count: usize) -> bool {
    match node.kind() {
        Kind::VARIABLE_DECLARATION | Kind::PROPERTY_DECLARATION => false,
        Kind::BLOCK => {
            let last = node.children().last();
            let ends_with_it = last.is_some_and(|last| last.kind() == Kind::RETURN_STATEMENT);
            ends_with_it && returned(node).len() == 1
        }
        _ => count == 1,
    }
}

/// Has this value no members that something else could have, too? `null`, `1`, `[]`.
fn is_bare(value: Node) -> bool {
    let value = plain(value);
    let words = [Kind::IDENTIFIER, Kind::THIS_KEYWORD, Kind::SUPER_KEYWORD];
    let is_word = words.contains(&value.kind()) && value.text() != "undefined";
    value.children().next().is_none() && !is_word
}

/// Does the type of this value depend on nothing else, as that of `{ total: 1 }`?
fn is_constant(value: Node) -> bool {
    let mut parts = std::iter::once(value).chain(value.below());
    parts.all(|part| match part.kind() {
        Kind::IDENTIFIER => Role::of(part) != Role::Name || part.text() == "undefined",
        Kind::SHORTHAND_PROPERTY_ASSIGNMENT | Kind::THIS_KEYWORD | Kind::SUPER_KEYWORD => false,
        _ => true,
    })
}
