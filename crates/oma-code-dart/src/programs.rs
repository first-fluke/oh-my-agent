//! Which files of the project one program can have.
//!
//! A value gets from one file to another only when a program has both of them. What a program can have the packages say:
//! all files of its own package, and the `lib` folders of those that the package needs, itself or through others. Where a
//! file leads further than its `pubspec.yaml` says, that counts as well.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::packages::{Need, Own, Packages, config_of};
use crate::paths;
use crate::world::{F, World};

/// What leads from one package of the project to another. For any thread.
///
/// Packages have numbers here. One more stands for all files that lie in none.
pub struct Leads<'w, 'a> {
    packages: &'w [Own<'a>],
    by_folder: FxHashMap<&'a str, usize>,
    by_name: FxHashMap<&'a str, Vec<usize>>,
    /// Those that have others in their folder.
    around: FxHashSet<usize>,
    /// The project is a folder of a larger repository, and what lies beside it can need every package.
    is_part_of_more: bool,
    more: Mutex<More>,
}

/// Where files lead although the `pubspec.yaml` of their package does not say so.
#[derive(Default)]
struct More {
    /// From which package to which of the project, and whether to more than its `lib` folder.
    inside: BTreeSet<(usize, usize, bool)>,
    /// From which package to which that does not lie in the project.
    outside: BTreeSet<(usize, String)>,
}

/// Which files can be in a program with others.
pub struct Programs<'w, 'a> {
    world: &'w World<'a>,
    leads: Leads<'w, 'a>,
    more: More,
    /// For each package what its programs can have.
    seen: Vec<OnceCell<Seen>>,
    /// What `pub get` wrote, by the number of the file.
    installed: RefCell<FxHashMap<Option<u32>, Rc<Packages<'a>>>>,
}

/// What the programs of a package can have.
#[derive(Default)]
struct Seen {
    /// The packages of which they can have every file, and those of which they can have the `lib` folder.
    whole: FxHashSet<usize>,
    lib: FxHashSet<usize>,
    /// The `lib` folders of all packages that somebody outside of the project can have.
    what_is_public: bool,
}

/// A package on the way: one of the project by its number, or another one.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Part<'a> {
    Ours(usize),
    Other(Need<'a>),
}

/// Where a file lies.
#[derive(Clone, Copy)]
struct Spot {
    package: usize,
    is_in_lib: bool,
    /// Can somebody outside of the project have it?
    is_public: bool,
}

impl<'w, 'a> Leads<'w, 'a> {
    pub fn new(world: &'w World<'a>) -> Self {
        let packages = world.own_packages().all.as_slice();
        let (mut by_folder, mut by_name) = (FxHashMap::default(), FxHashMap::default());
        for (number, package) in packages.iter().enumerate() {
            by_folder.insert(package.folder, number);
            let same: &mut Vec<_> = by_name.entry(package.name).or_default();
            same.push(number);
        }
        let above = |package: &Own<'a>| by_folder_above(&by_folder, paths::folder(package.folder));
        let around = packages.iter().filter_map(above).collect();
        let root = world.context.root().path();
        let mut above = root.ancestors().map(|folder| folder.join(".git").exists());
        let is_whole = above.next() == Some(true);
        Leads {
            packages,
            by_folder,
            by_name,
            around,
            is_part_of_more: !is_whole && above.any(|has_repository| has_repository),
            more: Mutex::default(),
        }
    }

    /// The package that a file lies in, by its absolute path.
    pub fn package(&self, path: &str) -> usize {
        let package = by_folder_above(&self.by_folder, paths::folder(path));
        package.unwrap_or(self.packages.len())
    }

    /// A file of this package leads to this one, given by its absolute path.
    pub fn note(&self, from: usize, path: &str) {
        let own = self
            .packages
            .get(from)
            .filter(|_| !self.around.contains(&from));
        if own.is_some_and(|own| paths::is_within(path, own.folder)) {
            // Most files lead only to others of their package.
            return;
        }
        let to = self.package(path);
        let is_whole = !self.is_in_lib(to, path);
        if to != from && (is_whole || !self.says(from, self.packages[to].name)) {
            self.more().inside.insert((from, to, is_whole));
        }
    }

    /// The same for the name of a package that does not lie in the project, or for the path of such a file.
    pub fn note_outside(&self, from: usize, name: &str) {
        if !self.says(from, name) {
            self.more().outside.insert((from, name.to_owned()));
        }
    }

    fn more(&self) -> MutexGuard<'_, More> {
        self.more.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Does the `pubspec.yaml` of this package name that one?
    fn says(&self, package: usize, name: &str) -> bool {
        let package = self.packages.get(package).into_iter();
        let mut needs = package.flat_map(|own| own.needs.iter().chain(&own.needs_too));
        needs.any(|need| need.name == name)
    }

    fn is_in_lib(&self, package: usize, path: &str) -> bool {
        let package = self.packages.get(package);
        package.is_some_and(|package| path[package.folder.len()..].starts_with("/lib/"))
    }

    fn spot(&self, path: &str) -> Spot {
        let package = self.package(path);
        let is_in_lib = self.is_in_lib(package, path);
        let is_public = || self.is_part_of_more || self.packages[package].is_published;
        Spot {
            package,
            is_in_lib,
            is_public: is_in_lib && is_public(),
        }
    }

    /// The packages that a `pubspec.yaml` means. Of those with the same name it can be each.
    fn parts(&self, needs: &[Need<'a>]) -> impl Iterator<Item = Part<'a>> {
        needs.iter().flat_map(|need| {
            let ours = self.by_name.get(need.name).map_or(&[][..], Vec::as_slice);
            let other = ours.is_empty().then_some(Part::Other(*need));
            ours.iter().map(|&number| Part::Ours(number)).chain(other)
        })
    }
}

/// The nearest package whose folder this is, or a folder above it.
fn by_folder_above<'p>(packages: &FxHashMap<&str, usize>, folder: &'p str) -> Option<usize> {
    let above = |folder: &&'p str| (!folder.is_empty()).then(|| paths::folder(folder));
    let mut folders = std::iter::successors(Some(folder), above);
    folders.find_map(|folder| packages.get(folder).copied())
}

impl<'w, 'a> Programs<'w, 'a> {
    /// All files of the project have been noted.
    pub fn new(world: &'w World<'a>, mut leads: Leads<'w, 'a>) -> Self {
        let more = std::mem::take(&mut leads.more).into_inner();
        Programs {
            world,
            more: more.unwrap_or_else(PoisonError::into_inner),
            seen: (0..=leads.packages.len())
                .map(|_| OnceCell::new())
                .collect(),
            leads,
            installed: RefCell::default(),
        }
    }

    /// Can this file see what the other one declares, through whatever others?
    pub fn sees(&self, from: F<'a>, file: F<'a>) -> bool {
        self.has(self.leads.package(from.path), self.leads.spot(file.path))
    }

    /// Can a program have both? That can also be one of somebody else, or one that a tool writes for a package.
    pub fn have_both(&self, one: F<'a>, other: F<'a>) -> bool {
        let (one, other) = (self.leads.spot(one.path), self.leads.spot(other.path));
        let mut packages = 0..self.seen.len();
        one.package == other.package
            || one.is_public && other.is_public
            || packages.any(|package| self.has(package, one) && self.has(package, other))
    }

    fn has(&self, package: usize, file: Spot) -> bool {
        let seen = self.seen[package].get_or_init(|| self.find(package));
        let is_in = seen.lib.contains(&file.package) || seen.what_is_public && file.is_public;
        file.is_in_lib && is_in || seen.whole.contains(&file.package)
    }

    fn find(&self, start: usize) -> Seen {
        let (all, installed) = (self.leads.packages, self.installed(start));
        let needs_too = |package: usize| {
            let own = all.get(package).into_iter();
            own.flat_map(|own| self.leads.parts(&own.needs_too))
        };
        let mut seen = Seen::default();
        seen.whole.insert(start);
        let mut waiting: Vec<Part> = needs_too(start).collect();
        waiting.push(Part::Ours(start));
        let mut known = FxHashSet::default();
        while let Some(part) = waiting.pop() {
            if !known.insert(part) {
                continue;
            }
            match part {
                Part::Ours(package) => {
                    seen.lib.insert(package);
                    let own = all.get(package).into_iter();
                    waiting.extend(own.flat_map(|own| self.leads.parts(&own.needs)));
                    let inside = (package, 0, false)..(package + 1, 0, false);
                    for &(_, to, is_whole) in self.more.inside.range(inside) {
                        waiting.push(Part::Ours(to));
                        if is_whole && seen.whole.insert(to) {
                            waiting.extend(needs_too(to));
                        }
                    }
                    let outside = (package, String::new())..(package + 1, String::new());
                    let outside = self.more.outside.range(outside);
                    waiting.extend(outside.map(|(_, name)| Part::Other(Need::of(name))));
                }
                Part::Other(need) => match installed.has(need.name) {
                    // Nobody knows what it needs. What a server has cannot need what no server has.
                    None if need.is_hosted => seen.what_is_public = true,
                    None => seen.lib.extend(0..all.len()),
                    Some(lib) => match self.ours_in(lib, need.name) {
                        Some(package) => waiting.push(Part::Ours(package)),
                        None => {
                            let needs = installed.needs(self.world, need.name).iter();
                            waiting.extend(needs.map(|name| Part::Other(Need::of(name))));
                        }
                    },
                },
            }
        }
        seen
    }

    /// What `pub get` wrote for this package.
    fn installed(&self, package: usize) -> Rc<Packages<'a>> {
        let config = self.leads.packages.get(package).and_then(|own| {
            let pubspec = self.world.file(&format!("{}/pubspec.yaml", own.folder));
            config_of(self.world, pubspec)
        });
        let mut known = self.installed.borrow_mut();
        let read = || match config {
            Some(config) => Packages::read(self.world, config),
            None => Packages::default(),
        };
        let packages = known.entry(config.map(|config| config.id));
        Rc::clone(packages.or_insert_with(|| Rc::new(read())))
    }

    /// The package of the project with this name, when the folder is its own, also through a link. It can also be a
    /// published copy of it.
    fn ours_in(&self, lib: &str, name: &str) -> Option<usize> {
        let ours = self.leads.by_name.get(name)?.iter();
        let lib = self.world.context.root().locate(lib).ok()?;
        let folder = paths::folder(self.world.own_file(&lib).path);
        let is_it = |package: &usize| self.leads.packages[*package].folder == folder;
        ours.copied().find(is_it)
    }
}
