//! What happens to the target in a place that uses it. The syntax says all of it.

use oma_code_core::UseKind;

use super::{Aim, Search};
use crate::syntax::ast::{Flags, ForHeader, Kind, N};
use crate::syntax::token::T;

impl<'a> Search<'_, 'a> {
    /// `name` stands for the target.
    pub(super) fn kind(&self, name: N<'a>) -> UseKind {
        let Some(parent) = name.parent() else {
            return UseKind::Use;
        };
        match parent.kind {
            Kind::Combinator { .. } => UseKind::Import,
            Kind::Argument { name: label, .. } if label == name => UseKind::Label,
            Kind::FieldInitializer { name: field, .. } if field == name => UseKind::Write,
            Kind::ConstructorCall { name: own, .. } if name.is(own) => UseKind::Call,
            Kind::EnumConstant(constant) if name.is(constant.constructor) => UseKind::Call,
            Kind::NamedType { .. } => match parent.parent().map(|around| around.kind) {
                // `new Cart()`, and `factory Cart.of() = Order;`
                Some(Kind::New { .. } | Kind::Constructor(_)) => UseKind::Call,
                _ => UseKind::Type,
            },
            // `Cart(:total) = cart` takes the value of the field and gives it to the variable.
            Kind::VariablePattern { assigns: true, .. } => match self.aim {
                Aim::OfValues { .. } => UseKind::Read,
                _ => UseKind::Write,
            },
            Kind::VariablePattern { .. } | Kind::FieldPattern { .. } => UseKind::Read,
            Kind::Constructor(one) if name.is(one.head) => UseKind::Declaration,
            _ if !name.is(parent.name_node()) => self.kind_of_value(name),
            _ if parent.has(Flags::THIS | Flags::SUPER) => UseKind::Parameter,
            _ => UseKind::Declaration,
        }
    }

    /// The same for what stands for a value, which can be more than the name: `cart.total`.
    fn kind_of_value(&self, value: N<'a>) -> UseKind {
        let Some(around) = value.parent() else {
            return UseKind::Read;
        };
        match around.kind {
            Kind::Member { name, .. } if name == value => self.kind_of_value(around),
            Kind::Shorthand { .. } | Kind::Instantiation { .. } => self.kind_of_value(around),
            // `onTap!()`
            Kind::Postfix { sign: T::Bang, .. } => self.kind_of_value(around),
            // `onTap?.call()`, and the constructor in `Cart.empty()`
            Kind::Member { name, .. } if name.word() == "call" || self.is_constructor(name) => {
                match self.kind_of_value(around) {
                    UseKind::Call => UseKind::Call,
                    _ => UseKind::Read,
                }
            }
            Kind::Call { callee, .. } if callee == value => UseKind::Call,
            // `@Cart()`, and not `@cart`
            Kind::Annotation { target, .. } if target == value && target.end < around.end => {
                UseKind::Call
            }
            Kind::Assignment { target, .. } if target == value => UseKind::Write,
            Kind::Unary { sign, .. } | Kind::Postfix { sign, .. }
                if matches!(sign, T::PlusPlus | T::MinusMinus) =>
            {
                UseKind::Write
            }
            Kind::For(each) | Kind::ForElement(each) => match each.header {
                ForHeader::Each { target, .. } if target == value => UseKind::Write,
                _ => UseKind::Read,
            },
            _ => UseKind::Read,
        }
    }

    /// Does this name behind the dot make a value of the target?
    fn is_constructor(&self, name: N<'a>) -> bool {
        let word = name.word();
        let mut classes = self.kin.wanted.iter();
        word == "new"
            || classes.any(|class| self.world.constructors(class).any(|one| one.name() == word))
    }
}

#[cfg(test)]
mod tests;
