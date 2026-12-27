//! Definition: where the names at some places are declared.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

use oma_code_core::{
    Answer, Context, Declaration, Found, Location, Open, Place, Position, ProjectPath, SourceText,
    Why, name_at,
};

use crate::doubt::Doubt;
use crate::meaning::{Meaning, meaning};
use crate::packages::Choices;
use crate::project::Project;
use crate::scope::class_around;
use crate::syntax::arena::Arena;
use crate::syntax::ast::{Flags, Kind, N, Ns};
use crate::types::Types;
use crate::world::{F, World};

/// # Errors
/// The question is over, or a file with one of the places cannot be read.
pub fn definition(
    context: &Context,
    places: &[Place],
    named_sdk: Option<&str>,
) -> Answer<Vec<Vec<Declaration>>> {
    declared(context, places, named_sdk, false)
}

/// The same for a question about uses. There a name also means the variable that it declares itself, as in
/// `case Cart(:final total)`.
///
/// # Errors
/// The question is over, or a file with one of the places cannot be read.
pub fn meanings(
    context: &Context,
    places: &[Place],
    named_sdk: Option<&str>,
) -> Answer<Vec<Vec<Declaration>>> {
    declared(context, places, named_sdk, true)
}

fn declared(
    context: &Context,
    places: &[Place],
    named_sdk: Option<&str>,
    for_uses: bool,
) -> Answer<Vec<Vec<Declaration>>> {
    let arena = Arena::default();
    let mut names = Vec::new();
    let mut in_files: BTreeMap<&ProjectPath, Vec<u32>> = BTreeMap::new();
    for place in places {
        let text = context.read(&place.path)?;
        for name in names_at(&text, place.at) {
            let starts = in_files.entry(&place.path).or_default();
            starts.push(name.start as u32);
            names.push(arena.text(&text.as_str()[name]));
        }
    }
    let mut world = World::new(&arena, context, Some(arena.list(&names)), named_sdk);
    if !for_uses {
        world.near = places;
    }
    let mut files: Vec<F> = Vec::new();
    for (path, mut starts) in in_files {
        starts.sort_unstable();
        starts.dedup();
        let file = world.own_file(path);
        world.ask(file, &starts);
        files.push(file);
    }
    let (choices, packages) = Choices::new(&world, &files);
    let projects = packages
        .into_iter()
        .map(|packages| Types::new(Project::new(&world, packages)));
    let mut projects: Vec<Types> = projects.collect();

    let mut found: Vec<LeadsTo> = Vec::new();
    found.resize_with(places.len(), LeadsTo::default);
    let mut cases = Vec::new();
    loop {
        for (place, leads_to) in places.iter().zip(&mut found) {
            context.check()?;
            let file = world.own_file(&place.path);
            match name(&world, file, place.at) {
                Ok(name) => {
                    let types = &mut projects[choices.of(&world, file).unwrap_or_default()];
                    leads_to.add(&world, name, meaning(types, name), for_uses);
                }
                Err(doubt) => leads_to.doubt = Some(doubt),
            }
        }
        // Where a condition chooses the file, the name can be declared in each of them.
        let Some(case) = world.case_besides(&cases, false) else {
            break;
        };
        cases.push(case);
        for types in &mut projects {
            *types = Types::new(types.project.under(case));
        }
    }
    let mut open = Vec::new();
    let all = places.iter().zip(found).map(|(place, leads_to)| {
        let nobody = leads_to.nobody.filter(|_| leads_to.nodes.is_empty());
        if let Some(doubt) = leads_to.doubt.or(nobody) {
            let (path, message) = (place.path.clone(), doubt.to_string());
            open.push(Open::at(path, place.at, doubt.why, message));
        }
        let besides = leads_to.besides.iter();
        let besides = besides.filter(|node| !leads_to.nodes.contains(node));
        let nodes = leads_to.nodes.iter().chain(besides);
        nodes.map(|node| declared_at(&world, node)).collect()
    });
    let all = all.collect();
    Ok(Found::new(all, open))
}

/// What one of the places leads to, in all cases together.
#[derive(Default)]
struct LeadsTo<'a> {
    nodes: Vec<N<'a>>,
    /// A variable or a parameter that the name also stands for. That is the same in every case.
    besides: Ns<'a>,
    doubt: Option<Doubt<'a>>,
    /// In one of the cases nobody has the name. A file for one condition need not have what another one has, so that
    /// counts only when nothing is found at all.
    nobody: Option<Doubt<'a>>,
}

impl<'a> LeadsTo<'a> {
    fn add(&mut self, world: &World<'a>, name: N<'a>, meaning: Meaning<'a>, for_uses: bool) {
        let word = name.word();
        let found = match meaning {
            Meaning::Found(all) => Ok(all),
            Meaning::Own(node) => Ok(world.arena.list(&[node])),
            Meaning::Both(own, others) => {
                let is_own = own.iter().any(|node| Some(*node) == name.parent());
                let is_named = if for_uses {
                    !is_covered(world, own, others)
                } else {
                    // Who asks where something is declared stands there already.
                    !is_own
                };
                if is_named {
                    self.besides = own;
                }
                others
            }
            Meaning::Nothing => Err(Doubt::undecided("nothing declares {}", word)),
            Meaning::Untyped => Err(Doubt::untyped(word)),
            Meaning::Unknown(doubt) => Err(doubt),
        };
        match found {
            Ok(nodes) => {
                for node in nodes {
                    if !self.nodes.contains(node) {
                        self.nodes.push(node);
                    }
                }
            }
            Err(doubt) if doubt.says_nobody(word) => {
                self.nobody.get_or_insert(doubt);
            }
            Err(doubt) => {
                self.doubt.get_or_insert(doubt);
            }
        }
    }
}

/// Are the uses of this parameter also uses of what it stands for? That is so for `super.x`. But when the constructor
/// above is not in the project, nobody lists them.
fn is_covered<'a>(world: &World<'a>, own: Ns<'a>, others: Result<Ns<'a>, Doubt<'a>>) -> bool {
    let is_parameter = |node: &N| matches!(node.kind, Kind::Parameter(_)) && node.has(Flags::SUPER);
    let is_ours = |node: &N<'a>| world.file_of(node).own.is_some();
    own.iter().all(is_parameter) && others.is_ok_and(|others| others.iter().all(is_ours))
}

/// The names that can stand at a place, as offsets: in `'$a$b'` there are two, and outside of a text `a$b` is one.
fn names_at(text: &SourceText, at: Position) -> Vec<Range<usize>> {
    let (Some(whole), Some(offset)) = (name_at(text, at), text.offset(at)) else {
        return Vec::new();
    };
    let text = text.as_str();
    let width = text[offset..].chars().next().map_or(0, char::len_utf8);
    let cut = |signs: &[char]| {
        let before = text[whole.start..offset + width].rfind(signs);
        let start = before.map_or(whole.start, |at| whole.start + at + 1);
        let behind = text[start..whole.end].find(signs);
        start..behind.map_or(whole.end, |at| start + at)
    };
    let mut names = vec![cut(&['#']), cut(&['#', '$'])];
    names.dedup();
    names.retain(|name| !name.is_empty());
    names
}

/// The name at a place, as the tree has it.
fn name<'a>(world: &World<'a>, file: F<'a>, at: Position) -> Result<N<'a>, Doubt<'a>> {
    let none = Doubt::new(Why::NoName, "no name stands here", "");
    let (Some(tree), Some(text)) = (world.tree(file), world.source(file)) else {
        return Err(none);
    };
    let names = names_at(text, at);
    for name in &names {
        let is_here = |hit: &&N| hit.start as usize == name.start && hit.end as usize == name.end;
        if let Some(hit) = tree.hits.iter().find(is_here) {
            return Ok(hit);
        }
        let mut lost = tree.lost.iter();
        if lost.any(|&(start, _)| start as usize == name.start) {
            return Err(Doubt::new(
                Why::Syntax,
                "the text here is not understood",
                "",
            ));
        }
    }
    let text = "{} stands in a comment or a text";
    let name = names
        .first()
        .map(|name| world.arena.text(&world.text(file)[name.clone()]));
    Err(name.map_or(none, |name| Doubt::new(Why::Text, text, name)))
}

/// The place of the name of a declaration.
fn declared_at(world: &World, node: N) -> Declaration {
    let file = world.file_of(node);
    let start = place_of(node) as usize;
    let path = match file.own.map(ProjectPath::new) {
        Some(Ok(path)) => Location::Project(path),
        _ => Location::Outside(PathBuf::from(file.path)),
    };
    let at = world
        .source(file)
        .map_or(Position::START, |text| text.position(start));
    Declaration { path, at }
}

/// Where the name of a declaration begins. A constructor without a name has that of its class.
pub fn place_of(node: N) -> u32 {
    let name = match node.kind {
        Kind::Constructor(constructor) => constructor.name.or(constructor.head),
        Kind::Primary(constructor) => constructor
            .name
            .or_else(|| class_around(node).and_then(|class| class.name_node())),
        _ => node.name_node(),
    };
    name.unwrap_or(node).start
}

#[cfg(test)]
mod tests;
