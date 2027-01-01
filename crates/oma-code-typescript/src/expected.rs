//! What is expected of an expression by what stands around it.
//!
//! The compiler says that, but not for what stands in a list that is spread. In
//! `const all: Cart[] = [...(is_full ? [{ total: 1 }] : [])]` it refuses the object as soon as its key has another name,
//! and yet it says that it expects nothing of it. The same holds for some keys and for a `get`, and in front of `satisfies` it only
//! speaks of the type there, see [`is_unsaid`]. So from there the way goes on here, by the same steps that the compiler takes
//! everywhere else.

mod more;

use std::iter::successors;

use crate::doubt::{is_expression, is_function, is_inline, is_missing};
use crate::inferred::all;
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Reply, Type};
use crate::role::bare_key;
use crate::tree::Node;
use crate::walk::is_const;

/// When a value has to fit more unions at once than that, each part of them counts.
const MOST_ASKED: usize = 100;

/// What is expected of an expression can go for a part of it, too.
const WITHIN: [Kind; 12] = [
    Kind::ARRAY_LITERAL_EXPRESSION,
    Kind::AS_EXPRESSION,
    Kind::BINARY_EXPRESSION,
    Kind::CONDITIONAL_EXPRESSION,
    Kind::NON_NULL_EXPRESSION,
    Kind::OBJECT_LITERAL_EXPRESSION,
    Kind::PARENTHESIZED_EXPRESSION,
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SATISFIES_EXPRESSION,
    Kind::SPREAD_ASSIGNMENT,
    Kind::SPREAD_ELEMENT,
    Kind::TYPE_ASSERTION_EXPRESSION,
];

enum Expected {
    /// What the compiler says about it. That is all that counts.
    Told(Option<Type>),
    Found {
        /// All of these. More than one behind a key like `[name]`, see [`behind_key`](Checker::behind_key), and in front of
        /// `satisfies`.
        itself: Vec<Type>,
        /// A list, and all of these of everything in it.
        in_list: Vec<Type>,
    },
}

impl Expected {
    /// All types that the value itself has to fit.
    fn of_itself(self) -> Vec<Type> {
        match self {
            Self::Told(said) => Vec::from_iter(said),
            Self::Found { itself, .. } => itself,
        }
    }
}

impl Checker<'_> {
    /// The type that is expected of an expression. In a list that is spread, a function does not get to know what it takes:
    /// for that, [`said_at`](Self::said_at) has the word of the compiler.
    pub fn expected_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        let mut found = match self.expected_of(file, node, false)? {
            Expected::Told(said) => return Ok(said),
            Expected::Found { itself, .. } => itself,
        };
        let own = found.len();
        // For `[name]` the compiler only speaks of the cart in `{ [name: string]: Cart } | { [id: number]: Order }`. Its own
        // search goes by that.
        found.extend(self.said_at(file, node)?);
        self.sift(&mut found, own, file, node, false)?;
        self.either(&found)
    }

    /// All types that are expected of an expression, each on its own: it is certain that it has to fit each of them. Only for
    /// a whole project.
    pub fn each_expected_at(&self, file: &File, node: Node) -> Reply<Vec<Type>> {
        let mut found = self.expected_of(file, node, true)?.of_itself();
        found.extend(self.more_at(file, node, false)?);
        let own = found.len();
        self.sift(&mut found, own, file, node, true)?;
        Ok(found)
    }

    /// Leaves out what asks for nothing beside the others. `own`: so many of them do not come from the compiler.
    fn sift(
        &self,
        found: &mut Vec<Type>,
        own: usize,
        file: &File,
        node: Node,
        is_each: bool,
    ) -> Reply<()> {
        if found.len() < 2 {
            return Ok(());
        }
        // Before everything is loaded, all parts of a union count, see [`taking`](Self::taking).
        let is_known = self.has_everything();
        let value = self.compared(file, node)?;
        let takes = |of: &Type| match &value {
            Some(value) => self.is_assignable(value, of),
            None => Ok(true),
        };
        let takes_all = |part: &Type| {
            // A function says nothing about the keys of an object, but of what a call gives back all that stands in it counts.
            let is_empty =
                !self.has_properties(part)? && !(is_each && self.has_signatures(part)?);
            match is_known && is_empty {
                // `void` has no members either, but it does not take an object.
                true => takes(part),
                false => Ok(is_empty),
            }
        };
        // `Cart[] & Order[]` takes an object with a key that neither of them has, and `Cart[]` alone does not.
        let is_taken = is_known && all(found.iter().map(takes))?.contains(&true);
        let asks = |(at, of): (usize, &Type)| {
            // What has to be a `Cart` anyway can stand for `Cart | Order`, too. But what the compiler says of an object stays.
            let is_fit = is_taken && at < own && self.is_fit_by(of, found)?;
            // Beside `Cart` it says nothing that `object` or `unknown` takes everything.
            let parts = all(self.something(of)?.iter().map(takes_all))?;
            let is_free = match is_known {
                true => parts.contains(&true),
                false => !parts.contains(&false),
            };
            Ok(!is_fit && !is_free)
        };
        let asks = all(found.iter().enumerate().map(asks))?;
        if asks.contains(&true) {
            let mut asks = asks.into_iter();
            found.retain(|_| asks.next() == Some(true));
        }
        Ok(())
    }

    /// Is one of the types missing that this has to fit?
    pub fn is_partly_missing(&self, file: &File, node: Node) -> Reply<bool> {
        Ok(match self.expected_of(file, node, false)? {
            Expected::Found { itself, .. } => itself.iter().any(is_missing),
            Expected::Told(_) => false,
        })
    }

    /// `const shop: Shop = { cart: same({ total: 1 }) };`: does this value stand in something that goes where nobody finds the type?
    pub fn is_lost_around(&self, file: &File, node: Node) -> Reply<bool> {
        let around = successors(handed_on_by(&node), handed_on_by);
        let around = around.filter(|outer| is_expression(*outer));
        let said = all(around.map(|outer| self.said_at(file, outer)))?;
        Ok(said.iter().flatten().any(is_missing))
    }

    /// The word of the compiler about that, where it is all that counts.
    pub fn told_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        Ok(match self.expected_of(file, node, false)? {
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

    /// `is_each`: see [`each_expected_at`](Self::each_expected_at).
    fn expected_of(&self, file: &File, node: Node, is_each: bool) -> Reply<Expected> {
        let said = match self.is_one_of_tuples(file, node)? {
            true => None,
            false => self.said_at(file, node)?,
        };
        let [part, outer] = holder(node);
        let is_part =
            node.kind() == Kind::SPREAD_ELEMENT && part.kind() == Kind::ARRAY_LITERAL_EXPRESSION;
        if !is_part && !is_inside_of_one(node) {
            return Ok(Expected::Told(said));
        }
        let (of, in_list) = match self.expected_of(file, outer, is_each)? {
            // Inside of a type that it has told, the compiler also knows which part of a union it is.
            Expected::Told(_) if said.is_some() && !is_unsaid(part) => {
                return Ok(Expected::Told(said));
            }
            Expected::Told(told) => {
                let more = self.more_at(file, outer, false)?;
                ([Vec::from_iter(told), more].concat(), Vec::new())
            }
            Expected::Found { itself, in_list } => (itself, in_list),
        };
        let behind_key = |of: Vec<Type>| {
            let of = of.into_iter();
            Ok(all(of.map(|of| self.behind_key(of, file, part, is_each)))?.concat())
        };
        let (mut found, in_list) = match part.kind() {
            Kind::SPREAD_ELEMENT => (Vec::new(), of),
            Kind::ARRAY_LITERAL_EXPRESSION => {
                let within = |list: &Type| match self.in_list(list, file, outer, node)? {
                    // `carts.concat([...more])`: it has numbers, but the compiler does not know how to go through it.
                    None if is_part => self.in_object(list, "0"),
                    found => Ok(found),
                };
                ([each(&of, within)?, in_list].concat(), Vec::new())
            }
            Kind::GET_ACCESSOR | Kind::PROPERTY_ASSIGNMENT => (behind_key(of)?, Vec::new()),
            Kind::METHOD_DECLARATION => {
                let results = self.results(behind_key(of)?, file, part, is_each)?;
                (self.wanted_back([part, node], results)?, Vec::new())
            }
            Kind::ARROW_FUNCTION | Kind::FUNCTION_EXPRESSION => {
                // Of `(() => ({ total: 1 }))()` it is said right away what has to come out of it.
                let results = match outer == part {
                    true => self.results(of, file, part, is_each)?,
                    false => of,
                };
                let in_list = if outer == part { Vec::new() } else { in_list };
                (self.wanted_back([part, node], results)?, in_list)
            }
            // `const cart: Cart = { total: 1, tax: 1 } satisfies Paid;`
            Kind::SATISFIES_EXPRESSION => ([of, Vec::from_iter(said.clone())].concat(), in_list),
            _ => (of, in_list),
        };
        let is_said = found.iter().all(|of| Some(of) == said.as_ref());
        if said.is_some() && is_said && in_list.is_empty() {
            return Ok(Expected::Told(said));
        }
        if let Kind::ARRAY_LITERAL_EXPRESSION | Kind::OBJECT_LITERAL_EXPRESSION = node.kind() {
            let takers = found
                .into_iter()
                .map(|of| self.taking(of, file, node, is_each));
            found = all(takers)?.concat();
        }
        let itself = found;
        Ok(Expected::Found { itself, in_list })
    }

    /// What this function has to give back when it has to fit all of these.
    fn results(
        &self,
        functions: Vec<Type>,
        file: &File,
        function: Node,
        is_each: bool,
    ) -> Reply<Vec<Type>> {
        let results = |of: Type| {
            // `Cart | (() => Cart)`: only the second part can take a function.
            let takers = self.taking(of, file, function, is_each)?;
            let parts = all(takers.iter().map(|of| self.something(of)))?.concat();
            // `{ (): Cart; (name: string): Order }` and `(() => Cart) & (() => Order)`: it has to fit each of the two.
            let asks = |part: &Type| {
                let forms = self.all_forms(part, false)?;
                let results = all(forms.iter().map(|form| self.result(form)))?;
                Ok(results.into_iter().flatten().collect())
            };
            self.one_of(all(parts.iter().map(asks))?, is_each)
        };
        Ok(all(functions.into_iter().map(results))?.concat())
    }

    /// A value has to fit one part of a union, and this is what each part asks for. `is_each`: what has to fit `A & B | A & C`
    /// has to fit `A` and `B | C`.
    fn one_of(&self, asked: Vec<Vec<Type>>, is_each: bool) -> Reply<Vec<Type>> {
        if !is_each {
            return Ok(asked.concat());
        }
        let mut found = vec![Vec::new()];
        for part in asked.iter().filter(|part| !part.is_empty()) {
            let mut both = Vec::new();
            for one in &found {
                both.extend(part.iter().map(|of| with(one, of)));
            }
            both.sort_by_key(Vec::len);
            found = Vec::new();
            for one in both {
                // What has to fit `A` anyway can stand for `A | B`, too.
                let is_in = |other: &Vec<Type>| other.iter().all(|of| one.contains(of));
                if !found.iter().any(is_in) {
                    found.push(one);
                }
                if found.len() > MOST_ASKED {
                    return Ok(asked.concat());
                }
            }
        }
        each(&found, |one| self.either(one))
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

    /// The type of this value as the compiler compares it. In what a function gives back it does not mind a key that a type does
    /// not have.
    fn compared(&self, file: &File, value: Node) -> Reply<Option<Type>> {
        match self.type_at(file, value)? {
            Some(own) if is_given_back(value) => self.widened(&own).map(Some),
            own => Ok(own),
        }
    }

    /// The parts of a union that can take this object, list or function: what stands in it says which ones. Before everything
    /// is loaded nobody knows that, and all of them count.
    fn taking(&self, of: Type, file: &File, value: Node, is_each: bool) -> Reply<Vec<Type>> {
        if !of.flags.has(types::UNION) || !self.has_everything() {
            return Ok(vec![of]);
        }
        let own = match is_each {
            true => self.compared(file, value)?,
            false => self.type_at(file, value)?,
        };
        let Some(own) = own else {
            return Ok(vec![of]);
        };
        let parts = self.parts(&of)?;
        let takers = |own: &Type| {
            let takes = |part: &Type| Ok(self.is_assignable(own, part)?.then(|| part.clone()));
            each(&parts, takes)
        };
        let found = takers(&own)?;
        if let Some(takers) = self.either(&found)? {
            return Ok(vec![takers]);
        }
        let found = takers(&self.widened(&own)?)?;
        let Some(takers) = self.either(&found)? else {
            return Ok(vec![of]);
        };
        let is_itself = !is_each && !is_given_back(value);
        if !is_itself || !self.is_assignable(&own, &of)? || self.is_assignable(&own, &takers)? {
            return Ok(vec![takers]);
        }
        // `{ total: 1 }` fits the second part of `Paid | { [id: number]: string }`, but only because the first one has such a key.
        let others = Vec::from_iter(parts.into_iter().filter(|part| !found.contains(part)));
        Ok([Some(takers), self.either(&others)?]
            .into_iter()
            .flatten()
            .collect())
    }

    /// What stands in a type behind the key of this entry. All of that counts.
    fn behind_key(&self, of: Type, file: &File, entry: Node, is_each: bool) -> Reply<Vec<Type>> {
        let name = self.name_of_entry(file, entry)?;
        let own = match &name {
            Some(_) => None,
            None => self.type_at(file, entry.parent())?,
        };
        let own = own.map_or(Ok(Vec::new()), |own| self.indexes(&own))?;
        let asks = |part: &Type| {
            if let Some(name) = &name {
                return self.by_name(part, name);
            }
            // `{ [name]: { total: 1 } }` can have every name. It has something like `[name: string]: Cart` itself, and the
            // compiler compares that with what the type says about all names, about numbers and so on.
            let mut met = all(self.each_of(part)?.iter().map(|of| self.indexes(of)))?.concat();
            met.retain(|index| own.iter().any(|own| own.meets(index)));
            Ok(met.into_iter().map(|index| index.value_type).collect())
        };
        let takers = self.taking(of, file, entry.parent(), is_each)?;
        let parts = all(takers.iter().map(|of| self.something(of)))?.concat();
        let Some(name) = name.as_ref().filter(|_| !is_each) else {
            return self.one_of(all(parts.iter().map(asks))?, is_each);
        };
        // Behind a written name the compiler decides between the parts of a union.
        let told = match has_value_as_key(entry) {
            true => all(parts.iter().map(|part| self.each_of(part)))?.concat(),
            false => takers,
        };
        let beside = all(parts.iter().map(|part| self.beside(part, name)))?;
        Ok([each(&told, |of| self.in_object(of, name))?, beside.concat()].concat())
    }
}

/// All of these, and this one.
fn with(all: &[Type], one: &Type) -> Vec<Type> {
    let is_new = !all.contains(one);
    all.iter().chain(is_new.then_some(one)).cloned().collect()
}

fn each<T>(of: &[T], ask: impl Fn(&T) -> Reply<Option<Type>>) -> Reply<Vec<Type>> {
    Ok(all(of.iter().map(ask))?.into_iter().flatten().collect())
}

/// `{ [name]: 1 }`, and not `{ ["name"]: 1 }`.
fn has_value_as_key(entry: Node) -> bool {
    let key = bare_key(entry);
    key.parent() != entry && !key.is_quoted()
}

/// Does the compiler look into this without a word about all that it expects there? That is a list that is spread, a `get`, and
/// `{ [name]: { total: 1 } }`, also when a method has such a name. And in front of `satisfies` it only speaks of the type there.
pub fn is_unsaid(outer: Node) -> bool {
    // A class can have them, too.
    let is_entry = || outer.parent().kind() == Kind::OBJECT_LITERAL_EXPRESSION;
    match outer.kind() {
        Kind::PROPERTY_ASSIGNMENT => has_value_as_key(outer),
        Kind::GET_ACCESSOR => is_entry(),
        Kind::METHOD_DECLARATION => is_entry() && has_value_as_key(outer),
        Kind::SATISFIES_EXPRESSION => {
            let mut around = outer.above();
            let around = around.find(|around| around.kind() != Kind::PARENTHESIZED_EXPRESSION);
            // In `const cart = { total: 1 } satisfies Cart;` nothing else is expected.
            !around.is_some_and(|around| match around.kind() {
                Kind::EXPORT_ASSIGNMENT | Kind::EXPRESSION_STATEMENT => true,
                Kind::VARIABLE_DECLARATION => around.child(Part::Type).is_missing(),
                _ => false,
            })
        }
        kind => kind == Kind::SPREAD_ELEMENT,
    }
}

/// Does it stand in one of those, with nothing but other values around it there, or with functions that give it back?
fn is_inside_of_one(node: Node) -> bool {
    successors(handed_on_by(&node), handed_on_by).any(is_unsaid)
}

/// Does it only come to its place as what a function gives back? Then the compiler does not mind a key that a type does not
/// have.
fn is_given_back(node: Node) -> bool {
    let gives = |outer: Node| is_function(outer) || outer.kind() == Kind::CALL_EXPRESSION;
    successors(handed_on_by(&node), handed_on_by).any(gives)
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

/// The entry, function or other value in which this stands, and the value to which that belongs: the object of an entry, and
/// the call for `(() => ({ total: 1 }))()`.
fn holder(node: Node) -> [Node; 2] {
    let part = giver(node.parent());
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
    [part, outer]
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
