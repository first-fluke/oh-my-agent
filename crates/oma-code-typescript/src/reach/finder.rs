//! Where the imports in the files of a folder lead.

use std::rc::Rc;

use serde_json::Value;

use crate::config::Config;
use crate::disk::{Disk, join};
use crate::ways::{Known, Ways};

/// Finds what files of a project with this config import, also the files of packages.
pub struct Finder<'q> {
    disk: &'q Disk<'q>,
    ways: &'q Ways<'q>,
    config: Option<Rc<Config>>,
    /// Where import paths without a dot in front lead, for all configs that say the same about it.
    known: Rc<Known>,
}

impl<'q> Finder<'q> {
    pub fn new(disk: &'q Disk<'q>, ways: &'q Ways<'q>, config: Option<Rc<Config>>) -> Self {
        let known = ways.known_by(config.as_deref());
        Self {
            disk,
            ways,
            config,
            known,
        }
    }

    /// The file that an import path means in a folder. It has to be one that the compiler finds by itself.
    pub fn means(&self, home: &str, path: &str) -> Option<String> {
        if path.starts_with(['.', '/']) {
            return self.source(home, path);
        }
        let place = self.place(home);
        if let Some(known) = self.known.borrow().get(&place)
            && let Some(known) = known.get(path)
        {
            return known.clone();
        }
        let file = self.source(home, path);
        let mut known = self.known.borrow_mut();
        let known = known.entry(place).or_default();
        known.insert(path.to_owned(), file.clone());
        file
    }

    fn source(&self, home: &str, path: &str) -> Option<String> {
        let file = if path.starts_with(['.', '/']) {
            self.disk.source(&join(home, path))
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
    pub fn types(&self, home: &str, name: &str) -> Option<String> {
        self.ways.referred(self.config.as_deref(), home, name)
    }

    /// Where the files in a folder find their packages, see [`Places`](crate::packages::Places).
    pub fn place(&self, home: &str) -> Rc<str> {
        self.ways.place(home)
    }
}
