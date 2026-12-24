//! References: every place that has the name is a use, something else, or open.

use std::collections::HashSet;

use oma_code_core::{
    Answer, Context, Found, Language, Open, Place, ProjectPath, Reason, Refusal, SourceText,
    Symbol, Use, UseKind, Why, Word,
};

use crate::doubt::Doubt;
use crate::kin::{Belongs, Kin};
use crate::meaning::{Meaning, by_place};
use crate::names::by_scope;
use crate::packages::{Choices, Outside};
use crate::project::{Project, Whose};
use crate::scope::class_of;
use crate::syntax::arena::Arena;
use crate::syntax::ast::{Class, ClassKind, Flags, Kind, N, Ns};
use crate::syntax::parser::Mistake;
use crate::types::{Look, Ty, Types};
use crate::world::{F, L, World, found};

/// # Errors
/// The question is over, or it is about something that has no name to look for.
pub fn references(context: &Context, symbol: &Symbol, named_sdk: Option<&str>) -> Answer<Vec<Use>> {
    let name = symbol.own_name.as_str();
    if name.contains(' ') {
        // An extension without a name, or an operator.
        let message = format!(
            "{} is used without naming it, so its uses cannot be listed",
            symbol.name
        );
        return Err(Refusal::new(Reason::Unsupported, message));
    }
    // Where the name stands, also in comments and texts. All names are ASCII, so bytes that are no text hide none.
    let looked = context.scan(Language::Dart, |_, text| {
        let text = text.as_str();
        let own = places(name, text);
        (!own.is_empty()).then(|| with_label(name, text, own))
    })?;
    looked.and_then(|files| {
        let arena = Arena::default();
        let mut names = vec![arena.text(name)];
        names.extend(label(names[0]));
        let world = World::new(&arena, context, Some(arena.list(&names)), named_sdk);
        Search::new(&world, symbol, files)?.run()
    })
}

fn places(name: &str, text: &str) -> Vec<u32> {
    let word = Word::new(name, Language::Dart);
    word.places(text).map(|at| at as u32).collect()
}

/// Who calls a constructor with `this._x` calls it `x`.
fn label(name: &str) -> Option<&str> {
    let label = name.strip_prefix('_')?;
    label
        .starts_with(|first: char| first.is_ascii_alphabetic())
        .then_some(label)
}

/// The places of a name and of its label, in the order of the text.
fn with_label(name: &str, text: &str, mut own: Vec<u32>) -> Vec<u32> {
    if let Some(label) = label(name) {
        own.extend(places(label, text));
        own.sort_unstable();
    }
    own
}

/// What the target is, which says who can mean it.
#[derive(Clone, Copy)]
enum Aim<'a> {
    /// It is declared at the top level of this library. Scopes and imports say everything, so no type is needed.
    TopLevel(L<'a>),
    /// It is declared in a function and has no meaning outside of its file.
    Local,
    /// Values have it: a field, a property or a method, with whether a class or an extension declares it.
    OfValues { by_extension: bool },
    /// A class has it: a static member, a constructor with a name or a constant of an enum.
    OfClass,
    /// A parameter that other files can name.
    Parameter,
}

struct Search<'w, 'a> {
    world: &'w World<'a>,
    projects: Vec<Types<'w, 'a>>,
    choices: Choices,
    files: Vec<(F<'a>, ProjectPath)>,
    name: &'a str,
    home: F<'a>,
    aim: Aim<'a>,
    kin: Kin<'a>,
    uses: Vec<Use>,
    open: Vec<Open>,
}

impl<'w, 'a> Search<'w, 'a> {
    fn new(
        world: &'w World<'a>,
        symbol: &Symbol,
        looked: Vec<(ProjectPath, Vec<u32>)>,
    ) -> Result<Self, Refusal> {
        let name = world.arena.text(&symbol.own_name);
        let mut files = Vec::new();
        for (path, places) in looked {
            let file = world.own_file(&path);
            world.ask(file, &places);
            files.push((file, path));
        }
        let home = world.own_file(&symbol.place.path);
        if !files.iter().any(|(file, _)| *file == home) {
            // A file that is not in the list of the project, like one that Git ignores.
            let text = world.text(home);
            world.ask(home, &with_label(name, text, places(name, text)));
            files.push((home, symbol.place.path.clone()));
        }
        files.extend(labelled(world, name, &files)?);

        let of_files: Vec<F> = files.iter().map(|(file, _)| *file).collect();
        let (choices, packages) = Choices::new(world, &of_files);
        let projects = packages.into_iter().map(|packages| {
            let mut project = Project::new(world, packages);
            project.outside = Outside::of(world, home);
            Types::new(project)
        });
        let mut projects: Vec<Types> = projects.collect();
        let are_several = projects.len() > 1;
        let own = &mut projects[choices.of(world, home).unwrap_or_default()];
        let (aim, wanted) = aim(own, symbol, home)?;
        let kin = Kin::new(own, wanted, are_several);
        Ok(Search {
            world,
            projects,
            choices,
            files,
            name,
            home,
            aim,
            kin,
            uses: Vec::new(),
            open: Vec::new(),
        })
    }

    fn run(mut self) -> Answer<Vec<Use>> {
        for (file, path) in std::mem::take(&mut self.files) {
            self.world.context.check()?;
            if let Some(source) = self.world.source(file) {
                self.look_at(
                    file,
                    &Here {
                        path: &path,
                        source,
                    },
                );
            }
        }
        Ok(Found::new(self.uses, self.open))
    }

    fn look_at(&mut self, file: F<'a>, here: &Here) {
        let number = self.choices.of(self.world, file).unwrap_or_default();
        let has_copy = self.has_other_copy(number);
        let project = &mut self.projects[number].project;
        // A name with `_` belongs to its library. Only its label can stand elsewhere.
        let is_hidden = self.name.starts_with('_') && {
            let library = project.library(file);
            library != project.library(self.home)
        };
        match self.aim {
            Aim::Local if file != self.home => return,
            Aim::TopLevel(library) if !has_copy && !project.sees(file, self.name, library) => {
                return;
            }
            _ => {}
        }
        let Some(tree) = self.world.tree(file) else {
            return;
        };
        for &hit in tree.hits {
            // Its own name is the declaration and no use.
            let is_own = declared_by(hit).is_some_and(|node| self.kin.wanted.contains(&node));
            if is_own || is_hidden && hit.word() == self.name {
                continue;
            }
            match self.is_use(number, hit, has_copy) {
                Ok(true) => self.uses.push(Use {
                    place: here.place(hit.start),
                    kind: kind(hit),
                }),
                Ok(false) => {}
                Err(doubt) => self.open.push(here.open(hit.start, doubt)),
            }
        }
        for &(at, mistake) in tree.lost {
            let is_name = here.source.as_str()[at as usize..].starts_with(self.name);
            if !(is_hidden && is_name) {
                self.open.push(here.lost(at, mistake));
            }
        }
    }

    /// Does this name mean the target?
    fn is_use(&mut self, number: usize, hit: N<'a>, has_copy: bool) -> Result<bool, Doubt<'a>> {
        let meaning = match self.aim {
            Aim::TopLevel(_) | Aim::Local => self.by_scope(number, hit, has_copy),
            _ => self.by_type(number, hit, has_copy),
        };
        let one;
        let all = match meaning {
            Meaning::Nothing => return Ok(false),
            Meaning::Untyped => {
                // Everything that a value has can be meant, but an extension needs to know the type.
                if let Aim::OfValues { by_extension: true } = self.aim {
                    return Ok(false);
                }
                let text = "{} stands on a value of type dynamic";
                return Err(Doubt::new(Why::Untyped, text, hit.word()));
            }
            Meaning::Unknown(doubt) => return Err(doubt),
            Meaning::Found(all) => all,
            Meaning::Own(node, others) => {
                one = [&[node][..], others].concat();
                &one
            }
        };
        let types = &mut self.projects[number];
        let mut answer = Ok(false);
        for node in all {
            match self.kin.has(number, types, node) {
                Belongs::Yes => return Ok(true),
                // A call of what it overrides can end in the target.
                Belongs::Above if !is_exact(hit, node) => return Ok(true),
                Belongs::Above | Belongs::No => {}
                Belongs::Unsure(doubt) => answer = Err(doubt),
            }
        }
        answer
    }

    // ---- what a name means, as far as it can mean the target

    fn by_scope(&mut self, number: usize, hit: N<'a>, has_copy: bool) -> Meaning<'a> {
        let project = &mut self.projects[number].project;
        let ours = match by_scope(project, hit, Whose::Ours) {
            // A member, a label or something else that is never declared at the top level.
            None => return Meaning::Nothing,
            Some(Ok(found @ [_, ..])) => return Meaning::Found(found),
            Some(Ok(_)) if !has_copy => return Meaning::Nothing,
            Some(ours) => ours,
        };
        // Nobody in the project declares it. It is a name of others when a package has it.
        match (by_scope(project, hit, Whose::Anybody), ours) {
            (Some(Ok(found @ [_, ..])), _) => Meaning::Found(found),
            (_, Err(doubt)) => Meaning::Unknown(doubt),
            _ => Meaning::Nothing,
        }
    }

    fn by_type(&mut self, number: usize, hit: N<'a>, has_copy: bool) -> Meaning<'a> {
        let types = &mut self.projects[number];
        let whose = if has_copy {
            Whose::Anybody
        } else {
            Whose::Ours
        };
        if !can_stand(types, self.aim, self.name, hit, whose) {
            return Meaning::Nothing;
        }
        if let Some(meaning) = by_place(types, hit) {
            return meaning;
        }
        if let Some(found) = self.world.lexical(hit.word(), hit) {
            return match self.aim {
                Aim::OfValues { .. } => Meaning::of(types.name(hit), hit),
                _ => Meaning::Found(found),
            };
        }
        let Aim::OfValues { .. } = self.aim else {
            return Meaning::Nothing;
        };
        // Without a class around it a name stands for something at the top level. That also goes first where the class
        // has the name from above, but it needs the packages, so it is looked for last.
        match types.of_this(hit) {
            Look::Nobody => return Meaning::Nothing,
            Look::Found(member) => {
                let mut all = member.found.iter();
                if all.all(|node| matches!(self.kin.has(number, types, node), Belongs::No)) {
                    return Meaning::Nothing;
                }
            }
            _ => {}
        }
        Meaning::of(types.name(hit), hit)
    }

    /// An example can use a published copy of the package that the target lies in: the same address, another file.
    fn has_other_copy(&self, number: usize) -> bool {
        let own = self.choices.of(self.world, self.home).unwrap_or_default();
        let Some((package, folder)) = self.projects[own].project.packages.home(self.home) else {
            return false;
        };
        let other = self.projects[number].project.packages.has(package);
        other.is_some_and(|other| other != folder)
    }
}

/// The files that have the label of a name with `_` and not the name itself. Nobody can write it as a label unless a
/// constructor has a parameter `this._x`.
fn labelled<'a>(
    world: &World<'a>,
    name: &'a str,
    files: &[(F<'a>, ProjectPath)],
) -> Result<Vec<(F<'a>, ProjectPath)>, Refusal> {
    let sets_it = |hit: &N<'a>| {
        let parent = hit.parent().filter(|parent| {
            hit.word() == name
                && parent.has(Flags::NAMED)
                && parent.has(Flags::THIS | Flags::DECLARING)
        });
        parent.is_some_and(|parent| matches!(parent.kind, Kind::Parameter(_)))
    };
    let mut trees = files.iter().filter_map(|(file, _)| world.tree(file));
    let Some(label) = label(name).filter(|_| trees.any(|tree| tree.hits.iter().any(sets_it)))
    else {
        return Ok(Vec::new());
    };
    let known: HashSet<&ProjectPath> = files.iter().map(|(_, path)| path).collect();
    let more = world.context.scan(Language::Dart, |path, text| {
        let places = places(label, text.as_str());
        (!places.is_empty() && !known.contains(path)).then_some(places)
    })?;
    let more = found(Ok(more)).into_iter().map(|(path, places)| {
        let file = world.own_file(&path);
        world.ask(file, &places);
        (file, path)
    });
    Ok(more.collect())
}

/// What the question is about, and what is declared there: both halves of a property.
fn aim<'a>(
    types: &mut Types<'_, 'a>,
    symbol: &Symbol,
    home: F<'a>,
) -> Result<(Aim<'a>, Ns<'a>), Refusal> {
    let world = types.project.world;
    let at = world
        .source(home)
        .and_then(|text| text.offset(symbol.place.at));
    let hits = world.tree(home).map_or(&[][..], |tree| tree.hits);
    let name = hits.iter().find(|hit| Some(hit.start as usize) == at);
    let Some(mut target) = name.and_then(|name| declared_by(name)) else {
        let message = format!("nothing is declared at {}", symbol.place);
        return Err(Refusal::new(Reason::NoSymbol, message));
    };
    let one = |node: N<'a>| world.arena.list(&[node]);
    if around(target).is_none() {
        // Also the prefix of an import, which counts in all files of the library.
        let found = types.project.top_level(home, target.name(), Whose::Ours);
        let library = types.project.library(home);
        return Ok((Aim::TopLevel(library), found.unwrap_or_default()));
    }
    if target.has(Flags::THIS) && matches!(target.kind, Kind::Parameter(_)) {
        // `this.x` names the field.
        target = types.field_named(target, target.name()).unwrap_or(target);
    }
    let Some(class) = class_of(target) else {
        let is_known_outside = target.has(Flags::NAMED)
            || matches!(
                target.parent().map(|around| around.kind),
                Some(Kind::Constructor(_) | Kind::Primary(_))
            );
        let is_parameter = matches!(target.kind, Kind::Parameter(_)) && is_known_outside;
        return Ok(if is_parameter {
            (Aim::Parameter, one(target))
        } else {
            (Aim::Local, one(target))
        });
    };
    match target.kind {
        Kind::Constructor(_) | Kind::Primary(_) if target.name().is_empty() => {
            let message = format!(
                "a constructor without a name is called by the name of its class: ask for {}",
                class.name()
            );
            Err(Refusal::new(Reason::Unsupported, message))
        }
        Kind::Constructor(_) | Kind::Primary(_) => Ok((Aim::OfClass, one(target))),
        _ => {
            let is_static = target.has(Flags::STATIC);
            let halves = world.member(class, target.name()).iter().copied();
            let halves: Vec<N> = halves
                .filter(|half| half.has(Flags::STATIC) == is_static)
                .collect();
            let by_extension = matches!(
                class.kind,
                Kind::Class(Class {
                    kind: ClassKind::Extension,
                    ..
                })
            );
            let aim = if is_static {
                Aim::OfClass
            } else {
                Aim::OfValues { by_extension }
            };
            Ok((aim, world.arena.list(&halves)))
        }
    }
}

/// Can the target be meant where this name stands? That saves the types of many places, and proves some that would stay
/// open without it.
fn can_stand<'a>(
    types: &mut Types<'_, 'a>,
    aim: Aim,
    name: &str,
    hit: N<'a>,
    whose: Whose,
) -> bool {
    let Some(parent) = hit.parent() else {
        return true;
    };
    let is_label = matches!(parent.kind, Kind::Argument { name, .. } if name == hit);
    if hit.word() != name {
        let is_handed_on = parent.has(Flags::SUPER);
        return is_label || is_handed_on && matches!(parent.kind, Kind::Parameter(_));
    }
    match (aim, parent.kind) {
        // What a class has is not what its values have.
        (Aim::OfValues { .. }, Kind::Member { target, name, .. }) if name == hit => {
            !matches!(types.value(target), Ty::Class(..))
        }
        (Aim::OfClass, Kind::Member { target, name, .. }) if name == hit => {
            names_class(types, target, whose)
        }
        (Aim::OfClass, Kind::NamedType { name, prefix, .. }) if name == hit => prefix.is_some(),
        (Aim::OfClass, Kind::FieldPattern { .. }) => false,
        (Aim::OfClass, _) => !is_label && !matches!(parent.kind, Kind::Combinator { .. }),
        (Aim::Parameter, Kind::Member { name, .. }) => name != hit,
        (_, Kind::NamedType { .. } | Kind::Combinator { .. } | Kind::Shorthand { .. }) => false,
        _ => true,
    }
}

/// Can this be the name of a class? A value has no static members and no constructors.
fn names_class<'a>(types: &mut Types<'_, 'a>, node: N<'a>, whose: Whose) -> bool {
    let name = match node.kind {
        Kind::Name(_) => node,
        Kind::Member { name, .. } => name,
        Kind::Instantiation { target, .. } => return names_class(types, target, whose),
        _ => return false,
    };
    match by_scope(&mut types.project, name, whose) {
        Some(Ok(found)) => {
            let mut found = found.iter();
            found.any(|one| matches!(one.kind, Kind::Class(_) | Kind::Alias(_)))
        }
        Some(Err(_)) => true,
        None => false,
    }
}

/// The file that is looked at, for places in the answer.
struct Here<'t> {
    path: &'t ProjectPath,
    source: &'t SourceText,
}

impl Here<'_> {
    fn place(&self, at: u32) -> Place {
        Place {
            path: self.path.clone(),
            at: self.source.position(at as usize),
        }
    }

    fn open(&self, at: u32, doubt: Doubt) -> Open {
        let at = self.source.position(at as usize);
        Open::at(self.path.clone(), at, doubt.why, doubt.to_string())
    }

    /// A name in a part of the text that the parser does not understand.
    fn lost(&self, at: u32, mistake: Mistake) -> Open {
        let line = self.source.position(mistake.at as usize).line();
        let message = format!(
            "the text here is not understood: line {line} should have {}",
            mistake.expected
        );
        Open::at(
            self.path.clone(),
            self.source.position(at as usize),
            Why::Syntax,
            message,
        )
    }
}

/// The declaration that this is the name of.
fn declared_by<'a>(name: N<'a>) -> Option<N<'a>> {
    let parent = name.parent()?;
    let is_own = match parent.kind {
        Kind::Constructor(constructor) => name.is(constructor.name.or(constructor.head)),
        Kind::VariablePattern { assigns, .. } => !assigns,
        _ => name.is(parent.name_node()),
    };
    is_own.then_some(parent)
}

/// Does this name mean the member that it leads to, and never one that overrides it? So it is behind `super`, and where a
/// constructor sets a field.
fn is_exact(name: N, member: N) -> bool {
    let Some(parent) = name.parent() else {
        return false;
    };
    match parent.kind {
        Kind::Parameter(_) => parent.has(Flags::THIS | Flags::SUPER),
        Kind::FieldInitializer { name: field, .. } => field == name,
        Kind::Argument { name: label, .. } if label == name => {
            // The label of a field is one for a primary constructor.
            let callee = parent.parent().map(|call| call.kind);
            class_of(member).is_some()
                || matches!(callee, Some(Kind::Call { callee, .. }) if is_behind_super(callee))
        }
        _ => is_behind_super(parent),
    }
}

/// Is it `super.name`? In a mixin that is what the class with the mixin has above it, which can be anything that
/// overrides the member the mixin knows.
fn is_behind_super(node: N) -> bool {
    let is_there = match node.kind {
        Kind::Member { target, .. } => matches!(target.kind, Kind::Super),
        _ => false,
    };
    let is_mixin =
        |node: N| matches!(node.kind, Kind::Class(class) if class.kind == ClassKind::Mixin);
    is_there && !node.ancestors().any(is_mixin)
}

/// What a declaration stands in. Nothing: it stands at the top level.
fn around<'a>(node: N<'a>) -> Option<N<'a>> {
    let parent = node.parent()?;
    match parent.kind {
        Kind::Fields(_) => parent.parent(),
        _ => Some(parent),
    }
}

fn kind(name: N) -> UseKind {
    match name.parent().map(|parent| parent.kind) {
        Some(Kind::Combinator { .. }) => UseKind::Import,
        Some(Kind::Argument { name: label, .. }) if label == name => UseKind::Label,
        _ => UseKind::Use,
    }
}

#[cfg(test)]
mod tests;
