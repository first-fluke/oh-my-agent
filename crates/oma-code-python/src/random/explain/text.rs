//! What a text names, like the one in `patch("shop.cart.total")` or in `setattr(cart, "total", 0)`.
//!
//! The usual answer judges these texts by itself, so its code cannot be the witness. `ty` gets them as code instead.

use std::sync::Arc;
use std::{iter, slice};

use oma_code_core::{ProjectPath, SourceText};

use crate::environment::{Environments, ROUNDS};
use crate::files::{Files, inside};
use crate::setup::Setup;
use crate::tokens::{Role, Tokens, in_name};
use crate::ty::{Spot, Target, Ty, Type};

/// What Python looks up for a text, one after the other: `shop`, `cart` and `total`.
pub struct Named<'t> {
    parts: Vec<&'t str>,
    /// The number of the part that the question is about.
    asked: usize,
    /// So many parts are the name of a module for certain.
    modules: usize,
    /// Is this a call that looks for what its text says?
    pub is_followed: bool,
}

/// What such a path leads to.
pub struct Led {
    pub places: Vec<Target>,
    pub said: String,
}

impl<'t> Named<'t> {
    pub fn new(tokens: &'t Tokens, spot: &Spot) -> Option<Self> {
        let token = tokens.at(spot.offset)?;
        let content = tokens.content(token);
        let text = &tokens.source().as_str()[content.clone()];
        let bracket = tokens.bracket(token);
        let called = bracket.and_then(|_| tokens.called(token));
        let is_called = |names: &[&str]| called.is_some_and(|at| names.contains(&tokens.text(at)));
        let is_of_patch = called
            .is_some_and(|at| tokens.before(at) == "." && at > 1 && tokens.is(at - 2, "patch"));
        let is_first = |at: Option<&usize>| at.copied() == bracket.map(|bracket| bracket + 1);
        let object = tokens.chain(token.saturating_sub(1));
        let has_object = is_called(&["setattr", "delattr", "getattr", "hasattr", "spy"])
            || is_of_patch && is_called(&["object"]);
        let named = if has_object && is_first(object.last()) {
            Self::behind(tokens, &object, text)?
        } else {
            Self {
                parts: text.split('.').collect(),
                asked: text[..spot.offset - content.start].matches('.').count(),
                modules: 1,
                is_followed: is_first(Some(&token))
                    && (is_of_patch || is_called(&["patch", "setattr", "delattr"])),
            }
        };
        let is_name = |part: &&str| !part.is_empty() && part.chars().all(in_name);
        let is_path = named.parts.len() > 1 && named.parts.iter().all(is_name);
        is_path.then_some(named)
    }

    /// The same for a name that is taken from an object. An import has to say what the first name of the object is, and
    /// these come from the last to the first.
    pub fn behind(tokens: &'t Tokens, object: &[usize], name: &'t str) -> Option<Self> {
        let (first, further) = object.split_last()?;
        let (mut parts, modules) = imported(tokens, tokens.text(*first))?;
        parts.extend(further.iter().rev().map(|at| tokens.text(*at)));
        parts.push(name);
        Some(Self {
            asked: parts.len() - 1,
            modules,
            parts,
            is_followed: true,
        })
    }

    /// Does a class of the project stand in front of the part of the question?
    pub fn is_of_class(&self, files: &Files, path: &ProjectPath) -> Option<bool> {
        let front = Self {
            parts: self.parts[..self.asked].to_vec(),
            asked: self.asked.checked_sub(1)?,
            ..*self
        };
        let led = front.led(files, path)?;
        let is_class = |place: &Target| match place {
            Target::Inside(Spot { path, offset }) => {
                let tokens = files.tokens(path).ok()?;
                Some(tokens.before(tokens.at(*offset)?) == "class")
            }
            Target::Module(_) | Target::Outside(..) => None,
        };
        Some(led.places.iter().any(|place| is_class(place) == Some(true)))
    }

    /// Where `ty` says that the path leads, up to the part of the question.
    pub fn led(&self, files: &Files, path: &ProjectPath) -> Option<Led> {
        let (parts, asked) = (&self.parts, self.asked);
        let mut text = files.tokens(path).ok()?.source().as_str().to_owned();
        // `import shop`, `from shop import cart as part1` with `part1.total`, and `from shop.cart import total`
        text += &format!("\nimport {}", parts[0]);
        let mut names = vec![Spot::new(path, text.len() - parts[0].len())];
        for at in 1..parts.len() {
            text += &format!("\nfrom {} import {}", parts[..at].join("."), parts[at]);
            if at < asked {
                let further = parts[at + 1..=asked].join(".");
                text += &format!(" as part{at}\npart{at}.{further}");
            }
            names.push(Spot::new(path, text.len() - parts[at.max(asked)].len()));
        }
        // A function that nobody knows can put something in front of the path.
        let others = match self.is_followed {
            true => vec![],
            false => others(files, &parts[..asked], parts[asked])?,
        };
        names.extend(others.iter().cloned());
        let all = declared(files, path, text, &names)?;
        let named = parts[..=asked].join(".");
        let (own, behind) = all.split_at(asked + 1);
        let (behind, longer) = behind.split_at(parts.len() - asked - 1);
        let is_far = |places: &[Target]| places.iter().all(|place| place.path().is_none());
        // A module of the project can have more names than `ty` sees.
        let is_known = |at: &usize| !own[*at].is_empty() && (*at > 0 || is_far(&own[0]));
        let Some(module) = (0..own.len()).rev().find(is_known) else {
            let can_have = |parts| files.can_have(parts).unwrap_or(true);
            let front = &parts[..self.modules];
            let said = if behind.iter().any(|places| !places.is_empty()) {
                format!("{named} is a package")
            } else if self.is_followed
                && !can_have(front)
                && !can_have(&parts[..=asked])
                && is_nowhere(files, front)?
            {
                format!("the project has no {}", front.join("."))
            } else {
                return None;
            };
            return Some(Led {
                places: vec![],
                said,
            });
        };
        let mut places = own[module].clone();
        // Which of two files with one name counts is what the usual answer can have wrong as well. One that does not have the
        // rest of the module is none of them.
        let front = &parts[..module.max(1)];
        let is_only_far =
            is_far(&places) && is_nowhere(files, &parts[..self.modules]) == Some(true);
        if self.is_followed
            && !is_only_far
            && homes(files, front)?.len() > usize::from(!is_far(&places))
        {
            return None;
        }
        let said = format!("{named} leads to {}", shown(files, &places));
        places.extend(others.into_iter().map(Target::Inside));
        places.extend(longer.iter().flatten().cloned());
        Some(Led { places, said })
    }
}

/// The path of what an import calls by this name, and how much of it is a module. Nothing when the file has the name for
/// something else as well.
fn imported<'t>(tokens: &'t Tokens, name: &str) -> Option<(Vec<&'t str>, usize)> {
    let imports = tokens.imports().iter();
    let names = imports.flat_map(|import| import.names.iter().map(move |names| (import, names)));
    let mut names = names.filter(|(_, (parts, alias))| tokens.is(alias.unwrap_or(parts[0]), name));
    let (import, (parts, alias)) = names.next().filter(|(import, _)| import.dots == 0)?;
    if names.next().is_some()
        || (0..tokens.len()).any(|at| tokens.is(at, name) && binds(tokens, at))
    {
        return None;
    }
    // `import shop.cart` makes only `shop`.
    let is_whole = import.is_from() || alias.is_some();
    let own = if is_whole { &parts[..] } else { &parts[..1] };
    let modules = if import.is_from() {
        &import.module[..]
    } else {
        own
    };
    let all = import.module.iter().chain(own);
    let all = all.map(|part| tokens.text(*part)).collect();
    Some((all, modules.len()))
}

/// Does something else than an import give this name a value here?
pub fn binds(tokens: &Tokens, name: usize) -> bool {
    match tokens.role_of(name) {
        Role::Declared | Role::Parameter => true,
        Role::Name => matches!(tokens.text(name + 1), "=" | ":="),
        _ => false,
    }
}

/// Where `ty` finds the names at these places when the file has this text.
pub fn declared(
    files: &Files,
    path: &ProjectPath,
    text: String,
    names: &[Spot],
) -> Option<Vec<Vec<Target>>> {
    let all = with_text(files, path, text, |ty| ty.definitions(names).ok())?.into_iter();
    let mut all = all.collect::<Result<Vec<_>, _>>().ok()?;
    for (places, name) in all.iter_mut().zip(names) {
        // An import that finds nothing leads to itself.
        places.retain(|place| !matches!(place, Target::Inside(spot) if spot == name));
    }
    Some(all)
}

/// Asks a `ty` that sees everything when the file has this text.
fn with_text<T>(
    files: &Files,
    path: &ProjectPath,
    text: String,
    ask: impl FnOnce(&mut Ty) -> Option<T>,
) -> Option<T> {
    let view = files.with(iter::once((path, text.as_str())));
    let (way, root) = (ROUNDS[ROUNDS.len() - 1], ProjectPath::root());
    let environments = Environments::new(files);
    let groups = environments.groups(&view, slice::from_ref(path), &root, way);
    let setup = Setup::for_names(&groups.ok()?.first()?.modules, way.0).ok()?;
    let mut ty = Ty::begin(files.context, &root, setup).ok()?;
    ty.write(path, Arc::new(SourceText::new(text))).ok()?;
    ask(&mut ty)
}

/// The classes of the whole value in front of a name, as in `make().total`. A question about it goes by its last name, `make`.
/// So the value gets one here. Nothing when it can be something else than an object of these.
pub fn classes(files: &Files, path: &ProjectPath, name: usize) -> Option<Vec<Target>> {
    let tokens = files.tokens(path).ok()?;
    let source = tokens.source().as_str();
    let dot = name.checked_sub(1).filter(|dot| tokens.is(*dot, "."))?;
    let begin = tokens.range(tokens.value(dot)).start;
    let end = tokens.range(dot - 1).end;
    let text = format!(
        "{}(__value := {}){}",
        &source[..begin],
        &source[begin..end],
        &source[end..]
    );
    let spot = Spot::new(path, begin + 1);
    let types = with_text(files, path, text, |ty| ty.types(&[spot]).ok()?.pop()?.ok())?;
    let classes = types.into_iter().map(|one| match one {
        Type::Class(class) => Some(class),
        Type::Any | Type::Object | Type::Never | Type::Other => None,
    });
    let classes = classes.collect::<Option<Vec<_>>>()?;
    (!classes.is_empty()).then_some(classes)
}

/// The modules of the project that can be called like this, also behind other names. Folders without an `__init__.py` are one
/// package together.
fn homes(files: &Files, module: &[&str]) -> Option<Vec<String>> {
    let (name, package) = module.split_last()?;
    let homes = files.tree().ok()?.around(package, name);
    let homes = homes.map(|home| inside(home, name));
    Some(
        homes
            .filter(|home| !files.folders.files_of(home).is_empty())
            .collect(),
    )
}

/// Does the project have no module that can be called like this? The one in front of it could make it with `sys.modules`.
fn is_nowhere(files: &Files, module: &[&str]) -> Option<bool> {
    for (at, name) in module.iter().enumerate() {
        if homes(files, &module[..=at])?.is_empty() {
            return Some(at == 0 || others(files, &module[..at], name)?.is_empty());
        }
    }
    Some(false)
}

/// The places with a name in the modules that are called like this. Nothing when one of them can have names that its text does
/// not say.
fn others(files: &Files, module: &[&str], name: &str) -> Option<Vec<Spot>> {
    let mut all = Vec::new();
    for path in homes(files, module)?
        .iter()
        .flat_map(|home| files.folders.files_of(home))
    {
        let tokens = files.tokens(&path).ok()?;
        let gives_more = |at| matches!(tokens.text(at), "__getattr__" | "globals" | "modules");
        let is_open = tokens.imports().iter().any(|import| import.star);
        if is_open || (0..tokens.len()).any(gives_more) {
            return None;
        }
        let is_own = |at: &usize| {
            let role = tokens.role_of(*at);
            tokens.is(*at, name) && matches!(role, Role::Import | Role::Declared | Role::Name)
        };
        let own = (0..tokens.len()).filter(is_own);
        all.extend(own.map(|at| Spot::new(&path, tokens.range(at).start)));
    }
    Some(all)
}

pub fn shown(files: &Files, places: &[Target]) -> String {
    let shown = places.iter().map(|place| match place {
        Target::Inside(Spot { path, offset }) => {
            let text = files.context.read(path);
            let at = text.map(|text| format!(":{}", text.position(*offset)));
            format!("{path}{}", at.unwrap_or_default())
        }
        Target::Module(path) => path.to_string(),
        Target::Outside(path, at) => format!("{}:{at}", path.display()),
    });
    shown.collect::<Vec<_>>().join(" and ")
}
