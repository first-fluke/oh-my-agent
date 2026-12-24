//! References: every place that has the name is a use, something else, or open.

use oma_code_core::{
    Answer, Context, Found, Language, Open, Place, ProjectPath, Reason, Refusal, SourceText,
    Symbol, Use, UseKind, Why, Word,
};

use crate::doubt::Doubt;
use crate::names::by_scope;
use crate::packages::Choices;
use crate::project::{Project, Whose};
use crate::syntax::arena::Arena;
use crate::syntax::ast::{Flags, Kind, N, Ns};
use crate::syntax::parser::Mistake;
use crate::world::{F, L, World};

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
        let places = places(name, text.as_str());
        (!places.is_empty()).then_some(places)
    })?;
    looked.and_then(|files| {
        let arena = Arena::default();
        let world = World::new(
            &arena,
            context,
            Some(arena.list(&[arena.text(name)])),
            named_sdk,
        );
        Search::new(&world, symbol, files)?.run()
    })
}

fn places(name: &str, text: &str) -> Vec<u32> {
    let word = Word::new(name, Language::Dart);
    word.places(text).map(|at| at as u32).collect()
}

/// Whose names can mean the target.
enum Reach<'a> {
    /// Every file that sees its library.
    Library(L<'a>),
    /// Only its own file: it is declared in a function.
    File,
}

struct Search<'w, 'a> {
    world: &'w World<'a>,
    projects: Vec<Project<'w, 'a>>,
    choices: Choices,
    files: Vec<(F<'a>, ProjectPath)>,
    name: &'a str,
    home: F<'a>,
    /// The declaration, with both halves of a getter and a setter.
    wanted: Ns<'a>,
    reach: Reach<'a>,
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
            world.ask(home, &places(name, world.text(home)));
            files.push((home, symbol.place.path.clone()));
        }
        let of_files: Vec<F> = files.iter().map(|(file, _)| *file).collect();
        let (choices, packages) = Choices::new(world, &of_files);
        let projects = packages
            .into_iter()
            .map(|packages| Project::new(world, packages));
        let mut search = Search {
            world,
            projects: projects.collect(),
            choices,
            files,
            name,
            home,
            wanted: &[],
            reach: Reach::File,
            uses: Vec::new(),
            open: Vec::new(),
        };
        search.aim(symbol)?;
        Ok(search)
    }

    /// Finds the declaration that the question is about.
    fn aim(&mut self, symbol: &Symbol) -> Result<(), Refusal> {
        let world = self.world;
        let at = world
            .source(self.home)
            .and_then(|text| text.offset(symbol.place.at));
        let hits = world.tree(self.home).map_or(&[][..], |tree| tree.hits);
        let name = hits.iter().find(|hit| Some(hit.start as usize) == at);
        let Some(target) = name.and_then(|name| declared_by(name)) else {
            let message = format!("nothing is declared at {}", symbol.place);
            return Err(Refusal::new(Reason::NoSymbol, message));
        };
        if around(target).is_none() {
            let (home, name) = (self.home, self.name);
            let project = self.project(home);
            // Also the prefix of an import, which counts in all files of the library.
            let found = project.top_level(home, name, Whose::Ours);
            let library = project.library(home);
            self.wanted = found.unwrap_or_default();
            self.reach = Reach::Library(library);
        } else if is_member(target) {
            let message = "members of classes and named parameters are not built yet";
            return Err(Refusal::new(Reason::Unsupported, message));
        } else {
            self.wanted = world.arena.list(&[target]);
        }
        Ok(())
    }

    fn project(&mut self, file: F<'a>) -> &mut Project<'w, 'a> {
        let number = self.choices.of(self.world, file).unwrap_or_default();
        &mut self.projects[number]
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
        let name = self.name;
        let copy = match self.reach {
            Reach::File if file != self.home => return,
            Reach::File => None,
            Reach::Library(library) => {
                let copy = self.other_copy(file);
                if copy.is_none() && !self.project(file).sees(file, name, library) {
                    return;
                }
                copy
            }
        };
        let Some(tree) = self.world.tree(file) else {
            return;
        };
        for &hit in tree.hits {
            let project = self.project(file);
            let doubt = match by_scope(project, hit, Whose::Ours) {
                // A member, a label or something else that is never declared at the top level.
                None => continue,
                Some(Ok(found)) if found.iter().any(|node| self.wanted.contains(node)) => {
                    // Its own name is the declaration and no use.
                    if !declared_by(hit).is_some_and(|node| self.wanted.contains(&node)) {
                        self.uses.push(Use {
                            place: here.place(hit.start),
                            kind: kind(hit),
                        });
                    }
                    continue;
                }
                Some(Ok([])) if copy.is_some() => None,
                Some(Ok(_)) => continue,
                Some(Err(doubt)) => Some(doubt),
            };
            // Nobody in the project declares it. It is a name of others when a package has it.
            let project = self.project(file);
            let others = by_scope(project, hit, Whose::Anybody).and_then(Result::ok);
            let others = others.unwrap_or_default();
            if let Some(copy) = &copy
                && others
                    .iter()
                    .any(|node| project.world.file_of(node) == copy.file)
            {
                let text = "the project of this file uses another copy of the package {}";
                self.open
                    .push(here.open(hit.start, Doubt::new(Why::Undecided, text, copy.package)));
            } else if let Some(doubt) = doubt.filter(|_| others.is_empty()) {
                self.open.push(here.open(hit.start, doubt));
            }
        }
        self.open.extend(
            tree.lost
                .iter()
                .map(|&(at, mistake)| here.lost(at, mistake)),
        );
    }

    /// An example can use a published copy of the package that the target lies in: the same address, another file.
    fn other_copy(&mut self, file: F<'a>) -> Option<Copy<'a>> {
        let home = self.home;
        let (package, folder) = self.project(home).packages.home(home)?;
        let other = self
            .project(file)
            .packages
            .has(package)
            .filter(|other| *other != folder)?;
        let file = self
            .world
            .file(&format!("{other}{}", home.path.strip_prefix(folder)?));
        Some(Copy { package, file })
    }
}

/// The file of the target as another project has it.
struct Copy<'a> {
    package: &'a str,
    file: F<'a>,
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

/// Can the name stand behind a dot or in front of an argument?
fn is_member(node: N) -> bool {
    let of_class = matches!(around(node).map(|node| node.kind), Some(Kind::Class(_)));
    match node.kind {
        Kind::TypeParameter { .. } => false,
        Kind::Parameter(_) => {
            node.has(Flags::NAMED | Flags::THIS | Flags::SUPER)
                || matches!(node.parent().map(|node| node.kind), Some(Kind::Primary(_)))
        }
        _ => of_class,
    }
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
        _ => UseKind::Use,
    }
}

#[cfg(test)]
mod tests;
