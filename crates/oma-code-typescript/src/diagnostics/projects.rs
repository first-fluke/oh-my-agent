//! Which projects have a file that no config above it lists?
//!
//! The types of a library can lie in `types`, and its only config in `test/types`, because the tests of the types import
//! them. Then the compiler looks at them with the settings of these tests, and with no others.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use oma_code_core::{Context, ProjectPath, Refusal};

use crate::config::Configs;
use crate::disk::{Disk, folder};
use crate::graph::{self, Graph};
use crate::own::Own;

/// The configs of the projects that have each of these files. None when nobody has it.
///
/// An editor asks the configs above a file, and the first one counts whose project has it, also when that is only by an
/// import. After these come all others: those that list the file, and when there are none, those that have it by an import.
/// Nobody can say which one of them counts more. The first of them lies closest to the file.
///
/// # Errors
/// The question is over.
pub fn having(
    context: &Context,
    disk: &Disk,
    own: &Own,
    configs: &Configs,
    files: BTreeSet<&ProjectPath>,
) -> Result<BTreeMap<ProjectPath, Vec<Rc<str>>>, Refusal> {
    let mut all = BTreeMap::new();
    if files.is_empty() {
        return Ok(all);
    }
    let everywhere = configs.with_files();
    let graph = match everywhere.is_empty() {
        true => None,
        false => Some(graph::scan_imports(context)?),
    };
    let graph = graph.map(|scanned| Graph::new(context, disk, own, configs, scanned));
    for file in files {
        let found = match &graph {
            Some(graph) => having_one(disk, configs, graph, &everywhere, file)?,
            None => Vec::new(),
        };
        all.insert(file.clone(), found);
    }
    Ok(all)
}

fn having_one(
    disk: &Disk,
    configs: &Configs,
    graph: &Graph,
    everywhere: &BTreeSet<String>,
    file: &ProjectPath,
) -> Result<Vec<Rc<str>>, Refusal> {
    let leading = graph.loading([file.clone()])?;
    for config in configs.asked(file) {
        if graph.comes_to(&config, file, &leading)? {
            return Ok(vec![Rc::from(config)]);
        }
    }
    let full = disk.full(file);
    let listing = everywhere.iter();
    let listing = listing.filter(|config| configs.contains(config, &full));
    let mut found: Vec<_> = listing.collect();
    if found.is_empty() {
        for config in everywhere {
            if graph.comes_to(config, file, &leading)? {
                found.push(config);
            }
        }
    }
    found.sort_by_key(|config| Reverse(shared(config, &full)));
    Ok(found
        .into_iter()
        .map(|config| Rc::from(&**config))
        .collect())
}

/// So many folders lie above both of these files.
fn shared(one: &str, other: &str) -> usize {
    let folders = |path| folder(path).unwrap_or_default().split('/');
    let both = folders(one).zip(folders(other));
    both.take_while(|(one, other)| one == other).count()
}
