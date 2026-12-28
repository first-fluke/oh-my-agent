//! References: every place that has the name is a use, something else, or open.

mod generated;
mod kind;
mod text;

use std::collections::BTreeMap;
use std::path::Path;

use oma_code_core::{
    Answer, Context, Flag, Found, Language, Open, Place, ProjectPath, Reason, Refusal, SourceText,
    Symbol, Use, UseKind, Why, Word,
};

use crate::doubt::Doubt;
use crate::kin::{Belongs, Kin};
use crate::meaning::{Meaning, by_place};
use crate::names::by_scope;
use crate::packages::Choices;
use crate::programs::Programs;
use crate::project::{Project, Whose};
use crate::refs::generated::{Listed, Missing};
use crate::scope::{class_of, declared_with};
use crate::syntax::arena::Arena;
use crate::syntax::ast::{Class, ClassKind, Flags, Kind, N, Ns};
use crate::syntax::parser::Mistake;
use crate::types::{Look, Ty, Types};
use crate::world::{F, L, World, directive};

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
    let arena = Arena::default();
    let mut names = vec![arena.text(name)];
    let mut world = World::new(&arena, context, Some(arena.list(&names)), named_sdk);
    // What the outline of a file does not have is most often declared in a function.
    let is_inside = symbol.flags.contains(&Flag::Local);
    if is_inside && target(&world, &names, symbol).is_some_and(is_local) {
        let files = with_names(&world, &names, vec![symbol.place.path.clone()]);
        return Search::new(&world, symbol, &names, files, Vec::new(), None)?.run();
    }
    expect_sdk(&world, symbol);
    if name.starts_with('_') {
        let library = Own::of(&world, &symbol.place.path);
        let files = with_names(&world, &names, library.files);
        let search = Search::new(&world, symbol, &names, files, library.missing, None)?;
        // Nobody else can say it, unless a constructor makes a label of it.
        let label = label(names[0]).filter(|_| search.sets_label());
        if library.is_known && label.is_none() {
            return search.run();
        }
        names.extend(label);
        world = World::new(&arena, context, Some(arena.list(&names)), named_sdk);
        expect_sdk(&world, symbol);
    }
    // Only a proven top-level target can do without the package graph. The tree
    // stays in the world for aim and the search itself.
    world.top_level_only =
        symbol.name == symbol.own_name && target(&world, &names, symbol).is_some_and(is_top_level);
    let listed = Listed::new(&world);
    // Where a name stands, also in comments and texts. All names are ASCII, so bytes that are no text hide none.
    let looked = context.scan(Language::Dart, |path, text| {
        let text = text.as_str();
        let seen = (places(&names, text), listed.leads(path, text));
        (!seen.0.is_empty() || !seen.1.is_empty()).then_some(seen)
    })?;
    looked.and_then(|looked| {
        let (mut files, mut leads) = (Vec::new(), Vec::new());
        for (path, (places, more)) in looked {
            if !more.is_empty() {
                leads.push((path.clone(), more));
            }
            if !places.is_empty() {
                files.push((path, places));
            }
        }
        let beside = listed.follow(&world, &names, leads)?;
        files.extend(beside.files);
        let programs = listed.between.map(|leads| Programs::new(&world, leads));
        let search = Search::new(&world, symbol, &names, files, beside.missing, programs)?;
        Ok(search.run()?.with_open(beside.unread))
    })
}

/// A member can come from a class of the SDK, and other names nearly never lead there.
fn expect_sdk(world: &World, symbol: &Symbol) {
    if symbol.name != symbol.own_name {
        world.expect_sdk(world.own_file(&symbol.place.path));
    }
}

/// The library that a file belongs to.
struct Own<'a> {
    files: Vec<ProjectPath>,
    /// Its parts that are not there.
    missing: Vec<Missing<'a>>,
    /// Nothing else can belong to it. Otherwise a line of it is not understood, a part of it is there and cannot be read,
    /// or it is a part itself and no library lists it.
    is_known: bool,
}

impl<'a> Own<'a> {
    fn of(world: &World<'a>, path: &ProjectPath) -> Self {
        let home = world.own_file(path);
        let (_, packages) = Choices::new(world, &[home]);
        let mut project = Project::new(world, packages.into_iter().next().unwrap_or_default());
        let library = project.library(home);
        let paths = library.files.iter().filter_map(|file| file.own);
        let mut own = Own {
            files: paths
                .filter_map(|path| ProjectPath::new(path).ok())
                .collect(),
            missing: Vec::new(),
            is_known: library.lonely.is_none() && project.unclear(library).is_none(),
        };
        for part in library.missing {
            let file = world.file_of(part);
            let uri = directive(part).map_or("", |one| one.uri);
            let place = project.place(uri, file);
            own.is_known &= !place.is_some_and(|part| Path::new(part.path).is_file());
            own.missing.push(Missing {
                file,
                at: part.start,
                uri: uri.to_owned(),
                is_part: true,
            });
        }
        own
    }
}

/// Those of these files that have a name, each with the places.
fn with_names(
    world: &World,
    names: &[&str],
    files: Vec<ProjectPath>,
) -> Vec<(ProjectPath, Vec<u32>)> {
    let files = files.into_iter().map(|path| {
        let places = places(names, world.text(world.own_file(&path)));
        (path, places)
    });
    files.filter(|(_, places)| !places.is_empty()).collect()
}

/// Where the names stand, in the order of the text.
fn places(names: &[&str], text: &str) -> Vec<u32> {
    let mut all = Vec::new();
    for name in names {
        let word = Word::new(name, Language::Dart);
        all.extend(word.places(text).map(|at| at as u32));
    }
    all.sort_unstable();
    all
}

/// Who calls a constructor with `{this._x}` calls it `x`.
fn label(name: &str) -> Option<&str> {
    let label = name.strip_prefix('_')?;
    label
        .starts_with(|first: char| first.is_ascii_alphabetic())
        .then_some(label)
}

/// What the target is, which says who can mean it.
#[derive(Clone, Copy)]
enum Aim<'a> {
    /// It is declared at the top level of this library. Scopes and imports say everything, so no type is needed.
    TopLevel(L<'a>),
    /// It is declared in a function and has no meaning outside of its file.
    Local,
    /// Values have it: a field, a property or a method. What an extension or an extension type declares only the type of
    /// a value has, and no value says it when the program runs.
    OfValues { by_type: bool },
    /// A class has it: a static member, a constructor with a name or a constant of an enum.
    OfClass,
    /// A parameter that other files can name.
    Parameter,
}

struct Search<'w, 'a> {
    world: &'w World<'a>,
    symbol: &'w Symbol,
    projects: Vec<Types<'w, 'a>>,
    choices: Choices,
    /// Those that have the name, in the order of their paths.
    files: Vec<(F<'a>, ProjectPath)>,
    missing: Vec<Missing<'a>>,
    name: &'a str,
    /// Others call it by a label that does not begin with `_`.
    has_label: bool,
    home: F<'a>,
    aim: Aim<'a>,
    /// The extension that the target is a member of, by its name.
    extension: Option<&'a str>,
    kin: Kin<'a>,
    /// Who can see the target, and who can meet it when a program runs. Nothing: only its library is searched.
    programs: Option<Programs<'w, 'a>>,
    /// By the number of the file, and the place in it.
    found: BTreeMap<(usize, u32), Result<Use, Open>>,
    /// The projects are looked at under a condition.
    supposes: bool,
}

impl<'w, 'a> Search<'w, 'a> {
    fn new(
        world: &'w World<'a>,
        symbol: &'w Symbol,
        names: &[&'a str],
        looked: Vec<(ProjectPath, Vec<u32>)>,
        missing: Vec<Missing<'a>>,
        programs: Option<Programs<'w, 'a>>,
    ) -> Result<Self, Refusal> {
        let mut files = Vec::new();
        for (path, places) in looked {
            let file = world.own_file(&path);
            world.ask(file, &places);
            files.push((file, path));
        }
        let home = world.own_file(&symbol.place.path);
        if !files.iter().any(|(file, _)| *file == home) {
            // A file that is not in the list of the project, like one that Git ignores.
            world.ask(home, &places(names, world.text(home)));
            files.push((home, symbol.place.path.clone()));
        }
        files.sort_by(|(_, one), (_, other)| one.cmp(other));

        let of_files = files.iter().map(|(file, _)| *file);
        let of_files = of_files.chain(missing.iter().map(|one| one.file));
        let (choices, packages) = Choices::new(world, &of_files.collect::<Vec<F>>());
        let projects = packages.into_iter().map(|packages| {
            let mut project = Project::new(world, packages);
            project.asked = Some(home);
            Types::new(project)
        });
        let mut projects: Vec<Types> = projects.collect();
        let are_several = projects.len() > 1;
        let own = &mut projects[choices.of(world, home).unwrap_or_default()];
        let (aim, wanted) = aim(own, symbol, home)?;
        let kin = Kin::new(own, wanted, are_several);
        Ok(Search {
            world,
            symbol,
            projects,
            choices,
            files,
            missing,
            name: names[0],
            has_label: names.len() > 1,
            home,
            aim,
            extension: extension_of(wanted),
            kin,
            programs,
            found: BTreeMap::new(),
            supposes: false,
        })
    }

    fn run(mut self) -> Answer<Vec<Use>> {
        let besides = [self.not_generated(), self.without_name()];
        self.look_through()?;
        let mut cases = Vec::new();
        while let Some(case) = self.world.case_besides(&cases, true) {
            cases.push(case);
            self.suppose(case)?;
            self.look_through()?;
        }
        let (mut uses, mut open) = (Vec::new(), Vec::new());
        for found in self.found.into_values() {
            match found {
                Ok(one) => uses.push(one),
                Err(place) => open.push(place),
            }
        }
        open.extend(besides.into_iter().flatten());
        Ok(Found::new(uses, open))
    }

    /// From here on this condition holds, by which directives lead to other files. What is a use in any case is one.
    fn suppose(&mut self, case: &'a str) -> Result<(), Refusal> {
        for types in &mut self.projects {
            *types = Types::new(types.project.under(case));
        }
        let are_several = self.projects.len() > 1;
        let own = &mut self.projects[self.choices.of(self.world, self.home).unwrap_or_default()];
        let wanted;
        (self.aim, wanted) = aim(own, self.symbol, self.home)?;
        self.extension = extension_of(wanted);
        self.kin = Kin::new(own, wanted, are_several);
        self.supposes = true;
        Ok(())
    }

    fn look_through(&mut self) -> Result<(), Refusal> {
        let files = std::mem::take(&mut self.files);
        for (number, (file, path)) in files.iter().enumerate() {
            self.world.context.check()?;
            if let Some(source) = self.world.source(file) {
                let here = Here {
                    number,
                    path,
                    source,
                };
                self.look_at(file, &here);
            }
        }
        self.files = files;
        Ok(())
    }

    fn look_at(&mut self, file: F<'a>, here: &Here) {
        let number = self.choices.of(self.world, file).unwrap_or_default();
        let has_copy = self.has_other_copy(number);
        let by_type = matches!(self.aim, Aim::OfClass | Aim::OfValues { by_type: true });
        if !self.can_matter(file, by_type) {
            return;
        }
        let project = &mut self.projects[number].project;
        // A name with `_` belongs to its library. Only its label can stand elsewhere.
        let is_hidden = self.name.starts_with('_') && {
            let home = project.library(self.home);
            !project.may_belong(file, home)
        };
        match self.aim {
            Aim::Local if file != self.home => return,
            Aim::TopLevel(library)
                if !has_copy
                    && !project.sees(file, self.name, library)
                    && !project.combines(file, self.name) =>
            {
                return;
            }
            _ => {}
        }
        if let Some(extension) = self.extension.filter(|_| !has_copy) {
            let home = project.library(self.home);
            if !project.sees(file, extension, home) {
                return;
            }
        }
        let Some(tree) = self.world.tree(file) else {
            return;
        };
        for &hit in tree.hits {
            // Its own name is the declaration and no use.
            let is_own = declared_by(hit).is_some_and(|node| self.kin.wanted.contains(&node));
            if is_own || is_hidden && hit.word() == self.name || self.is_known(here, hit.start) {
                continue;
            }
            let found = match hit.parent().map(|parent| parent.kind) {
                Some(Kind::Symbol(_)) => self.by_symbol(number, hit),
                _ => self.is_use(number, hit, has_copy),
            };
            self.note(here, hit.start, self.kind(hit), found);
        }
        let text = here.source.as_str();
        let is_name = |at: u32| text[at as usize..].starts_with(self.name);
        for &(at, mistake) in tree.lost {
            if !(is_hidden && is_name(at)) {
                let lost = || Err(here.lost(at, mistake));
                self.found.entry((here.number, at)).or_insert_with(lost);
            }
        }
        if is_hidden {
            return;
        }
        let texts = tree.texts.iter().copied();
        let texts: Vec<(u32, N)> = texts.filter(|&(at, _)| is_name(at)).collect();
        for (at, node) in texts {
            if !self.is_known(here, at) {
                let written = &text[node.start as usize..node.end as usize];
                let found = self.by_text(number, node, written);
                self.note(here, at, UseKind::Text, found);
            }
        }
    }

    /// Can a name in this file mean the target? In a type, only when the file sees where the target or what it overrides
    /// is declared. On a value without a type, when a program can have both files.
    fn can_matter(&self, file: F<'a>, by_type: bool) -> bool {
        let programs = match (self.aim, &self.programs) {
            (Aim::TopLevel(_) | Aim::Local, _) | (_, None) => return true,
            (_, Some(programs)) => programs,
        };
        let above = self.kin.overrides().iter();
        let above = above.map(|one| self.world.file_of(one));
        std::iter::once(self.home).chain(above).any(|home| {
            home.own.is_none()
                || if by_type {
                    programs.sees(file, home)
                } else {
                    programs.have_both(file, home)
                }
        })
    }

    /// Is it a use in another case already?
    fn is_known(&self, here: &Here, at: u32) -> bool {
        matches!(self.found.get(&(here.number, at)), Some(Ok(_)))
    }

    fn note(&mut self, here: &Here, at: u32, kind: UseKind, found: Result<bool, Doubt<'a>>) {
        let key = (here.number, at);
        match found {
            Ok(true) => {
                let place = here.place(at);
                self.found.insert(key, Ok(Use { place, kind }));
            }
            Ok(false) => {}
            // A file for another condition need not have every name.
            Err(doubt) if self.supposes && doubt.says_nobody(self.name) => {}
            Err(doubt) => {
                let open = || Err(here.open(at, doubt));
                self.found.entry(key).or_insert_with(open);
            }
        }
    }

    /// Does this name mean the target?
    fn is_use(&mut self, number: usize, hit: N<'a>, has_copy: bool) -> Result<bool, Doubt<'a>> {
        let meaning = match self.aim {
            Aim::TopLevel(_) | Aim::Local => self.by_scope(number, hit, has_copy),
            _ => self.by_type(number, hit, has_copy),
        };
        let both;
        let (all, unknown) = match meaning {
            Meaning::Nothing => return Ok(false),
            Meaning::Untyped => (&[][..], Some(Doubt::untyped(hit.word()))),
            Meaning::Unknown(doubt) => (&[][..], Some(doubt)),
            Meaning::Found(all) => (all, None),
            Meaning::Own(ref node) => (std::slice::from_ref(node), None),
            Meaning::Both(own, others) => {
                both = [own, others.unwrap_or_default()].concat();
                (&both[..], others.err())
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
        match unknown {
            Some(doubt) if self.can_be_meant(hit, doubt) => Err(doubt),
            _ => answer,
        }
    }

    /// Nobody knows what this name means. Can it be the target all the same?
    fn can_be_meant(&self, hit: N<'a>, doubt: Doubt<'a>) -> bool {
        let by_type = matches!(self.aim, Aim::OfValues { by_type: true });
        if doubt.is_of_a_type() {
            return self.can_matter(self.world.file_of(hit), true);
        }
        // Everything that a value itself has can be meant when the value has no type.
        !(by_type && (doubt.why == Why::Untyped || doubt.comes_from_nothing(self.name)))
    }

    // ---- what a name means, as far as it can mean the target

    fn by_scope(&mut self, number: usize, hit: N<'a>, has_copy: bool) -> Meaning<'a> {
        if matches!(self.aim, Aim::Local) && self.world.lexical(hit.word(), hit).is_none() {
            // Nothing around it has this name, so it comes from outside of the function.
            return Meaning::Nothing;
        }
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

    /// Does a constructor have a parameter like `{this._x}`? Everybody can call that with `x: 1`.
    fn sets_label(&self) -> bool {
        let trees = self
            .files
            .iter()
            .filter_map(|(file, _)| self.world.tree(file));
        let mut around = trees.flat_map(|tree| tree.hits.iter().filter_map(|hit| hit.parent()));
        around.any(|node| {
            let is_named = node.has(Flags::NAMED) && node.has(Flags::THIS | Flags::DECLARING);
            is_named && matches!(node.kind, Kind::Parameter(_))
        })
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

/// What is declared at the place of the symbol. Its file is read for these names, unless somebody has done that.
fn target<'a>(world: &World<'a>, names: &[&str], symbol: &Symbol) -> Option<N<'a>> {
    let home = world.own_file(&symbol.place.path);
    world.ask(home, &places(names, world.text(home)));
    let at = world.source(home)?.offset(symbol.place.at)?;
    let mut hits = world.tree(home)?.hits.iter();
    declared_by(hits.find(|hit| hit.start as usize == at)?)
}

/// What the question is about, and what is declared there: both halves of a property.
fn aim<'a>(
    types: &mut Types<'_, 'a>,
    symbol: &Symbol,
    home: F<'a>,
) -> Result<(Aim<'a>, Ns<'a>), Refusal> {
    let world = types.project.world;
    let Some(mut target) = target(world, &[], symbol) else {
        let message = format!("nothing is declared at {}", symbol.place);
        return Err(Refusal::new(Reason::NoSymbol, message));
    };
    let one = |node: N<'a>| world.arena.list(&[node]);
    if is_top_level(target) {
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
        return Ok(if is_local(target) {
            (Aim::Local, world.arena.list(&together(target)))
        } else {
            (Aim::Parameter, one(target))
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
            let by_type = matches!(
                class.kind,
                Kind::Class(Class {
                    kind: ClassKind::Extension | ClassKind::ExtensionType,
                    ..
                })
            );
            let aim = if is_static {
                Aim::OfClass
            } else {
                Aim::OfValues { by_type }
            };
            Ok((aim, world.arena.list(&halves)))
        }
    }
}

fn is_top_level(target: N) -> bool {
    around(target).is_none()
}

/// Is it declared in a function, and nobody outside of its file can name it? That is not so for a parameter with a
/// label, or for one of a constructor, to which `super.x` can lead.
fn is_local(target: N) -> bool {
    let is_of_constructor = || {
        let parent = target.parent().map(|around| around.kind);
        matches!(parent, Some(Kind::Constructor(_) | Kind::Primary(_)))
    };
    let is_known_outside = matches!(target.kind, Kind::Parameter(_))
        && (target.has(Flags::NAMED) || is_of_constructor());
    around(target).is_some() && class_of(target).is_none() && !is_known_outside
}

/// The places that declare the same as this one, with itself.
fn together<'a>(target: N<'a>) -> Vec<N<'a>> {
    match target.kind {
        Kind::VariablePattern { .. } => declared_with(target),
        _ => vec![target],
    }
}

/// The name of the extension that these are members of. Only who sees an extension can use what it has.
fn extension_of<'a>(wanted: Ns<'a>) -> Option<&'a str> {
    let class = class_of(wanted.first()?)?;
    let is_one = matches!(
        class.kind,
        Kind::Class(Class {
            kind: ClassKind::Extension,
            ..
        })
    );
    is_one.then(|| class.name())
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
        // A pattern reads what values have, and declares variables.
        (Aim::OfClass | Aim::Parameter, Kind::FieldPattern { .. }) => false,
        (Aim::OfClass | Aim::Parameter, Kind::VariablePattern { assigns: false, .. }) => false,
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
    number: usize,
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

/// The declaration at the top level that this one stands in, or itself.
fn outermost<'a>(node: N<'a>) -> N<'a> {
    let all = std::iter::successors(Some(node), |node| around(node));
    all.last().unwrap_or(node)
}

#[cfg(test)]
mod tests;
