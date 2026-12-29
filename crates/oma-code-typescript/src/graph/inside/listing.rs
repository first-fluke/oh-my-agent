//! Which files does a config list?
//!
//! In a large repository hundreds of configs take what they say about that from the same one. So the files are looked for
//! only once for all of them.

use std::cell::OnceCell;
use std::ops::Range;
use std::rc::Rc;

use rustc_hash::FxHashMap as HashMap;

use super::super::{Graph, key};
use super::runs;
use crate::config::folders_as_found;
use crate::disk::folder;

/// The files that belong to all configs with the same [`choice`](crate::config::Config::choice).
pub struct Listing {
    /// Their numbers, in their order.
    files: Vec<usize>,
    /// The place of each, see [`found`](crate::config::Configs::found).
    places: Vec<usize>,
    /// Both as the compiler finds them, the place in front. Most who ask do not need the order.
    found: OnceCell<Vec<(usize, usize)>>,
}

impl Listing {
    pub fn files(&self) -> &[usize] {
        &self.files
    }

    /// Is one of these files there? They are in their order, too.
    pub fn has_one(&self, files: &[usize]) -> bool {
        let (few, mut many) = match files.len() < self.files.len() {
            true => (files, &*self.files),
            false => (&*self.files, files),
        };
        few.iter().any(|file| {
            many = &many[many.partition_point(|other| other < file)..];
            many.first() == Some(file)
        })
    }
}

impl Graph<'_> {
    /// Does a config list one of these files? They are in their order.
    pub fn lists_one(&self, config: &str, files: &[usize]) -> bool {
        let choice = self.configs.read(config).choice();
        if !self.listings.borrow().contains_key(&choice) {
            let area = self.area(config);
            let near = area.iter().flat_map(|run| {
                let [from, to] =
                    [run.start, run.end].map(|end| files.partition_point(|file| *file < end));
                &files[from..to]
            });
            let near: Vec<_> = near.collect();
            // It is less work to look only at these, until so many configs with the same choice have asked.
            let mut asked = self.asked.borrow_mut();
            let asked = asked.entry(choice).or_default();
            *asked += near.len();
            if *asked < area.iter().map(Range::len).sum() {
                let full = |file: usize| self.disk.full(&self.files[file]);
                return near
                    .into_iter()
                    .any(|file| self.configs.contains(config, &full(*file)));
            }
        }
        self.listing(config).has_one(files)
    }

    pub fn listing(&self, config: &str) -> Rc<Listing> {
        let choice = self.configs.read(config).choice();
        if let Some(known) = self.listings.borrow().get(&choice) {
            return known.clone();
        }
        let area = self.area(config).into_iter().flatten();
        let area = area.map(|file| (file, &self.files[file]));
        let found = self.configs.found(config, area).into_iter();
        let (places, files) = found.map(|(place, _, file)| (place, file)).unzip();
        let found = OnceCell::new();
        let listing = Rc::new(Listing {
            files,
            places,
            found,
        });
        self.listings.borrow_mut().insert(choice, listing.clone());
        listing
    }

    /// The files that a config lists, in the order in which the compiler takes them.
    pub fn listed(&self, config: &str) -> Vec<usize> {
        let listing = self.listing(config);
        let found = listing.found.get_or_init(|| self.as_found(&listing));
        let found = found.iter();
        let found = found.map(|(place, file)| (*place, &self.files[*file], *file));
        self.configs.in_order(config, found)
    }

    /// The files of a listing as the compiler finds them, each behind its place. Those of a folder are in order already, so only
    /// the folders have to be sorted.
    fn as_found(&self, listing: &Listing) -> Vec<(usize, usize)> {
        let mut numbers = HashMap::default();
        let mut folders = Vec::new();
        let files = listing.places.iter().zip(&listing.files);
        let files = files.map(|(place, file)| {
            let number = numbers.entry(self.folder_of(*file)).or_insert_with(|| {
                folders.push(folder(self.files[*file].as_str()).unwrap_or_default());
                folders.len() - 1
            });
            (*place, *number, *file)
        });
        let mut files: Vec<_> = files.collect();
        let mut order: Vec<_> = (0..folders.len()).collect();
        order.sort_unstable_by(|one, other| folders_as_found(folders[*one], folders[*other]));
        let mut turns = vec![0; folders.len()];
        for (turn, number) in order.into_iter().enumerate() {
            turns[number] = turn;
        }
        files.sort_by_key(|(place, number, _)| (*place, turns[*number]));
        let files = files.into_iter();
        files.map(|(place, _, file)| (place, file)).collect()
    }

    /// The numbers of the files among which are all that a config lists, see [`Configs::area`].
    ///
    /// [`Configs::area`]: crate::config::Configs::area
    fn area(&self, config: &str) -> Vec<Range<usize>> {
        let area = self.configs.area(config);
        let runs = self.runs();
        let folders = area.folders.iter().map(|folder| folder.to_lowercase());
        let folders = folders.flat_map(|folder| runs.of(&folder));
        let named = area
            .files
            .iter()
            .filter_map(|file| self.known.get(&key(file)));
        let named = named.flat_map(|named| &named.files);
        let named = named.map(|(_, number)| *number..number + 1);
        runs::joined(folders.cloned().chain(named).collect())
    }
}
