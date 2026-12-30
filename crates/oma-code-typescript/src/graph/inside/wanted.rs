//! Does a project have one of some files?
//!
//! Who knows all files of a project can say that. But a project of a large repository can have a hundred thousand files, and
//! there can be more than a thousand projects, while a question mostly asks about a few files in a few projects. Everyone
//! who can have one of these files is known, see [`Graph::loading`], and whatever lies between a project and such a file is
//! among them. So here somebody goes only there, and no further than to the first one of the files.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::{mem, slice};

use oma_code_core::{ProjectPath, Refusal};
use rustc_hash::FxHashSet as HashSet;

use super::super::{Graph, Reached, is_mixed};
use super::Follower;

/// So many steps are nothing, however small a repository is.
const FEW_STEPS: usize = 1 << 10;

/// Some files that a question asks about.
pub struct Wanted {
    pub files: Vec<ProjectPath>,
    /// The numbers of those that the graph has, in their order.
    numbers: Vec<usize>,
    /// Everyone who can have one of them, once somebody has asked for that.
    leading: OnceCell<Reached>,
}

impl Wanted {
    /// What [`Graph::loading`] says about the files.
    ///
    /// # Errors
    /// The question is over.
    pub fn leading(&self, graph: &Graph) -> Result<&Reached, Refusal> {
        if self.leading.get().is_none() {
            let leading = graph.loading(self.files.iter().cloned())?;
            // To go up to a file takes far less time than to go through its imports.
            graph.went(leading.len() / 16 + graph.files.len() / 1024);
            self.leading.set(leading).ok();
        }
        Ok(self.leading.get_or_init(Reached::default))
    }
}

impl Graph<'_> {
    pub fn wanted(&self, files: Vec<ProjectPath>) -> Wanted {
        let numbers = files.iter();
        let numbers = numbers.filter_map(|file| self.files.binary_search(file).ok());
        let mut numbers: Vec<_> = numbers.collect();
        numbers.sort_unstable();
        Wanted {
            files,
            numbers,
            leading: OnceCell::new(),
        }
    }

    /// The configs of all projects, in their order.
    pub(super) fn all_projects(&self) -> &[Rc<str>] {
        self.projects.get_or_init(|| {
            let projects = self.configs.projects().into_iter();
            projects.map(Rc::from).collect()
        })
    }

    /// Is this the config of one of them?
    pub fn is_project(&self, config: &str) -> bool {
        let projects = self.all_projects();
        projects.binary_search_by(|one| (**one).cmp(config)).is_ok()
    }

    /// Does the project with this config have one of these files? `is_sure`: it does not count that it only can have one, see
    /// [`has`](Self::has).
    ///
    /// # Errors
    /// The question is over.
    pub fn has_one(&self, config: &str, wanted: &Wanted, is_sure: bool) -> Result<bool, Refusal> {
        let project = (Some(config.to_owned()), true);
        let is_known = self.census.borrow().is_some() || self.orders.borrow().has(&project);
        if !is_known {
            let found = Follower::new(self, Some(config), true).finds(wanted, is_sure)?;
            if let Some(found) = found {
                return Ok(found);
            }
            self.take_census()?;
        }
        let having = self.having(Some(config), true)?;
        let mut files = wanted.numbers.iter();
        Ok(files.any(|file| having.has(*file, is_sure)))
    }

    /// The first project that has one of these files, and of which this is true, too. `is_sure` as for
    /// [`has_one`](Self::has_one).
    ///
    /// # Errors
    /// The question is over.
    pub fn first_with(
        &self,
        wanted: &Wanted,
        is_sure: bool,
        is_true: impl Fn(&Rc<str>) -> Result<bool, Refusal>,
    ) -> Result<Option<Rc<str>>, Refusal> {
        let projects = self.all_projects();
        // To look what each of them lists takes time, too.
        self.went(2 * projects.len());
        if self.is_far() {
            self.take_census()?;
        }
        let census = self.census.borrow().clone();
        if let Some(census) = census {
            for config in census.having_one(&wanted.numbers, is_sure) {
                if is_true(config)? {
                    return Ok(Some(config.clone()));
                }
            }
            return Ok(None);
        }
        let leading: Vec<_> = wanted.leading(self)?.numbers().collect();
        for config in projects {
            if self.begins(config, &leading)
                && self.has_one(config, wanted, is_sure)?
                && is_true(config)?
            {
                return Ok(Some(config.clone()));
            }
        }
        Ok(None)
    }

    /// A question has gone so many steps further. One is what it takes to go through the imports of a file.
    fn went(&self, steps: usize) {
        self.gone.set(self.gone.get() + steps);
    }

    /// Has a question gone so far that it had better know all projects, see [`Census`](super::Census)? To look at all of them
    /// takes several steps for each file.
    fn is_far(&self) -> bool {
        self.gone.get() > (self.files.len() / 2).max(FEW_STEPS)
    }
}

impl Follower<'_, '_> {
    /// Does the project have one of these files? Nothing when that takes too long.
    pub(super) fn finds(mut self, wanted: &Wanted, is_sure: bool) -> Result<Option<bool>, Refusal> {
        let (graph, leading) = (self.graph, wanted.leading(self.graph)?);
        let listing = self.path.as_deref().map(|path| graph.listing(path));
        let listed = listing.iter().flat_map(|listing| listing.files()).copied();
        // The files to which it comes now, and those from which it still has to go on.
        let mut next: Vec<_> = listed.chain(self.types()).collect();
        let mut way = Vec::new();
        let mut seen = vec![false; graph.files.len()];
        let mut meant = HashSet::default();
        loop {
            for file in next.drain(..) {
                if leading.has(file) && !mem::replace(&mut seen[file], true) {
                    if wanted.numbers.binary_search(&file).is_ok() {
                        return Ok(Some(true));
                    }
                    way.push(file);
                }
            }
            let Some(file) = way.pop() else {
                return Ok(Some(false));
            };
            graph.check()?;
            graph.went(1);
            if graph.is_far() {
                return Ok(None);
            }
            for import in self.imports(file, &mut BTreeMap::new()) {
                let to = import.to;
                let is_part = import.is_loaded || is_mixed(&graph.files[to]);
                // Only for these somebody has to look what stands there.
                let is_new = is_part && leading.has(to) && !seen[to];
                let is_there = |written| graph.read(file).contains(written);
                if is_new && import.unsure.is_none_or(is_there) {
                    next.push(to);
                }
            }
            // Nobody can say where some imports lead.
            let keys = graph.unsure.get(&graph.files[file]).filter(|_| !is_sure);
            for key in keys.into_iter().flatten() {
                if meant.insert(key) {
                    next.extend(graph.meant_by(slice::from_ref(key)));
                }
            }
        }
    }
}
