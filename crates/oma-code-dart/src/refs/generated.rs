//! Files that a generator writes. Git often ignores them, so that no list has them, and they are not there before
//! somebody runs the generator.

use std::path::Path;

use oma_code_core::{Open, Position, ProjectPath, Refusal, Why, parallel};
use rustc_hash::{FxHashMap, FxHashSet};

use super::{Aim, Search, outermost, places};
use crate::packages;
use crate::paths;
use crate::programs::Leads;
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
    /// What leads between packages, only for a search that needs to know which files a program can have.
    pub between: Option<Leads<'w, 'a>>,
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
    /// More files that have the names, each with the places.
    pub files: Vec<(ProjectPath, Vec<u32>)>,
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
            packages: &world.own_packages().folders,
            between: (!world.top_level_only).then(|| Leads::new(world)),
        }
    }

    /// The addresses in the text of this file that lead to none of the listed files.
    pub fn leads(&self, path: &ProjectPath, text: &str) -> Vec<Lead> {
        let file = self.absolute(path);
        let folder = paths::folder(&file);
        let package = self
            .between
            .as_ref()
            .map(|leads| (leads, leads.package(&file)));
        let mut leads = Vec::new();
        let mut add = |at: u32, uri: &str, is_part: bool| {
            let Some(path) = self.path(uri, folder) else {
                let name = uri
                    .strip_prefix("package:")
                    .and_then(|uri| uri.split('/').next());
                if let (Some((between, from)), Some(name)) = (package, name) {
                    between.note_outside(from, name);
                }
                return;
            };
            let inside = path.strip_prefix(self.root);
            let Some(inside) = inside.and_then(|inside| inside.strip_prefix('/')) else {
                // Nobody knows what that one needs.
                if let Some((between, from)) = package {
                    between.note_outside(from, &path);
                }
                return;
            };
            if let Some((between, from)) = package
                && paths::folder(&path) != folder
            {
                between.note(from, &path);
            }
            if !self.files.contains(inside) {
                leads.push(Lead {
                    at,
                    uri: uri.to_owned(),
                    path,
                    is_part,
                });
            }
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

    fn absolute(&self, path: &ProjectPath) -> String {
        format!("{}/{path}", self.root)
    }

    /// The absolute path that an address means. Nothing for one of a package that the project does not have.
    fn path(&self, uri: &str, folder: &str) -> Option<String> {
        if let Some(path) = uri.strip_prefix("package:") {
            let (package, path) = path.split_once('/')?;
            let lib = self.packages.get(package)?;
            Some(paths::join(lib, &paths::decoded(path)))
        } else if let Some(path) = paths::from_uri(uri) {
            Some(path)
        } else if uri.is_empty() || paths::has_scheme(uri) {
            None
        } else {
            Some(paths::join(folder, &paths::decoded(uri)))
        }
    }

    /// Goes where these addresses lead, also through each other, and looks for the names there.
    ///
    /// Generated files can be most of the text of a project. So several are looked into at once, and only those stay
    /// that have a name.
    ///
    /// # Errors
    /// The question is over.
    pub fn follow(
        &self,
        world: &World<'a>,
        names: &[&str],
        leads: Vec<(ProjectPath, Vec<Lead>)>,
    ) -> Result<Beside<'a>, Refusal> {
        let mut beside = Beside::default();
        // Every place that an address leads to, and whether a file is there.
        let mut known = FxHashMap::default();
        let mut seen = FxHashSet::default();
        let mut waiting = leads;
        while !waiting.is_empty() {
            let all = waiting.iter().flat_map(|(_, leads)| leads);
            let mut new: Vec<&str> = all.map(|lead| lead.path.as_str()).collect();
            new.retain(|path| !known.contains_key(*path));
            new.sort_unstable();
            new.dedup();
            // Through a link it can be one that is listed, or one that lies elsewhere.
            let root = world.context.root();
            let there = parallel(&new, |_, path| {
                Path::new(path).is_file().then(|| root.locate(path).ok())
            });
            let mut files = Vec::new();
            for (path, there) in new.into_iter().zip(there) {
                let file = there.iter().flatten().filter(|file| {
                    !self.files.contains(file.as_str()) && world.own(path).is_some()
                });
                files.extend(file.filter(|file| seen.insert((*file).clone())).cloned());
                known.insert(path.to_owned(), there);
            }
            let leads = std::mem::take(&mut waiting);
            for (from, lead) in leads
                .iter()
                .flat_map(|(from, leads)| leads.iter().map(move |lead| (from, lead)))
            {
                match (&self.between, &known[&lead.path]) {
                    (Some(between), Some(there)) => {
                        let package = between.package(&self.absolute(from));
                        match there {
                            Some(file) => between.note(package, &self.absolute(file)),
                            None => between.note_outside(package, &lead.path),
                        }
                    }
                    (_, None) if lead.is_part || is_generated(&lead.uri) => {
                        beside.missing.push(Missing {
                            file: world.own_file(from),
                            at: lead.at,
                            uri: lead.uri.clone(),
                            is_part: lead.is_part,
                        });
                    }
                    _ => {}
                }
            }
            let looked = world.context.look_into(&files, |path, text| {
                let text = text.as_str();
                let mut leads = self.leads(path, text);
                // What lies there itself is noted already, and what a link leads to is not.
                leads.retain(|lead| match known.get(&lead.path) {
                    Some(Some(Some(file))) => self.absolute(file) != lead.path,
                    _ => true,
                });
                let places = places(names, text);
                (!places.is_empty() || !leads.is_empty()).then_some((places, leads))
            })?;
            for (path, looked) in files.into_iter().zip(looked) {
                match looked {
                    Ok(None) => {}
                    Ok(Some((places, leads))) => {
                        if !leads.is_empty() {
                            waiting.push((path.clone(), leads));
                        }
                        if !places.is_empty() {
                            beside.files.push((path, places));
                        }
                    }
                    Err(unread) => beside.unread.push(unread.into()),
                }
            }
        }
        let missing = &mut beside.missing;
        missing.sort_by(|a, b| (a.file.path, a.at).cmp(&(b.file.path, b.at)));
        Ok(beside)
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
        if let Some(extension) = self.extension.filter(|_| one.is_part) {
            return project.sees(one.file, extension, home);
        }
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
