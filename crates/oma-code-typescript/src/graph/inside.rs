//! Which files does a project have? Those that its config lists, and whatever one of them imports, at any
//! depth.
//!
//! Imports are followed as the compiler does it, by what this config says about paths: in another project the
//! same import can lead elsewhere. Only an import of a package of the repository leads to its source here,
//! whether the package is built or not.
//!
//! Also the order is that of the compiler, because its answers depend on it. Of two types that are alike it keeps
//! the one from the file that it has read first.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{Graph, Sort, Written, is_mixed, is_script};
use crate::config::Config;
use crate::disk::join;
use crate::own::without_file_ending;
use crate::packages::large;
use crate::program::{Came, Project};
use crate::statements::{Reader, Statements, Token};
use crate::ways::Followed;

mod census;
mod foreign;
mod listing;
mod order;
mod resolver;
mod rivals;
mod runs;

pub use census::Census;
use census::FEW;
pub use foreign::{Abroad, Foreign};
pub use listing::Listing;
use order::Order;
pub use order::Orders;
pub use resolver::Shared;
use resolver::{Import, Resolver};
pub use rivals::{Rivals, can_count};
pub use runs::Runs;

/// A project by its config, and by whether only its own files count.
type Home = (Option<String>, bool);
pub type Projects<T> = RefCell<HashMap<Home, T>>;

/// Some of the files asked about, and where to begin to read them.
pub struct Group {
    pub files: BTreeSet<ProjectPath>,
    pub order: Vec<ProjectPath>,
    pub large: bool,
}

/// When an ambient file brings the big package into both groups, the roots that would import it
/// anyway share much of that load. Spread the other roots out, keeping neighbours together in
/// runs of half a group. The compiler's order within each group is restored afterwards.
fn balance<T>(files: &mut [T], size: usize, extra: impl Fn(&T) -> bool) {
    let count = |part: &[T]| part.iter().filter(|file| extra(file)).count();
    for pair in files.chunks_exact_mut(2 * size) {
        let (one, other) = pair.split_at_mut(size);
        let (a, b) = one.split_at_mut(size / 2);
        let (c, d) = other.split_at_mut(size / 2);
        let [first, second, third, fourth] = [count(a), count(b), count(c), count(d)];
        if (first + fourth).abs_diff(third + second) < (first + second).abs_diff(third + fourth) {
            b.swap_with_slice(d);
        }
    }
}

/// Who knows which files a project has?
enum Having {
    One(Rc<Order>),
    /// The one with this number.
    All(Rc<Census>, usize),
}

impl Having {
    /// `is_sure`: it does not count that the project only can have the file.
    fn has(&self, file: usize, is_sure: bool) -> bool {
        match self {
            Self::One(order) if is_sure => order.surely_has(file),
            Self::One(order) => order.has(file),
            Self::All(census, project) => census.has(*project, file, is_sure),
        }
    }
}

/// What holds in a project without an import.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ambient {
    /// Files that declare something for everyone, ask for such files with `/// <reference`, or have only
    /// declarations. With them come the modules that pass on what they say.
    pub files: BTreeSet<ProjectPath>,
    /// Those of them that declare something for everyone.
    pub speaking: BTreeSet<ProjectPath>,
}

impl Graph<'_> {
    /// Once the groups own their roots, ambient files and load order, give the space for the
    /// traversals back to the compiler. A later project can ask again from the same texts.
    pub fn release_traversals(&self) {
        self.orders.take();
        self.around.take();
        self.near.take();
        self.leads.forget();
        self.meant.take();
        self.read.take();
        self.census.take();
        self.shared.release();
    }

    /// Does the project with this config have a file? Without `is_part` it has also the files that no config
    /// lists, when this is the nearest one, and what they import: a test knows what the setup of the tests
    /// brings. Files without any config are taken for one project, too.
    ///
    /// # Errors
    /// The question is over.
    pub fn has(
        &self,
        config: Option<&str>,
        is_part: bool,
        file: &ProjectPath,
    ) -> Result<bool, Refusal> {
        self.knows(config, is_part, file, false)
    }

    /// The same without the files that it only can have, because nobody can read what its config says about some
    /// import.
    ///
    /// # Errors
    /// The question is over.
    pub fn surely_has(
        &self,
        config: Option<&str>,
        is_part: bool,
        file: &ProjectPath,
    ) -> Result<bool, Refusal> {
        self.knows(config, is_part, file, true)
    }

    fn knows(
        &self,
        config: Option<&str>,
        is_part: bool,
        file: &ProjectPath,
        is_sure: bool,
    ) -> Result<bool, Refusal> {
        let having = self.having(config, is_part)?;
        let number = self.files.binary_search(file);
        Ok(number.is_ok_and(|number| having.has(number, is_sure)))
    }

    fn having(&self, config: Option<&str>, is_part: bool) -> Result<Having, Refusal> {
        if let Some(config) = config.filter(|_| is_part) {
            let project = (Some(config.to_owned()), true);
            let orders = self.orders.borrow();
            // One more is too many to go through each alone.
            let is_enough = orders.alone >= FEW && !orders.has(&project);
            drop(orders);
            if is_enough {
                self.take_census()?;
            }
            if let Some(census) = &*self.census.borrow()
                && let Some(project) = census.number(config)
            {
                return Ok(Having::All(census.clone(), project));
            }
        }
        Ok(Having::One(self.order(config, is_part)?))
    }

    /// From now on all projects are known together.
    fn take_census(&self) -> Result<(), Refusal> {
        if self.census.borrow().is_none() {
            let census = Census::new(self)?;
            self.census.replace(Some(Rc::new(census)));
            self.orders.take();
        }
        Ok(())
    }

    /// The files of a project with an import that can lead to every file, because nobody can read what its config says.
    ///
    /// # Errors
    /// The question is over.
    pub fn unsure_in(
        &self,
        config: Option<&str>,
        is_part: bool,
    ) -> Result<Vec<ProjectPath>, Refusal> {
        let mut files = Vec::new();
        for file in self.unsure.keys() {
            if self.has(config, is_part, file)? {
                files.push(file.clone());
            }
        }
        Ok(files)
    }

    /// Does a file say something to everyone, but its project does not have it? Nobody there hears it, and all others
    /// have to be looked at without it.
    ///
    /// # Errors
    /// The question is over.
    pub fn is_stray(&self, config: Option<&str>, file: &ProjectPath) -> Result<bool, Refusal> {
        let is_listed = |config| self.configs.contains(config, &self.disk.full(file));
        let can_be = config.is_some_and(|config| !is_listed(config));
        Ok(can_be && self.speaks_for_everyone(file) && !self.surely_has(config, true, file)?)
    }

    fn order(&self, config: Option<&str>, is_part: bool) -> Result<Rc<Order>, Refusal> {
        let project = (config.map(str::to_owned), is_part);
        if let Some(known) = self.orders.borrow_mut().get(&project) {
            return Ok(known);
        }
        let order = Rc::new(Follower::new(self, config, is_part).follow()?);
        self.orders.borrow_mut().add(project, order.clone());
        Ok(order)
    }

    /// The files of a project in the order in which the compiler reads them.
    ///
    /// # Errors
    /// The question is over.
    #[cfg(test)]
    pub fn read_by(&self, config: Option<&str>) -> Result<Vec<ProjectPath>, Refusal> {
        let order = self.order(config, true)?;
        let taken = |file: &usize| order.taken(*file);
        let mut files: Vec<_> = (0..self.files.len()).collect();
        files.retain(|file| taken(file).is_some());
        files.sort_by_key(taken);
        Ok(files
            .into_iter()
            .map(|file| self.files[file].clone())
            .collect())
    }

    /// The files that the compiler has to get, one after the other, to read them in the same order as in the whole
    /// project. Of two types that are alike it keeps the one from the file that it has read first, and functions with
    /// one name it tries in this order, too.
    ///
    /// `files` are those that a question is about, and `others` what else it needs. `elsewhere`: the config of the
    /// project when that is not the nearest one of the files. `follows`: the compiler goes on to what they import. Then
    /// the list has some more, to which it would come anyway.
    ///
    /// # Errors
    /// The question is over.
    pub fn arrange(
        &self,
        elsewhere: Option<&Rc<str>>,
        files: &BTreeSet<ProjectPath>,
        others: &BTreeSet<ProjectPath>,
        follows: bool,
    ) -> Result<Vec<ProjectPath>, Refusal> {
        let orders = self.orders_of(elsewhere, files)?;
        Ok(self.arranged(&orders, files, others, follows))
    }

    fn arranged(
        &self,
        orders: &[Rc<Order>],
        files: &BTreeSet<ProjectPath>,
        others: &BTreeSet<ProjectPath>,
        follows: bool,
    ) -> Vec<ProjectPath> {
        let mut left: BTreeSet<_> = files.union(others).collect();
        let mut arranged = Vec::new();
        for order in orders {
            let number = |file: &ProjectPath| self.files.binary_search(file).ok();
            let numbers = left.iter().filter_map(|file| number(file));
            let mut numbers: Vec<_> = numbers.filter(|file| order.has(*file)).collect();
            if follows {
                numbers = order.starts(&numbers);
            } else {
                numbers.sort_by_key(|file| order.taken(*file));
            }
            for file in numbers.into_iter().map(|file| &self.files[file]) {
                left.remove(file);
                arranged.push(file);
            }
        }
        arranged.extend(left);
        // What two projects import is in the list twice.
        let mut seen = HashSet::default();
        arranged.retain(|file| seen.insert(*file));
        arranged.into_iter().cloned().collect()
    }

    /// Gives a project more files. Those of which the graph does not know where they come get a place, too: files of
    /// packages, and what it does not follow, like JSON. In the whole project such a file comes before the first one that
    /// imports it. Perhaps it comes even sooner there, by way of a file that is not here, but never later. `follows`: see
    /// [`arrange`](Self::arrange).
    ///
    /// # Errors
    /// The question is over.
    pub fn bring(
        &self,
        project: &mut Project,
        came: &[Came],
        follows: bool,
    ) -> Result<(), Refusal> {
        let elsewhere = project.elsewhere().cloned();
        let orders = self.orders_of(elsewhere.as_ref(), &project.files)?;
        // The place of a file in the first project that has it.
        let place = |file: &ProjectPath| {
            let file = self.files.binary_search(file).ok()?;
            let mut orders = orders.iter().enumerate();
            orders.find_map(|(number, order)| Some((number, order.taken(file)?)))
        };
        let known: Vec<_> = came.iter().map(|one| place(one.path.as_ref()?)).collect();
        let own = came.iter().zip(&known).filter(|(_, at)| at.is_some());
        let own = own.filter_map(|(one, _)| one.path.clone());
        project.others.extend(own);
        project.order = self.arranged(&orders, &project.files, &project.others, follows);

        let numbers = came.iter().map(|one| one.key.as_str()).zip(0..);
        let numbers: HashMap<&str, usize> = numbers.collect();
        let mut places = known.clone();
        loop {
            let mut is_done = true;
            for (number, one) in came.iter().enumerate() {
                if known[number].is_some() {
                    continue;
                }
                let by = one.by.iter().filter_map(|by| {
                    let at = numbers.get(by.key.as_str());
                    at.map_or_else(|| place(by.path.as_ref()?), |at| places[*at])
                });
                let first = by.chain(places[number]).min();
                is_done &= first == places[number];
                places[number] = first;
            }
            if is_done {
                break;
            }
        }
        let order = project.order.iter();
        let order = order.filter_map(|file| Some((place(file)?, file)));
        let order: BTreeMap<_, _> = order.collect();
        project.brought.clear();
        // Whoever imports a file was there before that one.
        for (number, one) in came.iter().enumerate().rev() {
            if known[number].is_none() {
                let behind = places[number].and_then(|at| order.range(at..).next());
                let behind = behind.map(|(_, file)| (*file).clone());
                let brought = project.brought.entry(behind).or_default();
                brought.push(one.full.clone());
            }
        }
        Ok(())
    }

    /// Roots of a whole project, in groups small enough for a fresh compiler. Keep those that lead to the
    /// same large external package together. Every group also gets the declaration and the ambient files.
    ///
    /// # Errors
    /// The question is over.
    pub fn groups(
        &self,
        elsewhere: Option<&Rc<str>>,
        files: &BTreeSet<ProjectPath>,
        others: &BTreeSet<ProjectPath>,
        memory_mb: u32,
    ) -> Result<Vec<Group>, Refusal> {
        // Before looking into packages, rule out small repositories and small questions. A generated
        // library can take four fifths of the allowance. Checking a few dozen files alongside it still
        // fits. Without it there is room for hundreds. These estimates never limit which files we read.
        let mb = memory_mb as usize;
        if files.len() < 2 || files.len() < mb / 25 || self.files.len() < mb / 5 * 4 {
            return Ok(Vec::new());
        }
        let importers = self.large.get_or_init(|| {
            let big = self.foreign().filter_map(|(_, spec, users)| {
                let users: Vec<_> = users.map(|(file, _)| file).collect();
                let place = self.place(*users.first()?);
                large(self.disk, &place, spec, memory_mb).then_some(users)
            });
            big.flatten().collect()
        });
        if importers.is_empty() {
            return Ok(Vec::new());
        }
        let orders = self.orders_of(elsewhere, files)?;
        let [order] = orders.as_slice() else {
            return Ok(Vec::new());
        };
        let leads = order.leading(importers);
        let number = |file: &ProjectPath| self.files.binary_search(file).ok();
        let large = |file: &ProjectPath| number(file).is_some_and(|i| leads[i]);
        let shared = others.iter().any(large);
        let (mut heavy, mut rest): (Vec<_>, Vec<_>) =
            files.iter().partition(|file| shared || large(file));
        if heavy.is_empty() {
            return Ok(Vec::new());
        }
        // In the compiler's traversal, files with common imports tend to be neighbours. Restore the
        // starting points of that same traversal for each part.
        let taken = |file: &&ProjectPath| order.taken(number(file)?);
        heavy.sort_by_key(taken);
        rest.sort_by_key(taken);
        let group = |part: &[&ProjectPath], large| {
            let files = part.iter().copied().cloned().collect();
            let order = self.arranged(&orders, &files, others, true);
            Group {
                files,
                order,
                large,
            }
        };
        let size = (mb / 16).max(1);
        if shared {
            balance(&mut heavy, size, |file| !large(file));
        }
        let heavy = heavy.chunks(size).map(|part| group(part, true));
        let rest = rest.chunks((mb / 2).max(1)).map(|part| group(part, false));
        Ok(heavy.chain(rest).collect())
    }

    /// How the compiler reads the projects of these files, see [`arrange`](Self::arrange).
    fn orders_of(
        &self,
        elsewhere: Option<&Rc<str>>,
        files: &BTreeSet<ProjectPath>,
    ) -> Result<Vec<Rc<Order>>, Refusal> {
        let mut projects: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for file in files {
            let config = elsewhere.cloned().or_else(|| self.configs.of(file));
            projects.entry(config).or_default().push(file);
        }
        let orders = projects.into_iter().map(|(config, files)| {
            let order = self.order(config.as_deref(), true)?;
            let number = |file: &ProjectPath| self.files.binary_search(file).ok();
            let is_part = |file: &&ProjectPath| number(file).is_some_and(|file| order.has(file));
            match files.iter().all(is_part) {
                true => Ok(order),
                false => self.order(config.as_deref(), false),
            }
        });
        orders.collect()
    }

    /// How long the text of a file is.
    pub fn length(&self, file: &ProjectPath) -> usize {
        let number = self.files.binary_search(file);
        number.map_or(0, |number| self.lengths[number])
    }

    /// How much text the files of the repository have that the compiler reads for this project.
    ///
    /// # Errors
    /// The question is over.
    pub fn length_behind(&self, project: &Project) -> Result<usize, Refusal> {
        let mut length = 0;
        for order in self.orders_of(project.elsewhere(), &project.files)? {
            let is_needed = self.needed(&order, project);
            let files = order.files().filter(|(stop, _)| is_needed[*stop]);
            length += files.map(|(_, file)| self.lengths[file]).sum::<usize>();
        }
        Ok(length)
    }

    /// Which stops of an order are needed for what a project gives to the compiler?
    fn needed(&self, order: &Order, project: &Project) -> Vec<bool> {
        let files = project.files.iter().chain(&project.others);
        let files = files.filter_map(|file| self.files.binary_search(file).ok());
        let files: Vec<_> = files.filter(|file| order.has(*file)).collect();
        order.behind(&files)
    }

    /// The files whose imports the compiler has to follow by other configs when it has the whole projects of these
    /// files, see [`arrange`](Self::arrange), and what a build makes and they import.
    ///
    /// # Errors
    /// The question is over.
    pub fn guests(
        &self,
        elsewhere: Option<&Rc<str>>,
        files: &BTreeSet<ProjectPath>,
    ) -> Result<Followed, Refusal> {
        let mut all = Followed::default();
        for order in self.orders_of(elsewhere, files)? {
            for (config, guests) in &order.guests {
                let guests = guests.iter().map(|file| self.files[*file].clone());
                let decided = all.decided.entry(config.clone());
                decided.or_default().extend(guests);
            }
            let users = self.built_by_file();
            all.built.extend(
                users
                    .filter(|(file, _)| order.has(*file))
                    .map(|(_, built)| built),
            );
        }
        Ok(all)
    }

    /// The configs of all projects that have one of these files. `leading` is what [`loading`](Self::loading)
    /// says about them. `is_sure`: it does not count that a project only can have one, see [`has`](Self::has).
    ///
    /// # Errors
    /// The question is over.
    pub fn projects(
        &self,
        files: &[ProjectPath],
        leading: &BTreeSet<ProjectPath>,
        is_sure: bool,
    ) -> Result<BTreeSet<Rc<str>>, Refusal> {
        let numbers = files
            .iter()
            .filter_map(|file| self.files.binary_search(file).ok());
        let numbers: Vec<_> = numbers.collect();
        if self.census.borrow().is_none() {
            let leading = self.numbers(leading);
            let projects = self.configs.projects().into_iter();
            let projects = projects.filter(|config| self.begins(config, &leading));
            // One more is enough to know that there are many.
            let projects: Vec<_> = projects.take(FEW + 1).collect();
            if projects.len() <= FEW {
                let mut found = BTreeSet::new();
                for config in projects {
                    let having = self.having(Some(&config), true)?;
                    if numbers.iter().any(|file| having.has(*file, is_sure)) {
                        found.insert(Rc::from(config));
                    }
                }
                return Ok(found);
            }
            self.take_census()?;
        }
        let census = self.census.borrow();
        let found = census
            .iter()
            .flat_map(|census| census.having_one(&numbers, is_sure));
        Ok(found.cloned().collect())
    }

    /// The first one of these projects that has a file. `is_sure` as for [`projects`](Self::projects).
    ///
    /// # Errors
    /// The question is over.
    pub fn one_with(
        &self,
        projects: &BTreeSet<Rc<str>>,
        file: &ProjectPath,
        is_sure: bool,
    ) -> Result<Option<Rc<str>>, Refusal> {
        let Ok(number) = self.files.binary_search(file) else {
            return Ok(None);
        };
        if let Some(census) = &*self.census.borrow() {
            let mut having = census.having(number, is_sure);
            return Ok(having.find(|config| projects.contains(*config)).cloned());
        }
        for config in projects {
            if self.having(Some(config), true)?.has(number, is_sure) {
                return Ok(Some(config.clone()));
            }
        }
        Ok(None)
    }

    /// The numbers of these files, in their order.
    fn numbers(&self, files: &BTreeSet<ProjectPath>) -> Vec<usize> {
        let mut from = 0;
        let numbers = files.iter().filter_map(|file| {
            let number = self.files[from..].binary_search(file);
            from += number.unwrap_or_else(|next| next);
            number.is_ok().then_some(from)
        });
        numbers.collect()
    }

    /// Does the project with this config surely have a file, because it lists it or by an import? `leading` is what
    /// [`loading`](Self::loading) says about the file.
    ///
    /// # Errors
    /// The question is over.
    pub fn comes_to(
        &self,
        config: &str,
        file: &ProjectPath,
        leading: &BTreeSet<ProjectPath>,
    ) -> Result<bool, Refusal> {
        let leading = self.numbers(leading);
        Ok(self.begins(config, &leading) && self.surely_has(Some(config), true, file)?)
    }

    /// Does a project begin with one of these files? Hardly any does, and that is quick to see.
    fn begins(&self, config: &str, leading: &[usize]) -> bool {
        self.lists_one(config, leading) || {
            let named = Follower::new(self, Some(config), true).types();
            let mut named = named.iter();
            named.any(|number| leading.binary_search(number).is_ok())
        }
    }

    pub fn runs(&self) -> &Runs {
        self.runs.get_or_init(|| Runs::new(&self.files))
    }

    /// Does the compiler read these files in this order, too, when it has the project of `at`? Not when that lacks
    /// one of them. `elsewhere`: the config of the project when that is not the nearest one of this file.
    ///
    /// # Errors
    /// The question is over.
    pub fn is_in_order(
        &self,
        elsewhere: Option<&Rc<str>>,
        at: &ProjectPath,
        files: &[&ProjectPath],
    ) -> Result<bool, Refusal> {
        let config = elsewhere.cloned().or_else(|| self.configs.of(at));
        let is_part = self.has(config.as_deref(), true, at)?;
        let order = self.order(config.as_deref(), is_part)?;
        let taken = |file: &&ProjectPath| order.taken(self.files.binary_search(file).ok()?);
        let taken: Option<Vec<_>> = files.iter().map(taken).collect();
        Ok(taken.is_some_and(|taken| taken.is_sorted()))
    }

    /// What holds for this file without an import, because it is certainly in the same project.
    ///
    /// # Errors
    /// The question is over.
    pub fn around(&self, file: &ProjectPath) -> Result<Rc<Ambient>, Refusal> {
        self.around_in(self.configs.of(file).as_deref(), file)
    }

    /// The same when the file is asked about in the project with this config.
    ///
    /// # Errors
    /// The question is over.
    pub fn around_in(
        &self,
        config: Option<&str>,
        file: &ProjectPath,
    ) -> Result<Rc<Ambient>, Refusal> {
        let is_part = self.has(config, true, file)?;
        let project = (config.map(str::to_owned), is_part);
        if let Some(known) = self.around.borrow().get(&project) {
            return Ok(known.clone());
        }
        let having = self.having(config, is_part)?;
        let is_there = |file: &&ProjectPath| {
            let number = self.files.binary_search(file);
            number.is_ok_and(|number| having.has(number, true))
        };
        let files: BTreeSet<_> = self.ambient.iter().filter(is_there).collect();
        let speaking = files.iter().filter(|file| self.speaks_for_everyone(file));
        let passing = files.iter().filter_map(|file| self.passing().get(*file));
        let passing = passing.flatten().map(|number| &self.files[*number]);
        let ambient = Rc::new(Ambient {
            speaking: speaking.copied().cloned().collect(),
            files: files
                .iter()
                .copied()
                .chain(passing.filter(is_there))
                .cloned()
                .collect(),
        });
        let mut around = self.around.borrow_mut();
        around.insert(project, ambient.clone());
        Ok(ambient)
    }

    /// The modules that only pass on what a file adds to them, by that file: `declare module "./index" { interface Cart { total:
    /// number } }`, and `./index` has `export { Cart } from "./cart"`. The compiler does not load a module because of that. But
    /// where the project has it, every `Cart` gets more, also for those who import it from `./cart`.
    fn passing(&self) -> &HashMap<ProjectPath, Vec<usize>> {
        self.passing.get_or_init(|| {
            let of = |(file, keys): (&ProjectPath, &Vec<String>)| {
                let modules = keys.iter().filter_map(|key| self.known.get(key));
                let modules = modules.flat_map(|named| &named.files);
                let modules = modules.map(|(_, number)| *number);
                let modules: Vec<_> = modules
                    .filter(|module| self.passes_on(*module, file))
                    .collect();
                (!modules.is_empty()).then(|| (file.clone(), modules))
            };
            self.described.iter().filter_map(of).collect()
        })
    }

    /// Does a module have something from elsewhere to which this file can add?
    fn passes_on(&self, module: usize, file: &ProjectPath) -> bool {
        let text = self.context.read(&self.files[module]).ok();
        let Statements {
            imports,
            exports,
            stars,
            ..
        } = text.map_or_else(Statements::default, |text| Statements::read(text.as_str()));
        let is_added = |name: &str| self.adding_to(name).contains(file);
        let is_brought = |name: &str| imports.iter().any(|import| import.here == name);
        let mut exports = exports.iter();
        !stars.is_empty()
            || exports
                .any(|one| is_added(&one.here) && (one.from.is_some() || is_brought(&one.there)))
    }

    /// The import paths that the compiler finds in a file, but for those in its comments.
    fn read(&self, number: usize) -> Rc<[Written]> {
        if let Some(known) = self.read.borrow().get(&number) {
            return known.clone();
        }
        let file = &self.files[number];
        let text = self.context.read(file).ok();
        let text = text.as_ref().map_or("", |text| text.as_str());
        let paths = imported(text, is_script(file.as_str())).into_iter();
        let written = paths.map(|path| match Written::new(path, file) {
            Written::Other(spec) => Written::Other(without_file_ending(&spec).to_owned()),
            written => written,
        });
        let written: Rc<[_]> = written.collect();
        let mut read = self.read.borrow_mut();
        read.insert(number, written.clone());
        written
    }
}

/// The paths of all imports in the code of a text. What stands in quotation marks is no code, except for what
/// is in `${}`.
fn imported(text: &str, is_script: bool) -> Vec<&str> {
    let mut read = Reader { text, at: 0 };
    let (mut found, mut before) = (Vec::new(), [Token::End; 6]);
    // For each `${` that is open: how many braces are open behind it.
    let mut open: Vec<u32> = Vec::new();
    loop {
        read.skip();
        let begin = read.at;
        let mut token = read.token();
        let goes_on = match (token, open.last_mut()) {
            (Token::End, _) => return found,
            (Token::Sign('}'), Some(0)) => open.pop().is_some(),
            (Token::Sign('}'), Some(open)) => {
                *open -= 1;
                false
            }
            (Token::Sign('{'), Some(open)) => {
                *open += 1;
                false
            }
            (Token::Sign('/'), _) if can_be_pattern(before[5]) => {
                read.at = begin + pattern(&text[begin..]);
                false
            }
            _ => text[begin..].starts_with('`'),
        };
        if goes_on {
            let (length, is_open) = long_text(&text[begin + 1..]);
            read.at = begin + 1 + length;
            token = Token::Text(text[begin + 1..read.at].trim_end_matches('`'));
            if is_open {
                open.push(0);
            }
        }
        if let Token::Text(path) = token
            && is_import(&before, is_script)
        {
            found.push(path);
        }
        before.rotate_left(1);
        before[5] = token;
    }
}

/// How long is a text in backticks up to its end, or up to the next `${`, with that? And is it that?
fn long_text(text: &str) -> (usize, bool) {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at..] {
            [b'\\', _, ..] => at += 2,
            [b'`', ..] => return (at + 1, false),
            [b'$', b'{', ..] => return (at + 2, true),
            _ => at += 1,
        }
    }
    (bytes.len(), false)
}

/// Does a `/` behind this token begin a regular expression? Elsewhere it divides, or it belongs to a tag.
fn can_be_pattern(before: Token) -> bool {
    let words = " await case delete do else in of return typeof void yield ";
    match before {
        Token::Word(word) => words.contains(&format!(" {word} ")),
        Token::Sign(sign) => !matches!(sign, ')' | ']' | '}' | '<'),
        Token::Text(_) => false,
        Token::End => true,
    }
}

/// How long is the regular expression at the beginning of a text? Only the `/` when it does not end in its line.
fn pattern(text: &str) -> usize {
    let bytes = text.as_bytes();
    let (mut at, mut is_class) = (1, false);
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 1,
            b'[' => is_class = true,
            b']' => is_class = false,
            b'/' if !is_class => return at + 1,
            b'\n' => return 1,
            _ => {}
        }
        at += 1;
    }
    1
}

/// Does an import path come behind these tokens?
fn is_import(before: &[Token; 6], is_script: bool) -> bool {
    use Token::{Sign, Word};
    match before {
        [.., Word("from" | "import")]
        | [.., Word("import"), Sign('(')]
        | [
            ..,
            Word("import"),
            Word(_),
            Sign('='),
            Word("require"),
            Sign('('),
        ]
        | [
            Word("import"),
            Word("type"),
            Word(_),
            Sign('='),
            Word("require"),
            Sign('('),
        ] => true,
        [.., Word("require"), Sign('(')] => is_script,
        _ => false,
    }
}

/// Goes through one project.
struct Follower<'f, 'q> {
    graph: &'f Graph<'q>,
    path: Option<Rc<str>>,
    is_part: bool,
    config: Option<Rc<Config>>,
    resolver: Resolver<'f, 'q>,
    /// Where imports lead by other configs, for the files about which these decide.
    others: HashMap<Rc<str>, Self>,
    /// Can another config decide about the files of a folder? By the numbers of the folders.
    can_decide: HashMap<usize, bool>,
}

impl<'f, 'q> Follower<'f, 'q> {
    fn new(graph: &'f Graph<'q>, path: Option<&str>, is_part: bool) -> Self {
        let config = path.map(|path| graph.configs.read(path));
        Self {
            graph,
            path: path.map(Rc::from),
            is_part,
            resolver: Resolver::new(graph, config.clone()),
            config,
            others: HashMap::default(),
            can_decide: HashMap::default(),
        }
    }

    /// Goes through all files of the project.
    fn follow(mut self) -> Result<Order, Refusal> {
        let graph = self.graph;
        let runtime = self.resolver.runtime().map(str::to_owned);
        let mut order = Order::new(graph.files.len(), runtime);
        // Files that the compiler does not load. They come after all others and so change nothing in their order.
        let mut later = Vec::new();
        for start in self.listed().into_iter().chain(self.types()) {
            self.go(start, &mut order, &mut later)?;
        }
        if !self.is_part {
            let path = self.path.as_deref();
            let is_near = |file: &usize| graph.configs.of(&graph.files[*file]).as_deref() == path;
            later.extend((0..graph.files.len()).rev().filter(is_near));
        }
        // Nobody can say where imports in some files lead.
        let mut unsure: Vec<_> = graph.unsure.iter().collect();
        loop {
            while let Some(start) = later.pop() {
                self.go(start, &mut order, &mut later)?;
            }
            let has = |file| {
                graph
                    .files
                    .binary_search(file)
                    .is_ok_and(|file| order.has(file))
            };
            let Some(at) = unsure.iter().position(|(file, _)| has(file)) else {
                return Ok(order);
            };
            order.doubt();
            let (_, keys) = unsure.swap_remove(at);
            later.extend(graph.meant_by(keys));
        }
    }

    /// Goes from a file to all that it leads to.
    fn go(
        &mut self,
        start: usize,
        order: &mut Order,
        later: &mut Vec<usize>,
    ) -> Result<(), Refusal> {
        let graph = self.graph;
        if order.has(start) {
            return Ok(());
        }
        order.meet(start, None);
        // Where the imports of the files on the way lead, as far as it has followed them.
        let mut next = Vec::new();
        // The files between the first one and this one, each with the imports that are left, and where its part of these
        // begins.
        let mut way = vec![(start, self.imports(start, order).into_iter(), 0)];
        while let Some((file, imports, begin)) = way.last_mut() {
            let file = *file;
            let Some(import) = imports.next() else {
                order.take(file, next.drain(*begin..));
                way.pop();
                continue;
            };
            let is_new = !order.has(import.to);
            if is_new {
                graph.check()?;
                // Now somebody has to look what stands there.
                let mut unsure = import.unsure.into_iter();
                if unsure.any(|written| !graph.read(file).contains(written)) {
                    continue;
                }
            }
            if import.is_loaded {
                next.push(import.to);
                if is_new {
                    order.meet(import.to, Some(file));
                    let imports = self.imports(import.to, order).into_iter();
                    way.push((import.to, imports, next.len()));
                }
            } else if is_new && (!self.is_part || is_mixed(&graph.files[import.to])) {
                later.push(import.to);
            }
        }
        Ok(())
    }

    /// Where the imports of a file lead, in the order in which the compiler follows them.
    fn imports(&mut self, file: usize, order: &mut Order) -> Vec<Import<'f>> {
        let graph = self.graph;
        let here = self.resolver.imports(file);
        let path = self.path.as_deref();
        let can_decide = self.can_decide.entry(graph.folder_of(file));
        let can_decide = can_decide.or_insert_with(|| {
            let folder = graph.disk.full(&graph.files[file].folder());
            let home = graph.own.around(&folder);
            graph.configs.can_decide(path, home.as_ref())
        });
        if !*can_decide {
            return here;
        }
        let Some(own) = graph.configs.deciding(path, &graph.files[file]) else {
            return here;
        };
        let new = || Self::new(graph, Some(&own), true);
        let other = self.others.entry(own.clone()).or_insert_with(new);
        let there = other.resolver.imports(file);
        let configs = [&self.config, &other.config];
        let [this, that] = configs.map(|config| config.clone().unwrap_or_default());
        // Without its config nobody knows from what a build makes `./dist/cart.js`.
        let is_inner = |(at, _): &(usize, Sort)| match &**graph.paths.at(*at) {
            Written::Other(spec) => spec.starts_with('#'),
            _ => false,
        };
        let is_same = || this.finds_like(&that) && !graph.imports[file].iter().any(is_inner);
        if there == here && (here.is_empty() || is_same()) {
            return here;
        }
        order.guests.entry(own).or_default().insert(file);
        there
    }

    /// The files that the config lists, in its order.
    fn listed(&self) -> Vec<usize> {
        let listed = self.path.as_deref().map(|path| self.graph.listed(path));
        listed.unwrap_or_default()
    }

    /// The files of the repository that come in by `types`.
    fn types(&self) -> Vec<usize> {
        let config = self.config.as_deref();
        let has_roots = config.is_some_and(|config| config.options().contains_key("typeRoots"));
        let found = config.into_iter().flat_map(|config| {
            config.types().filter_map(|name| match name {
                _ if has_roots => self.resolver.by_roots(name, true),
                name if name.starts_with('.') => self.resolver.at(&join(config.home(), name), true),
                name => self.resolver.by_name(name, true),
            })
        });
        found.collect()
    }
}

#[cfg(test)]
mod tests;
