//! Imports that lead out of the repository.
//!
//! A large repository has thousands of such paths and hundreds of thousands of files with one of them, and somebody asks for
//! each of its projects anew. So they are put in order only once, for each file and for each config.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal};
use rustc_hash::FxHashMap as HashMap;

use super::super::{Graph, Sort, Written, can_have_tags, is_mixed};
use super::order::Order;
use crate::config::Config;
use crate::packages::{Places, speaks};
use crate::program::Project;

/// An import path of a file that leads out of the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreign<'g> {
    pub file: &'g ProjectPath,
    /// Without the ending of a file.
    pub path: &'g str,
    /// It is the name in `/// <reference types="node" />`.
    pub is_types: bool,
    /// It only looks like an import, see [`Graph::is_import`].
    is_unsure: bool,
}

/// For each config some paths in its files by their numbers, and the first file with each.
type ByConfig = HashMap<Option<Rc<str>>, Vec<(usize, usize)>>;

/// What is known about all of them, once somebody has asked for it.
#[derive(Default)]
pub struct Abroad {
    all: OnceCell<All>,
    projects: ByProject,
    /// Those of them that lead to a package which says something to everyone.
    speaking: RefCell<ByConfig>,
    /// Does a path lead to such a package from this place?
    speaks: RefCell<HashMap<(Rc<str>, usize), bool>>,
    places: Places,
    /// See [`Graph::has_packages`].
    has_packages: OnceCell<bool>,
}

#[derive(Default)]
struct All {
    /// The numbers of the paths, in the order of what they say.
    paths: Vec<usize>,
    /// For each file where its own part of `imports` begins, and at last where all of them end.
    begins: Vec<usize>,
    /// The paths in each file by their places in `paths`, and how certain it is that these are imports.
    imports: Vec<(usize, Sort)>,
}

impl All {
    fn of(&self, file: usize) -> &[(usize, Sort)] {
        &self.imports[self.begins[file]..self.begins[file + 1]]
    }
}

/// Which of these paths the files of each project have.
#[derive(Default)]
struct ByProject {
    /// Has somebody asked about a project?
    is_asked: Cell<bool>,
    all: OnceCell<ByConfig>,
}

impl ByProject {
    /// Those of the project with this config, each with the first file that has it. `paths`: the numbers of all paths, and
    /// the files with each. `config_of`: the config of a file.
    ///
    /// Most questions are about one project, and then nobody has to know to which one all other files belong. So all of them
    /// are looked at together only when somebody asks about a second one.
    fn of<P, F>(
        &self,
        config: Option<&Rc<str>>,
        paths: impl FnOnce() -> P,
        config_of: impl Fn(usize) -> Option<Rc<str>>,
    ) -> Vec<(usize, usize)>
    where
        P: Iterator<Item = (usize, F)>,
        F: Iterator<Item = usize>,
    {
        // A file can have many of these paths.
        let mut known = HashMap::default();
        let mut config_of = |file| {
            let config = known.entry(file).or_insert_with(|| config_of(file));
            config.clone()
        };
        if !self.is_asked.replace(true) {
            let mut is_there = |file: &usize| config_of(*file).as_ref() == config;
            let found = paths().filter_map(|(path, mut files)| {
                let first = files.find(&mut is_there)?;
                Some((path, first))
            });
            return found.collect();
        }
        let all = self.all.get_or_init(|| {
            let mut all = ByConfig::default();
            for (path, files) in paths() {
                for file in files {
                    let known = all.entry(config_of(file)).or_default();
                    if known.last().is_none_or(|(last, _)| *last != path) {
                        known.push((path, file));
                    }
                }
            }
            all
        });
        all.get(&config.cloned()).cloned().unwrap_or_default()
    }
}

impl Graph<'_> {
    fn all_foreign(&self) -> &All {
        self.abroad.all.get_or_init(|| {
            let mut all = All {
                begins: vec![0; self.files.len() + 1],
                ..All::default()
            };
            let mut paths: Vec<_> = self.foreign().collect();
            paths.sort_unstable_by_key(|(_, spec, _)| *spec);
            let mut found = Vec::new();
            for (path, _, files) in paths {
                let place = all.paths.len();
                all.paths.push(path);
                found.extend(files.map(|(file, sort)| (file, (place, sort))));
            }
            // Those of a file stay in the order of the paths.
            found.sort_by_key(|(file, _)| *file);
            for (file, _) in &found {
                all.begins[file + 1] += 1;
            }
            for file in 1..all.begins.len() {
                all.begins[file] += all.begins[file - 1];
            }
            all.imports = found.into_iter().map(|(_, import)| import).collect();
            all
        })
    }

    /// The import paths that lead out of the repository from the projects of these files. They come in the order in which
    /// the compiler comes to the files with them.
    ///
    /// # Errors
    /// The question is over.
    pub fn foreign_in(&self, files: &BTreeSet<ProjectPath>) -> Result<Vec<Foreign<'_>>, Refusal> {
        let mut all = Vec::new();
        for order in self.orders_of(None, files)? {
            self.foreign_of(&order, |stop| order.is_certain(stop), &mut all);
        }
        Ok(all)
    }

    /// The same for those files only to which the compiler comes when it begins with what this project gives it.
    ///
    /// # Errors
    /// The question is over.
    pub fn foreign_behind(&self, project: &Project) -> Result<Vec<Foreign<'_>>, Refusal> {
        let mut all = Vec::new();
        for order in self.orders_of(project.elsewhere(), &project.files)? {
            let is_needed = self.needed(&order, project);
            self.foreign_of(&order, |stop| is_needed[stop], &mut all);
        }
        Ok(all)
    }

    /// Adds those in the files of a project. `is_read`: does the compiler come to this stop of the order?
    fn foreign_of<'g>(
        &'g self,
        order: &Order,
        is_read: impl Fn(usize) -> bool,
        found: &mut Vec<Foreign<'g>>,
    ) {
        let all = self.all_foreign();
        for (_, number) in order.files().filter(|(stop, _)| is_read(*stop)) {
            let file = &self.files[number];
            if is_mixed(file) {
                continue;
            }
            // The import that the compiler adds to a file with tags.
            let added = order.runtime.as_deref().filter(|_| can_have_tags(file));
            let imports = all.of(number).iter().map(|(place, sort)| {
                let path = self.paths.at(all.paths[*place]).text();
                Foreign {
                    file,
                    path,
                    is_types: false,
                    is_unsure: *sort < Sort::Import && added != Some(path),
                }
            });
            found.extend(imports);
            let imports = self.imports[number].iter();
            let types = imports.filter_map(|(at, _)| match &**self.paths.at(*at) {
                Written::Types(name) => Some(name),
                _ => None,
            });
            found.extend(types.map(|path| Foreign {
                file,
                path,
                is_types: true,
                is_unsure: false,
            }));
        }
    }

    /// Does the compiler find this import in its file, too?
    pub fn is_import(&self, foreign: &Foreign) -> bool {
        let written = || Written::Other(foreign.path.to_owned());
        let number = self.files.binary_search(foreign.file);
        !foreign.is_unsure || number.is_ok_and(|number| self.read(number).contains(&written()))
    }

    /// The import paths in the files of the project with this config that lead to types which say something to everyone,
    /// each with the first file that has it.
    pub fn speaking(&self, config: Option<&str>) -> Vec<(&str, &ProjectPath)> {
        let path = |number: usize| self.paths.at(number).text();
        let config = config.map(Rc::from);
        let mut speaking = self.abroad.speaking.borrow_mut();
        let found = speaking.entry(config).or_insert_with_key(|config| {
            let paths = || {
                let paths = self.foreign();
                paths.map(|(number, _, files)| (number, files.map(|(file, _)| file)))
            };
            let config_of = |file: usize| self.configs.of(&self.files[file]);
            let projects = &self.abroad.projects;
            let mut found = projects.of(config.as_ref(), paths, config_of);
            found.retain(|(number, file)| self.leads_to_everyone(*number, path(*number), *file));
            found.sort_unstable_by_key(|(number, _)| path(*number));
            found
        });
        let found = found.iter();
        found
            .map(|(number, file)| (path(*number), &self.files[*file]))
            .collect()
    }

    /// Does the path with this number, written in this file, lead to types that say something to everyone? Files that find
    /// their packages in the same place find the same ones.
    fn leads_to_everyone(&self, number: usize, path: &str, file: usize) -> bool {
        let mut known = self.abroad.speaks.borrow_mut();
        let known = known.entry((self.place(file), number));
        *known.or_insert_with_key(|(place, _)| speaks(self.disk, place, path))
    }

    /// Can the compiler come to a package from any file of the repository, because somebody has installed some?
    pub fn has_packages(&self) -> bool {
        *self.abroad.has_packages.get_or_init(|| {
            let mut folders: Vec<_> = self.files.iter().map(ProjectPath::folder).collect();
            folders.dedup();
            let mut folders = folders.iter().map(|folder| self.disk.full(folder));
            folders.any(|home| !self.abroad.places.of(self.disk, &home).is_empty())
        })
    }

    /// Where the compiler finds the packages that a config names.
    pub fn place_of(&self, config: &Config) -> Rc<str> {
        self.abroad.places.of(self.disk, config.home())
    }

    /// Where a file finds its packages.
    pub fn place(&self, file: usize) -> Rc<str> {
        let home = self.disk.full(&self.files[file].folder());
        self.abroad.places.of(self.disk, &home)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asks about projects one after the other. `configs` has that of each file, and `paths` the files with each path.
    struct Asked<'a> {
        configs: &'a [&'a str],
        paths: &'a [&'a [usize]],
        projects: ByProject,
        /// The files whose config somebody wanted to know.
        looked: RefCell<BTreeSet<usize>>,
    }

    impl Asked<'_> {
        fn of(&self, config: &str) -> Vec<(usize, usize)> {
            let paths = || {
                let paths = self.paths.iter().enumerate();
                paths.map(|(path, files)| (path, files.iter().copied()))
            };
            let config_of = |file: usize| {
                self.looked.borrow_mut().insert(file);
                Some(Rc::from(self.configs[file]))
            };
            self.projects.of(Some(&config.into()), paths, config_of)
        }
    }

    const PATHS: [&[usize]; 4] = [&[1, 2, 3], &[0, 2], &[0, 3, 4], &[]];

    fn asked<'a>(configs: &'a [&'a str]) -> Asked<'a> {
        Asked {
            configs,
            paths: &PATHS,
            projects: ByProject::default(),
            looked: RefCell::default(),
        }
    }

    /// Nobody looks further than to the first file with each path.
    #[test]
    fn the_paths_of_a_single_project() {
        let asked = asked(&["web"; 5]);
        assert_eq!(asked.of("web"), [(0, 1), (1, 0), (2, 0)]);
        assert_eq!(*asked.looked.borrow(), BTreeSet::from([0, 1]));
        assert!(asked.projects.all.get().is_none());
    }

    /// The first one gets the same alone as together with the other one.
    #[test]
    fn the_paths_of_two_projects() {
        let asked = asked(&["app", "app", "web", "web", "app"]);
        let alone = asked.of("web");
        assert_eq!(alone, [(0, 2), (1, 2), (2, 3)]);
        assert!(asked.projects.all.get().is_none());
        assert_eq!(asked.of("app"), [(0, 1), (1, 0), (2, 0)]);
        assert!(asked.projects.all.get().is_some());
        assert_eq!(asked.of("web"), alone);
        assert_eq!(asked.of("api"), []);
    }
}
