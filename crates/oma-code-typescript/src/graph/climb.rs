//! Who can have a file, through any number of imports?
//!
//! Most of a repository can be on the way to a symbol, and one question goes that way several times. So each file knows the
//! lists of those that can have it, and each list is followed once.

use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal};
use rustc_hash::FxHashMap as HashMap;

use super::paths::{Importers, Keys};
use super::{Form, Graph, Sort, import_names, name, within};
use crate::config::fits_name;
use crate::disk::{folder, is_below};

/// The keys of import paths of which nobody knows where they lead, see [`is_guess`](super::is_guess), by what they have in
/// common with the files that they can mean. With each comes the number of its list.
#[derive(Default)]
pub(super) struct Guesses {
    /// By folder, see [`within`].
    within: HashMap<String, usize>,
    /// By the folder of a package, see [`all_of`](super::all_of).
    whole: HashMap<String, usize>,
    /// By the last part of a path, each with its folder, see [`vague`](super::vague).
    vague: HashMap<String, Vec<(String, usize)>>,
}

impl Guesses {
    /// Those among these keys.
    pub fn new(keys: &Keys) -> Self {
        let mut guesses = Self::default();
        for (key, list) in keys.all() {
            if let Some(folder) = key.strip_suffix("/**") {
                guesses.within.insert(folder.to_owned(), list);
            } else if let Some((folder, name)) = key.rsplit_once("/*/") {
                match name {
                    "" => drop(guesses.whole.insert(folder.to_owned(), list)),
                    name => {
                        let same = guesses.vague.entry(name.to_owned()).or_default();
                        same.push((folder.to_owned(), list));
                    }
                }
            }
        }
        guesses
    }

    /// The lists for a file that can be meant by its name.
    fn named(&self, path: &str, names: &[(Form, String)]) -> impl Iterator<Item = usize> {
        let last: BTreeSet<_> = names.iter().map(|(_, path)| name(path)).collect();
        let same = last.into_iter().filter_map(|name| self.vague.get(name));
        let around = same
            .flatten()
            .filter(|(at, _)| at.is_empty() || is_below(path, at));
        around.map(|(_, list)| *list)
    }
}

/// The lists of those that can have a file, by their numbers.
pub(super) struct Above {
    /// What it has in common with the other files of its folder.
    around: Rc<Around>,
    /// Its own ones: first those by which the compiler finds it, and how many these are.
    own: Box<[usize]>,
    sure: usize,
}

impl Above {
    /// Those by which the compiler finds it, too.
    pub fn sure(&self) -> impl Iterator<Item = usize> {
        self.around
            .sure
            .iter()
            .chain(&self.own[..self.sure])
            .copied()
    }

    /// The others.
    pub fn unsure(&self) -> impl Iterator<Item = usize> {
        let around = self.around.unsure.iter();
        around.chain(&self.own[self.sure..]).copied()
    }
}

/// The same for all files of a folder.
pub(super) struct Around {
    sure: Vec<usize>,
    unsure: Vec<usize>,
    /// Lists that count for a file with a name that fits.
    named: Vec<(Rc<str>, usize)>,
}

impl Graph<'_> {
    /// Who can have this file?
    pub(super) fn above(&self, file: &ProjectPath) -> Above {
        let path = file.as_str().to_lowercase();
        let around = self.around_folder(folder(&path).unwrap_or_default());
        let names = import_names(&path);
        let (exact, parts): (Vec<_>, Vec<_>) =
            names.iter().partition(|(form, _)| self.is_exact(*form));
        let lists = |names: Vec<&(Form, String)>| {
            let lists = names
                .into_iter()
                .map(|(_, name)| self.importers.number(name));
            lists.flatten().collect::<Vec<_>>()
        };
        let mut own = lists(exact);
        own.extend(
            names
                .iter()
                .filter_map(|(_, name)| self.unsure_lists.get(name)),
        );
        let sure = own.len();
        own.extend(lists(parts));
        own.extend(self.guesses.named(&path, &names));
        let fitting = around.named.iter();
        let fitting = fitting.filter(|(pattern, _)| fits_name(pattern, name(&path), true));
        own.extend(fitting.map(|(_, list)| *list));
        Above {
            around,
            own: own.into(),
            sure,
        }
    }

    /// `at` is in lower case.
    fn around_folder(&self, at: &str) -> Rc<Around> {
        if let Some(known) = self.arounds.borrow().get(at) {
            return known.clone();
        }
        let above = std::iter::successors(Some(at), |path| folder(path));
        let above: Vec<_> = above.filter(|at| !at.is_empty()).chain([""]).collect();
        let hidden = above.iter().map(|at| within(at));
        let guessed = above.iter().filter_map(|at| self.guesses.within.get(*at));
        let guessed = guessed.chain(self.guesses.whole.get(self.home(at)));
        let mut around = Around {
            sure: hidden
                .filter_map(|key| self.unsure_lists.get(&key).copied())
                .collect(),
            unsure: guessed.copied().collect(),
            named: Vec::new(),
        };
        for (name, list) in self.loaders.around(at) {
            match name {
                Some(name) => around.named.push((name.clone(), list)),
                None => around.unsure.push(list),
            }
        }
        let around = Rc::new(around);
        let mut arounds = self.arounds.borrow_mut();
        arounds.insert(at.to_owned(), around.clone());
        around
    }
}

/// On the way from some files to everyone who can have them.
pub(super) struct Climb<'g, 'q> {
    graph: &'g Graph<'q>,
    /// Does only the compiler count, see [`Graph::loading`]?
    really: bool,
    /// Who has been reached, by the numbers of the files.
    seen: Vec<bool>,
    /// Those of them from which nobody has gone on yet.
    queue: Vec<usize>,
    /// The files with an import that stands in a comment or in the code, see [`Graph::has_noted`].
    noted: Vec<usize>,
    /// Which lists have been followed.
    followed: Vec<bool>,
}

impl<'g, 'q> Climb<'g, 'q> {
    pub fn new(graph: &'g Graph<'q>, really: bool) -> Self {
        Self {
            graph,
            really,
            seen: vec![false; graph.files.len()],
            queue: Vec::new(),
            noted: Vec::new(),
            followed: vec![false; graph.importers.len()],
        }
    }

    /// All files that can have one of these, with these.
    pub fn from(mut self, files: BTreeSet<ProjectPath>) -> Result<BTreeSet<ProjectPath>, Refusal> {
        let graph = self.graph;
        for file in &files {
            match graph.files.binary_search(file) {
                Ok(number) => self.reach(number),
                Err(_) => self.go(file, &graph.above(file)),
            }
        }
        loop {
            while let Some(number) = self.queue.pop() {
                graph.check()?;
                let file = &graph.files[number];
                self.go(file, graph.aboves[number].get_or_init(|| graph.above(file)));
            }
            // What stands in a comment only the parser says, and nearly all of these are known by another import now.
            let Some(number) = self.noted.pop() else {
                break;
            };
            if !self.seen[number] && graph.has_noted(number) {
                self.reach(number);
            }
        }
        let seen = graph.files.iter().zip(self.seen);
        let seen = seen.filter(|(_, is_seen)| *is_seen);
        Ok(seen.map(|(file, _)| file.clone()).chain(files).collect())
    }

    /// Goes from a file to those that can import it directly.
    fn go(&mut self, file: &ProjectPath, above: &Above) {
        let (graph, really) = (self.graph, self.really);
        // A project has the files behind such a page all the same.
        if !really && graph.closed.contains(file) {
            return;
        }
        above.sure().for_each(|list| self.follow(list));
        if !really {
            above.unsure().for_each(|list| self.follow(list));
            graph.routes.of(file).for_each(|number| self.reach(number));
        }
    }

    /// Goes to the files of a list.
    fn follow(&mut self, list: usize) {
        if std::mem::replace(&mut self.followed[list], true) {
            return;
        }
        let files: &'g Importers = self.graph.importers.at(list);
        for (number, sort) in files {
            if *sort == Sort::Noted {
                self.noted.push(*number);
            } else if !self.really || *sort > Sort::Text {
                self.reach(*number);
            }
        }
    }

    fn reach(&mut self, number: usize) {
        if !std::mem::replace(&mut self.seen[number], true) {
            self.queue.push(number);
        }
    }
}
