//! Who can have a file, through any number of imports?
//!
//! Most of a repository can be on the way to a symbol, and one question goes that way several times. So each file knows the
//! lists of those that can have it, each list is followed once, and several threads go on from the files of a step.

use std::collections::BTreeSet;
use std::iter;
use std::mem;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use oma_code_core::{ProjectPath, Refusal, in_parts};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::loaders::Loaders;
use super::paths::{Keys, Paths};
use super::routes::Routes;
use super::{Form, Graph, Named, Reached, Sort, home, import_names, name, within};
use crate::config::fits_name;
use crate::disk::{folder, is_below};
use crate::known::Known;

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
    around: Arc<Around>,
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
#[derive(Default)]
pub(super) struct Around {
    sure: Vec<usize>,
    unsure: Vec<usize>,
    /// Lists that count for a file with a name that fits.
    named: Vec<(Arc<str>, usize)>,
}

/// All that leads from a file to those that can have it. Several threads can ask.
#[derive(Clone, Copy)]
pub(super) struct Upward<'g> {
    files: &'g [ProjectPath],
    /// See [`Graph::known`].
    known: &'g HashMap<String, Named>,
    homes: &'g HashSet<String>,
    has_suffixes: bool,
    paths: &'g Paths,
    importers: &'g Keys,
    guesses: &'g Guesses,
    unsure_lists: &'g HashMap<String, usize>,
    loaders: &'g Loaders,
    routes: &'g Routes,
    closed: &'g HashSet<ProjectPath>,
    aboves: &'g [OnceLock<Above>],
    arounds: &'g Known<Arc<Around>>,
}

impl Upward<'_> {
    /// Who can have this file?
    pub fn above(self, file: &ProjectPath) -> Above {
        let path = file.as_str().to_lowercase();
        let around = self.around(folder(&path).unwrap_or_default());
        let names = import_names(&path);
        // Can the compiler find a file by a name of this form?
        let is_exact = |form: Form| form != Form::Part || self.has_suffixes;
        let (exact, parts): (Vec<_>, Vec<_>) = names.iter().partition(|(form, _)| is_exact(*form));
        let lists = |names: Vec<&(Form, String)>| {
            let lists = names.into_iter().flat_map(|(_, name)| self.lists(name));
            lists.collect::<Vec<_>>()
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

    /// The lists of the files with an import path that has this key.
    pub fn lists(self, key: &str) -> impl Iterator<Item = usize> {
        let path = self.known.get(key).and_then(|named| named.path.get());
        let path = path.map(|number| self.paths.list(*number));
        self.importers.number(key).into_iter().chain(path)
    }

    /// `at` is in lower case.
    fn around(self, at: &str) -> Arc<Around> {
        self.arounds.get(at, || Arc::new(self.look_around(at)))
    }

    fn look_around(self, at: &str) -> Around {
        let above = iter::successors(Some(at), |path| folder(path));
        let above: Vec<_> = above.filter(|at| !at.is_empty()).chain([""]).collect();
        let hidden = above.iter().map(|at| within(at));
        let guessed = above.iter().filter_map(|at| self.guesses.within.get(*at));
        let guessed = guessed.chain(self.guesses.whole.get(home(self.homes, at)));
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
        around
    }
}

/// On the way from some files to everyone who can have them.
struct Climb<'g> {
    up: Upward<'g>,
    /// Does only the compiler count, see [`Graph::loading`]?
    really: bool,
    /// Who has been reached, by the numbers of the files.
    seen: Vec<AtomicBool>,
    /// Which lists have been followed.
    followed: Vec<AtomicBool>,
}

/// Where a climb goes on, by the numbers of the files.
#[derive(Default)]
struct Next {
    /// Those that a step has reached first.
    files: Vec<usize>,
    /// Those with an import that stands in a comment or in the code, see [`Graph::has_noted`].
    noted: Vec<usize>,
}

impl Graph<'_> {
    pub(super) fn upward(&self) -> Upward<'_> {
        Upward {
            files: &self.files,
            known: &self.known,
            homes: &self.homes,
            has_suffixes: self.has_suffixes,
            paths: &self.paths,
            importers: &self.importers,
            guesses: &self.guesses,
            unsure_lists: &self.unsure_lists,
            loaders: &self.loaders,
            routes: &self.routes,
            closed: &self.closed,
            aboves: &self.aboves,
            arounds: &self.arounds,
        }
    }

    /// All files that can have one of these, with these.
    pub(super) fn climb(
        &self,
        files: impl IntoIterator<Item = ProjectPath>,
        really: bool,
    ) -> Result<Reached, Refusal> {
        let climb = Climb::new(self.upward(), really);
        let (mut next, mut others) = (Next::default(), BTreeSet::new());
        for file in files {
            match self.files.binary_search(&file) {
                Ok(number) => climb.reach(number, &mut next),
                Err(_) => {
                    climb.go(&file, &climb.up.above(&file), &mut next);
                    others.insert(file);
                }
            }
        }
        climb.go_on(next, || self.check(), |number| self.has_noted(number))?;
        let seen = climb.seen.into_iter().map(AtomicBool::into_inner);
        Ok(Reached::new(&self.files, seen.collect(), others))
    }
}

impl<'g> Climb<'g> {
    fn new(up: Upward<'g>, really: bool) -> Self {
        let flags = |count| iter::repeat_with(AtomicBool::default).take(count).collect();
        Self {
            up,
            really,
            seen: flags(up.files.len()),
            followed: flags(up.importers.len()),
        }
    }

    /// Goes on until nobody new is reached. `has_noted`: see [`Graph::has_noted`].
    fn go_on(
        &self,
        mut next: Next,
        check: impl Fn() -> Result<(), Refusal>,
        has_noted: impl Fn(usize) -> bool,
    ) -> Result<(), Refusal> {
        loop {
            while !next.files.is_empty() {
                check()?;
                let mut files = mem::take(&mut next.files);
                for part in in_parts(&mut files, |_, files| self.step(files)) {
                    next.files.extend(part.files);
                    next.noted.extend(part.noted);
                }
            }
            // What stands in a comment only the parser says, and nearly all of these are known by another import now.
            let Some(number) = next.noted.pop() else {
                return Ok(());
            };
            if !self.seen[number].load(Ordering::Relaxed) && has_noted(number) {
                self.reach(number, &mut next);
            }
        }
    }

    /// Goes on from these files.
    fn step(&self, files: &[usize]) -> Next {
        let mut next = Next::default();
        for number in files {
            let file = &self.up.files[*number];
            let above = self.up.aboves[*number].get_or_init(|| self.up.above(file));
            self.go(file, above, &mut next);
        }
        next
    }

    /// Goes from a file to those that can import it directly.
    fn go(&self, file: &ProjectPath, above: &Above, next: &mut Next) {
        // A project has the files behind such a page all the same.
        if !self.really && self.up.closed.contains(file) {
            return;
        }
        above.sure().for_each(|list| self.follow(list, next));
        if !self.really {
            above.unsure().for_each(|list| self.follow(list, next));
            let gets = self.up.routes.of(file);
            gets.for_each(|number| self.reach(number, next));
        }
    }

    /// Goes to the files of a list.
    fn follow(&self, list: usize, next: &mut Next) {
        if !is_first(&self.followed[list]) {
            return;
        }
        for (number, sort) in self.up.importers.at(list) {
            if *sort == Sort::Noted {
                next.noted.push(*number);
            } else if !self.really || *sort > Sort::Text {
                self.reach(*number, next);
            }
        }
    }

    fn reach(&self, number: usize, next: &mut Next) {
        if is_first(&self.seen[number]) {
            next.files.push(number);
        }
    }
}

/// Is nobody here before? Of several threads only one gets a yes.
fn is_first(flag: &AtomicBool) -> bool {
    !flag.load(Ordering::Relaxed) && !flag.swap(true, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many files are enough for several threads.
    #[test]
    fn several_threads_reach_all_that_one_would_reach() {
        let count = 4000;
        let path = |number| ProjectPath::new(&format!("{number:04}.ts")).unwrap();
        let files: Vec<_> = (0..count).map(path).collect();
        let sort = |number| match number % 5 {
            1 => Sort::Text,
            3 => Sort::Noted,
            _ => Sort::Import,
        };
        let (mut importers, mut aboves) = (Keys::default(), Vec::new());
        for number in 0..count {
            // Nobody has a file at the end, and some have each other.
            let near = (1..=4).map(|by| 4 * number + by).chain([number / 3]);
            let near = near.filter(|other| *other < count);
            let list = near.map(|other| (other, sort(number + other)));
            let own = [importers.add(list.collect())].into();
            aboves.push(OnceLock::from(Above {
                around: Arc::default(),
                own,
                sure: usize::from(number % 7 != 3),
            }));
        }
        let up = Upward {
            files: &files,
            known: &HashMap::default(),
            homes: &HashSet::default(),
            has_suffixes: false,
            paths: &Paths::default(),
            importers: &importers,
            guesses: &Guesses::default(),
            unsure_lists: &HashMap::default(),
            loaders: &Loaders::default(),
            routes: &Routes::default(),
            closed: &[path(5)].into_iter().collect(),
            aboves: &aboves,
            arounds: &Known::default(),
        };
        let has_noted = |number: usize| number.is_multiple_of(4);
        for really in [false, true] {
            let climb = Climb::new(up, really);
            let mut next = Next::default();
            climb.reach(0, &mut next);
            climb.go_on(next, || Ok(()), has_noted).unwrap();
            let seen = climb.seen.into_iter().map(AtomicBool::into_inner);

            let mut expected = vec![false; count];
            let mut left = vec![0];
            while let Some(number) = left.pop() {
                let is_end = if really { number % 7 == 3 } else { number == 5 };
                if mem::replace(&mut expected[number], true) || is_end {
                    continue;
                }
                let list = importers.at(number).iter();
                let list = list.filter(|(other, sort)| match sort {
                    Sort::Noted => has_noted(*other),
                    Sort::Text => !really,
                    _ => true,
                });
                left.extend(list.map(|(other, _)| *other));
            }
            let reached = expected.iter().filter(|is_seen| **is_seen).count();
            assert!((1000..count - 100).contains(&reached), "{reached}");
            assert!(seen.eq(expected), "{really}");
        }
    }
}
