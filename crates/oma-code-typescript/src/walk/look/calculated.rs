//! Values that the compiler calculates: `price + tax`, `-price`, `${SPACE}/add`.
//!
//! Most of them are a number, a text or a `boolean`, whatever they are made of. The others are something else as long
//! as a part of them is missing.

use super::{HANDING_ON, Look, plain};
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Handle, Reply};
use crate::tree::Node;
use crate::walk::compare::is_known;
use crate::walk::guards::{root, way};
use crate::walk::{Choice, Step};

impl<'l> Look<'l, '_> {
    /// A sum is `any` when nobody knows one of its parts. A product is a number then, but when nobody knows any part
    /// of it, it can also be a `bigint`.
    pub fn calculated(&mut self, node: Node<'l>) -> Reply<()> {
        self.seen.is_typed = true;
        let parts = parts(node);
        // All of them are asked at once.
        let types = parts.iter();
        let types = types.map(|part| self.checker.type_at(self.file, *part));
        let types: Vec<_> = types.collect();
        let whole = self.checker.type_at(self.file, node)?;
        let mut unknown = Vec::new();
        for (part, type_) in parts.iter().zip(types) {
            if !is_known(type_?.as_ref()) {
                unknown.push(*part);
            }
        }
        let is = |flag| whole.as_ref().is_some_and(|whole| whole.flags.has(flag));
        let is_text = node.kind() == Kind::TEMPLATE_EXPRESSION;
        if is_text && is(types::STRING) {
            self.go(Step::Constant, node);
            return Ok(());
        }
        // With `as const` the type of a text is made of those of its parts.
        let is_open = match is(types::NUMBER) {
            true => unknown.len() == parts.len(),
            false => is_text || !is_known(whole.as_ref()),
        };
        if is_open {
            unknown.into_iter().for_each(|part| self.names(part));
        }
        Ok(())
    }

    /// The type of `${SPACE}/add` is just this text when each part of it is a constant. When the compiler does not
    /// find one of them, it can be any text, and nothing says so.
    pub fn constant(&mut self, value: Node<'l>) -> Reply<()> {
        let mut parts = parts(value);
        parts.retain(|part| !part.is_quoted() && part.kind() != Kind::NUMERIC_LITERAL);
        if parts.iter().any(|part| way(*part).is_none()) {
            return Ok(());
        }
        // All of them are asked at once.
        let found = parts.iter();
        let found = found.map(|part| (self.symbol(*part), self.variable(root(*part))));
        let found: Vec<_> = found.collect();
        let mut next = Vec::new();
        for (part, (constant, variable)) in parts.into_iter().zip(found) {
            let (constant, variable) = (constant?, variable?);
            let mut declared = constant.iter().flat_map(|constant| &constant.declarations);
            if let Some(one) = declared.next() {
                let file = self.checker.file_by(one.file())?;
                let one = file.tree.node(one.index());
                let value = one.child(Part::Initializer);
                let has_type = !one.child(Part::Type).is_missing();
                match one.kind() {
                    Kind::ENUM_MEMBER if value.is_missing() => {}
                    Kind::VARIABLE_DECLARATION | Kind::ENUM_MEMBER
                        if !has_type && !value.is_missing() =>
                    {
                        next.push(Step::Constant(Handle::new(&file, value)));
                    }
                    _ => return Ok(()),
                }
            } else if variable.is_none_or(|variable| variable.flags.has(symbols::ALIAS)) {
                next.push(Step::Inside(self.at(part)));
            } else {
                // `cart.name`
                return Ok(());
            }
        }
        self.choose(Choice::Here);
        self.seen.next.extend(next);
        Ok(())
    }
}

/// `price * 2`, but not `price || 2`.
pub fn is_calculated(node: Node) -> bool {
    let operator = node.child(Part::OperatorToken).kind();
    node.kind() == Kind::BINARY_EXPRESSION && !HANDING_ON.contains(&operator)
}

/// The price, the tax and the 2 of `(price + tax) * 2`, and the name in `cart/${name}`.
fn parts(node: Node) -> Vec<Node> {
    let (mut found, mut left) = (Vec::new(), vec![node]);
    while let Some(one) = left.pop() {
        let one = plain(one);
        match one.kind() {
            Kind::PREFIX_UNARY_EXPRESSION => left.extend(one.children()),
            Kind::TEMPLATE_EXPRESSION => {
                let parts = one.children().map(|part| part.child(Part::Expression));
                left.extend(parts.filter(|part| !part.is_missing()));
            }
            _ if is_calculated(one) => {
                left.extend([Part::Right, Part::Left].map(|side| one.child(side)));
            }
            _ => found.push(one),
        }
    }
    found
}
