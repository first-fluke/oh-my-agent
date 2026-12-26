//! Small projects for the tests of this crate.
//!
//! A test writes into its sources what it expects. `/*1*/` in front of the name of a declaration gives it a label, and
//! `/*=1*/` in front of a name says that it has to mean this declaration; `/*=1,2*/` are several, and `/*=*/` none.
//! `/*=<String>*/` is the declaration of the SDK with this name. `/*?1*/` stands in front of a name of which nobody can
//! know whether it means the first. Several marks can stand in front of one name. In front of a quotation mark they are
//! about the name behind it.

use std::collections::BTreeSet;

use oma_code_core::{
    Answer, Context, Flag, Found, Open, Place, Position, ProjectPath, Root, SourceText, Symbol,
    SymbolKind, Use, testing,
};

use crate::definition::place_of;
use crate::packages::Choices;
use crate::paths;
use crate::project::Project;
use crate::refs;
use crate::syntax::arena::Arena;
use crate::syntax::ast::N;
use crate::types::Types;
use crate::world::{F, World};

/// A small SDK of our own: the declarations that the tests need.
const SDK: [(&str, &str); 3] = [
    ("core/core.dart", include_str!("sdk/core.dart")),
    ("async/async.dart", include_str!("sdk/async.dart")),
    (
        "collection/collection.dart",
        include_str!("sdk/collection.dart"),
    ),
];

/// Paths begin in the folder of the project; `../x` lies beside it.
pub struct Sources<'t> {
    project: testing::Project,
    files: &'t [(&'t str, &'t str)],
}

/// A place that a test has marked.
struct Mark {
    path: String,
    at: usize,
    labels: String,
    says: Says,
}

#[derive(Clone, Copy, PartialEq)]
enum Says {
    Declares,
    Means,
    MayMean,
}

impl Mark {
    fn declares(&self) -> bool {
        self.says == Says::Declares
    }

    fn has(&self, label: &str) -> bool {
        self.labels.split(',').any(|one| one == label)
    }
}

impl<'t> Sources<'t> {
    pub fn new(files: &'t [(&'t str, &'t str)]) -> Self {
        let project = testing::Project::new(&[("app/README.md", "")]);
        for (path, text) in files {
            project.write(&paths::join("/app", path)[1..], text);
        }
        for (path, text) in SDK {
            project.write(&format!("sdk/lib/{path}"), text);
        }
        Sources { project, files }
    }

    /// Where a file or a folder lies on the disk.
    pub fn absolute(&self, path: &str) -> String {
        paths::join(&paths::from_system(self.project.root().path()), path)
    }

    /// A question of its own, about the files as they are now.
    pub fn context(&self) -> Context {
        let root = self.project.root().path().join("app");
        self.project
            .context_in(Root::open(&root).expect("a folder"))
    }

    fn marks(&self) -> Vec<Mark> {
        let mut marks = Vec::new();
        for (path, text) in self.files {
            let path = self.absolute(&format!("app/{path}"));
            let mut from = 0;
            while let Some(begin) = text[from..].find("/*").map(|at| from + at + 2) {
                let end = begin + text[begin..].find("*/").expect("the end of a comment");
                let words = &text[begin..end];
                let mut at = end + 2;
                while text[at..].starts_with("/*") {
                    at += text[at..].find("*/").expect("the end of a comment") + 2;
                }
                at += usize::from(text[at..].starts_with(['\'', '"']));
                marks.push(Mark {
                    path: path.clone(),
                    at,
                    labels: words.trim_start_matches(['=', '?']).to_owned(),
                    says: match words.as_bytes().first() {
                        Some(b'=') => Says::Means,
                        Some(b'?') => Says::MayMean,
                        _ => Says::Declares,
                    },
                });
                from = end + 2;
            }
        }
        marks
    }

    /// Asks `meaning` about every name that has to mean something, and compares. Nothing: it does not know it, which only
    /// `/*?*/` may expect.
    pub fn check(&self, meaning: impl for<'a> Fn(&mut Types<'_, 'a>, N<'a>) -> Option<Vec<N<'a>>>) {
        let context = self.context();
        let arena = Arena::default();
        let sdk = self.absolute("sdk");
        let world = World::new(&arena, &context, None, Some(&sdk));
        let marks = self.marks();
        let uses = || marks.iter().filter(|mark| !mark.declares());
        assert!(uses().next().is_some(), "nothing is asked");
        let mut asked: Vec<F> = Vec::new();
        for mark in uses() {
            let file = world.file(&mark.path);
            assert!(file.own.is_some(), "only names in the project can be asked");
            world.ask(file, &[]);
            if !asked.contains(&file) {
                asked.push(file);
            }
        }
        let (choices, packages) = Choices::new(&world, &asked);
        let projects = packages
            .into_iter()
            .map(|packages| Types::new(Project::new(&world, packages)));
        let mut projects: Vec<Types> = projects.collect();
        let label = |node: N| {
            let file = world.file_of(node);
            let at = place_of(node) as usize;
            let mut own = marks.iter().filter(|mark| mark.declares());
            match own.find(|mark| mark.path == file.path && mark.at == at) {
                Some(mark) => mark.labels.clone(),
                None if file.path.starts_with(&sdk) => format!("<{}>", node.name()),
                None => format!("<{}: {}>", file.path, line(world.text(file), at)),
            }
        };
        let mut wrong = Vec::new();
        for mark in uses() {
            let file = world.file(&mark.path);
            let tree = world.tree(file).expect("an asked file");
            let place = format!("{}: {}", mark.path, line(world.text(file), mark.at));
            let Some(name) = tree.hits.iter().find(|hit| hit.start as usize == mark.at) else {
                wrong.push(format!("{place}\n  is no name in the tree"));
                continue;
            };
            let types = &mut projects[choices.of(&world, file).expect("a project")];
            let found = meaning(types, name);
            let found: Option<BTreeSet<String>> =
                found.map(|all| all.into_iter().map(label).collect());
            let expected = mark.labels.split(',').filter(|label| !label.is_empty());
            let expected =
                (mark.says == Says::Means).then(|| expected.map(str::to_owned).collect());
            if found != expected {
                let text = |all: Option<BTreeSet<String>>| {
                    all.map_or("unknown".to_owned(), |all| format!("{all:?}"))
                };
                let (found, expected) = (text(found), text(expected));
                wrong.push(format!(
                    "{place}\n  {} is {found} and not {expected}",
                    name.word()
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Asks for the references of everything that has a label, and compares them with all names that are marked to mean
    /// it.
    pub fn check_references(&self) {
        let marks = self.marks();
        let app = self.absolute("app/");
        let mut wrong = Vec::new();
        for target in marks.iter().filter(|mark| mark.declares()) {
            let Some(path) = target.path.strip_prefix(&app).map(|path| &path[1..]) else {
                continue;
            };
            let marked = |says: Says| -> Vec<String> {
                let same = marks
                    .iter()
                    .filter(|mark| mark.says == says && mark.has(&target.labels));
                let mut places: Vec<Place> = same
                    .map(|mark| self.place(&mark.path[app.len() + 1..], mark.at))
                    .collect();
                places.sort();
                places.dedup();
                places.iter().map(Place::to_string).collect()
            };
            let (uses, open) = self.references(path, target.at);
            let uses: Vec<String> = uses.iter().map(|one| one.place.to_string()).collect();
            let at = |open: &Open| open.at.unwrap_or(Position::START);
            let open: Vec<String> = open
                .iter()
                .map(|one| format!("{}:{}", one.path, at(one)))
                .collect();
            let sorts = [
                ("uses", uses, Says::Means),
                ("open places", open, Says::MayMean),
            ];
            for (what, found, says) in sorts {
                let expected = marked(says);
                if found != expected {
                    let label = &target.labels;
                    wrong.push(format!(
                        "{what} of {label}\n  are {found:?}\n  not {expected:?}"
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The uses of what is declared at an offset, and what is open.
    pub fn references(&self, path: &str, at: usize) -> (Vec<Use>, Vec<Open>) {
        let text = &self.text(path)[at..];
        let end = text.find(|c: char| !c.is_alphanumeric() && c != '_' && c != '$');
        parts(self.ask(path, at, &text[..end.unwrap_or(text.len())]))
    }

    /// Asks for the references of a symbol with this name at an offset.
    pub fn ask(&self, path: &str, at: usize, name: &str) -> Answer<Vec<Use>> {
        let symbol = Symbol {
            name: name.to_owned(),
            own_name: name.to_owned(),
            kind: SymbolKind::Variable,
            place: self.place(path, at),
            start_line: 1,
            end_line: 1,
            // Only a hint: the engine looks for itself.
            flags: [Flag::Local].into(),
        };
        let sdk = self.absolute("sdk");
        refs::references(&self.context(), &symbol, Some(&sdk))
    }

    pub fn text(&self, path: &str) -> &'t str {
        let file = self.files.iter().find(|(name, _)| *name == path);
        file.expect("a file of the test").1
    }

    pub fn place(&self, path: &str, at: usize) -> Place {
        let at = SourceText::new(self.text(path)).position(at);
        Place {
            path: ProjectPath::new(path).expect("a path"),
            at,
        }
    }
}

/// What an answer has, and what it leaves open.
pub fn parts<T>(answer: Answer<T>) -> (T, Vec<Open>) {
    match answer {
        Ok(Found::Complete(all)) => (all.into_items(), Vec::new()),
        Ok(Found::Incomplete(some)) => {
            let open = some.open().to_vec();
            (some.into_items(), open)
        }
        Err(refusal) => panic!("no answer: {refusal}"),
    }
}

/// The line around a place, for messages.
fn line(text: &str, at: usize) -> &str {
    let start = text[..at].rfind('\n').map_or(0, |end| end + 1);
    let end = text[at..].find('\n').map_or(text.len(), |end| at + end);
    text[start..end].trim()
}
