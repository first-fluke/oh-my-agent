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

use super::components::Components;
use super::{Around, Search};
use crate::doubt::{is_element, is_of_element};
use crate::engine::Failure;
use crate::graph::is_mixed;
use crate::judge::Places;
use crate::mixed::{self, Declared, Reach, Tags};
use crate::names::Names;
use crate::pinned::{Kind, Part};
use crate::program::Compiler;
use crate::role::Role;
use crate::statements::DEFAULT;
use crate::subject::Subject;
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
    /// Names that a component takes.
    pub given: Vec<Prop<'n>>,
}

/// A name that a component takes, like `total` in `<Cart total="1">`.
pub(super) struct Prop<'n> {
    page: &'n ProjectPath,
    at: usize,
    /// How the tag is called.
    tag: String,
    /// The name of the question that stands here. It can be written in another way.
    name: String,
}

impl<'q> Search<'q> {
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
            given: Vec::new(),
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
            if reach.by_value && !reach.elements {
                let given = Tags::new(file, text.as_str(), reach).given(&found);
                pages.given.extend(given.into_iter().map(|(at, tag)| Prop {
                    page: file,
                    at,
                    tag: tag.to_owned(),
                    name: found[&at].to_owned(),
                }));
            }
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
    /// from are left to [`unimported`](Self::unimported).
    pub(super) fn pages(
        &self,
        compiler: &mut Compiler,
        around: Around<'q>,
        names: &Names,
        subject: &Subject,
    ) -> Result<Vec<Open>, Failure> {
        let files = names.files.difference(&names.unimported);
        let files = files.filter(|file| is_mixed(file)).collect::<Vec<_>>();
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let by_value = subject.is_member || names.as_property;
        let extending = match by_value {
            true => self.extending(compiler, around.graph, names, subject)?,
            false => None,
        };
        let reach = Reach {
            elements: by_value
                && (around.graph.has_elements()
                    || extending.as_deref().is_some_and(mixed::is_of_elements)
                    || self.is_of_elements(compiler, subject)?),
            by_value,
            everyone: names.for_everyone,
        };
        let files = files.into_iter();
        let pages = self.write_pages(compiler, files.clone(), names, reach);
        // Where a component declares the prop itself, its name in the tag is this prop. What a package declares is no member
        // from here, unless a file of the repository gives it to a type there.
        let is_own = !subject.adds && extending.is_none();
        let mut components = Components::new(self, around, is_own);
        let mut own: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for one in &pages.given {
            let Some(script) = pages.scripts.get(one.page) else {
                continue;
            };
            let script = compiler.tree_of(script)?;
            if components.declare(compiler, one.page, &script.tree, &one.tag, &one.name)? {
                own.entry(one.page).or_default().insert(one.at);
            }
        }
        let is_own = |(page, at): &(&ProjectPath, usize)| {
            let own = own.get(*page);
            own.is_some_and(|own| own.contains(at))
        };
        let mut open = pages.left;
        open.retain(|place| !is_own(place));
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
                let script = match &pages.scripts[home] {
                    script if script == module => file.clone(),
                    script => compiler.tree_of(script)?,
                };
                let mut named = Vec::new();
                for place in places {
                    if is_read && !can_be_code(&file.tree, place, reach, &runs) {
                        continue;
                    }
                    // `{one && <Cart total={1} />}`. In a script of Vue such a tag is a variable of that script.
                    let name = file.tree.name_at(place.end);
                    let tag = tag_around(name).filter(|_| {
                        let is_read = is_read && !file.tree.has_mistake_in(0..place.end);
                        is_read && !reach.elements && home.extension() != Some("vue")
                    });
                    if let Some(tag) = tag
                        && components.declare(compiler, home, &script.tree, &tag, &name.text())?
                    {
                        continue;
                    }
                    named.push((text.from_utf16(place.start), place.end));
                }
                if subject.is_member && !named.is_empty() {
                    let (tags, none) = (Tags::new(home, text.as_str(), reach), BTreeSet::new());
                    let own = own.get(home).unwrap_or(&none);
                    let (script, module) = (&script.tree, &file.tree);
                    let page = Declared::new(home, text.as_str(), tags, own, script, module);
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

impl Search<'_> {
    /// Is it something that an element of the browser takes, like the `title` of `<p title="1">`? The types of the framework
    /// say what it takes, so the member has to belong to one of these.
    fn is_of_elements(&self, compiler: &Compiler, subject: &Subject) -> Result<bool, Failure> {
        let declared = compiler.tree_of(&subject.file)?;
        let name = declared.tree.name_at(subject.end);
        let mut around = name.above().map(|of| of.child(Part::Name).text());
        Ok(around.any(|of| mixed::is_of_elements(&of)))
    }
}

/// Did the compiler see the statement that ends every module? It does not behind a comment or a text without an end.
fn is_read(tree: &Tree) -> bool {
    let root = tree.root();
    let mut statements = root.children();
    statements.any(|one| one.kind() == Kind::EXPORT_DECLARATION && one.end() == root.end())
}

/// Can a name at this place of a module be code that means the symbol? `runs`: can somebody run this text?
fn can_be_code(tree: &Tree, place: &Range<u32>, reach: Reach, runs: &dyn Fn(Node) -> bool) -> bool {
    // Behind a mistake the tree can lack what stands there.
    if tree.has_mistake_in(0..place.end) {
        return true;
    }
    let name = tree.name_at(place.end);
    if !name.is_missing() {
        // What stands in the tags of a page is written with [`Tags`], and this is one in braces.
        return match Role::of(name) {
            Role::Attribute(all) => reach.by_value && (reach.elements || !is_plain(all)),
            _ => reach.elements || !is_element(name) || name.text().contains('-'),
        };
    }
    let text = tree.text_at(place.start);
    let tag = text.parent().child(Part::OpeningElement);
    if !tag.is_missing() {
        // In Astro a whole script can stand in braces, and for TypeScript that is a text, too.
        return is_script(tag);
    }
    !text.is_missing() && runs(text)
}

/// The tag in an expression that has an attribute with this name.
fn tag_around(name: Node) -> Option<String> {
    match Role::of(name) {
        Role::Attribute(all) => Some(all.parent().child(Part::TagName).text().into_owned()),
        _ => None,
    }
}

/// Are these the attributes of an element that only the browser knows, and not one with a class of its own?
fn is_plain(attributes: Node) -> bool {
    let tag = attributes.parent().child(Part::TagName).text();
    let has_class = |one: Node| one.child(Part::Name).text() == "is";
    is_of_element(attributes)
        && !tag.contains('-')
        && tag != "slot"
        && !attributes.children().any(has_class)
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
