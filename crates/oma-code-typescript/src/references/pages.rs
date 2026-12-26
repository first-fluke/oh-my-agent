//! Names in files like `cart.vue` and `cart.mdx`.
//!
//! Only the compiler of the framework knows what such a name means. But TypeScript can read the code of the file as
//! modules, with every sign at its place. Where their trees have no name there is only a comment or a text, so nothing
//! there can be the symbol, unless a browser runs that text. In `t("cart.total")` it does not, just as in `cart.ts`.
//! What the file declares itself is no member of a type from elsewhere, see `mixed/declared.rs`. All other places are
//! open.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use oma_code_core::{Open, ProjectPath, SourceText, Why};

use super::{Around, Search};
use crate::engine::Failure;
use crate::graph::is_mixed;
use crate::judge::Places;
use crate::mixed::{self, Declared, Reach};
use crate::names::Names;
use crate::pinned::{Kind, Part};
use crate::program::Compiler;
use crate::statements::DEFAULT;
use crate::tree::{Node, Tree};

const FOREIGN: &str = "only the compiler of the framework understands this file";

/// The modules of such files.
pub(super) struct Pages<'n> {
    /// The names in each module.
    pub places: Places,
    /// The file of each module.
    pub homes: BTreeMap<ProjectPath, &'n ProjectPath>,
    /// The module with the scripts of each file.
    pub scripts: BTreeMap<&'n ProjectPath, ProjectPath>,
    /// Where each file has code that can make a text which a browser runs.
    pub runs: BTreeMap<&'n ProjectPath, Vec<Range<usize>>>,
    /// Names that are in no module, although they can be code.
    pub left: BTreeSet<(&'n ProjectPath, usize)>,
    /// The same in files that nobody can read as modules.
    pub unread: BTreeSet<(&'n ProjectPath, usize)>,
}

impl Search<'_> {
    /// Writes these files as modules, for the next project that has them.
    pub(super) fn write_pages<'n>(
        &self,
        compiler: &mut Compiler,
        files: impl Iterator<Item = &'n ProjectPath>,
        names: &Names,
        reach: Reach,
    ) -> Pages<'n> {
        let mut pages = Pages {
            places: Places::new(),
            homes: BTreeMap::new(),
            scripts: BTreeMap::new(),
            runs: BTreeMap::new(),
            left: BTreeSet::new(),
            unread: BTreeSet::new(),
        };
        for file in files {
            let text = self.texts.text(file);
            let mut found = mixed::places(file, text.as_str(), &names.of(file));
            let defaults = names.defaults(file, text.as_str());
            found.retain(|at, name| *name != DEFAULT || defaults.contains(at));
            if found.is_empty() {
                continue;
            }
            let Some(read) = mixed::modules(file, &text, &found, reach) else {
                pages.unread.extend(found.keys().map(|at| (file, *at)));
                continue;
            };
            pages.left.extend(read.left.iter().map(|at| (file, *at)));
            pages.runs.insert(file, read.runs);
            for module in read.modules {
                let is_first = !pages.scripts.contains_key(file);
                if is_first {
                    pages.scripts.insert(file, module.path.clone());
                }
                if is_first || !module.places.is_empty() {
                    compiler.write(&module.path, &module.text);
                }
                if !module.places.is_empty() {
                    pages.homes.insert(module.path.clone(), file);
                    pages.places.insert(module.path, module.places);
                }
            }
        }
        pages
    }

    /// The names of the symbol that are open in files of frameworks. Those for which nothing there says where they come
    /// from are left to [`unimported`](Self::unimported). `is_member`: the symbol is a member of a type or an object.
    pub(super) fn pages(
        &self,
        compiler: &mut Compiler,
        around: Around,
        names: &Names,
        is_member: bool,
    ) -> Result<Vec<Open>, Failure> {
        let files = names.files.difference(&names.unimported);
        let files = files.filter(|file| is_mixed(file));
        let reach = Reach {
            elements: names.for_everyone || around.graph.has_elements(),
            everyone: names.for_everyone,
        };
        let pages = self.write_pages(compiler, files.clone(), names, reach);
        let mut open = pages.left;
        open.extend(pages.unread);
        for file in files {
            let text = self.texts.text(file);
            let loads = names.loads.get(file).into_iter().flatten();
            open.extend(loads.map(|load| (file, text.from_utf16(load.path.start))));
        }
        if !pages.places.is_empty() {
            for (module, places) in &pages.places {
                let file = compiler.tree_of(module)?;
                let home = pages.homes[module];
                let text = self.texts.text(home);
                let is_read = is_read(&file.tree);
                let runs = |node: Node| reach.everyone && is_run(&text, node, &pages.runs[home]);
                let named = places
                    .iter()
                    .filter(|place| !is_read || can_be_code(&file.tree, place, &runs));
                let named = named.map(|place| (text.from_utf16(place.start), place.end));
                let mut named: Vec<_> = named.collect();
                if is_member && !named.is_empty() {
                    let script = match &pages.scripts[home] {
                        script if script == module => file.clone(),
                        script => compiler.tree_of(script)?,
                    };
                    let page = Declared::new(home, text.as_str(), &script.tree, &file.tree);
                    named.retain(|(at, end)| !page.has(*at, *end));
                }
                open.extend(named.into_iter().map(|(at, _)| (home, at)));
            }
        }
        let open = open.into_iter().map(|(file, at)| {
            let at = self.texts.text(file).position(at);
            Open::at(file.clone(), at, Why::Undecided, FOREIGN)
        });
        Ok(open.collect())
    }
}

/// Did the compiler see the statement that ends every module? It does not behind a comment or a text without an end.
fn is_read(tree: &Tree) -> bool {
    let root = tree.root();
    let mut statements = root.children();
    statements.any(|one| one.kind() == Kind::EXPORT_DECLARATION && one.end() == root.end())
}

/// Can a name at this place of a module be code? `runs`: can somebody run this text?
fn can_be_code(tree: &Tree, place: &Range<u32>, runs: &dyn Fn(Node) -> bool) -> bool {
    // Behind a mistake the tree can lack what stands there.
    if !tree.name_at(place.end).is_missing() || tree.has_mistake_in(0..place.end) {
        return true;
    }
    let text = tree.text_at(place.start);
    let tag = text.parent().child(Part::OpeningElement);
    if !tag.is_missing() {
        // In Astro a whole script can stand in braces, and for TypeScript that is a text, too.
        return is_script(tag);
    }
    !text.is_missing() && runs(text)
}

/// Is it the tag of a script?
fn is_script(tag: Node) -> bool {
    tag.child(Part::TagName).text() == "script"
}

/// Can a browser, or a library for its pages, run this text in the code of a file? There it knows what holds for
/// everyone. It gets the values of attributes, as in `{one && <b onclick={"total()"} />}`, what is written as HTML, and
/// scripts. All other texts are as in `cart.ts`: the path of an import, or a key for `t("cart.total")`. `made`: see
/// `Modules::runs`.
fn is_run(page: &SourceText, text: Node, made: &[Range<usize>]) -> bool {
    let place = |at| page.from_utf16(at);
    let around = [Kind::JSX_ATTRIBUTE, Kind::JSX_ELEMENT];
    match text.above().find(|of| around.contains(&of.kind())) {
        Some(of) if of.kind() == Kind::JSX_ATTRIBUTE => {
            let value = &page.as_str()[place(of.begin())..place(of.end())];
            mixed::can_run(&of.child(Part::Name).text(), value)
        }
        Some(element) => is_script(element.child(Part::OpeningElement)),
        None => made.iter().any(|part| part.contains(&place(text.begin()))),
    }
}
