//! What a value has to fit although the compiler does not say so.
//!
//! In `{ cart?: object } & { [name: string]: Order }` it expects an `object` behind `cart`, and it refuses what is no order. And of
//! what a function gives back it only expects a `Cart` for `(() => Cart) | (() => Paid)` when every `Paid` is a cart as well, also
//! where only the second type can take the function. When both take something else, it expects nothing at all. Here is what is
//! certain in such places.

use std::iter::{once, successors};
use std::slice::from_ref;

use super::{each, giver, handed_on_by, holder, is_unsaid, with};
use crate::doubt::is_missing;
use crate::inferred::{all, is_open};
use crate::pinned::{Kind, Part};
use crate::program::{Checker, File, Reply, Type};
use crate::role::bare_key;
use crate::tree::Node;

/// From here on nothing outside is asked of a value.
const ENDS: [Kind; 2] = [Kind::EXPRESSION_STATEMENT, Kind::VARIABLE_DECLARATION];

impl Checker<'_> {
    /// All that this has to fit beside what the compiler says of it. A union can stand for several types that take it: it has to
    /// fit one of them, and nobody knows which one. So for the meaning of a key only what `is_certain` counts. Before everything
    /// is loaded nobody knows that, see [`has_more_around`](Self::has_more_around).
    pub fn more_at(&self, file: &File, node: Node, is_certain: bool) -> Reply<Vec<Type>> {
        let values = once(node).chain(told_around(node));
        if !self.has_everything() || !self.hides_any(file, values)? {
            return Ok(Vec::new());
        }
        let needed = self.needed(file, [node; 2])?.into_iter();
        let mut found = all(needed.map(|of| self.taking(of, file, node, true)))?.concat();
        if is_certain {
            found = all(found.iter().map(|of| self.common(of)))?.concat();
        }
        let said = self.said_at(file, node)?;
        found.retain(|of| Some(of) != said.as_ref());
        Ok(found)
    }

    /// Can a value have to fit more than the compiler says somewhere on the way from here outwards, also where a call takes it?
    pub fn has_more_around(&self, file: &File, node: Node) -> Reply<bool> {
        let values = once(node).chain(node.above());
        self.hides_any(
            file,
            values.take_while(|value| !ENDS.contains(&value.kind())),
        )
    }

    fn hides_any<'t>(&self, file: &File, values: impl Iterator<Item = Node<'t>>) -> Reply<bool> {
        for value in values {
            if self.hides_more(file, value)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Does the compiler compare the entry with this value with more than the type of its name, or can the function that gives it
    /// back have to give back something that the compiler does not say?
    fn hides_more(&self, file: &File, value: Node) -> Reply<bool> {
        let outer = giver(value.parent());
        let is_entry = [Kind::METHOD_DECLARATION, Kind::PROPERTY_ASSIGNMENT]
            .contains(&outer.kind())
            && outer.parent().kind() == Kind::OBJECT_LITERAL_EXPRESSION;
        let function = match outer.kind() {
            _ if is_entry => {
                let of = self.expected_at(file, outer.parent())?;
                let (Some(of), Some(name)) = (of, self.name_of_entry(file, outer)?) else {
                    return Ok(false);
                };
                for part in self.something(&of)? {
                    if !self.beside(&part, &name)?.is_empty() {
                        return Ok(true);
                    }
                }
                if outer.kind() != Kind::METHOD_DECLARATION {
                    return Ok(false);
                }
                let told = self.told_at(file, outer.parent())?;
                told.map_or(Ok(None), |of| self.in_object(&of, &name))?
            }
            Kind::ARROW_FUNCTION | Kind::FUNCTION_EXPRESSION => self.told_at(file, outer)?,
            _ => None,
        };
        let is_given_back = value.parent() != outer
            || value == outer.child(Part::Body) && value.kind() != Kind::BLOCK;
        let Some(function) = function.filter(|_| is_given_back) else {
            return Ok(false);
        };
        let parts = self.something(&function)?;
        let forms = all(parts.iter().map(|part| self.all_forms(part, false)))?.concat();
        let results = each(&forms, |form| self.result(form))?;
        let is_one = results.iter().all(|of| Some(of) == results.first());
        // `((name: string) => Cart) | ((id: number) => Cart)`: here it says nothing.
        Ok(!is_one || !results.is_empty() && self.said_at(file, value)?.is_none())
    }

    /// `cart` for `{ cart: 1 }`, and for `{ [Kind.Cart]: 1 }`. The key `[name]` can have every name.
    pub(super) fn name_of_entry(&self, file: &File, entry: Node) -> Reply<Option<String>> {
        let key = bare_key(entry);
        if key.parent() == entry {
            return Ok(Some(key.text().into_owned()));
        }
        let name = self.type_at(file, key)?;
        Ok(name.and_then(|name| self.one_name(&name)))
    }

    /// All that this has to fit, by the steps that the compiler takes: from the outermost one inwards. `value` stands there,
    /// perhaps as one side of a condition.
    fn needed(&self, file: &File, [node, value]: [Node; 2]) -> Reply<Vec<Type>> {
        if told_around(node).next().is_none() {
            return Ok(self.expected_of(file, node, true)?.of_itself());
        }
        let [part, outer] = holder(node);
        let name = bare_key(part).text();
        let by_name = |of: &Type| self.by_name(of, &name);
        let in_list = |of: &Type| Ok(Vec::from_iter(self.in_list(of, file, outer, node)?));
        let given_back = |of: &Type| {
            let results = each(&self.all_forms(of, false)?, |form| self.result(form))?;
            self.wanted_back([part, node], results)
        };
        match part.kind() {
            Kind::ARRAY_LITERAL_EXPRESSION => {
                let lists = self.needed(file, [outer; 2])?;
                self.asked_in(lists, file, [outer, value], in_list)
            }
            Kind::PROPERTY_ASSIGNMENT => {
                let objects = self.needed(file, [outer; 2])?;
                self.asked_in(objects, file, [outer, value], by_name)
            }
            Kind::METHOD_DECLARATION => {
                let objects = self.needed(file, [outer; 2])?;
                let methods = self.asked_in(objects, file, [outer, part], by_name)?;
                self.asked_in(methods, file, [part, value], given_back)
            }
            // Of `(() => ({ total: 1 }))()` it is said right away what has to come out of it.
            Kind::ARROW_FUNCTION | Kind::FUNCTION_EXPRESSION if outer != part => {
                let results = self.needed(file, [outer; 2])?;
                self.wanted_back([part, node], results)
            }
            Kind::ARROW_FUNCTION | Kind::FUNCTION_EXPRESSION => {
                let functions = self.needed(file, [outer; 2])?;
                self.asked_in(functions, file, [part, value], given_back)
            }
            // `{ sent: true, ...{ total: 1 } }`: the whole object has to fit it.
            Kind::SPREAD_ASSIGNMENT => self.needed(file, [outer; 2]),
            _ => self.needed(file, [outer, value]),
        }
    }

    /// `inner` stands in `value`, and that has to fit all of these. Of a union each part counts that can take the value: `inner`
    /// has to fit what one of them asks for.
    fn asked_in(
        &self,
        of: Vec<Type>,
        file: &File,
        [value, inner]: [Node; 2],
        asks: impl Fn(&Type) -> Reply<Vec<Type>>,
    ) -> Reply<Vec<Type>> {
        let own = self.type_at(file, value)?;
        let own = own.map_or(Ok(None), |own| self.widened(&own).map(Some))?;
        let takes = |part: &Type| match &own {
            Some(own) => self.is_assignable(own, part),
            None => Ok(true),
        };
        let mut found = Vec::new();
        for of in of {
            let takers = self.taking(of, file, value, true)?;
            let (mut asked, mut is_free) = (Vec::new(), false);
            for part in all(takers.iter().map(|of| self.something(of)))?.concat() {
                let asks = each(&asks(&part)?, |of| {
                    let parts = self.something(of)?;
                    match of.is_plain() || parts.iter().any(Type::takes_all) {
                        true => Ok(None),
                        false => self.either(&parts),
                    }
                })?;
                match asks.is_empty() {
                    // `() => void` takes a function with everything in there, a `string` takes no function.
                    true => is_free |= takes(&part)?,
                    false => asked.push(asks),
                }
            }
            if is_free {
                continue;
            }
            if asked.len() > 1 {
                // `1 | Order` and `2 | Order`: an object can only be the order.
                let asks = asked.iter().map(|part| {
                    let takers = part
                        .iter()
                        .map(|of| self.taking(of.clone(), file, inner, true));
                    Ok(all(takers)?.concat())
                });
                asked = all(asks)?;
            }
            let asked = self.one_of(asked, true)?;
            found = asked.iter().fold(found, |all, one| with(&all, one));
        }
        Ok(found)
    }

    /// What all parts of a union ask for: the `A` in `A & B | A & C`.
    fn common(&self, of: &Type) -> Reply<Vec<Type>> {
        let mut parts = all(self.something(of)?.iter().map(|part| self.each_of(part)))?;
        let mut found = parts.pop().unwrap_or_default();
        found.retain(|of| parts.iter().all(|other| other.contains(of)));
        Ok(found)
    }

    /// All that something behind this name has to fit: the property, and what each signature holds for it. The type is no union.
    pub(super) fn by_name(&self, of: &Type, name: &str) -> Reply<Vec<Type>> {
        let property = self.passed(of, name)?;
        let own = property.map_or(Ok(None), |property| self.type_of(&property))?;
        let found = Vec::from_iter(own.into_iter().chain(self.held_for(of, name)?));
        match found.is_empty() {
            // `{ [name in T]: Cart }`
            true => Ok(Vec::from_iter(self.in_object(of, name)?)),
            false => Ok(found),
        }
    }

    /// `{ cart?: object } & { [name: string]: Order }`: of what stands behind `cart` the compiler says only that it is an `object`. But
    /// it compares it with the order, too. This is all that it does not speak of. The type is no union.
    pub fn beside(&self, of: &Type, name: &str) -> Reply<Vec<Type>> {
        let mut held = self.held_for(of, name)?;
        // As long as something is missing, it can be anything.
        let is_known = self.has_everything();
        let is_lost = |of: &Type| !is_known && is_missing(of);
        held.retain(|of| !is_open(of) || is_lost(of));
        if held.is_empty() {
            return Ok(Vec::new());
        }
        let said = Vec::from_iter(self.in_object(of, name)?);
        let mut found = Vec::new();
        for one in held {
            // A `string` says nothing about an object, and what has to be a cart anyway can stand for `Cart | Order`, too.
            let has_members = !self.with_members(from_ref(&one))?.is_empty();
            let is_said = said.contains(&one) || self.is_fit_by(&one, &said)?;
            if !is_said && (has_members || is_lost(&one)) {
                found = with(&found, &one);
            }
        }
        Ok(found)
    }

    /// All that the signatures of a type hold for this name, by the parts of an intersection. The type is no union.
    pub fn held_for(&self, of: &Type, name: &str) -> Reply<Vec<Type>> {
        let parts = self.each_of(of)?;
        let mut found = Vec::new();
        for index in all(parts.iter().map(|part| self.indexes(part)))?.concat() {
            if self.holds_for(&index, name)? {
                found.push(index.value_type);
            }
        }
        Ok(found)
    }
}

/// The entries, functions and other values around this one, as far as the compiler says what it expects of them.
fn told_around<'t>(node: Node<'t>) -> impl Iterator<Item = Node<'t>> {
    successors(handed_on_by(&node), handed_on_by)
        .take_while(|outer| !is_unsaid(*outer) && outer.kind() != Kind::SATISFIES_EXPRESSION)
}
