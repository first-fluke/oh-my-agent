//! Which files does a config list?
//!
//! In a large repository hundreds of configs take what they say about that from the same one. So the files are looked for
//! only once for all of them.

use std::cell::OnceCell;
use std::ops::Range;
use std::rc::Rc;

use super::super::{Graph, key};
use super::runs;
use crate::config::by_place;

/// The files that belong to all configs with the same [`choice`](crate::config::Config::choice).
pub struct Listing {
    /// Their numbers, in their order.
    files: Vec<usize>,
    /// The place of each, see [`found`](crate::config::Configs::found).
    places: Vec<usize>,
    /// Both as the compiler finds them, the place in front. Most who ask do not need the order, and it takes longer than to
    /// find them.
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
        let with_path = |(place, file): (&usize, &usize)| (*place, &self.files[*file], *file);
        let found = listing.found.get_or_init(|| {
            let found = listing.places.iter().zip(&listing.files);
            let mut found: Vec<_> = found.map(with_path).collect();
            found.sort_by(by_place);
            let found = found.into_iter();
            found.map(|(place, _, file)| (place, file)).collect()
        });
        let found = found.iter().map(|(place, file)| with_path((place, file)));
        self.configs.in_order(config, found)
    }

    /// The numbers of the files among which are all that a config lists, see [`Configs::area`].
    ///
    /// [`Configs::area`]: crate::config::Configs::area
    fn area(&self, config: &str) -> Vec<Range<usize>> {
        let area = self.configs.area(config);
        let runs = self.runs();
        let folders = area.folders.iter().flat_map(|folder| runs.of(folder));
        let named = area
            .files
            .iter()
            .filter_map(|file| self.known.get(&key(file)));
        let named = named.flat_map(|named| &named.files);
        let named = named.map(|(_, number)| *number..number + 1);
        runs::joined(folders.cloned().chain(named).collect())
    }
}
