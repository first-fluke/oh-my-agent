//! Places that name a symbol although nobody gets it there: the text in `Pick<Cart, "total">`, and a key of what a test
//! puts in the place of a module.
//!
//! The compiler checks the first one only against the names that a cart has, and most of the others not at all. But
//! whoever gives the symbol another name has to change these, too.

use std::collections::BTreeSet;

use oma_code_core::{ProjectPath, Refusal, UseKind};

use super::{Judge, Places, Verdict};
use crate::pinned::{Kind, Part};
use crate::program::{File, Reply};
use crate::role::Role;
use crate::statements::DEFAULT;
use crate::tree::Node;
use crate::walk::plain;

/// The functions of test tools that put something in the place of a module: those of Vitest and Jest, and `mock.module`
/// of Bun.
const MOCKING: [&str; 5] = ["doMock", "mock", "module", "setMock", "unstable_mockModule"];

impl Judge<'_> {
    /// Does this text name the symbol as a member of `of`? Nobody gets anything by such a text, so a text for which
    /// nothing says it names nothing.
    pub(super) fn by_text(&self, file: &File, text: Node, of: Node) -> Reply<Verdict> {
        Ok(match self.property(file, text, of, None)? {
            Verdict::Use => Verdict::Named(UseKind::Text),
            Verdict::Undecided(_) => Verdict::Other,
            verdict => verdict,
        })
    }

    /// Takes away what is left open of such texts when nothing more can be loaded.
    ///
    /// # Errors
    /// The question is over.
    pub fn leave_texts(&self, places: &Places, verdicts: &mut [Verdict]) -> Result<(), Refusal> {
        let places = places.iter();
        let places = places.flat_map(|(file, places)| places.iter().map(move |at| (file, at.end)));
        for ((file, end), verdict) in places.zip(verdicts) {
            if !verdict.is_open() && !matches!(verdict, Verdict::Undecided(_)) {
                continue;
            }
            let is_told = self.checker.find(|| {
                let file = self.checker.file(file)?;
                Ok(matches!(Role::of(file.tree.name_at(end)), Role::Told(_)))
            })?;
            if is_told == Ok(true) {
                *verdict = Verdict::Other;
            }
        }
        Ok(())
    }

    /// Is this a key of what a test puts in the place of a module that has the symbol by this name?
    pub(super) fn is_mocked(&self, file: &File, name: Node) -> bool {
        let Role::Key(object) = Role::of(name) else {
            return false;
        };
        let (Some(around), Some(from)) = (self.around, &file.path) else {
            return false;
        };
        let Some(path) = mocked(object).filter(|_| !self.subject.is_member) else {
            return false;
        };
        let modules = around.graph.targets(&path, from);
        let (name, mut seen) = (name.text(), BTreeSet::new());
        let mut modules = modules.into_iter();
        modules.any(|module| self.is_exported_as(module, &name, &mut seen))
    }

    /// Does this module export the symbol by this name? `seen`: the ways that lead back to where they begin.
    fn is_exported_as(
        &self,
        module: &ProjectPath,
        name: &str,
        seen: &mut BTreeSet<(ProjectPath, String)>,
    ) -> bool {
        let Some(around) = self.around else {
            return false;
        };
        if !self.names.through.files().contains(module)
            || !seen.insert((module.clone(), name.to_owned()))
        {
            return false;
        }
        let statements = around.texts.statements(module);
        let own = &self.subject.name;
        if *module == self.subject.file {
            let mut exports = statements.exports.iter();
            return name == own && self.names.is_public(own)
                || exports.any(|one| one.here == name && one.there == *own && one.from.is_none());
        }
        let mut comes = |path: &str, there: &str| {
            let targets = around.graph.targets(path, module).into_iter();
            let targets: Vec<_> = targets.cloned().collect();
            let mut targets = targets.iter();
            targets.any(|target| self.is_exported_as(target, there, seen))
        };
        for export in statements.exports.iter().filter(|one| one.here == name) {
            let is_it = match &export.from {
                Some(path) => comes(path, &export.there),
                None => {
                    let imports = statements.imports.iter();
                    let mut imports = imports.filter(|one| one.here == export.there);
                    imports.any(|one| {
                        one.from
                            .as_ref()
                            .is_some_and(|path| comes(path, &one.there))
                    })
                }
            };
            if is_it {
                return true;
            }
        }
        // `export *` does not pass on the default export.
        name != DEFAULT && statements.stars.iter().any(|path| comes(path, name))
    }
}

/// The path in `vi.mock("./cart", () => ({ total: 1 }))` for this object.
fn mocked(object: Node) -> Option<String> {
    let through = [
        Kind::PARENTHESIZED_EXPRESSION,
        Kind::RETURN_STATEMENT,
        Kind::BLOCK,
        Kind::ARROW_FUNCTION,
        Kind::FUNCTION_EXPRESSION,
    ];
    let mut above = object.above();
    let call = above.find(|node| !through.contains(&node.kind()))?;
    if call.kind() != Kind::CALL_EXPRESSION {
        return None;
    }
    let called = plain(call.child(Part::Expression));
    let name = called.child(Part::Name).text();
    if !MOCKING.contains(&&*name) {
        return None;
    }
    let path = call.child(Part::Arguments).children().next()?;
    // `vi.mock(import("./cart"), …)`
    let path = match path.kind() {
        Kind::CALL_EXPRESSION => path.child(Part::Arguments).children().next()?,
        _ => path,
    };
    path.is_quoted().then(|| path.text().into_owned())
}
