//! A change in Python follows the imports used for whole-file references.
//! Only the files reached through them need their declarations read.

mod surface;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use oma_code_core::dependents::{Links, Surface, dependents as reached, differences};
use oma_code_core::{Answer, Change, Context, Found, Language, ProjectPath, Refusal, parallel};
use rustc_hash::FxHashMap as HashMap;

use crate::environment::{Environments, ROUNDS};
use crate::files::Files;
use crate::mentions::module_path;
use crate::search_path::{self, Changing};
use crate::tokens::Tokens;

pub fn dependents(context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
    let changed = differences(context, changes, |_, text| {
        surface::read(&Tokens::of(text), false)
    })?;
    changed.and_then(|changed| {
        if changed.is_empty() {
            return Ok(Found::new(Vec::new(), Vec::new()));
        }
        let asked: Vec<_> = changed.keys().cloned().collect();
        let files = Files::having(context, &asked);
        let scanned = context.scan(Language::Python, |_, text| {
            let source = text.as_str();
            let changing = search_path::is_changing(source);
            (changing || source.contains("import")).then_some(changing)
        })?;
        scanned.and_then(|scanned| {
            let changing = scanned.iter().filter(|(_, changes)| *changes);
            files
                .changing
                .get_or_init(|| Changing::new(changing.map(|(path, _)| path.clone())));
            let paths: Vec<_> = scanned.into_iter().map(|(path, _)| path).collect();
            let mut graph = Imports {
                context,
                importers: HashMap::default(),
                targets: HashMap::default(),
            };
            imports_of_files(&files, &paths, |importer, name, file| {
                graph
                    .importers
                    .entry(file.clone())
                    .or_default()
                    .insert(importer.clone());
                graph
                    .targets
                    .entry(importer.clone())
                    .or_default()
                    .entry(name.to_owned())
                    .or_default()
                    .insert(file.clone());
            })?;
            drop(files);
            reached(context, Language::Python, &graph, &changed)
        })
    })
}

struct Imports<'c> {
    context: &'c Context,
    importers: HashMap<ProjectPath, BTreeSet<ProjectPath>>,
    targets: HashMap<ProjectPath, HashMap<String, BTreeSet<ProjectPath>>>,
}

impl Links for Imports<'_> {
    fn importers(&self, file: &ProjectPath) -> Vec<ProjectPath> {
        self.importers
            .get(file)
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    }

    fn targets(&self, path: &str, importer: &ProjectPath) -> Vec<ProjectPath> {
        self.targets
            .get(importer)
            .and_then(|targets| targets.get(path))
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    }

    fn leads(&self, path: &str, importer: &ProjectPath, file: &ProjectPath) -> bool {
        self.targets
            .get(importer)
            .and_then(|targets| targets.get(path))
            .is_some_and(|files| files.contains(file))
    }

    fn read(&self, files: &[ProjectPath]) -> Result<Vec<Option<Surface>>, Refusal> {
        let context = self.context;
        parallel(files, |_, path| {
            context.check()?;
            let source = context.read(path).ok();
            Ok(source.and_then(|source| surface::read(&Tokens::new(source), true)))
        })
        .into_iter()
        .collect()
    }
}

/// Under which names each file is imported. For diagnostics the names are enough.
/// No compiler needs to decide what every mention of them means.
fn imports_of_files(
    files: &Files,
    paths: &[ProjectPath],
    mut record: impl FnMut(&ProjectPath, &str, &ProjectPath),
) -> Result<(), Refusal> {
    let environments = Environments::new(files);
    // Use the same groups and resolved imports as references_of_files.
    let (step, _) = ROUNDS[0];
    for alike in environments.alike(files, paths, &ProjectPath::root(), step)? {
        for number in alike.numbers {
            files.context.check()?;
            let path = &paths[number];
            let tokens = files.imports(path)?;
            for import in tokens.imports() {
                let leads = alike.around.leads(path, &tokens, import);
                for lead in leads.iter().filter(|lead| !lead.files.is_empty()) {
                    let Some(module) = lead.named().into_iter().next() else {
                        continue;
                    };
                    let mut written = lead
                        .name()
                        .map_or_else(|| tokens.module(import), |parts| parts.join("."));
                    // A plain folder has no file of its own. Only the part behind 'import' has one.
                    if import.dots > 0 {
                        let parts: Vec<_> =
                            import.module.iter().map(|at| tokens.text(*at)).collect();
                        if !lead.is(&parts) {
                            written = child_module(
                                &written,
                                module.rsplit('/').next().unwrap_or_default(),
                            );
                        }
                    }
                    for file in &lead.files {
                        let there = module_path(file);
                        let mut name = written.clone();
                        // 'import a.b' names 'a', too. 'from a import b' can name the file 'a/b.py'.
                        if let Some(below) = module
                            .strip_prefix(there)
                            .and_then(|tail| tail.strip_prefix('/'))
                        {
                            for _ in below.split('/') {
                                if let Some(at) = name.rfind('.') {
                                    name.truncate(at);
                                }
                            }
                        } else if let Some(part) = there
                            .strip_prefix(&module)
                            .and_then(|tail| tail.strip_prefix('/'))
                        {
                            name = child_module(&name, part);
                        }
                        record(path, &name, file);
                    }
                }
            }
            for load in tokens.loaded() {
                let leads = alike.around.loaded(path, &tokens, load);
                for file in leads.iter().flat_map(|lead| &lead.files) {
                    for name in &load.modules {
                        record(path, name, file);
                    }
                }
            }
        }
    }
    Ok(())
}

/// The path of a submodule, including any dots that stand for its package.
fn child_module(module: &str, name: &str) -> String {
    let dot = if module.ends_with('.') { "" } else { "." };
    format!("{module}{dot}{name}")
}
