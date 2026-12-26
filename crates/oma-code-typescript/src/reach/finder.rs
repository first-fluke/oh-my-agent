//! Where the imports in the files of a folder lead.

use std::rc::Rc;

use rustc_hash::FxHashMap as HashMap;
use serde_json::Value;

use crate::config::Config;
use crate::disk::{Disk, join, upward};
use crate::ways::Ways;

/// Finds what files of a project with this config import, also the files of packages.
pub struct Finder<'q> {
    disk: &'q Disk<'q>,
    ways: &'q Ways<'q>,
    config: Option<Rc<Config>>,
    /// See [`place`](Self::place), by folder.
    places: HashMap<String, Rc<str>>,
}

impl<'q> Finder<'q> {
    pub fn new(disk: &'q Disk<'q>, ways: &'q Ways<'q>, config: Option<Rc<Config>>) -> Self {
        Self {
            disk,
            ways,
            config,
            places: HashMap::default(),
        }
    }

    /// The file that an import path means in a folder. It has to be one that the compiler finds by itself.
    pub fn means(&self, home: &str, path: &str) -> Option<String> {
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

    /// Where the files in a folder find their packages: what holds the nearest `node_modules`. All files of such a place
    /// find the same.
    pub fn place(&mut self, home: &str) -> Rc<str> {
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
