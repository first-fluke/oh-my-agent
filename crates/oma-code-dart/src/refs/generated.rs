//! Files that a generator writes. Git often ignores them, so that no list has them, and they are not there before
//! somebody runs the generator.

use std::path::Path;

use oma_code_core::{Open, Position, ProjectPath, Why};
use rustc_hash::{FxHashMap, FxHashSet};

use super::{Aim, Search, outermost};
use crate::packages;
use crate::paths;
use crate::syntax::arena::Arena;
use crate::syntax::ast::{DirectiveKind, N};
use crate::syntax::parser;
use crate::world::{F, World, directive};

/// The files that are searched anyway, and what it takes to see which addresses lead to others. For any thread.
pub struct Listed<'w, 'a> {
    root: &'w str,
    files: FxHashSet<&'w str>,
    /// The `lib` folders of the packages in the project.
    packages: &'w FxHashMap<&'a str, &'a str>,
}

/// The address of a file in the project that the project does not list.
pub struct Lead {
    /// Where the directive begins that has it.
    at: u32,
    uri: String,
    path: String,
    is_part: bool,
}

/// Where addresses lead that the list does not have.
#[derive(Default)]
pub struct Beside<'a> {
    /// More files to search.
    pub files: Vec<ProjectPath>,
    pub missing: Vec<Missing<'a>>,
    /// Files that are there and that nobody can read.
    pub unread: Vec<Open>,
}

/// A file that the text of another one needs and that is not there.
pub struct Missing<'a> {
    pub file: F<'a>,
    pub at: u32,
    pub uri: String,
    pub is_part: bool,
}

/// From where nothing leads to the target.
#[derive(Default)]
struct Useless<'a> {
    /// Folders of packages.
    packages: FxHashSet<Option<&'a str>>,
    /// Files, each with the number of its project.
    files: FxHashSet<(usize, u32)>,
}

impl<'w, 'a> Listed<'w, 'a> {
    pub fn new(world: &'w World<'a>) -> Self {
        let files = world.files().iter().map(ProjectPath::as_str);
        Listed {
            root: world.root(),
            files: files.filter(|path| path.ends_with(".dart")).collect(),
            packages: world.own_packages(),
        }
    }

    /// The addresses in the text of this file that lead to none of the listed files.
    pub fn leads(&self, path: &ProjectPath, text: &str) -> Vec<Lead> {
        let folder = format!("{}/{}", self.root, paths::folder(path.as_str()));
        let mut leads = Vec::new();
        let mut add = |at: u32, uri: &str, is_part: bool| {
            let path = self.path(uri, &folder);
            leads.extend(path.map(|path| Lead {
                at,
                uri: uri.to_owned(),
                path,
                is_part,
            }));
        };
        let arena = Arena::default();
        let header = parser::header(&arena, 0, text);
        for node in header.directives {
            let Some(one) = directive(node) else {
                continue;
            };
            if matches!(one.kind, DirectiveKind::Library | DirectiveKind::PartOf) {
                continue;
            }
            let others = one.others.iter().map(|&(_, uri)| uri);
            for uri in std::iter::once(one.uri).chain(others) {
                add(node.start, uri, one.kind == DirectiveKind::Part);
            }
        }
        if header.broken {
            let mut lost: Vec<_> = parser::addresses(text).collect();
            let is_in = |node: &N, at: u32| node.start <= at && at < node.end;
            lost.retain(|one| !header.directives.iter().any(|node| is_in(node, one.at)));
            for one in lost {
                add(one.at, one.uri, one.is_part);
            }
        }
        leads
    }

    /// The absolute path of a file that lies in the project and is not listed.
    fn path(&self, uri: &str, folder: &str) -> Option<String> {
        let path = if let Some(path) = uri.strip_prefix("package:") {
            let (package, path) = path.split_once('/')?;
            paths::join(self.packages.get(package)?, &paths::decoded(path))
        } else if uri.is_empty() || paths::has_scheme(uri) {
            return None;
        } else {
            paths::join(folder, &paths::decoded(uri))
        };
        let inside = path.strip_prefix(self.root)?.strip_prefix('/')?;
        (!self.files.contains(inside)).then_some(path)
    }

    /// Goes where these addresses lead, also through each other.
    pub fn follow(&self, world: &World<'a>, leads: Vec<(ProjectPath, Vec<Lead>)>) -> Beside<'a> {
        let mut beside = Beside::default();
        let mut seen = FxHashSet::default();
        let mut waiting = leads;
        while let Some((from, leads)) = waiting.pop() {
            for lead in leads {
                if !Path::new(&lead.path).is_file() {
                    if lead.is_part || is_generated(&lead.uri) {
                        beside.missing.push(Missing {
                            file: world.own_file(&from),
                            at: lead.at,
                            uri: lead.uri,
                            is_part: lead.is_part,
                        });
                    }
                    continue;
                }
                // Through a link it can be one that is listed, or one that lies elsewhere.
                let Ok(path) = world.context.root().locate(&lead.path) else {
                    continue;
                };
                let is_new = !self.files.contains(path.as_str())
                    && world.own(&lead.path).is_some()
                    && seen.insert(path.clone());
                if !is_new {
                    continue;
                }
                match world.context.read(&path) {
                    Ok(text) => {
                        waiting.push((path.clone(), self.leads(&path, text.as_str())));
                        beside.files.push(path);
                    }
                    Err(unread) => beside.unread.push(unread.into()),
                }
            }
        }
        let missing = &mut beside.missing;
        missing.sort_by(|a, b| (a.file.path, a.at).cmp(&(b.file.path, b.at)));
        beside
    }
}

impl<'a> Search<'_, 'a> {
    /// What is generated later can use the target as well. One place stands for all files that are not there: the first
    /// of those that can have a use.
    pub(super) fn not_generated(&mut self) -> Option<Open> {
        let missing = std::mem::take(&mut self.missing);
        let mut useless = Useless::default();
        let first = missing.iter().find(|one| self.can_use(one, &mut useless))?;
        let source = self.world.source(first.file);
        let at = source.map_or(Position::START, |text| text.position(first.at as usize));
        let path = ProjectPath::new(first.file.own?).ok()?;
        let name = first.uri.rsplit('/').next().unwrap_or(&first.uri);
        let uses = match missing.len() - 1 {
            0 => ", so uses in it".to_owned(),
            1 => ", like another file, so uses in them".to_owned(),
            more => format!(", like {more} other files, so uses in them"),
        };
        let message = format!("{name} is not there{uses} are missing here: has the generator run?");
        Some(Open::at(path, at, Why::Missing, message))
    }

    /// Can a file that is not there use the target?
    fn can_use(&mut self, one: &Missing<'a>, useless: &mut Useless<'a>) -> bool {
        let number = self.choices.of(self.world, one.file).unwrap_or_default();
        let project = &mut self.projects[number].project;
        let home = project.library(self.home);
        let around = self.kin.wanted.first().map(|one| outermost(one));
        let is_hidden = self.name.starts_with('_') && !self.has_label
            || around.is_some_and(|around| around.name().starts_with('_'));
        match self.aim {
            Aim::Local => false,
            _ if is_hidden => one.is_part && project.may_belong(one.file, home),
            // It has imports of its own, and nobody knows them.
            _ if !one.is_part => {
                let package = packages::around(self.world, one.file).map(|(folder, _)| folder);
                useless.packages.insert(package)
                    && packages::can_import(self.world, one.file, self.home)
            }
            Aim::TopLevel(_) => project.sees(one.file, self.name, home),
            // A value of the class can come through any number of files.
            _ => {
                let mut waiting = vec![one.file];
                while let Some(file) = waiting.pop() {
                    if file == self.home {
                        return true;
                    }
                    if file.own.is_some() && useless.files.insert((number, file.id)) {
                        waiting.extend(project.leads_to(file));
                    }
                }
                false
            }
        }
    }
}

/// Generators write names with two endings, like `order.g.dart`. Any other library that is not there is a mistake in the
/// text and says nothing about uses.
fn is_generated(uri: &str) -> bool {
    let name = uri.rsplit('/').next().unwrap_or(uri);
    name.strip_suffix(".dart")
        .is_some_and(|name| name.contains('.'))
}

#[cfg(test)]
mod tests;
