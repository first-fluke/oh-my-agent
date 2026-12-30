//! The import paths of all files, each of them once.
//!
//! A large repository has hundreds of thousands of imports, and most of them say the same as others. So each path has a
//! number, and what it stands for is worked out once for all files that have it.

use std::hash::{BuildHasher, Hash, Hasher};
use std::mem;
use std::sync::Arc;

use rustc_hash::{FxBuildHasher, FxHashMap as HashMap};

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

/// A path with the hash of its text. When the paths of several threads come together, nobody has to read all texts again for
/// that, which are still in the memory of other processors.
#[derive(Clone)]
pub(super) struct Hashed {
    hash: u64,
    written: Arc<Written>,
}

impl Hashed {
    /// One without a dot in front loses the ending of a file, as all others have already.
    pub fn new(mut written: Written) -> Self {
        if let Written::Other(spec) = &mut written {
            spec.truncate(without_file_ending(spec).len());
        }
        Self {
            hash: FxBuildHasher.hash_one(&written),
            written: Arc::new(written),
        }
    }
}

impl Hash for Hashed {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}

impl PartialEq for Hashed {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.written == other.written
    }
}

impl Eq for Hashed {}

/// The paths, and who has them.
#[derive(Default)]
pub(super) struct Paths {
    numbers: HashMap<Hashed, usize>,
    all: Vec<(Arc<Written>, Importers)>,
    /// The list of the first path in [`Keys`]. Those of the others stand behind it.
    first: usize,
}

impl Paths {
    /// With room for so many.
    pub fn with_room(count: usize) -> Self {
        Self {
            numbers: HashMap::with_capacity_and_hasher(count, FxBuildHasher),
            all: Vec::with_capacity(count),
            first: 0,
        }
    }

    /// The number of a path.
    pub fn number(&mut self, written: Written) -> usize {
        self.number_of(Hashed::new(written))
    }

    pub fn number_of(&mut self, path: Hashed) -> usize {
        let number = self.numbers.entry(path);
        *number.or_insert_with_key(|path| {
            self.all.push((path.written.clone(), Importers::new()));
            self.all.len() - 1
        })
    }

    /// The paths alone, in the order of their numbers.
    pub fn into_all(self) -> Vec<Hashed> {
        let mut all: Vec<_> = self.numbers.into_iter().collect();
        all.sort_unstable_by_key(|(_, number)| *number);
        all.into_iter().map(|(path, _)| path).collect()
    }

    pub fn at(&self, number: usize) -> &Arc<Written> {
        &self.all[number].0
    }

    /// These files have the path with this number, too. They come in the order of their numbers, and hardly ever is one of
    /// them in front of another one that is there already.
    pub fn extend(&mut self, number: usize, files: Importers) {
        let known = &mut self.all[number].1;
        if known.is_empty() {
            *known = files;
        } else if let Some((first, _)) = files.first() {
            if known.last().is_some_and(|(last, _)| last < first) {
                known.extend(files);
                return;
            }
            let mut both = known.split_off(known.partition_point(|(file, _)| file < first));
            both.extend(files);
            both.sort_by_key(|(file, _)| *file);
            for (file, sort) in both {
                add(known, file, sort);
            }
        }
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
