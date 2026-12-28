//! What is expected of an expression by what stands around it.
//!
//! The compiler says that, but not for what stands in a list that is spread. In
//! `const all: Cart[] = [...(is_full ? [{ total: 1 }] : [])]` it refuses the object as soon as its key has another name,
//! and yet it says that it expects nothing of it. So from there the way goes on here, by the same steps that the compiler
//! takes everywhere else.

use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Index, Reply, Type};
use crate::role::bare_key;
use crate::tree::Node;
use crate::walk::is_const;

/// What is expected of an expression can go for a part of it, too.
const WITHIN: [Kind; 10] = [
    Kind::ARRAY_LITERAL_EXPRESSION,
    Kind::AS_EXPRESSION,
    Kind::BINARY_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::NON_NULL_EXPRESSION,
    Kind::OBJECT_LITERAL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SPREAD_ASSIGNMENT,
    Kind::TYPE_ASSERTION_EXPRESSION,
];

enum Expected {
    Itself(Type),
    /// A list, and this of everything in it.
    ListOf(Type),
}

impl Checker<'_> {
    /// The type that is expected of an expression. In a list that is spread, a function does not get to know what it takes:
    /// for that, [`said_at`](Self::said_at) has the word of the compiler.
    pub fn expected_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        Ok(match self.expected_of(file, node)? {
            Some(Expected::Itself(type_)) => Some(type_),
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

    fn expected_of(&self, file: &File, node: Node) -> Reply<Option<Expected>> {
        let said = match self.is_one_of_tuples(file, node)? {
            true => None,
            false => self.said_at(file, node)?,
        };
        let part = node.parent();
        let is_part =
            node.kind() == Kind::SPREAD_ELEMENT && part.kind() == Kind::ARRAY_LITERAL_EXPRESSION;
        if said.is_some() || !is_part && !(is_spread(node) && is_handed_on(node)) {
            return Ok(said.map(Expected::Itself));
        }
        let entries = [Kind::PROPERTY_ASSIGNMENT, Kind::SPREAD_ASSIGNMENT];
        let outer = match entries.contains(&part.kind()) {
            true => part.parent(),
            false => part,
        };
        let Some(expected) = self.expected_of(file, outer)? else {
            return Ok(None);
        };
        let found = match (part.kind(), expected) {
            (Kind::SPREAD_ELEMENT, Expected::Itself(of)) => return Ok(Some(Expected::ListOf(of))),
            (Kind::ARRAY_LITERAL_EXPRESSION, Expected::ListOf(of)) => Some(of),
            (Kind::ARRAY_LITERAL_EXPRESSION, Expected::Itself(list)) => {
                match self.in_list(&list, file, outer, node)? {
                    // `carts.concat([...more])`: it has numbers, but the compiler does not know how to go through it.
                    None if is_part => self.in_object(&list, "0")?,
                    found => found,
                }
            }
            (Kind::PROPERTY_ASSIGNMENT, Expected::Itself(of)) => {
                self.behind_key(&of, file, part)?
            }
            (_, Expected::Itself(of)) => Some(of),
            (_, all) => return Ok(Some(all)),
        };
        let found = match found {
            Some(of) if node.kind() == Kind::OBJECT_LITERAL_EXPRESSION => {
                Some(self.taking(of, file, node)?)
            }
            found => found,
        };
        Ok(found.map(Expected::Itself))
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

    /// What stands in a type behind the key of this entry.
    fn behind_key(&self, of: &Type, file: &File, entry: Node) -> Reply<Option<Type>> {
        let key = bare_key(entry);
        if key.parent() == entry || key.is_quoted() {
            return self.in_object(of, &key.text());
        }
        let (name, own) = (
            self.type_at(file, key)?,
            self.type_at(file, entry.parent())?,
        );
        let (Some(name), Some(own)) = (name, own) else {
            return Ok(None);
        };
        let own = self.indexes(&own)?;
        let parts = match of.flags.has(types::UNION) {
            true => self.parts(of)?,
            false => vec![of.clone()],
        };
        let mut found = Vec::new();
        for part in &parts {
            // `{ [Kind.Cart]: { total: 1 } }`
            if self.is_name(&name) {
                found.extend(self.in_object_by(part, &name)?);
                continue;
            }
            // `{ [name]: { total: 1 } }` can have every name. It has something like `[name: string]: Cart` itself, and the
            // compiler compares that with what the type says about all names, about numbers and so on.
            let mut met = self.indexes(part)?;
            met.retain(|index| own.iter().any(|own| own.meets(index)));
            let is_text = |index: &Index| index.key_type.flags.has(types::STRING);
            // What holds for all names says no more than the others.
            if !met.iter().all(is_text) {
                met.retain(|index| !is_text(index));
            }
            found.extend(met.into_iter().map(|index| index.value_type));
        }
        self.either(&found)
    }
}

/// Does it stand in a list that is spread?
fn is_spread(node: Node) -> bool {
    let mut above = node.above().map(Node::kind);
    above.find(|kind| !WITHIN.contains(kind)) == Some(Kind::SPREAD_ELEMENT)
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
