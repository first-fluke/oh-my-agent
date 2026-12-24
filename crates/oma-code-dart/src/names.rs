//! What a name means as far as scopes and imports say it. For a declaration at the top level of a file this is all that
//! counts, and no type has to be known for it.

use crate::project::{Found, Project, Whose};
use crate::scope::class_around;
use crate::syntax::ast::{Kind, N};

/// The declarations that this name means. Nothing: it is a member, a label or something else that is never declared at
/// the top level of a file. An empty list: nobody declares it that `whose` allows.
pub fn by_scope<'a>(project: &mut Project<'_, 'a>, name: N<'a>, whose: Whose) -> Option<Found<'a>> {
    let world = project.world;
    let one = |node: N<'a>| Some(Ok(world.arena.list(&[node])));
    let parent = name.parent()?;
    match parent.kind {
        Kind::Class(_)
        | Kind::Alias(_)
        | Kind::Function(_)
        | Kind::Variable { .. }
        | Kind::Parameter(_)
        | Kind::TypeParameter { .. }
        | Kind::EnumConstant(_)
        | Kind::VariablePattern { assigns: false, .. }
            if name.is(parent.name_node()) =>
        {
            return one(parent);
        }
        Kind::Directive(directive) if name.is(directive.prefix) => return one(parent),
        Kind::Directive(_) => return None,
        Kind::Combinator { .. } => {
            return Some(project.given(parent.parent()?, name.word(), whose));
        }
        Kind::Constructor(constructor) if name.is(constructor.head) => {
            let class = class_around(parent).filter(|class| class.name() == name.word());
            return class.and_then(one);
        }
        Kind::Constructor(constructor) if name.is(constructor.name) => return None,
        Kind::Primary(_) | Kind::Symbol(_) | Kind::Shorthand { .. } | Kind::Jump { .. } => {
            return None;
        }
        Kind::RecordTypeField {
            name: Some(own), ..
        }
        | Kind::Argument { name: own, .. }
        | Kind::FieldPattern {
            name: Some(own), ..
        }
        | Kind::FieldInitializer { name: own, .. }
        | Kind::ConstructorCall {
            name: Some(own), ..
        }
        | Kind::Labeled { label: own, .. }
        | Kind::NamedType {
            constructor: Some(own),
            ..
        } if own == name => {
            return None;
        }
        // In front of the dot can also stand a class or a value. Then the name is no business of the top level.
        Kind::Member {
            target: before,
            name: own,
            ..
        }
        | Kind::NamedType {
            prefix: Some(before),
            name: own,
            ..
        } if own == name => {
            prefix(project, before)?;
            let file = world.file_of(name);
            return Some(project.imported(file, Some(before.word()), name.word(), whose));
        }
        _ => {}
    }
    Some(match world.lexical(name.word(), name) {
        Some(found) => Ok(found),
        None => project.top_level(world.file_of(name), name.word(), whose),
    })
}

/// The import whose prefix this name is, if it is one.
pub fn prefix<'a>(project: &mut Project<'_, 'a>, name: N<'a>) -> Option<N<'a>> {
    let world = project.world;
    let word = name.word();
    let file = world.file_of(name);
    let import = project.prefix(file, word)?;
    let library = project.library(file);
    let is_declared =
        world.lexical(word, name).is_some() || !project.declared(library, word).is_empty();
    (!is_declared).then_some(import)
}

#[cfg(test)]
mod tests;
