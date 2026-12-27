//! Evidence for a different definition or a place left open by ty.
//! A missing use or a new doubt always needs review.

mod elsewhere;
mod forwarded;
mod tests;
mod text;

use std::cell::LazyCell;
use std::collections::BTreeSet;

use oma_code_core::{Context, Declaration, Location, Open, ProjectPath, Symbol, Why};

use self::elsewhere::elsewhere;
use self::text::{Led, Named, declared};
use super::{Question, ResultSet};
use crate::environment::{Environments, ROUNDS};
use crate::files::{Files, inside};
use crate::fixtures::patches;
use crate::kin;
use crate::mentions::{Asked, Look, Mention, Mentions, Scope};
use crate::origins::{Origin, Origins, Read};
use crate::tokens::{Kind, Role};
use crate::ty::{Spot, Target};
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
    let asked = with_kin(&files, symbol)?;
    let origins = origins(&files, &open.path)?;
    let read = origins.read(&open.path)?;
    let tokens = &read.tokens;
    let offset = tokens.source().offset(at)?;
    let token = tokens.at(offset)?;
    let is_exact =
        LazyCell::new(|| is_exact(&files, &origins, &read, &Spot::new(&open.path, offset)));
    let is_asked = |place: &Target| match place {
        Target::Inside(spot) => {
            asked.declares(spot) || asked.kin.above.places.contains(spot) && !*is_exact
        }
        _ => false,
    };
    let settled = |led: Led| (led.places.iter().any(is_asked) == found).then_some(led.said);
    match (open.why, found) {
        (Why::Untyped, false)
            if asked.is_member()
                && tokens.role_of(token) == Role::Attribute
                && tokens.is(token, &asked.name)
                && matches!(
                    Values::new(&origins).before(&read, token - 1),
                    Some(Value::Module(_))
                ) =>
        {
            let Origin::Module(module) = origins.at(&read, token.checked_sub(2)?) else {
                return None;
            };
            Some(format!("the receiver is the project module {module}"))
        }
        (Why::Untyped | Why::Missing, _) if tokens.role_of(token) == Role::Attribute => {
            // `total` in `cart.total`, when an import gives `cart`
            let taken = || {
                let object = tokens.chain(token.checked_sub(1)?);
                Named::behind(tokens, &object, tokens.text(token))?.led(&files, &open.path)
            };
            let led = elsewhere(&files, &open.path, token).or_else(taken);
            let is_missing = open.why == Why::Missing && !found;
            led.and_then(settled)
                .or_else(|| is_missing.then(|| receiver(&origins, &read, token, &asked))?)
                .or_else(|| {
                    // What a module makes is taken from the module, and not from an object.
                    let classes = text::classes(&files, &open.path, token)?;
                    let shown = text::shown(&files, &classes);
                    (!asked.is_member() && !found)
                        .then(|| format!("the whole value in front is an object of {shown}"))
                })
        }
        (Why::Untyped, _)
            if asked.is_member()
                && tokens.role_of(token) == Role::Argument
                && !tokens.in_pattern(token)
                && tokens.is(token, &asked.name) =>
        {
            let called = tokens.called(token)?;
            parameter(&origins, &read, called, &asked, found).or_else(|| {
                (!found).then(|| forwarded::parameter(&origins, &read, called, &asked))?
            })
        }
        (Why::Text, _) if tokens.kind(token) == Some(Kind::Text) => text(
            &files,
            &origins,
            &read,
            &Spot::new(&open.path, offset),
            &asked,
            found,
        )
        .and_then(settled)
        .or_else(|| (!found).then(|| outside(&files, &origins, &read, token, &asked))?),
        _ => None,
    }
}

/// What is asked about, with the members that belong to it.
fn with_kin(files: &Files, symbol: &Symbol) -> Option<Asked> {
    let mut asked = Asked::new(files, symbol).ok()?;
    if asked.is_member() {
        Mentions::find(files, &mut asked, &Environments::new(files)).ok()?;
    }
    Some(asked)
}

/// Does this place mean the member of one class, and never that of a class below it?
fn is_exact(files: &Files, origins: &Origins, read: &Read, spot: &Spot) -> bool {
    let tokens = &read.tokens;
    let token = tokens.at(spot.offset).unwrap_or_default();
    let look = match tokens.kind(token) {
        Some(Kind::Text) => Look::Member,
        _ => Look::Name,
    };
    let spot = spot.clone();
    let mention = Mention { spot, token, look };
    let is_in_path = || Named::new(tokens, &mention.spot)?.is_of_class(files, &read.path);
    kin::is_exact(origins, read, &mention) || look == Look::Member && is_in_path() == Some(true)
}

/// The usual answer goes by the type that a value is declared with, and `ty` by the value. When `ty` leads to a member that
/// overrides the same one as the asked member does, that is the whole difference.
pub(super) fn sibling(
    context: &Context,
    question: &Question,
    found: &Declaration,
) -> Option<String> {
    let (Question::References(symbol), Location::Project(path)) = (question, &found.path) else {
        return None;
    };
    let files = Files::new(context);
    let asked = with_kin(&files, symbol)?;
    let tokens = files.tokens(path).ok()?;
    let spot = Spot::new(path, tokens.source().offset(found.at)?);
    let text = tokens.source().as_str().to_owned();
    let led = declared(&files, path, text, &[spot])?.pop()?;
    let is_sibling = |place: &Target| {
        let Target::Inside(spot) = place else {
            return None;
        };
        let tokens = files.tokens(&spot.path).ok()?;
        let token = tokens.at(spot.offset)?;
        let class = tokens.range(tokens.class_around(token)?).start;
        let origins = origins(&files, &spot.path)?;
        let line = Values::new(&origins).ancestors(&Spot::new(&spot.path, class));
        let is_same = line.iter().any(|one| asked.kin.above.classes.contains(one));
        Some(is_same && tokens.is(token, &asked.name))
    };
    let are_all = !led.is_empty() && led.iter().all(|one| is_sibling(one) == Some(true));
    are_all.then(|| {
        let shown = text::shown(&files, &led);
        format!(
            "ty knows the value, which has the member at {shown}, and both override the same one"
        )
    })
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
    if !asked.is_member() && read.tokens.super_of(token).is_some() {
        return Some("super() has members of classes, and no names of a module".to_owned());
    }
    let values = Values::new(origins);
    let is_of_kin = |class: &Spot| asked.owns(class) || asked.kin.above.classes.contains(class);
    match (values.before(read, token - 1)?, &asked.scope) {
        (Value::Foreign(name), Scope::Module) if !name.starts_with("builtins.") => {
            return Some(format!(
                "the receiver is {name}, imported from outside the project"
            ));
        }
        (Value::Object(class), Scope::Member(_)) if !is_of_kin(&class) => {
            let there = origins.read(&class.path)?;
            let at = there.tokens.at(class.offset)?;
            let name = there.tokens.text(at);
            let object = Value::Object(class.clone());
            if values.is_of(&object, &asked.name, is_of_kin)? {
                return None;
            }
            let member = values
                .declaration(&object, &asked.name)
                .or_else(|| values.assignment(&class, &asked.name))?;
            if !asked.declares(&member) && !asked.kin.above.places.contains(&member) {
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
        && asked.is_member()
        && values.is_given(read, called, name, |at, _| asked.owns(at), &[])? == found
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
    let name = there.tokens.taking(function, name)?;
    let declared = there
        .tokens
        .source()
        .position(there.tokens.range(name).start);
    Some(format!(
        "keyword for the parameter declared at {}:{declared}",
        spot.path
    ))
}

/// Ask ty about `fp.name` in place of `hasattr(fp, "name")`. A declaration
/// outside the project on a library object cannot be the asked member.
fn outside(
    files: &Files,
    origins: &Origins,
    read: &Read,
    token: usize,
    asked: &Asked,
) -> Option<String> {
    let tokens = &read.tokens;
    let open = tokens.bracket(token)?;
    let called = open.checked_sub(1)?;
    let Scope::Member(owner) = &asked.scope else {
        return None;
    };
    if !tokens.is(open, "(")
        || tokens.kind(open + 1) != Some(Kind::Name)
        || origins.at(read, called) != Origin::Foreign("builtins.hasattr".to_owned())
        || tokens.before(called) == "."
        || token != open + 3
        || !tokens.is(open + 2, ",")
        || !tokens.is(token + 1, ")")
    {
        return None;
    }
    let source = tokens.source().as_str();
    let name = &source[tokens.content(token)];
    let values = Values::new(origins);
    let Value::Outside(class) = values.named(read, open + 1)? else {
        return None;
    };
    let mut classes = owner.declared().iter().chain(&asked.kin.below.classes);
    if name != asked.name || !classes.all(|class| values.has_only_project_bases(class)) {
        return None;
    }
    let mut text = source.to_owned();
    let start = tokens.range(called).start;
    let object = tokens.text(open + 1);
    text.replace_range(
        start..tokens.range(token + 1).end,
        &format!("{object}.{name}"),
    );
    let spot = Spot::new(&read.path, start + object.len() + 1);
    let places = declared(files, &read.path, text, &[spot])?.pop()?;
    if places.is_empty() || !places.iter().all(|one| matches!(one, Target::Outside(..))) {
        return None;
    }
    Some(format!(
        "{class}.{name} leads to {}",
        text::shown(files, &places)
    ))
}

/// What a call changes or looks up when it gets this text.
fn text(
    files: &Files,
    origins: &Origins,
    read: &Read,
    spot: &Spot,
    asked: &Asked,
    found: bool,
) -> Option<Led> {
    let tokens = &read.tokens;
    let named = Named::new(tokens, spot)?;
    // Any function can look for a member by a text. To be a use, it takes one that is known.
    let is_known = || {
        let called = tokens.called(tokens.at(spot.offset)?)?;
        let mock = Origin::Foreign("unittest.mock.patch".to_owned());
        Some(origins.at(read, called) == mock || patches(read, called) == Some(true))
    };
    if found && is_known() != Some(true) || asked.is_member() && !named.is_followed {
        return None;
    }
    named.led(files, &spot.path)
}

/// `ty` says nothing about a name in a line that never runs for it. At another place it does.
pub(super) fn silent(
    context: &Context,
    question: &Question,
    usual: &ResultSet,
    full: &ResultSet,
) -> Option<String> {
    let Question::Definition(place) = question else {
        return None;
    };
    let is_itself = |open: &Open| {
        open.why == Why::Untyped && open.path == place.path && open.at == Some(place.at)
    };
    if !usual.1.is_empty() || !full.0.is_empty() || !full.1.iter().all(is_itself) {
        return None;
    }
    let files = Files::new(context);
    let tokens = files.tokens(&place.path).ok()?;
    let token = tokens.at(tokens.source().offset(place.at)?)?;
    let led = elsewhere(&files, &place.path, token)?;
    let declaration = |place: &Target| match place {
        Target::Inside(Spot { path, offset }) => Some(Declaration {
            at: context.read(path).ok()?.position(*offset),
            path: Location::Project(path.clone()),
        }),
        Target::Module(_) | Target::Outside(..) => None,
    };
    let places = led.places.iter().map(declaration);
    let places: Option<BTreeSet<_>> = places.collect();
    (places? == usual.0).then_some(led.said)
}

/// A dotted import without an alias binds the first name to the package, as `import shop` does.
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
        if import.is_from() || alias.is_some() {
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

/// A namespace has no file to jump to. When ty cannot follow an import the full answer keeps the
/// import itself. Check every possible home in the whole project, including sibling packages.
pub(super) fn namespace(
    context: &Context,
    question: &Question,
    usual: &ResultSet,
    full: &ResultSet,
) -> Option<String> {
    let Question::Definition(place) = question else {
        return None;
    };
    let missing = |answer: &ResultSet| {
        matches!(&answer.1[..], [open] if open.why == Why::Missing
            && open.path == place.path && open.at == Some(place.at))
    };
    let here = Declaration {
        path: Location::Project(place.path.clone()),
        at: place.at,
    };
    if !usual.0.is_empty() || !missing(usual) || !missing(full) || full.0 != BTreeSet::from([here])
    {
        return None;
    }

    let files = Files::new(context);
    let tokens = files.tokens(&place.path).ok()?;
    let at = tokens.at(tokens.source().offset(place.at)?)?;
    let import = tokens.import_at(at)?;
    if import.dots != 0 {
        return None;
    }
    let end = import.module.iter().position(|part| *part == at)?;
    let parts = import.module[..=end].iter().map(|part| tokens.text(*part));
    let parts: Vec<_> = parts.collect();
    for (index, name) in parts.iter().enumerate() {
        let homes = files.around(&parts[..index], name).ok()?;
        if homes.is_empty()
            || !homes
                .iter()
                .all(|home| files.folders.is_plain(&inside(home, name)))
        {
            return None;
        }
    }
    Some(format!(
        "{} has only namespace folders, ty points back to the import",
        parts.join(".")
    ))
}
