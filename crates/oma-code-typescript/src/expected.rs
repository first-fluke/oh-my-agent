//! What is expected of an expression by what stands around it.
//!
//! The compiler says that, but not for what stands in a list that is spread. In
//! `const all: Cart[] = [...(is_full ? [{ total: 1 }] : [])]` it refuses the object as soon as its key has another name,
//! and yet it says that it expects nothing of it. The same holds for some keys, see [`is_unsaid`]. So from there the way goes
//! on here, by the same steps that the compiler takes everywhere else.

use std::iter::successors;

use crate::doubt::{is_function, is_inline, is_missing};
use crate::inferred::all;
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Reply, Type};
use crate::role::bare_key;
use crate::tree::Node;
use crate::walk::is_const;

/// What is expected of an expression can go for a part of it, too.
const WITHIN: [Kind; 11] = [
    Kind::ARRAY_LITERAL_EXPRESSION,
    Kind::AS_EXPRESSION,
    Kind::BINARY_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::NON_NULL_EXPRESSION,
    Kind::OBJECT_LITERAL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SPREAD_ASSIGNMENT,
    Kind::SPREAD_ELEMENT,
    Kind::TYPE_ASSERTION_EXPRESSION,
];

enum Expected {
    /// What the compiler says about it. That is all that counts.
    Told(Option<Type>),
    /// All of these. More than one behind a key like `[name]`, see [`behind_key`](Checker::behind_key).
    Itself(Vec<Type>),
    /// A list, and this of everything in it.
    ListOf(Vec<Type>),
}

impl Checker<'_> {
    /// The type that is expected of an expression. In a list that is spread, a function does not get to know what it takes:
    /// for that, [`said_at`](Self::said_at) has the word of the compiler.
    pub fn expected_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        let mut found = match self.expected_of(file, node)? {
            Expected::Told(said) => return Ok(said),
            Expected::Itself(found) => found,
            Expected::ListOf(_) => return Ok(None),
        };
        let own = found.len();
        found.extend(self.said_at(file, node)?);
        if found.len() > 1 {
            // Before everything is loaded, all parts of a union count, see [`taking`](Self::taking).
            let is_known = self.has_everything();
            let asks = |(at, of): (usize, &Type)| {
                // What has to be a `Cart` anyway can stand for `Cart | Order`, too. But the word of the compiler stays.
                let is_fit = is_known && at < own && self.is_fit_by(of, &found)?;
                // Beside `Cart` it says nothing that `object` or `unknown` takes everything.
                let parts = self.something(of)?;
                let members = all(parts.iter().map(|part| self.properties(part)))?;
                let is_free = match is_known {
                    true => members.iter().any(Vec::is_empty),
                    false => members.iter().all(Vec::is_empty),
                };
                Ok(!is_fit && !is_free)
            };
            let asks = all(found.iter().enumerate().map(asks))?;
            if asks.contains(&true) {
                let mut asks = asks.into_iter();
                found.retain(|_| asks.next() == Some(true));
            }
        }
        self.either(&found)
    }

    /// Is one of the types missing that this has to fit?
    pub fn is_partly_missing(&self, file: &File, node: Node) -> Reply<bool> {
        Ok(match self.expected_of(file, node)? {
            Expected::Itself(all) => all.iter().any(is_missing),
            _ => false,
        })
    }

    /// The word of the compiler about that, where it is all that counts.
    pub fn told_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        Ok(match self.expected_of(file, node)? {
            Expected::Told(said) => said,
            _ => None,
        })
    }

    /// `pair(...(isFull ? first : ([cart, order] as const)))`: each part of a tuple goes to a parameter of its own, and for
    /// one of several the compiler speaks only of the first parameter.
    fn is_one_of_tuples(&self, file: &File, node: Node) -> Reply<bool> {
        let is_list = node.parent().kind() == Kind::ARRAY_LITERAL_EXPRESSION;
        let value = match node.kind() == Kind::SPREAD_ELEMENT && !is_list {
            true => self.type_at(file, node.child(Part::Expression))?,
            false => None,
        };
        let several = value.filter(|value| value.flags.has(types::UNION));
        let parts = several.map_or(Ok(Vec::new()), |value| self.parts(&value))?;
        Ok(parts.iter().any(Type::is_tuple))
    }

    fn expected_of(&self, file: &File, node: Node) -> Reply<Expected> {
        let said = match self.is_one_of_tuples(file, node)? {
            true => None,
            false => self.said_at(file, node)?,
        };
        let part = giver(node.parent());
        let is_part =
            node.kind() == Kind::SPREAD_ELEMENT && part.kind() == Kind::ARRAY_LITERAL_EXPRESSION;
        if !is_part && !is_inside_of_one(node) {
            return Ok(Expected::Told(said));
        }
        let entries = [
            Kind::GET_ACCESSOR,
            Kind::METHOD_DECLARATION,
            Kind::PROPERTY_ASSIGNMENT,
            Kind::SPREAD_ASSIGNMENT,
        ];
        let outer = match entries.contains(&part.kind()) {
            true => part.parent(),
            false => called_in_place(part).unwrap_or(part),
        };
        let (is_told, expected) = match self.expected_of(file, outer)? {
            Expected::Told(said) => (true, Expected::Itself(Vec::from_iter(said))),
            own => (false, own),
        };
        let mut found = match (part.kind(), expected) {
            (Kind::SPREAD_ELEMENT, Expected::Itself(of)) => return Ok(Expected::ListOf(of)),
            (Kind::ARRAY_LITERAL_EXPRESSION, Expected::ListOf(of)) => of,
            (Kind::ARRAY_LITERAL_EXPRESSION, Expected::Itself(lists)) => {
                let in_list = |list: &Type| match self.in_list(list, file, outer, node)? {
                    // `carts.concat([...more])`: it has numbers, but the compiler does not know how to go through it.
                    None if is_part => self.in_object(list, "0"),
                    found => Ok(found),
                };
                each(&lists, in_list)?
            }
            (Kind::GET_ACCESSOR | Kind::PROPERTY_ASSIGNMENT, Expected::Itself(of)) => {
                all(of.into_iter().map(|of| self.behind_key(of, file, part)))?.concat()
            }
            (Kind::METHOD_DECLARATION, Expected::Itself(of)) => {
                let methods = all(of.into_iter().map(|of| self.behind_key(of, file, part)))?;
                self.wanted_back([part, node], self.results(&methods.concat())?)?
            }
            (Kind::ARROW_FUNCTION | Kind::FUNCTION_EXPRESSION, Expected::Itself(of)) => {
                // Of `(() => ({ total: 1 }))()` it is said right away what has to come out of it.
                let results = match outer == part {
                    true => self.results(&of)?,
                    false => of,
                };
                self.wanted_back([part, node], results)?
            }
            (_, Expected::Itself(of)) => of,
            (_, list) => return Ok(list),
        };
        // Inside of a type that it has told, the compiler also knows which part of a union it is.
        let is_known = is_told && !is_unsaid(part);
        if said.is_some() && (is_known || found.iter().all(|of| Some(of) == said.as_ref())) {
            return Ok(Expected::Told(said));
        }
        if node.kind() == Kind::OBJECT_LITERAL_EXPRESSION {
            found = all(found.into_iter().map(|of| self.taking(of, file, node)))?;
        }
        Ok(Expected::Itself(found))
    }

    /// What functions like these give back.
    fn results(&self, functions: &[Type]) -> Reply<Vec<Type>> {
        each(functions, |function| {
            let found = each(&self.something(function)?, |one| self.given_back(one))?;
            self.either(&found)
        })
    }

    /// What this value has to fit in a function that has to give back these: the value of a `return` or of a `yield`.
    fn wanted_back(&self, [function, value]: [Node; 2], results: Vec<Type>) -> Reply<Vec<Type>> {
        let has_star = |node: Node| !node.child(Part::AsteriskToken).is_missing();
        // Only `async` can stand in front of such a function.
        let is_plain = !has_star(function) && function.child(Part::Modifiers).is_missing();
        let by = value.parent();
        // `yield* carts`
        if is_plain || has_star(by) {
            return Ok(results);
        }
        // The cart in `Promise<Cart>` and in `Generator<Cart, Order>`. There the order is for the `return`.
        let place = usize::from(has_star(function) && by.kind() == Kind::RETURN_STATEMENT);
        each(&results, |result| {
            let inside = |one: &Type| Ok(self.arguments(one)?.get(place).cloned());
            self.either(&each(&self.something(result)?, inside)?)
        })
    }

    /// The parts of a union that can take this object: what stands in it says which ones. Before everything is loaded nobody
    /// knows that, and all of them count.
    fn taking(&self, of: Type, file: &File, object: Node) -> Reply<Type> {
        if !of.flags.has(types::UNION) || !self.has_everything() {
            return Ok(of);
        }
        let Some(own) = self.type_at(file, object)? else {
            return Ok(of);
        };
        let mut takers = Vec::new();
        for part in self.parts(&of)? {
            if self.is_assignable(&own, &part)? {
                takers.push(part);
            }
        }
        Ok(self.either(&takers)?.unwrap_or(of))
    }

    /// What stands in a type behind the key of this entry. All of that counts.
    fn behind_key(&self, of: Type, file: &File, entry: Node) -> Reply<Vec<Type>> {
        let (key, object) = (bare_key(entry), entry.parent());
        if key.parent() == entry || key.is_quoted() {
            return Ok(Vec::from_iter(self.in_object(&of, &key.text())?));
        }
        let (name, own) = (self.type_at(file, key)?, self.type_at(file, object)?);
        let (Some(name), Some(own)) = (name, own) else {
            return Ok(Vec::new());
        };
        let own = self.indexes(&own)?;
        let mut found = Vec::new();
        for part in self.something(&self.taking(of, file, object)?)? {
            // `{ [Kind.Cart]: { total: 1 } }`. What has to fit `A & B` has to fit each of them.
            if self.is_name(&name) {
                let each = match part.flags.has(types::INTERSECTION) {
                    true => self.parts(&part)?,
                    false => vec![part],
                };
                let each = each.iter().map(|of| self.in_object_by(of, &name));
                found.extend(all(each)?.into_iter().flatten());
                continue;
            }
            // `{ [name]: { total: 1 } }` can have every name. It has something like `[name: string]: Cart` itself, and the
            // compiler compares that with what the type says about all names, about numbers and so on.
            let mut met = self.indexes(&part)?;
            met.retain(|index| own.iter().any(|own| own.meets(index)));
            found.extend(met.into_iter().map(|index| index.value_type));
        }
        Ok(found)
    }
}

fn each(of: &[Type], ask: impl Fn(&Type) -> Reply<Option<Type>>) -> Reply<Vec<Type>> {
    Ok(all(of.iter().map(ask))?.into_iter().flatten().collect())
}

/// Does the compiler look into this without a word about all that it expects there? That is a list that is spread, and
/// `{ [name]: { total: 1 } }`, also when a method or a `get` has such a name.
pub fn is_unsaid(outer: Node) -> bool {
    let key = bare_key(outer);
    let is_value = key.parent() != outer && !key.is_quoted();
    match outer.kind() {
        Kind::PROPERTY_ASSIGNMENT => is_value,
        // A class can have them, too.
        Kind::GET_ACCESSOR | Kind::METHOD_DECLARATION => {
            is_value && outer.parent().kind() == Kind::OBJECT_LITERAL_EXPRESSION
        }
        kind => kind == Kind::SPREAD_ELEMENT,
    }
}

/// Does it stand in one of those, with nothing but other values around it there, or with functions that give it back?
fn is_inside_of_one(node: Node) -> bool {
    successors(handed_on_by(&node), handed_on_by).any(is_unsaid)
}

/// What hands on to this value what is expected of it.
fn handed_on_by<'t>(node: &Node<'t>) -> Option<Node<'t>> {
    let outer = giver(node.parent());
    let is_function = is_inline(outer) || outer.kind() == Kind::GET_ACCESSOR && is_unsaid(outer);
    // `(): Order => ({ total: 1 })` says by itself what it gives back.
    let gives = is_function && outer.child(Part::Type).is_missing();
    match gives {
        true => Some(called_in_place(outer).unwrap_or(outer)),
        false => (WITHIN.contains(&outer.kind()) && is_handed_on(*node)).then_some(outer),
    }
}

/// `(() => ({ total: 1 }))()`: the call.
fn called_in_place(function: Node) -> Option<Node> {
    let mut callee = function;
    while callee.parent().kind() == Kind::PARENTHESIZED_EXPRESSION {
        callee = callee.parent();
    }
    let call = callee.parent();
    let is_called = call.kind() == Kind::CALL_EXPRESSION && call.child(Part::Expression) == callee;
    (is_called && is_function(function)).then_some(call)
}

/// The function that a `return` or a `yield` belongs to.
fn giver(node: Node) -> Node {
    let mut functions = node.above().filter(|outer| is_function(*outer));
    match node.kind() {
        Kind::RETURN_STATEMENT | Kind::YIELD_EXPRESSION => functions.next().unwrap_or(node),
        _ => node,
    }
}

/// Is that what the expression around it can turn out to be?
fn is_handed_on(node: Node) -> bool {
    let outer = node.parent();
    match outer.kind() {
        Kind::BINARY_EXPRESSION => match outer.child(Part::OperatorToken).kind() {
            Kind::BAR_BAR_TOKEN | Kind::QUESTION_QUESTION_TOKEN => true,
            Kind::AMPERSAND_AMPERSAND_TOKEN | Kind::COMMA_TOKEN => outer.child(Part::Left) != node,
            _ => false,
        },
        Kind::CONDITIONAL_EXPRESSION => outer.child(Part::Condition) != node,
        // In `carts as Order[]` nothing from outside counts, and the compiler says so.
        Kind::AS_EXPRESSION | Kind::TYPE_ASSERTION_EXPRESSION => is_const(outer.child(Part::Type)),
        _ => true,
    }
}
