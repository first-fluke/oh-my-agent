//! What a name means where it stands. Behind a dot or in front of an argument the types around it say that.

use crate::doubt::Doubt;
use crate::names;
use crate::project::Whose;
use crate::scope::class_around;
use crate::syntax::ast::{Flags, Kind, N, Ns};
use crate::types::{Look, Types};

#[derive(Clone, Copy)]
pub enum Meaning<'a> {
    /// These declarations: one, both halves of a property, or the same variable in several cases.
    Found(Ns<'a>),
    /// It is the own name of this declaration, and may stand for others besides: `:final x` reads a getter, and `super.x`
    /// hands a value on to a parameter of the constructor above.
    Own(N<'a>, Ns<'a>),
    /// Something that no declaration has, like a label of a loop or a field of a record.
    Nothing,
    /// A member of a value whose type is `dynamic`.
    Untyped,
    Unknown(Doubt<'a>),
}

impl<'a> Meaning<'a> {
    pub fn of(look: Look<'a>, name: N<'a>) -> Self {
        match look {
            Look::Found(member) => Meaning::Found(member.found),
            Look::Given(class, _) => Meaning::Found(class),
            Look::Implied(_) => Meaning::Nothing,
            Look::Dynamic => Meaning::Untyped,
            Look::Nobody => Meaning::Unknown(Doubt::missing("{} is not found", name.word())),
            Look::Unknown(doubt) => Meaning::Unknown(doubt),
        }
    }
}

pub fn meaning<'a>(types: &mut Types<'_, 'a>, name: N<'a>) -> Meaning<'a> {
    by_place(types, name).unwrap_or_else(|| Meaning::of(types.name(name), name))
}

/// What a name means that does not stand alone: it declares something, or there is a dot in front of it, or it is a label
/// or a type. Nothing: it is a value, for which the scopes around it count first.
pub fn by_place<'a>(types: &mut Types<'_, 'a>, name: N<'a>) -> Option<Meaning<'a>> {
    let parent = name.parent()?;
    let look = match parent.kind {
        // own names
        Kind::Parameter(param) if name.is(param.name) => return Some(parameter(types, parent)),
        Kind::VariablePattern { assigns: false, .. } => return Some(variable(types, parent)),
        Kind::Constructor(one) | Kind::Primary(one) if name.is(one.name) => {
            return Some(Meaning::Own(parent, &[]));
        }
        Kind::Constructor(one) if name.is(one.head) => {
            // `new() { … }` has no other name.
            let class = class_around(parent).filter(|class| class.name() == name.word());
            return Some(match class {
                Some(class) => Meaning::Found(types.project.world.arena.list(&[class])),
                None => Meaning::Own(parent, &[]),
            });
        }
        Kind::Class(_)
        | Kind::Alias(_)
        | Kind::Function(_)
        | Kind::Variable { .. }
        | Kind::TypeParameter { .. }
        | Kind::EnumConstant(_)
        | Kind::Directive(_)
            if name.is(parent.name_node()) =>
        {
            return Some(Meaning::Own(parent, &[]));
        }

        // names that stand for nothing that is declared
        Kind::Directive(_)
        | Kind::RecordTypeField { .. }
        | Kind::Symbol(_)
        | Kind::Jump { .. }
        | Kind::Labeled { .. } => return Some(Meaning::Nothing),

        // members and parameters
        Kind::Member { name: own, .. } if own == name => types.access(parent),
        Kind::Shorthand { .. } => types.shorthand(parent),
        Kind::Argument { name: own, .. } if own == name => match parent.parent() {
            Some(call) if !matches!(call.kind, Kind::Record(_)) => types.labelled(call, parent),
            _ => return Some(Meaning::Nothing),
        },
        Kind::FieldPattern { name: own, .. } if name.is(own) => types.pattern_field(parent),
        Kind::FieldInitializer { name: own, .. } if own == name => types.field(parent, name),
        Kind::ConstructorCall { name: own, .. } if name.is(own) => types.constructor_in(parent),
        Kind::EnumConstant(constant) if name.is(constant.constructor) => {
            types.constructor_in(parent)
        }

        // names of types and imports
        Kind::NamedType { constructor, .. } if name.is(constructor) => types.constructor_in(parent),
        Kind::NamedType { .. } | Kind::Combinator { .. } => {
            let found = names::by_scope(&mut types.project, name, Whose::Anybody);
            return Some(match found {
                Some(Ok([]) | Err(_)) if matches!(name.word(), "void" | "dynamic" | "Never") => {
                    Meaning::Nothing
                }
                Some(Ok([])) => Meaning::of(Look::Nobody, name),
                Some(Ok(found)) => Meaning::Found(found),
                Some(Err(doubt)) => Meaning::Unknown(doubt),
                // `A.named`, which looks like a type behind a prefix
                None => Meaning::of(types.constructor_in(parent), name),
            });
        }
        _ => return None,
    };
    Some(Meaning::of(look, name))
}

/// In a constructor `this.x` means the field.
fn parameter<'a>(types: &mut Types<'_, 'a>, param: N<'a>) -> Meaning<'a> {
    if let (true, Some(name)) = (param.has(Flags::THIS), param.name_node()) {
        return Meaning::of(types.field(param, name), name);
    }
    if !param.has(Flags::SUPER) {
        return Meaning::Own(param, &[]);
    }
    match types.super_parameter(param) {
        Ok(above) => {
            let above: Vec<N> = above.declaration.into_iter().collect();
            Meaning::Own(param, types.project.world.arena.list(&above))
        }
        Err(doubt) => Meaning::Unknown(doubt),
    }
}

/// `Circle(:final radius)` reads the getter `radius` and declares a variable with the same name.
fn variable<'a>(types: &mut Types<'_, 'a>, pattern: N<'a>) -> Meaning<'a> {
    let field = pattern
        .ancestors()
        .find(|node| !matches!(node.kind, Kind::CastPattern { .. } | Kind::NullPattern(_)));
    let field = field.filter(|field| {
        matches!(
            field.kind,
            Kind::FieldPattern {
                from_pattern: true,
                ..
            }
        )
    });
    match field.map(|field| types.pattern_field(field)) {
        Some(Look::Found(member)) => Meaning::Own(pattern, member.found),
        Some(Look::Unknown(doubt)) => Meaning::Unknown(doubt),
        Some(Look::Nobody) => {
            Meaning::Unknown(Doubt::missing("the field {} is not found", pattern.name()))
        }
        _ => Meaning::Own(pattern, &[]),
    }
}

#[cfg(test)]
mod tests;
