//! Modules that have more than what their texts say.
//!
//! An ES module exports what it declares and what it passes on, and nothing else. A CommonJS module fills its exports
//! while the program runs: `Object.assign(exports, require("./cart"))`, `exports[key] = cart[key]`,
//! `module.exports = wrap(cart)`. So does `export = wrap(cart)` in TypeScript. Nobody sees these names, and the compiler
//! has nothing for them. But such a module can only hand on what it holds.

use oma_code_core::{Language, ProjectPath, Word};
use rustc_hash::FxHashSet as HashSet;

use crate::graph::Graph;
use crate::names::Texts;
use crate::statements::{ALL, DEFAULT};

/// Looks for a name in the modules behind an import path.
pub struct Filled<'f> {
    pub graph: &'f Graph<'f>,
    pub texts: &'f Texts<'f>,
    /// Can this module have at hand what is looked for?
    pub holds: &'f dyn Fn(&ProjectPath) -> bool,
}

impl Filled<'_> {
    /// Can this path, written in `importer`, lead to a module that has the name without saying so?
    pub fn can_have(&self, path: &str, importer: &ProjectPath, name: &str) -> bool {
        self.leads(path, importer, name, &mut HashSet::default())
    }

    fn leads(&self, path: &str, importer: &ProjectPath, name: &str, seen: &mut Seen) -> bool {
        let modules = self.graph.targets(path, importer);
        modules
            .into_iter()
            .any(|module| self.has(module, name, seen))
    }

    fn has(&self, module: &ProjectPath, name: &str, seen: &mut Seen) -> bool {
        // Whoever has such a module in the chain of imports holds everything that this one holds.
        if !(self.holds)(module) || !seen.insert((module.clone(), name.to_owned())) {
            return false;
        }
        let statements = self.texts.statements(module);
        let text = self.texts.text(module);
        let is_common = || Word::new("exports", Language::TypeScript).is_in(text.as_str());
        if statements.is_object || is_common() {
            return true;
        }
        // `export *` leaves the default export out.
        let stars = statements.stars.iter().filter(|_| name != DEFAULT);
        if stars
            .into_iter()
            .any(|path| self.leads(path, module, name, seen))
        {
            return true;
        }
        let passed = statements
            .exports
            .iter()
            .filter(|passed| passed.here == name);
        passed.into_iter().any(|passed| {
            // `import { total } from "./b"; export { total }`
            let imports = statements.imports.iter();
            let imports = imports.filter(|one| passed.from.is_none() && one.here == passed.there);
            let mut all = std::iter::once(passed).chain(imports);
            all.any(|one| {
                let path = one.from.as_ref().filter(|_| one.there != ALL);
                path.is_some_and(|path| self.leads(path, module, &one.there, seen))
            })
        })
    }
}

/// The modules in which each name was looked for.
type Seen = HashSet<(ProjectPath, String)>;
