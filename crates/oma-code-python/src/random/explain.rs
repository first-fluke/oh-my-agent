//! Evidence for a different definition or a place left open by ty.
//! A missing use or a new doubt always needs review.

mod tests;

use std::collections::BTreeSet;

use oma_code_core::{Context, Declaration, Location, Open, ProjectPath, Why};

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
    let origins = origins(&files, &open.path)?;
    let read = origins.read(&open.path)?;
    let tokens = &read.tokens;
    let offset = tokens.source().offset(at)?;
    let token = tokens.at(offset)?;
    match (open.why, found) {
        (Why::Untyped, false)
            if asked.is_member()
                && tokens.role_of(token) == Role::Attribute
                && tokens.is(token, &asked.name)
                && Values::new(&origins).before(&read, token - 1) == Some(Value::Module) =>
        {
            let Origin::Module(module) = origins.at(&read, token.checked_sub(2)?) else {
                return None;
            };
            Some(format!("the receiver is the project module {module}"))
        }
        (Why::Missing, false) if tokens.role_of(token) == Role::Attribute => {
            receiver(&origins, &read, token, &asked)
        }
        (Why::Untyped, _)
            if asked.is_member()
                && tokens.role_of(token) == Role::Argument
                && !tokens.in_pattern(token)
                && tokens.is(token, &asked.name) =>
        {
            parameter(&origins, &read, tokens.called(token)?, &asked, found)
        }
        (Why::Text, _) if tokens.kind(token) == Some(Kind::Text) => {
            text(&origins, &read, token, offset, &asked, found)
        }
        _ => None,
    }
}

fn origins<'f>(files: &'f Files<'f>, path: &ProjectPath) -> Option<Origins<'f>> {
    let paths = std::slice::from_ref(path);
    let groups = Environments::new(files)
        .alike(files, paths, &ProjectPath::root(), ROUNDS[0].0)
        .ok()?;
    Some(Origins::new(files, groups.into_iter().next()?.around))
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
            let object = Value::Object(class.clone());
            if values.is_of(&object, &asked.name, |at| owner.declared().contains(at))? {
                return None;
            }
            let member = values
                .declaration(&object, &asked.name)
                .or_else(|| values.assignment(&class, &asked.name))?;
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

fn parameter(
    origins: &Origins,
    read: &Read,
    called: usize,
    asked: &Asked,
    found: bool,
) -> Option<String> {
    let name = &asked.name;
    let values = Values::new(origins);
    let inspected = values.inspected(read, called);
    if let Some(Value::Class(class)) = &inspected
        && let Scope::Member(owner) = &asked.scope
        && values.is_set_by(read, called, name, |at| owner.declared().contains(at))? == found
    {
        let there = origins.read(&class.path)?;
        let at = there.tokens.source().position(class.offset);
        return Some(format!(
            "the signature belongs to the class at {}:{at}",
            class.path
        ));
    }
    if found {
        return None;
    }
    let callable = inspected.or_else(|| values.named(read, called))?;
    // A decorator can hide the signature, even when the file declares this very parameter.
    let Value::Function(spot, _) = callable else {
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
            && crate::fixtures::patches(read, called) == Some(true)
            && let Origin::Made(path, name) = origins.taken(read, subject, text)
            && name == asked.name
            && asked.declared.iter().any(|declared| declared.path == path)
        {
            return Some(format!("monkeypatch changes {name} in {path}"));
        }
    }
    let api = origins.at(read, called);
    if !found
        && asked.is_member()
        && api == Origin::Foreign("builtins.hasattr".to_owned())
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
        && (api == Origin::Foreign("unittest.mock.patch".to_owned())
            || crate::fixtures::patches(read, called) == Some(true))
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
    let module = |one: &Declaration| match &one.path {
        Location::Project(path) if one.at.line() == 1 && one.at.column() == 1 => Some(path.clone()),
        _ => None,
    };
    if usual.0.len() != 1 || !usual.1.is_empty() || full.0.is_empty() || !full.1.is_empty() {
        return None;
    }
    let package = module(usual.0.first()?)?;
    let children = full.0.iter().map(module).collect::<Option<BTreeSet<_>>>()?;
    let files = Files::new(context);
    let origins = origins(&files, &place.path)?;
    let read = origins.read(&place.path)?;
    let tokens = &read.tokens;
    let at = tokens.at(tokens.source().offset(place.at)?)?;
    let name = tokens.text(at);
    let Origin::Module(root) = origins.at(&read, at) else {
        return None;
    };
    if tokens.role_of(at) != Role::Name
        || !tokens.is(at + 1, ".")
        || package.as_str() != format!("{root}/__init__.py")
    {
        return None;
    }
    // Check every binding in this scope and every jump made by ty.
    let owners = read.owners(name)?;
    let mut imports = BTreeSet::new();
    for bound in owners.made_by(owners.at(at)?.by) {
        let import = tokens.import_at(bound)?;
        let (parts, alias) = import.names.iter().find(|(parts, _)| parts[0] == bound)?;
        if import.is_from() || alias.is_some() || parts.len() < 2 {
            return None;
        }
        let Origin::Module(child) = origins.at(&read, *parts.last()?) else {
            return None;
        };
        let [file] = &files.folders.files_of(&child)[..] else {
            return None;
        };
        imports.insert(file.clone());
    }
    (imports == children)
        .then(|| format!("all dotted imports bind {name} to its package {package}"))
}
