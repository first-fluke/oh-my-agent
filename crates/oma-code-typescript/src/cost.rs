//! Says what the loads of a question cost. Only for one measurement, this does not stay.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::time::Instant;

use oma_code_core::trace;

use crate::judge::Places;
use crate::program::{Level, Project};

/// What is tried in place of the usual.
#[derive(Debug, Clone, Copy)]
pub struct Tries {
    /// By how many percent the memory grows before garbage is collected.
    pub growth: u32,
    /// From here on it is collected more often, in MB.
    pub most_mb: Option<u32>,
    pub is_traced: bool,
    /// Every whole project gets a compiler of its own.
    pub is_apart: bool,
    /// What is loaded is let go before a whole project is loaded.
    pub is_first: bool,
    /// So many times farther go the small programs.
    pub farther: usize,
}

pub const USUAL: Tries = Tries {
    growth: 13000,
    most_mb: None,
    is_traced: false,
    is_apart: false,
    is_first: false,
    farther: 1,
};

thread_local! {
    static TRIES: Cell<Option<Tries>> = const { Cell::new(None) };
}

#[cfg(test)]
pub fn set(tries: Option<Tries>) {
    TRIES.set(tries);
}

pub fn tries() -> Tries {
    TRIES.get().unwrap_or(USUAL)
}

fn is_told() -> bool {
    TRIES.get().is_some()
}

fn first(places: &Places) -> String {
    let files = places.iter().take(5);
    let files = files.map(|(file, places)| format!("{file}:{}", places.len()));
    files.collect::<Vec<_>>().join(" ")
}

fn count(places: &Places) -> String {
    let all: usize = places.values().map(Vec::len).sum();
    format!("{all} places in {} files", places.len())
}

/// The small programs leave these places to the whole project.
pub fn left(why: &str, project: &Project, places: &Places) {
    if is_told() && !places.is_empty() {
        let config = project.config.as_deref().unwrap_or("-");
        println!(
            "  LEFT {why} | {config} | {} | {}",
            count(places),
            first(places)
        );
    }
}

/// These places are asked about at this level.
pub fn wanted(level: Level, places: &Places) {
    if is_told() {
        println!("  WANTED {level:?} | {} | {}", count(places), first(places));
    }
}

/// All places of a project were asked about.
pub fn judged(level: Level, mb: u32) {
    if is_told() {
        let trace::Values { highest, alive, .. } = trace::values();
        println!("  JUDGED {level:?} | now {mb} MB, highest {highest}, alive {alive}");
    }
}

/// Files and their bytes.
type Sum = (u32, u64);

/// One load.
pub struct Cost {
    begin: Instant,
    level: Level,
    what: String,
    before: u32,
    own: Sum,
    library: Sum,
    packages: BTreeMap<String, Sum>,
}

impl Cost {
    pub fn begin(level: Level, projects: &[Project], before: u32) -> Self {
        let mut what = format!("{} projects", projects.len());
        for project in projects.iter().take(3) {
            let Project {
                config,
                files,
                others,
                order,
                outside,
                ..
            } = project;
            let config = config.as_deref().unwrap_or("-");
            let (files, others) = (files.len(), others.len());
            let (order, outside) = (order.len(), outside.len());
            write!(what, " ({config} {files}+{others}+{outside}, {order})").unwrap();
        }
        Self {
            begin: Instant::now(),
            level,
            what,
            before,
            own: (0, 0),
            library: (0, 0),
            packages: BTreeMap::new(),
        }
    }

    /// The compiler reads this file.
    pub fn reads(&mut self, path: &str, is_library: bool) {
        if !is_told() || path.ends_with(".json") {
            return;
        }
        let bytes = std::fs::metadata(path).map_or(0, |about| about.len());
        let sum = match path.rsplit_once("/node_modules/") {
            _ if is_library => &mut self.library,
            None => &mut self.own,
            Some((_, inside)) => {
                let parts = 1 + usize::from(inside.starts_with('@'));
                let name: Vec<_> = inside.split('/').take(parts).collect();
                self.packages.entry(name.join("/")).or_default()
            }
        };
        sum.0 += 1;
        sum.1 += bytes;
    }

    pub fn end(self, is_loaded: bool, after: u32) {
        if !is_told() {
            return;
        }
        let trace::Values { highest, alive, .. } = trace::values();
        let kb = |sum: &Sum| format!("{}/{} kB", sum.0, sum.1 / 1024);
        let packages = self.packages.values();
        let all = packages.fold((0, 0), |all, one| (all.0 + one.0, all.1 + one.1));
        let mut largest: Vec<_> = self.packages.iter().collect();
        largest.sort_by_key(|(_, sum)| std::cmp::Reverse(sum.1));
        let largest = largest.iter().take(8);
        let largest = largest.map(|(name, sum)| format!("{name} {}", kb(sum)));
        println!(
            "  LOAD {:?} {} | {} | {} -> {after} MB, highest {highest}, alive {alive} | {} ms | own {}, packages {}, library {} | {}",
            self.level,
            if is_loaded { "whole" } else { "BROKEN" },
            self.what,
            self.before,
            self.begin.elapsed().as_millis(),
            kb(&self.own),
            kb(&all),
            kb(&self.library),
            largest.collect::<Vec<_>>().join(", "),
        );
    }
}
