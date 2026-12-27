//! Does the component behind a tag declare a prop itself?
//!
//! `<Cart total="1">` gives the component `Cart` its prop `total`. Where that one says itself which props it has, this is
//! one of them, and no member of a type from elsewhere. What a component passes on is none that it declares.
//!
//! A tag does not always say which component it means, so every one that it can mean has to declare the prop. A page
//! imports it, a tool like Nuxt finds it by the name of its file, or a script registers it for everyone:
//! `app.component("CartRow", Row)`. What comes in any other way leaves the place open.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use oma_code_core::{Context, ProjectPath, SourceText};
use rustc_hash::FxHashMap as HashMap;

use super::{Around, Search};
use crate::engine::{Failure, Parsed, tried};
use crate::graph::{Graph, each, is_mixed};
use crate::mixed::{self, Declared, Given, Reach, Said, flat};
use crate::names::Texts;
use crate::parts;
use crate::pinned::{Kind, Part};
use crate::program::Compiler;
use crate::statements::DEFAULT;
use crate::tree::{Node, Tree};

/// How many files can pass a component on. Those that import each other would have no end.
const DEEP: usize = 9;

/// Behind this path Nuxt has all components of an app.
const ALL: &str = "#components";

/// Follows the tags of pages to their components.
pub(super) struct Components<'q> {
    context: &'q Context,
    texts: &'q Texts<'q>,
    graph: &'q Graph<'q>,
    /// Can only a component of the repository have the props that somebody asks for? Then none of a package can be meant
    /// that has the same name as one of these.
    is_own: bool,
    /// What the scripts say about names of components, once a page has a tag that it does not declare.
    said: OnceCell<Said>,
    /// All files by what [`mixed::own_name`] says.
    files: OnceCell<HashMap<String, Vec<&'q ProjectPath>>>,
    /// The components that can have a name, by that name without its signs.
    called: HashMap<String, Vec<ProjectPath>>,
    /// Those that a tag of a page can mean.
    meant: HashMap<(ProjectPath, String), Vec<ProjectPath>>,
    /// Does a component declare a prop?
    declaring: HashMap<(ProjectPath, String), bool>,
}

impl<'q> Components<'q> {
    pub fn new(search: &Search<'q>, around: Around<'q>, is_own: bool) -> Self {
        Self {
            context: search.context,
            texts: search.texts,
            graph: around.graph,
            is_own,
            said: OnceCell::new(),
            files: OnceCell::new(),
            called: HashMap::default(),
            meant: HashMap::default(),
            declaring: HashMap::default(),
        }
    }

    /// Does every component that a tag of this page can mean declare the prop itself? `script`: the module with the
    /// scripts of the page.
    ///
    /// # Errors
    /// The question is over.
    pub fn declare(
        &mut self,
        compiler: &Compiler,
        page: &ProjectPath,
        script: &Tree,
        tag: &str,
        prop: &str,
    ) -> Result<bool, Failure> {
        let key = (page.clone(), tag.to_owned());
        let all = match self.meant.get(&key) {
            Some(known) => known.clone(),
            None => {
                let all = self.behind(compiler, page, script, tag)?;
                self.meant.insert(key, all.clone());
                all
            }
        };
        Ok(!all.is_empty() && all.iter().all(|one| self.has(one, prop)))
    }

    /// The components that a tag of this page can mean. None when somebody has to know more to say it.
    fn behind(
        &mut self,
        compiler: &Compiler,
        page: &ProjectPath,
        script: &Tree,
        tag: &str,
    ) -> Result<Vec<ProjectPath>, Failure> {
        let text = self.texts.text(page);
        let is_vue = page.extension() == Some("vue");
        // In Svelte `{#each rows as Row}` gives another meaning to `<Row />`.
        let is_given = || mixed::given_in_tags(page, text.as_str()).contains(tag);
        if tag.is_empty() || tag.contains(['.', ':']) || !is_vue && is_given() {
            return Ok(Vec::new());
        }
        let names = match is_vue {
            true => vec![tag.to_owned(), joined(tag, false), joined(tag, true)],
            false => vec![tag.to_owned()],
        };
        let only = |found: Option<ProjectPath>| Ok(found.into_iter().collect());
        let named = named(script.root(), &names);
        // Without `setup` the template has only what the script lists as its components.
        if !is_vue || mixed::has_setup(page, text.as_str()) {
            match named[..] {
                [] => {}
                [one] if path(one).is_some_and(|path| path == ALL) => {
                    return self.called(compiler, page, &there(one));
                }
                [one] => return only(self.imported(compiler, page, one, DEEP)?),
                _ => return Ok(Vec::new()),
            }
        }
        if !is_vue {
            return Ok(Vec::new());
        }
        match listed(script.root(), tag, &names) {
            Listed::Not => self.called(compiler, page, tag),
            Listed::As(name) => only(self.local(compiler, page, script, &name, DEEP)?),
            Listed::Somehow => Ok(Vec::new()),
        }
    }

    /// The component that a file gets by an import, also by way of scripts that pass it on.
    fn imported(
        &self,
        compiler: &Compiler,
        file: &ProjectPath,
        import: Node,
        deep: usize,
    ) -> Result<Option<ProjectPath>, Failure> {
        let is_one = [Kind::IMPORT_CLAUSE, Kind::IMPORT_SPECIFIER].contains(&import.kind());
        match path(import).filter(|_| is_one) {
            Some(path) => self.exported(compiler, file, &path, &there(import), deep),
            None => Ok(None),
        }
    }

    /// The same for a name in a script.
    fn local(
        &self,
        compiler: &Compiler,
        file: &ProjectPath,
        script: &Tree,
        name: &str,
        deep: usize,
    ) -> Result<Option<ProjectPath>, Failure> {
        match named(script.root(), &[name.to_owned()])[..] {
            [one] => self.imported(compiler, file, one, deep),
            _ => Ok(None),
        }
    }

    /// The same for what a path exports by this name.
    fn exported(
        &self,
        compiler: &Compiler,
        importer: &ProjectPath,
        path: &str,
        name: &str,
        deep: usize,
    ) -> Result<Option<ProjectPath>, Failure> {
        let files: BTreeSet<_> = self.graph.targets(path, importer).into_iter().collect();
        let (Some(deep), Some(file), 1) = (deep.checked_sub(1), files.first(), files.len()) else {
            return Ok(None);
        };
        if is_mixed(file) {
            return Ok((name == DEFAULT).then(|| (*file).clone()));
        }
        let script = compiler.tree_of(file)?;
        let mut stars = Vec::new();
        for one in script.tree.root().children() {
            if one.kind() == Kind::EXPORT_ASSIGNMENT && name == DEFAULT {
                // `export default Row`, but not `export default wrap(Row)`.
                let name = one.child(Part::Expression).text();
                return self.local(compiler, file, &script.tree, &name, deep);
            }
            if one.kind() != Kind::EXPORT_DECLARATION {
                continue;
            }
            let from = one.child(Part::ModuleSpecifier);
            let kinds = [Kind::EXPORT_SPECIFIER, Kind::NAMESPACE_EXPORT];
            let given = one.below().filter(|one| kinds.contains(&one.kind()));
            let given: Vec<_> = given.collect();
            if given.is_empty() && name != DEFAULT {
                stars.push(from.text());
            }
            let mut given = given.into_iter();
            let Some(given) = given.find(|one| one.child(Part::Name).text() == name) else {
                continue;
            };
            let there = there(given);
            return match from.is_missing() {
                _ if given.kind() == Kind::NAMESPACE_EXPORT => Ok(None),
                true => self.local(compiler, file, &script.tree, &there, deep),
                false => self.exported(compiler, file, &from.text(), &there, deep),
            };
        }
        // What the script declares itself comes before all that they have.
        let is_own = !named(script.tree.root(), &[name.to_owned()]).is_empty();
        for path in stars.into_iter().filter(|_| !is_own) {
            // Only one of them can export the name.
            if let Some(found) = self.exported(compiler, file, &path, name, deep)? {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }

    /// The components that a page of Vue can mean by a name that it does not declare itself.
    fn called(
        &mut self,
        compiler: &Compiler,
        page: &ProjectPath,
        tag: &str,
    ) -> Result<Vec<ProjectPath>, Failure> {
        let name = flat(tag);
        // A component is first of all what it calls itself.
        if !self.is_own || mixed::calls_itself(page, self.texts.text(page).as_str(), &name) {
            return Ok(Vec::new());
        }
        if let Some(known) = self.called.get(&name) {
            return Ok(known.clone());
        }
        let said = match self.said.get() {
            Some(said) => said,
            None => {
                let said = self.said()?;
                self.said.get_or_init(|| said)
            }
        };
        let found = self.find(compiler, said, &name)?;
        self.called.insert(name, found.clone());
        Ok(found)
    }

    /// What all scripts say about names of components.
    fn said(&self) -> Result<Said, Failure> {
        let look = |path: &ProjectPath, text: &SourceText| {
            let said = mixed::sayings(path, text.as_str());
            (!said.is_empty()).then_some(said)
        };
        let (all, _) = parts(each(self.context, look, |_| false)?);
        let mut out = Said::default();
        for (file, said) in all {
            out.add(&file, said);
        }
        Ok(out)
    }

    /// All components that this can be the name of. None when a script computes such names, or when nobody can follow what
    /// it registers by this one.
    fn find(
        &self,
        compiler: &Compiler,
        said: &Said,
        name: &str,
    ) -> Result<Vec<ProjectPath>, Failure> {
        if said.is_computed(name) {
            return Ok(Vec::new());
        }
        let mut found = BTreeSet::new();
        for (file, given) in said.given(name) {
            let one = match given {
                Given::Name(name) if !is_mixed(file) => {
                    let script = compiler.tree_of(file)?;
                    self.local(compiler, file, &script.tree, name, DEEP)?
                }
                Given::Path(path) => self.exported(compiler, file, path, DEFAULT, DEEP)?,
                Given::Name(_) | Given::Somehow => None,
            };
            let Some(one) = one else {
                return Ok(Vec::new());
            };
            found.insert(one);
        }
        let files = self.files.get_or_init(|| {
            let mut files = HashMap::<_, Vec<_>>::default();
            for file in self.graph.files() {
                files.entry(mixed::own_name(file)).or_default().push(file);
            }
            files
        });
        let ends = name.char_indices().map(|(at, _)| &name[at..]);
        for file in ends.filter_map(|end| files.get(end)).flatten() {
            if !said.can_be_called(file, name) {
                continue;
            }
            if file.extension() == Some("vue") {
                found.insert((*file).clone());
            } else if !is_mixed(file) && self.texts.statements(file).has_default {
                // `components/Row.tsx`
                return Ok(Vec::new());
            }
        }
        Ok(found.into_iter().collect())
    }

    /// A tag must name an import. A filename or a runtime registration alone does not bind it in the template.
    pub fn single(&self, page: &ProjectPath, script: &Tree, tag: &str) -> Option<&ProjectPath> {
        let names = [tag.to_owned(), joined(tag, false), joined(tag, true)];
        let imports = named(script.root(), &names);
        let [one] = imports.as_slice() else {
            return None;
        };
        if !matches!(one.kind(), Kind::IMPORT_CLAUSE | Kind::IMPORT_SPECIFIER)
            || path(*one).is_none_or(|path| path == ALL)
        {
            return None;
        }
        let [component] = self.meant.get(&(page.clone(), tag.to_owned()))?.as_slice() else {
            return None;
        };
        Some(component)
    }

    /// Does this component say itself that it has the prop?
    fn has(&mut self, component: &ProjectPath, prop: &str) -> bool {
        let key = (component.clone(), prop.to_owned());
        if let Some(known) = self.declaring.get(&key) {
            return *known;
        }
        let has = self.says(component, prop).unwrap_or(false);
        self.declaring.insert(key, has);
        has
    }

    fn says(&self, component: &ProjectPath, prop: &str) -> Option<bool> {
        // Nobody asks for a name in it, only for its scripts.
        let (text, names) = (self.texts.text(component), BTreeMap::new());
        let reach = Reach {
            elements: false,
            by_value: true,
            everyone: false,
        };
        let read = mixed::modules(component, &text, &names, reach)?;
        let script = read.modules.into_iter().next()?;
        let parse = || Parsed::of(script.path.as_str(), &script.text);
        let script = Tree::new(tried("parse", parse).ok()?);
        Some(Declared::of(component, text.as_str(), &script, &script).declares(prop))
    }
}

/// What gives something one of these names in a file.
fn named<'t>(root: Node<'t>, names: &[String]) -> Vec<Node<'t>> {
    let is_one = |one: &Node| {
        let name = one.child(Part::Name);
        name.is_word() && mixed::gives_name(*one) && names.iter().any(|one| *one == name.text())
    };
    root.below().filter(is_one).collect()
}

/// The path of the import or the export to which this name belongs.
fn path(name: Node) -> Option<String> {
    let mut paths = name.above().map(|of| of.child(Part::ModuleSpecifier));
    let path = paths.find(|path| !path.is_missing())?;
    Some(path.text().into_owned())
}

/// What a name in an import or an export is called where it comes from.
pub(super) fn there(name: Node) -> String {
    if name.kind() == Kind::IMPORT_CLAUSE {
        return DEFAULT.to_owned();
    }
    let there = name.child(Part::PropertyName);
    let there = if there.is_missing() {
        name.child(Part::Name)
    } else {
        there
    };
    there.text().into_owned()
}

/// What `components: { Row, "cart-row": Other }` in a page of Vue says about a tag.
enum Listed {
    /// Nothing.
    Not,
    /// It is what the script has by this name.
    As(String),
    /// Something that nobody can follow.
    Somehow,
}

/// `names`: see [`Components::behind`].
fn listed(root: Node, tag: &str, names: &[String]) -> Listed {
    if !mixed::is_whole(root) {
        return Listed::Somehow;
    }
    let mut out = Listed::Not;
    let lists = root.below();
    for list in lists.filter(|one| one.child(Part::Name).text() == "components") {
        let object = list.child(Part::Initializer);
        if !mixed::is_option(list, "components") || object.kind() != Kind::OBJECT_LITERAL_EXPRESSION
        {
            return Listed::Somehow;
        }
        for one in object.children() {
            let name = one.child(Part::Name);
            if name.is_missing() {
                // `...others`
                return Listed::Somehow;
            }
            if flat(&name.text()) != flat(tag) {
                continue;
            }
            let is_first = matches!(out, Listed::Not);
            if !is_first || names.iter().all(|one| *one != name.text()) {
                return Listed::Somehow;
            }
            let value = one.child(Part::Initializer);
            out = match one.kind() {
                Kind::SHORTHAND_PROPERTY_ASSIGNMENT => Listed::As(name.text().into_owned()),
                Kind::PROPERTY_ASSIGNMENT if value.is_word() => {
                    Listed::As(value.text().into_owned())
                }
                _ => return Listed::Somehow,
            };
        }
    }
    out
}

/// `cart-row` as one word: `cartRow`, or `CartRow` when that begins with a large letter, too.
fn joined(tag: &str, begins_large: bool) -> String {
    let mut out = String::new();
    let mut is_first = begins_large;
    for sign in tag.chars() {
        match sign {
            '-' => is_first = true,
            _ if is_first => out.extend(sign.to_uppercase()),
            _ => out.push(sign),
        }
        is_first &= sign == '-';
    }
    out
}
