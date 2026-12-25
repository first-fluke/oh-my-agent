//! What holds in all files of a project, although they do not import it: names from `declare global` and from
//! files that are no modules, and what `declare module "*.svg"` says.
//!
//! It holds as soon as the project has a file that says so: one that belongs to the config, or one that any of
//! those imports, at whatever depth. So the texts are followed from file to file, as the compiler does it. What
//! lies deep in packages is much more than the rest, and hardly ever says something that is missing elsewhere.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use oma_code_core::{Context, Refusal, parallel_while};
use serde_json::Value;

use crate::config::Config;
use crate::disk::{Disk, bare, folder, join, upward};
use crate::graph::Part;
use crate::ways::Ways;

pub struct Reach<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    ways: &'q Ways<'q>,
    config: Option<Rc<Config>>,
    /// The paths of all files that the project is known to have, without their endings.
    known: HashSet<String>,
    /// The import paths of packages that were looked up, with the place where a file finds its packages, and
    /// whether only their types were asked for.
    asked: HashSet<(Rc<str>, String, bool)>,
    /// That place, for the files in a folder: what holds the nearest `node_modules`.
    places: HashMap<String, Rc<str>>,
    /// Files of packages that were read, and nobody has looked yet where they lead.
    edge: Vec<(String, Part)>,
    /// Those that declare something for everyone.
    speaking: Vec<String>,
    /// Files that add something to a module, each with the import path of that.
    adding: Vec<(String, String)>,
}

impl<'q> Reach<'q> {
    /// Follows these files through the repository, and one step into each package.
    ///
    /// # Errors
    /// The question is over.
    pub fn new(
        context: &'q Context,
        disk: &'q Disk<'q>,
        ways: &'q Ways<'q>,
        config: Option<Rc<Config>>,
        files: Vec<String>,
    ) -> Result<Self, Refusal> {
        let mut reach = Self {
            context,
            disk,
            ways,
            config,
            known: HashSet::new(),
            asked: HashSet::new(),
            places: HashMap::new(),
            edge: Vec::new(),
            speaking: Vec::new(),
            adding: Vec::new(),
        };
        for file in &files {
            reach.is_new(file);
        }
        let (mut queue, mut packed) = (files, Vec::new());
        while !queue.is_empty() {
            let mut own = Vec::new();
            reach.read(&queue, |reach, file, part| {
                let found = reach.follow(file, &part).into_iter();
                let (inside, outside): (Vec<_>, Vec<_>) = found.partition(|file| ways.is_own(file));
                own.extend(inside);
                packed.extend(outside);
            })?;
            queue = own;
        }
        reach.step(&packed)?;
        Ok(reach)
    }

    /// The files that declare something for everyone, as far as somebody has looked.
    pub fn speaking(&self) -> &[String] {
        &self.speaking
    }

    /// Remembers to which modules a file adds something.
    pub fn remember(&mut self, file: &str, part: &Part) {
        let paths = part.adds_to.iter();
        self.adding
            .extend(paths.map(|path| (file.to_owned(), path.clone())));
    }

    /// The modules to which these files add something, as far as the project has them. The compiler loads a module only
    /// for somebody who imports it. Without it, it says that nobody can find the module, and what is added is lost.
    ///
    /// # Errors
    /// The question is over.
    pub fn added_to(&mut self) -> Result<Vec<String>, Refusal> {
        let files = self.adding.iter().filter_map(|(file, path)| {
            let found = self.means(folder(file)?, path);
            // A package can also name itself.
            found.or_else(|| self.ways.module(file, path))
        });
        let mut files: BTreeSet<_> = files.collect();
        if files.iter().any(|file| !self.has(file)) {
            // Perhaps a package deep below another one imports it.
            self.finish()?;
        }
        files.retain(|file| self.has(file));
        Ok(files.into_iter().collect())
    }

    /// Is the project known to have this file?
    fn has(&self, file: &str) -> bool {
        self.known.contains(bare(file))
    }

    /// Follows the packages to their ends.
    ///
    /// # Errors
    /// The question is over.
    pub fn finish(&mut self) -> Result<(), Refusal> {
        while !self.edge.is_empty() {
            let edge = std::mem::take(&mut self.edge);
            let follow = |(file, part): &(String, Part)| self.follow(file, part);
            let files: Vec<_> = edge.iter().flat_map(follow).collect();
            self.step(&files)?;
        }
        Ok(())
    }

    /// Reads some files of packages. Hardly anybody needs to know where they lead.
    fn step(&mut self, files: &[String]) -> Result<(), Refusal> {
        self.read(files, |reach, file, part| {
            reach.edge.push((file.to_owned(), part));
        })
    }

    /// Reads some files, and remembers those that declare something for everyone. `take` gets one after the
    /// other, while the next ones are read.
    fn read(
        &mut self,
        files: &[String],
        mut take: impl FnMut(&mut Self, &str, Part),
    ) -> Result<(), Refusal> {
        let context = self.context;
        let read = |file: &String| {
            context.check()?;
            // Whoever needs a file that nobody can read says so.
            let text = context.read_outside(Path::new(file)).ok();
            Ok(text.map_or_else(Part::default, |text| Part::new(file, text.as_str())))
        };
        let mut over = Ok(());
        parallel_while(files, read, |file, part| match part {
            Ok(part) => {
                if part.for_everyone {
                    self.speaking.push(file.clone());
                    self.remember(file, &part);
                }
                take(self, file, part);
            }
            Err(refusal) => over = Err(refusal),
        });
        over
    }

    /// The files that this one brings with it and that nobody has seen yet.
    fn follow(&mut self, file: &str, part: &Part) -> Vec<String> {
        let home = folder(file).unwrap_or_default();
        let leads = part.leads.iter();
        let mut found: Vec<_> = leads.filter_map(|path| self.lead(home, path)).collect();
        found.extend(part.types.iter().filter_map(|name| self.types(home, name)));
        found
    }

    /// The file that an import path means in a folder, when nobody has seen it yet. It has to be one that the
    /// compiler finds by itself.
    fn lead(&mut self, home: &str, path: &str) -> Option<String> {
        let is_seen = if path.starts_with(['.', '/']) {
            self.has(&join(home, path))
        } else {
            let place = self.place(home);
            !self.asked.insert((place, path.to_owned(), false))
        };
        if is_seen {
            return None;
        }
        self.means(home, path).filter(|file| self.is_new(file))
    }

    /// The file that an import path means in a folder.
    fn means(&self, home: &str, path: &str) -> Option<String> {
        let file = if path.starts_with(['.', '/']) {
            self.ways.source(&join(home, path))
        } else {
            let config = self.config.as_deref();
            let conditions = config.and_then(|config| config.options().get("customConditions"));
            let conditions = conditions
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice);
            let by_config = config.and_then(|config| self.ways.by_paths(config, path));
            by_config.or_else(|| self.ways.types(home, path, Some(conditions)))
        };
        // JSON says nothing to anybody who does not import it.
        file.filter(|file| !file.ends_with(".json"))
    }

    /// The same for `/// <reference types="node" />`.
    fn types(&mut self, home: &str, name: &str) -> Option<String> {
        let place = self.place(home);
        if !self.asked.insert((place, name.to_owned(), true)) {
            return None;
        }
        let file = self.ways.referred(self.config.as_deref(), home, name);
        file.filter(|file| self.is_new(file))
    }

    /// Remembers a file, and says whether it was unknown.
    fn is_new(&mut self, file: &str) -> bool {
        let bare = bare(file);
        // `./cart` means this file, too.
        if let Some(folder) = bare.strip_suffix("/index") {
            self.known.insert(folder.to_owned());
        }
        self.known.insert(bare.to_owned())
    }

    fn place(&mut self, home: &str) -> Rc<str> {
        if let Some(known) = self.places.get(home) {
            return known.clone();
        }
        let mut folders = upward(home);
        let place = folders.find(|at| self.disk.is_folder(&join(at, "node_modules")));
        let place: Rc<str> = place.unwrap_or_default().into();
        self.places.insert(home.to_owned(), place.clone());
        place
    }
}

#[cfg(test)]
mod tests;
