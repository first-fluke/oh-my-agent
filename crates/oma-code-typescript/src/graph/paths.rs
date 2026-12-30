//! The import paths of all files, each of them once.
//!
//! A large repository has hundreds of thousands of imports, and most of them say the same as others. So each path has a
//! number, and what it stands for is worked out once for all files that have it.

use std::mem;
use std::rc::Rc;

use rustc_hash::FxHashMap as HashMap;

use super::{Sort, Written};
use crate::own::without_file_ending;

/// Files that seem to import something, by their numbers in the graph, and how certain it is. A file can be in it twice
/// when it imports the same by two paths.
pub(super) type Importers = Vec<(usize, Sort)>;

/// Adds a file. All files before it have been added already.
pub(super) fn add(importers: &mut Importers, file: usize, sort: Sort) {
    match importers.last_mut() {
        Some((last, known)) if *last == file => *known = sort.max(*known),
        _ => importers.push((file, sort)),
    }
}

/// Who imports what, by the keys of the import paths. Each of these lists of files has a number. Those of the
/// [relative paths](Paths::move_to) have no key.
#[derive(Default)]
pub(super) struct Keys {
    numbers: HashMap<String, usize>,
    lists: Vec<Importers>,
}

impl Keys {
    /// The list for a key, and a new one when it has none yet.
    pub fn list(&mut self, key: String) -> &mut Importers {
        let new = self.lists.len();
        let number = *self.numbers.entry(key).or_insert(new);
        if number == new {
            self.lists.push(Importers::new());
        }
        &mut self.lists[number]
    }

    /// Adds a list without a key, and says its number.
    pub fn add(&mut self, files: Importers) -> usize {
        self.lists.push(files);
        self.lists.len() - 1
    }

    pub fn number(&self, key: &str) -> Option<usize> {
        self.numbers.get(key).copied()
    }

    pub fn at(&self, number: usize) -> &Importers {
        &self.lists[number]
    }

    pub fn at_mut(&mut self, number: usize) -> &mut Importers {
        &mut self.lists[number]
    }

    /// The keys, each with the number of its list.
    pub fn all(&self) -> impl Iterator<Item = (&str, usize)> {
        let all = self.numbers.iter();
        all.map(|(key, number)| (key.as_str(), *number))
    }

    /// How many lists are there?
    pub fn len(&self) -> usize {
        self.lists.len()
    }
}

/// The paths, and who has them.
#[derive(Default)]
pub(super) struct Paths {
    numbers: HashMap<Rc<Written>, usize>,
    all: Vec<(Rc<Written>, Importers)>,
    /// The list of the first path in [`Keys`]. Those of the others stand behind it.
    first: usize,
}

impl Paths {
    /// The number of a path. One without a dot in front loses the ending of a file, as all others have already.
    pub fn number(&mut self, mut written: Written) -> usize {
        if let Written::Other(spec) = &mut written {
            spec.truncate(without_file_ending(spec).len());
        }
        if let Some(known) = self.numbers.get(&written) {
            return *known;
        }
        let (number, written) = (self.all.len(), Rc::new(written));
        self.all.push((written.clone(), Importers::new()));
        self.numbers.insert(written, number);
        number
    }

    pub fn at(&self, number: usize) -> &Rc<Written> {
        &self.all[number].0
    }

    /// This file has the path with this number.
    pub fn add(&mut self, number: usize, file: usize, sort: Sort) {
        add(&mut self.all[number].1, file, sort);
    }

    /// All paths, in the order of their numbers.
    pub fn all(&self) -> impl Iterator<Item = (&Written, &Importers)> {
        self.all.iter().map(|(written, files)| (&**written, files))
    }

    /// Gives the lists of the relative paths to the others. All paths are there now.
    pub fn move_to(&mut self, keys: &mut Keys) {
        self.first = keys.len();
        for (written, files) in &mut self.all {
            keys.add(match **written {
                Written::Relative(_) => mem::take(files),
                // They are still needed here, see [`free`](Self::free).
                _ => Importers::new(),
            });
        }
    }

    /// The number that the list of a relative path has there.
    pub fn list(&self, number: usize) -> usize {
        self.first + number
    }

    /// Those without a dot in front, each with its number.
    pub fn free(&self) -> impl Iterator<Item = (usize, &str, &Importers)> {
        let all = self.all().enumerate();
        all.filter_map(|(number, (written, files))| match written {
            Written::Other(spec) => Some((number, spec.as_str(), files)),
            _ => None,
        })
    }
}
