//! What a name means where it stands. Behind a dot or in front of an argument the types around it say that.

use crate::doubt::Doubt;
use crate::names;
use crate::project::Whose;
use crate::scope::class_around;
use crate::syntax::ast::{Flags, Kind, N, Ns};
use crate::types::{Look, Ty, Types};

#[derive(Clone, Copy)]
pub enum Meaning<'a> {
    /// These declarations: one, both halves of a property, or the same variable in several cases.
    Found(Ns<'a>),
    /// It is the own name of this declaration.
    Own(N<'a>),
    /// Two things at once. The first is what it declares itself, or a variable that it sets. The second is what it
    /// takes or hands on: `:final x` reads a getter, and `super.x` gives a value to a parameter above.
    Both(Ns<'a>, Result<Ns<'a>, Doubt<'a>>),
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
            Look::Nobody => Meaning::Unknown(Doubt::nobody(name.word())),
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
        Kind::VariablePattern { .. } => return variable(types, parent),
        Kind::Constructor(one) | Kind::Primary(one) if name.is(one.name) => {
            return Some(Meaning::Own(parent));
        }
        Kind::Constructor(one) if name.is(one.head) => {
            // `new() { … }` has no other name.
            let class = class_around(parent).filter(|class| class.name() == name.word());
            return Some(match class {
                Some(class) => Meaning::Found(types.project.world.arena.list(&[class])),
                None => Meaning::Own(parent),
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
            return Some(Meaning::Own(parent));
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
        Kind::FieldPattern { name: own, .. } if name.is(own) => read_by(types, parent),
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
        return Meaning::Own(param);
    }
    let above = types.super_parameter(param).map(|above| above.declaration);
    let arena = types.project.world.arena;
    match above.transpose() {
        None => Meaning::Own(param),
        Some(above) => Meaning::Both(arena.list(&[param]), above.map(|one| arena.list(&[one]))),
    }
}

/// `Circle(:final radius)` reads the getter `radius` and declares a variable with the same name, and
/// `Circle(:radius) = circle` sets one that is there. Nothing: it only sets a variable.
fn variable<'a>(types: &mut Types<'_, 'a>, pattern: N<'a>) -> Option<Meaning<'a>> {
    let Kind::VariablePattern { name, assigns, .. } = pattern.kind else {
        return None;
    };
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
    let read = match field.map(|field| read_by(types, field)) {
        Some(Look::Found(member)) => Some(Ok(member.found)),
        Some(Look::Unknown(doubt)) => Some(Err(doubt)),
        Some(Look::Nobody) => Some(Err(Doubt::missing(
            "the field {} is not found",
            name.word(),
        ))),
        Some(Look::Dynamic) => Some(Err(Doubt::untyped(name.word()))),
        _ => None,
    };
    if !assigns {
        let own = types.project.world.arena.list(&[pattern]);
        return Some(read.map_or(Meaning::Own(pattern), |read| Meaning::Both(own, read)));
    }
    let read = read?;
    let set = Meaning::of(types.name(name), name);
    Some(match set {
        Meaning::Found(set) => Meaning::Both(set, read),
        _ => read.map_or_else(Meaning::Unknown, Meaning::Found),
    })
}

/// What a field of a pattern reads. Those of a record are declared nowhere, whatever its type is.
fn read_by<'a>(types: &mut Types<'_, 'a>, field: N<'a>) -> Look<'a> {
    match field.parent().map(|whole| whole.kind) {
        Some(Kind::RecordPattern(_)) => Look::Implied(Ty::Dynamic),
        _ => types.pattern_field(field),
    }
}

#[cfg(test)]
mod tests;
