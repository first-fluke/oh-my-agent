//! The import paths of all files, each of them once.
//!
//! A large repository has hundreds of thousands of imports, and most of them say the same as others. So each path has a
//! number, and what it stands for is worked out once for all files that have it.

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

/// The paths, and who has them.
#[derive(Default)]
pub(super) struct Paths {
    numbers: HashMap<Rc<Written>, usize>,
    all: Vec<(Rc<Written>, Importers)>,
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

    /// Those without a dot in front.
    pub fn free(&self) -> impl Iterator<Item = (&str, &Importers)> {
        self.all().filter_map(|(written, files)| match written {
            Written::Other(spec) => Some((spec.as_str(), files)),
            _ => None,
        })
    }
}
