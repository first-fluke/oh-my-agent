//! Names in files like `cart.vue` and `cart.mdx`.
//!
//! Only the compiler of the framework knows what such a name means. But TypeScript can read the code of the file as
//! modules, with every sign at its place. Where their trees have no name there is only a comment or a text, so nothing
//! there can be the symbol, unless a browser runs that text. In `t("cart.total")` it does not, just as in `cart.ts`.
//! What the file declares itself is no member of a type from elsewhere, see `mixed/declared.rs`.
//!
//! The compiler judges what is left in a script, see `judge/page.rs`. All other places are open.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use oma_code_core::{Open, ProjectPath, SourceText, UseKind, Why};
use rustc_hash::FxHashMap as HashMap;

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
    /// The scripts of each file.
    pub scripts: BTreeMap<&'n ProjectPath, Script>,
    /// Where each file has code that can make a text which a browser runs.
    pub runs: BTreeMap<&'n ProjectPath, Vec<Range<usize>>>,
    /// Names that are in no module, although they can be code.
    pub left: BTreeSet<(&'n ProjectPath, usize)>,
    /// The same in files that nobody can read as modules.
    pub unread: BTreeSet<(&'n ProjectPath, usize)>,
    /// Names that a component takes.
    pub given: Vec<Prop<'n>>,
}

/// The scripts of a file.
pub(super) struct Script {
    /// The first one of its modules. It has all of them.
    pub(super) module: ProjectPath,
    /// Where they stand there, in UTF-16.
    parts: Vec<Range<u32>>,
}

impl Script {
    fn has(&self, place: &Range<u32>) -> bool {
        let mut parts = self.parts.iter();
        parts.any(|part| part.start <= place.start && place.end <= part.end)
    }
}

/// Only names copied from the page enter the search. The compiler sees module offsets until it has finished.
#[derive(Default)]
pub(super) struct Positions(HashMap<ProjectPath, BTreeMap<u32, Original>>);

struct Original {
    file: ProjectPath,
    place: Range<u32>,
    kind: UseKind,
}

impl Positions {
    pub(super) fn restore(self, known: &mut super::Known) {
        if self.0.is_empty() {
            return;
        }
        let mut uses = Vec::new();
        for (file, map) in &self.0 {
            if let Some(places) = known.uses.get_mut(file) {
                places.retain(|place| {
                    if let Some(original) = map.get(&place.start) {
                        uses.push(original);
                        return false;
                    }
                    true
                });
            }
        }
        for one in uses {
            known.add(one.kind, one.file.clone(), one.place.clone());
        }
        for doubt in &mut known.doubts {
            if let Some(one) = self
                .0
                .get(&doubt.file)
                .and_then(|map| map.get(&doubt.place.start))
            {
                doubt.file = one.file.clone();
                doubt.place = one.place.clone();
            }
        }
    }
}

/// What such files say about the symbol.
pub(super) struct Paged {
    pub positions: Positions,
    /// The names in their scripts for which the compiler has to say what they are.
    pub known: Places,
    /// Where the scripts of these files stand.
    pub scripts: HashMap<ProjectPath, Vec<Range<u32>>>,
    /// The names of which only the compiler of the framework knows more.
    pub open: Vec<Open>,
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
            // A real file with the same name must keep its own text and its own uses.
            let read = mixed::modules(file, &text, &found, reach);
            let Some(read) = read.filter(|read| {
                !read
                    .modules
                    .iter()
                    .any(|module| self.disk.is_listed(&module.path))
            }) else {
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
            let mut parts = Some(read.scripts);
            for module in read.modules {
                let first = parts.take();
                let is_first = first.is_some();
                if let Some(parts) = first {
                    let part =
                        |part: Range<usize>| text.to_utf16(part.start)..text.to_utf16(part.end);
                    let script = Script {
                        module: module.path.clone(),
                        parts: parts.into_iter().map(part).collect(),
                    };
                    pages.scripts.insert(file, script);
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

    /// The names of the symbol in files of frameworks. Those for which nothing there says where they come from are left to
    /// [`unimported`](Self::unimported).
    pub(super) fn pages(
        &self,
        compiler: &mut Compiler,
        around: Around<'q>,
        names: &Names,
        subject: &Subject,
    ) -> Result<Paged, Failure> {
        let mut out = Paged {
            positions: Positions::default(),
            known: Places::new(),
            scripts: HashMap::default(),
            open: Vec::new(),
        };
        let files = names.files.difference(&names.unimported);
        let files = files.filter(|file| is_mixed(file)).collect::<Vec<_>>();
        if files.is_empty() {
            return Ok(out);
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
        // Both the script and the template see the same declarations. Append them before assigning offsets to the template.
        let expanded = |compiler: &Compiler,
                        page: &ProjectPath,
                        tree: &Tree,
                        parts: &[Range<u32>]|
         -> Result<Option<String>, Failure> {
            let source = self.texts.text(page);
            let globals = mixed::framework(page, source.as_str(), tree, parts);
            if !names.supplied.contains(page) {
                return Ok(globals);
            }
            let supplied =
                super::unimported::imports(self.disk, compiler, around, page, tree, parts)?;
            if supplied.is_empty() {
                return Ok(globals);
            }
            let original = tree.root().text();
            let code = globals.as_deref().unwrap_or(&original);
            Ok(code
                .strip_suffix(mixed::TAIL)
                .map(|head| format!("{head}{supplied}{}", mixed::TAIL)))
        };
        let files = files.into_iter();
        let pages = self.write_pages(compiler, files.clone(), names, reach);
        // Where a component declares the prop itself, its name in the tag is this prop. What a package declares is no member
        // from here, unless a file of the repository gives it to a type there.
        let is_own = !subject.adds && extending.is_none();
        let mut typed = Vec::new();
        let mut components = Components::new(self, around, is_own);
        let mut own: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for one in &pages.given {
            let Some(script) = pages.scripts.get(one.page) else {
                continue;
            };
            let script = compiler.tree_of(&script.module)?;
            if components.declare(compiler, one.page, &script.tree, &one.tag, &one.name)? {
                own.entry(one.page).or_default().insert(one.at);
            } else if subject.is_member
                && is_own
                && one.page.extension() == Some("vue")
                && mixed::has_setup(one.page, self.texts.text(one.page).as_str())
                && let Some(child) = components.single(one.page, &script.tree, &one.tag)
            {
                typed.push((child.clone(), one));
            }
        }
        // Keep the exact module for a child whose own expressions already have positions in it.
        let mut written: BTreeMap<_, Option<String>> = typed
            .iter()
            .map(|(child, _)| (child.clone(), None))
            .collect();
        let is_own = |(page, at): &(&ProjectPath, usize)| {
            let own = own.get(*page);
            own.is_some_and(|own| own.contains(at))
        };
        let mut open = pages.left;
        open.retain(|place| !is_own(place));
        open.extend(pages.unread);
        for file in files {
            let text = self.texts.text(file);
            // A loader may use the default export, but the framework does not name it at the import path.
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
                let first = &pages.scripts[home];
                let is_first = first.module == *module;
                let script = match is_first {
                    true => file.clone(),
                    false => compiler.tree_of(&first.module)?,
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
                    named.push(place);
                }
                let mut inherited = false;
                if subject.is_member && !named.is_empty() {
                    let (tags, none) = (Tags::new(home, text.as_str(), reach), BTreeSet::new());
                    let own = own.get(home).unwrap_or(&none);
                    let (script, module) = (&script.tree, &file.tree);
                    let page = Declared::new(home, text.as_str(), tags, own, script, module);
                    named.retain(|place| !page.has(text.from_utf16(place.start), place.end));
                    // A redeclared member and its uses still name the base, even if TypeScript sees only the new symbol.
                    inherited = named
                        .iter()
                        .any(|place| page.is_inherited(module.name_at(place.end)));
                }
                let code = text.as_str();
                let kind = home.extension();
                let svelte = kind == Some("svelte");
                let mdx = kind == Some("mdx");
                // Svelte rewrites exported JavaScript props and their comments before checking them.
                let js_props = svelte
                    && first.module.extension() == Some("js")
                    && subject.is_member
                    && code.contains("export let");
                let is_known = is_first
                    && is_read
                    && !inherited
                    && !js_props
                    && (subject.is_member || !names.supplied.contains(home))
                    && !(mdx && script.tree.root().has_mistake())
                    && !mixed::has_twice(script.tree.root(), &first.parts);
                let mut expressions = Vec::new();
                for place in named {
                    // Code a browser may run is just a string to TypeScript.
                    let in_text = reach.everyone && {
                        let token = file.tree.text_at(place.start);
                        !token.is_missing() && runs(token)
                    };
                    let at = text.from_utf16(place.start);
                    // Only Svelte can tell whether a dollar name unwraps a store.
                    let store = svelte && code[at..].starts_with('$');
                    if is_known && first.has(place) && !in_text && !store {
                        let known = out.known.entry(home.clone()).or_default();
                        known.push(place.clone());
                    } else if is_known
                        && !first.parts.is_empty()
                        && subject.is_member
                        && !in_text
                        && !store
                        && matches!(first.module.extension(), Some("ts" | "tsx"))
                        // A helper supplied to a Vue script need not be in the template's scope.
                        && match Role::of(file.tree.name_at(place.end)) {
                            Role::Property(receiver) => home.extension() != Some("vue") || receiver.kind() != Kind::CALL_EXPRESSION,
                            Role::Taken(_) | Role::Key(_) => home.extension() == Some("vue") && code.contains("v-for"),
                            _ => false,
                        }
                    {
                        expressions.push(place);
                    } else {
                        open.insert((home, at));
                    }
                }
                if !expressions.is_empty() {
                    let globals = expanded(compiler, home, &script.tree, &first.parts)?;
                    let script_text = script.tree.root().text();
                    let original = globals.as_deref().unwrap_or(&script_text);
                    let head = original.strip_suffix(mixed::TAIL).unwrap_or(original);
                    let offset = u32::try_from(head.encode_utf16().count()).unwrap_or(u32::MAX);
                    let render = mixed::render(home, &text, offset, &script.tree);
                    for place in expressions {
                        if let Some(target) =
                            render.as_ref().and_then(|render| render.mapped(place))
                        {
                            let original = Original {
                                file: home.clone(),
                                place: place.clone(),
                                kind: crate::kind::kind(file.tree.name_at(place.end), true),
                            };
                            out.positions
                                .0
                                .entry(home.clone())
                                .or_default()
                                .insert(target.start, original);
                            out.known.entry(home.clone()).or_default().push(target);
                        } else {
                            open.insert((home, text.from_utf16(place.start)));
                        }
                    }
                    if let Some(render) = render
                        && out.positions.0.contains_key(home)
                    {
                        let module = format!("{head}{}{}", render.code, mixed::TAIL);
                        compiler.write(&first.module, &module);
                        if let Some(keep) = written.get_mut(home) {
                            *keep = Some(module);
                        }
                    }
                }
            }
        }
        for (page, places) in &mut out.known {
            places.sort_by_key(|place| place.start);
            let script = &pages.scripts[page];
            if !out.positions.0.contains_key(page)
                && matches!(script.module.extension(), Some("ts" | "tsx"))
            {
                let file = compiler.tree_of(&script.module)?;
                if let Some(text) = expanded(compiler, page, &file.tree, &script.parts)? {
                    compiler.write(&script.module, &text);
                    if let Some(keep) = written.get_mut(page) {
                        *keep = Some(text);
                    }
                }
            }
            compiler.stand_in(page, script.module.clone());
            out.scripts.insert(page.clone(), script.parts.clone());
        }
        if !typed.is_empty() {
            self.test_props(compiler, typed, &written, &mut out, &mut open)?;
        }
        let open = open.into_iter().map(|(file, at)| {
            let at = self.texts.text(file).position(at);
            Open::at(file.clone(), at, Why::Undecided, FOREIGN)
        });
        out.open.extend(open);
        Ok(out)
    }
}

impl Search<'_> {
    /// Ask about the attribute where its type is in scope. Only a confirmed use replaces the open place.
    fn test_props<'a>(
        &self,
        compiler: &mut Compiler,
        props: Vec<(ProjectPath, &Prop<'a>)>,
        written: &BTreeMap<ProjectPath, Option<String>>,
        out: &mut Paged,
        open: &mut BTreeSet<(&'a ProjectPath, usize)>,
    ) -> Result<(), Failure> {
        let mut by_child = BTreeMap::<_, Vec<_>>::new();
        for (child, prop) in props {
            if !open.contains(&(prop.page, prop.at))
                || child.extension() != Some("vue")
                || !prop.name.chars().all(crate::statements::in_name)
            {
                continue;
            }
            by_child.entry(child).or_default().push(prop);
        }
        for (child, props) in by_child {
            let source = self.texts.text(&child);
            if !mixed::has_setup(&child, source.as_str()) {
                continue;
            }
            let names = BTreeMap::new();
            let reach = Reach {
                by_value: true,
                everyone: false,
                elements: false,
            };
            let Some(read) = mixed::modules(&child, &source, &names, reach) else {
                continue;
            };
            let Some(script) = read.modules.first() else {
                continue;
            };
            if read.scripts.len() != 1
                || !matches!(script.path.extension(), Some("ts" | "tsx"))
                || self.disk.is_listed(&script.path)
            {
                continue;
            }
            // A component can use the same member in its own script and template. Append to the module already written
            // for those places, preserving their declarations and their offsets.
            if !out.known.contains_key(&child) {
                compiler.write(&script.path, &script.text);
            }
            let file = compiler.tree_of(&script.path)?;
            let end = source.to_utf16(read.scripts[0].end);
            let Some(type_) = mixed::props_type(&file.tree, end) else {
                continue;
            };
            let type_ =
                &source.as_str()[source.from_utf16(type_.start)..source.from_utf16(type_.end)];
            let original = written[&child].as_deref().unwrap_or(&script.text);
            let Some(body) = original.strip_suffix(mixed::TAIL) else {
                continue;
            };
            let mut code = body.to_owned();
            let mut offset = u32::try_from(code.encode_utf16().count()).unwrap_or(u32::MAX);
            for prop in props {
                let prefix = format!("\n;(null! as {type_}).");
                code.push_str(&prefix);
                offset += u32::try_from(prefix.encode_utf16().count()).unwrap_or(u32::MAX);
                let size = u32::try_from(prop.name.encode_utf16().count()).unwrap_or(u32::MAX);
                let page = self.texts.text(prop.page);
                let begin = page.to_utf16(prop.at);
                // The argument in the page can have more signs than the property in the probe: sum-of-all and sumOfAll.
                let rest = &page.as_str()[prop.at..];
                let spelling = mixed::other_names(prop.page, &prop.name)
                    .into_iter()
                    .find(|name| rest.starts_with(name))
                    .map_or(prop.name.len(), |name| name.len());
                let original = Original {
                    file: prop.page.clone(),
                    place: begin..page.to_utf16(prop.at + spelling),
                    kind: UseKind::Write,
                };
                out.positions
                    .0
                    .entry(child.clone())
                    .or_default()
                    .insert(offset, original);
                out.known
                    .entry(child.clone())
                    .or_default()
                    .push(offset..offset + size);
                open.remove(&(prop.page, prop.at));
                code.push_str(&prop.name);
                offset += size;
            }
            code.push_str(mixed::TAIL);
            compiler.write(&script.path, &code);
            compiler.stand_in(&child, script.path.clone());
            out.scripts.entry(child).or_default();
        }
        Ok(())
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
