//! Which TypeScript and JavaScript files use a changed declaration, see [`oma_code_core::dependents`].
//!
//! Read signatures from the syntax tree alone. Follow imports in the same graph that finds uses of a name.

mod shape;
mod surface;
#[cfg(test)]
mod tests;
mod uses;

use std::cell::RefCell;
use std::mem;
use std::panic::resume_unwind;
use std::rc::Rc;
use std::thread;

use oma_code_core::dependents::{Links, Surface, dependents as reached, differences};
use oma_code_core::{
    Answer, Before, Change, Context, Found, Language, ProjectPath, Refusal, parallel,
};
use rustc_hash::FxHashMap as HashMap;
use tsrs_vfs::osvfs;

use crate::config::Configs;
use crate::disk::Disk;
use crate::graph::{self, Graph, Modules, is_mixed, is_script};
use crate::own::Own;

/// # Errors
/// The question is over.
pub fn dependents(context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
    let (changed, mut open) = crate::parts(differences(context, changes, surface::read)?);
    if changed.is_empty() {
        return Ok(Found::new(Vec::new(), open));
    }
    let disk = Disk::new(context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, osvfs::fs().use_case_sensitive_file_names());
    // The list of files already says which names can import each of them. Only what they import has to wait for their texts.
    let (finish, scanned) = thread::scope(|scope| {
        let scan = scope.spawn(|| graph::scan_imports(context));
        let finish = Graph::prepare(context, &disk, &own, &configs);
        let scanned = scan.join().unwrap_or_else(|panic| resume_unwind(panic));
        (finish, scanned)
    });
    let mut scanned = scanned?;
    for change in changes {
        // Whoever imports a file that is gone still says where it was.
        if let Before::Text(text) = &change.before {
            scanned.add_gone(&change.path, text.as_str());
        }
    }
    // The graph takes most of the memory.
    context.check()?;
    let graph = finish(scanned);
    let files = Files {
        context,
        graph: &graph,
        modules: RefCell::default(),
    };
    let found = reached(context, Language::TypeScript, &files, &changed)?;
    let mut is_last = context.ends_with_question();
    let found = found.map(|mut all| {
        all.retain(|file| is_checked(context, &configs, file));
        is_last &= all.is_empty();
        all
    });
    open.extend(graph.open().iter().cloned());
    if is_last {
        // To give all of it back piece by piece takes a while in a large repository. Now nothing comes that needs the memory,
        // and the system takes it back at once.
        mem::forget(graph);
        mem::forget(configs);
        mem::forget(own);
        mem::forget(disk);
    }
    Ok(found.with_open(open))
}

/// Does the compiler look at more than the syntax of this file?
fn is_checked(context: &Context, configs: &Configs, file: &ProjectPath) -> bool {
    let asks = || {
        let config = configs.of(file).map(|config| configs.read(&config));
        let is_on = config.is_some_and(|config| {
            let option = config.options().get("checkJs");
            option.and_then(|option| option.as_bool()) == Some(true)
        });
        is_on
            || context
                .read(file)
                .is_ok_and(|text| text.as_str().contains("@ts-check"))
    };
    !is_script(file.as_str()) || asks()
}

struct Files<'g> {
    context: &'g Context,
    graph: &'g Graph<'g>,
    /// Each file by itself, for [`Graph::means`].
    modules: RefCell<HashMap<ProjectPath, Rc<Modules>>>,
}

impl Files<'_> {
    fn module(&self, file: &ProjectPath) -> Rc<Modules> {
        let mut all = self.modules.borrow_mut();
        let known = all.entry(file.clone()).or_insert_with(|| {
            let mut modules = Modules::default();
            self.graph.add(file, &mut modules);
            Rc::new(modules)
        });
        known.clone()
    }
}

impl Links for Files<'_> {
    fn importers(&self, file: &ProjectPath) -> Vec<ProjectPath> {
        // Who imports what a file describes with `declare module` gets something of it, too.
        let all = self.graph.importers(file).chain(self.graph.users(file));
        // Only the compiler of their framework knows what files like `cart.vue` hand on, and no other compiler looks at them.
        let all = all.filter(|file| !is_mixed(file) && !self.graph.is_made(file));
        all.cloned().collect()
    }

    fn targets(&self, path: &str, importer: &ProjectPath) -> Vec<ProjectPath> {
        let all = self.graph.targets(path, importer).into_iter();
        all.cloned().collect()
    }

    fn leads(&self, path: &str, importer: &ProjectPath, file: &ProjectPath) -> bool {
        self.graph.means(path, importer, &self.module(file))
    }

    fn read(&self, files: &[ProjectPath]) -> Result<Vec<Option<Surface>>, Refusal> {
        // The threads share the question, but not the graph.
        let context = self.context;
        let read = |_, file: &ProjectPath| {
            context.check()?;
            let text = context.read(file).ok();
            Ok(text.and_then(|text| surface::read(file, text.as_str())))
        };
        parallel(files, read).into_iter().collect()
    }
}
