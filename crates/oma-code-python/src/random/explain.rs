//! Evidence for a different definition or a place left open by ty.
//! A missing use or a new doubt always needs review.

use oma_code_core::{Context, Location, Open, ProjectPath, Why};

use super::{Question, ResultSet};
use crate::environment::{Environments, ROUNDS};
use crate::files::Files;
use crate::mentions::{Asked, Scope};
use crate::origins::{Origin, Origins, Read};
use crate::tokens::{Kind, Role};
use crate::values::{Value, Values};

pub(super) fn reason(
    context: &Context,
    question: &Question,
    open: &Open,
    found: bool,
) -> Option<String> {
    let Question::References(symbol) = question else {
        return None;
    };
    let at = open.at?;
    let files = Files::new(context);
    let asked = Asked::new(&files, symbol).ok()?;
    let paths = std::slice::from_ref(&open.path);
    let groups = Environments::new(&files)
        .alike(&files, paths, &ProjectPath::root(), ROUNDS[0].0)
        .ok()?;
    let origins = Origins::new(&files, groups.into_iter().next()?.around);
    let read = origins.read(&open.path)?;
    let tokens = &read.tokens;
    let offset = tokens.source().offset(at)?;
    let token = tokens.at(offset)?;
    match (open.why, found) {
        (Why::Missing, false) if tokens.role_of(token) == Role::Attribute => {
            receiver(&origins, &read, token, &asked)
        }
        (Why::Untyped, false)
            if asked.is_member()
                && tokens.role_of(token) == Role::Argument
                && !tokens.in_pattern(token)
                && tokens.is(token, &asked.name) =>
        {
            parameter(&origins, &read, tokens.called(token)?, &asked.name)
        }
        (Why::Text, _) if tokens.kind(token) == Some(Kind::Text) => {
            text(&origins, &read, token, offset, &asked, found)
        }
        _ => None,
    }
}

/// Which other class or imported object owns this member?
fn receiver(origins: &Origins, read: &Read, token: usize, asked: &Asked) -> Option<String> {
    let values = Values::new(origins);
    match (values.before(read, token - 1)?, &asked.scope) {
        (Value::Foreign(name), Scope::Module) if !name.starts_with("builtins.") => {
            return Some(format!(
                "the receiver is {name}, imported from outside the project"
            ));
        }
        (Value::Object(class), Scope::Member(owner)) if !owner.declared().contains(&class) => {
            let there = origins.read(&class.path)?;
            let at = there.tokens.at(class.offset)?;
            let name = there.tokens.text(at);
            // Find the assignment itself, even when it is on the single base.
            let member = values
                .declaration(&Value::Object(class), &asked.name)
                .or_else(|| {
                    let [Some(base)] = there.tokens.bases(at)[..] else {
                        return None;
                    };
                    let Value::Class(base) = values.named(&there, base)? else {
                        return None;
                    };
                    values.declaration(&Value::Object(base), &asked.name)
                })?;
            if !asked.declared.contains(&member) {
                let assignment = origins.read(&member.path)?;
                let line = assignment.tokens.source().position(member.offset);
                return Some(format!(
                    "{name}.{} is defined at {}:{line}",
                    asked.name, member.path
                ));
            }
        }
        _ => {}
    }

    None
}

fn parameter(origins: &Origins, read: &Read, called: usize, name: &str) -> Option<String> {
    // A decorator can hide the signature, even when the file declares this very parameter.
    let Value::Function(spot, _) = Values::new(origins).named(read, called)? else {
        return None;
    };
    let there = origins.read(&spot.path)?;
    let function = there.tokens.at(spot.offset)?;
    let mut parameters = there.tokens.with_parameter(name);
    let (_, name) = parameters
        .find(|(of, at)| *of == function && !matches!(there.tokens.before(*at), "*" | "**"))?;
    let declared = there
        .tokens
        .source()
        .position(there.tokens.range(name).start);
    Some(format!(
        "keyword for the parameter declared at {}:{declared}",
        spot.path
    ))
}

/// What object a patch or an attribute lookup changes or inspects.
fn text(
    origins: &Origins,
    read: &Read,
    token: usize,
    offset: usize,
    asked: &Asked,
    found: bool,
) -> Option<String> {
    let tokens = &read.tokens;
    let called = tokens.called(token)?;
    let content = tokens.content(token);
    let text = &tokens.source().as_str()[content.clone()];
    if text == asked.name
        && tokens.before(called) == "."
        && let Some(subject) = tokens.subject(token)
    {
        if !found
            && !asked.is_member()
            && tokens.is(called, "object")
            && called >= 2
            && tokens.is(called - 2, "patch")
            && let Origin::Foreign(module) = origins.at(read, subject)
            && !module.starts_with("builtins.")
        {
            return Some(format!(
                "patch.object changes {module}.{text} outside the project"
            ));
        }
        if found
            && !asked.is_member()
            && tokens.is(called, "setattr")
            && called >= 2
            && tokens.is(called - 2, "monkeypatch")
            && let Origin::Made(path, name) = origins.taken(read, subject, text)
            && name == asked.name
            && asked.declared.iter().any(|declared| declared.path == path)
        {
            return Some(format!("monkeypatch changes {name} in {path}"));
        }
    }
    let Origin::Foreign(api) = origins.at(read, called) else {
        return None;
    };
    if !found
        && asked.is_member()
        && api == "builtins.hasattr"
        && text == asked.name
        && let Origin::Foreign(receiver) = origins.at(read, tokens.subject(token)?)
        && !receiver.starts_with("builtins.")
    {
        return Some(format!(
            "hasattr looks on {receiver}, imported from outside the project"
        ));
    }
    if found
        && !asked.is_member()
        && api == "unittest.mock.patch"
        && token == called + 2
        && content.end == offset + asked.name.len()
        && let Origin::Made(path, name) =
            origins.qualified(read, &text.split('.').collect::<Vec<_>>())?
        && name == asked.name
        && asked.declared.iter().any(|declared| declared.path == path)
    {
        return Some(format!(
            "the patch target {text} resolves to {name} in {path}"
        ));
    }
    None
}

/// A dotted import without an alias binds the first name to the package.
/// A jump straight to a submodule skips one component.
pub(super) fn package(
    context: &Context,
    question: &Question,
    usual: &ResultSet,
    full: &ResultSet,
) -> Option<String> {
    let Question::Definition(place) = question else {
        return None;
    };
    let module = |answer: &ResultSet| {
        let one = answer.0.first()?;
        if answer.0.len() != 1 || !answer.1.is_empty() || one.at.line() != 1 || one.at.column() != 1
        {
            return None;
        }
        match &one.path {
            Location::Project(path) => Some(path.clone()),
            Location::Outside(_) => None,
        }
    };
    let package = module(usual)?;
    let child = module(full)?;
    let tokens = crate::tokens::Tokens::new(context.read(&place.path).ok()?);
    let at = tokens.at(tokens.source().offset(place.at)?)?;
    let name = tokens.text(at);
    if tokens.role_of(at) != Role::Name
        || !tokens.is(at + 1, ".")
        || package.as_str() != format!("{name}/__init__.py")
    {
        return None;
    }
    for import in tokens.imports().iter().filter(|import| !import.is_from()) {
        for (parts, alias) in &import.names {
            if alias.is_none()
                && parts.len() > 1
                && parts.iter().enumerate().all(|(i, part)| {
                    tokens.is(at + 2 * i, tokens.text(*part))
                        && (i == 0 || tokens.is(at + 2 * i - 1, "."))
                })
            {
                let dotted = parts
                    .iter()
                    .map(|at| tokens.text(*at))
                    .collect::<Vec<_>>()
                    .join(".");
                if child.as_str() == format!("{}.py", dotted.replace('.', "/")) {
                    return Some(format!(
                        "import {dotted} binds {name} to its package {package}"
                    ));
                }
            }
        }
    }
    None
}
