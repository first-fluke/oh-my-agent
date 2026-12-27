//! Find users of a changed Dart declaration before asking the analyzer.
//!
//! Most edits end at the first comparison. Only a change visible outside a file needs
//! the directives of the project. Only its possible users need more than directives.

mod shape;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use oma_code_core::dependents::{Brings, Links, Surface, dependents as reached, differences};
use oma_code_core::{
    Answer, Change, Context, Found, Language, Open, ProjectPath, Refusal, SourceText, Why,
};
use rustc_hash::FxHashMap;

use crate::packages::Choices;
use crate::project::Project;
use crate::syntax::arena::Arena;
use crate::syntax::ast::{Directive, DirectiveKind, Kind, Ns};
use crate::syntax::parser;
use crate::world::{World, directive};

pub fn dependents(context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
    let (dart, settings): (Vec<_>, Vec<_>) = changes
        .iter()
        .cloned()
        .partition(|change| Language::of(&change.path) == Some(Language::Dart));
    let open = settings.into_iter().map(|change| {
        Open::file(
            change.path,
            Why::Undecided,
            "a change of Dart settings can affect the whole project",
        )
    });
    let changed = differences(context, &dart, |_, text| shape::before(text))?;
    changed.with_open(open).and_then(|changed| {
        if changed.is_empty() {
            return Ok(Found::new(Vec::new(), Vec::new()));
        }
        context.unignored_files()?.and_then(|files| {
            let arena = Arena::default();
            let world = World::new(&arena, context, None, None).with_files(files);
            let dart = world
                .files()
                .iter()
                .filter(|file| Language::of(file) == Some(Language::Dart));
            let scan = context.scan_files(dart.cloned().collect(), header, |_| false)?;
            scan.and_then(|headers| {
                let files = Files::new(&world, headers)?;
                let users = reached(context, Language::Dart, &files, &changed)?;
                Ok(users.map(|mut users| {
                    users.retain(|file| !changes.iter().any(|change| change.path == *file));
                    users
                }))
            })
        })
    })
}

struct Edge {
    uri: String,
    kind: DirectiveKind,
    brings: BTreeSet<Brings>,
}

/// A directive can name more than one file. Look at every choice, including
/// conditional imports meant for another platform.
fn edges(nodes: Ns) -> Vec<Edge> {
    let mut edges = Vec::new();
    for one in nodes.iter().filter_map(|node| directive(node)) {
        let others = one.others.iter().map(|&(_, uri)| uri);
        for uri in std::iter::once(one.uri).chain(others) {
            if !uri.is_empty() && !uri.starts_with("dart:") {
                edges.push(Edge {
                    uri: uri.to_owned(),
                    kind: one.kind,
                    brings: brings(one),
                });
            }
        }
    }
    edges
}

fn header(_: &ProjectPath, text: &SourceText) -> Option<Vec<Edge>> {
    let arena = Arena::default();
    let text = text.as_str();
    let header = parser::header(&arena, 0, text);
    let mut edges = edges(header.directives);
    if header.broken {
        // A broken line can still lead to the file that has changed.
        for address in parser::addresses(text) {
            if !edges.iter().any(|edge| edge.uri == address.uri) {
                edges.push(Edge {
                    kind: DirectiveKind::Import,
                    uri: address.uri.to_owned(),
                    brings: BTreeSet::from([all()]),
                });
            }
        }
    }
    (!edges.is_empty()).then_some(edges)
}

fn all() -> Brings {
    Brings::All {
        but: BTreeSet::new(),
    }
}

fn brings(one: &Directive) -> BTreeSet<Brings> {
    let exports = one.kind == DirectiveKind::Export;
    let prefix = one.prefix.map(|name| name.word());
    let mut shown: Option<BTreeSet<&str>> = None;
    let mut but = BTreeSet::new();
    for clause in one.combinators {
        if let Kind::Combinator { hides, names } = clause.kind {
            let names = names.iter().map(|name| name.word());
            if hides {
                but.extend(names.map(str::to_owned));
            } else {
                let names = names.collect::<BTreeSet<_>>();
                match &mut shown {
                    None => shown = Some(names),
                    Some(before) => before.retain(|name| names.contains(name)),
                }
            }
        }
    }
    if let Some(names) = shown {
        let names = names.into_iter().filter(|name| !but.contains(*name));
        let names = names.map(|name| {
            let here = match (exports, prefix) {
                (true, _) => format!("export {name}"),
                (_, Some(prefix)) => format!("{prefix}.{name}"),
                _ => name.to_owned(),
            };
            Brings::One {
                name: name.to_owned(),
                here,
            }
        });
        // Even an empty selection is broken if the file is gone.
        return names.chain([Brings::Nothing]).collect();
    }
    let takes = match (one.kind, prefix) {
        (DirectiveKind::Export, _) => Brings::Names { but },
        (DirectiveKind::Part, _) => return BTreeSet::from([all(), Brings::Names { but }]),
        (_, Some(prefix)) => Brings::Object(prefix.to_owned()),
        _ => Brings::All { but },
    };
    BTreeSet::from([takes])
}

/// For the first comparison, use the import as written. For the walk, use the
/// resolved project path, also for a file that has since disappeared.
fn add(surface: &mut Surface, path: String, brings: BTreeSet<Brings>) {
    for one in &brings {
        if let Brings::One { name, here } = one
            && here.starts_with("export ")
        {
            surface.exports.insert(name.clone(), here.clone());
        }
    }
    surface.imports.entry(path).or_default().extend(brings);
}

struct Files<'a> {
    context: &'a Context,
    headers: FxHashMap<ProjectPath, Surface>,
    users: FxHashMap<ProjectPath, BTreeSet<ProjectPath>>,
}

impl<'a> Files<'a> {
    fn new(world: &World<'a>, headers: Vec<(ProjectPath, Vec<Edge>)>) -> Result<Self, Refusal> {
        let mut files = Self {
            context: world.context,
            headers: FxHashMap::default(),
            users: FxHashMap::default(),
        };
        let sources: Vec<_> = headers
            .iter()
            .map(|(path, _)| world.own_file(path))
            .collect();
        let (choices, packages) = Choices::new(world, &sources);
        let mut projects: Vec<_> = packages
            .into_iter()
            .map(|p| Project::new(world, p))
            .collect();
        for ((path, edges), source) in headers.into_iter().zip(sources) {
            world.context.check()?;
            let Some(number) = choices.of(world, source) else {
                continue;
            };
            let shares = edges.iter().any(|edge| edge.kind == DirectiveKind::Part);
            let mut parts = Vec::new();
            let mut imports = Vec::new();
            for edge in edges {
                let target = projects[number].place(&edge.uri, source);
                let Some(target) = target.and_then(|file| world.inside(file)) else {
                    continue;
                };
                if edge.kind == DirectiveKind::Part {
                    parts.push(target.clone());
                } else if shares && edge.kind == DirectiveKind::Import {
                    imports.push((target.clone(), edge.brings.clone()));
                }
                files.connect(&path, &target, edge.brings);
            }
            // A part sees the library's declarations, its other parts and its imports.
            for part in parts {
                if world.files().binary_search(&part).is_err() {
                    continue;
                }
                files.connect(&part, &path, BTreeSet::from([all()]));
                for (target, brings) in &imports {
                    files.connect(&part, target, brings.clone());
                }
            }
        }
        Ok(files)
    }

    fn connect(&mut self, from: &ProjectPath, to: &ProjectPath, brings: BTreeSet<Brings>) {
        let surface = self.headers.entry(from.clone()).or_default();
        add(surface, to.as_str().to_owned(), brings);
        self.users
            .entry(to.clone())
            .or_default()
            .insert(from.clone());
    }
}

impl Links for Files<'_> {
    fn importers(&self, file: &ProjectPath) -> Vec<ProjectPath> {
        self.users
            .get(file)
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    }

    fn targets(&self, path: &str, _: &ProjectPath) -> Vec<ProjectPath> {
        ProjectPath::new(path).into_iter().collect()
    }

    fn leads(&self, path: &str, _: &ProjectPath, file: &ProjectPath) -> bool {
        path == file.as_str()
    }

    fn read(&self, files: &[ProjectPath]) -> Result<Vec<Option<Surface>>, Refusal> {
        let read = |path: &ProjectPath, text: &SourceText| {
            let surface = self.headers.get(path).cloned().unwrap_or_default();
            Some(shape::user(text.as_str(), surface))
        };
        let found = self.context.look_into(files, read)?;
        Ok(found.into_iter().map(Result::unwrap_or_default).collect())
    }
}
