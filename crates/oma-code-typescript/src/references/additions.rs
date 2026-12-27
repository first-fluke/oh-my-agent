//! Types of a package or of the browser that get all members of another type from this repository.
//!
//! With `declare module "vue" { interface HTMLAttributes extends Cart {} }` the `total` of `<p :total="1">` is that of
//! `Cart`. A package knows nothing of the repository, so only a file here can say that. Behind `extends` it names a type,
//! and that one names others, until one of them is that of the question. When none is, the types of packages and of the
//! browser have no such member.
//!
//! What stands between the braces of a type is new: in `interface Shop { cart: Cart }` nothing says that a `Shop` has the
//! members of a `Cart`. But `Shop["cart"]` has them. So where a type is taken out of another one, or nobody can say what
//! happens to it, every name counts that stands anywhere in these declarations.

use std::collections::BTreeMap;

use oma_code_core::ProjectPath;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::Search;
use super::components::there;
use crate::engine::Failure;
use crate::graph::{Graph, is_mixed, is_script};
use crate::mixed;
use crate::names::Names;
use crate::pinned::{Kind, Part};
use crate::program::Compiler;
use crate::role::import_path;
use crate::statements::DEFAULT;
use crate::subject::Subject;
use crate::tree::Node;

/// What gives a name to something from elsewhere.
const PASSING: [Kind; 6] = [
    Kind::EXPORT_SPECIFIER,
    Kind::IMPORT_CLAUSE,
    Kind::IMPORT_EQUALS_DECLARATION,
    Kind::IMPORT_SPECIFIER,
    Kind::NAMESPACE_EXPORT,
    Kind::NAMESPACE_IMPORT,
];

/// What gives a name to a type.
const TYPES: [Kind; 4] = [
    Kind::CLASS_DECLARATION,
    Kind::INTERFACE_DECLARATION,
    Kind::JS_TYPE_ALIAS_DECLARATION,
    Kind::TYPE_ALIAS_DECLARATION,
];

/// Types of the language that have no members but those of the types that they get.
const SAME: [&str; 9] = [
    "Exclude",
    "Extract",
    "NonNullable",
    "Omit",
    "Partial",
    "Pick",
    "Readonly",
    "Record",
    "Required",
];

/// How many modules it reads. Whoever imports more of them can have everything.
const MANY: usize = 40;

/// As what a name counts where it stands.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum As {
    /// `Shop` in `Shop.Row`. It is a namespace, and what stands in one has a name of its own.
    Front,
    /// `Row` in `Shop.Row`
    Behind,
    /// `Row`
    Type,
    /// `row` in `typeof row`, and all that can be a type, a value or a namespace.
    Any,
}

impl As {
    /// `otherwise`: as what it counts in `export { Row as Line }` and `import Line = Shop.Row`.
    fn of(name: Node, otherwise: Self) -> Self {
        let (mut at, mut as_) = (name, Self::Type);
        for of in name.above() {
            match of.kind() {
                Kind::QUALIFIED_NAME if of.child(Part::Left) == at => as_ = Self::Front,
                Kind::QUALIFIED_NAME if as_ == Self::Type => as_ = Self::Behind,
                Kind::QUALIFIED_NAME => {}
                Kind::TYPE_REFERENCE => return as_,
                Kind::IMPORT_EQUALS_DECLARATION if as_ == Self::Front => return as_,
                Kind::EXPORT_SPECIFIER | Kind::IMPORT_EQUALS_DECLARATION => return otherwise,
                _ => break,
            }
            at = of;
        }
        Self::Any
    }

    /// Can it be a name for this?
    fn fits(self, declared: Node) -> bool {
        let kind = declared.kind();
        let is_one = match self {
            Self::Front => kind == Kind::MODULE_DECLARATION,
            Self::Behind | Self::Type => TYPES.contains(&kind),
            Self::Any => true,
        };
        is_one || PASSING.contains(&kind)
    }
}

/// What declarations say, by the names that they give.
type Named<T> = HashMap<String, Vec<T>>;

/// Where a name stands.
#[derive(Clone, Copy)]
struct Home<'t> {
    file: &'t ProjectPath,
    /// What only this file knows, when nothing in it holds for everyone.
    own: &'t Named<Node<'t>>,
}

/// Something that has a name.
#[derive(Clone, Copy)]
struct Said<'t> {
    home: Home<'t>,
    node: Node<'t>,
    /// Does only the module know it in which it stands, and there every line?
    is_local: bool,
}

impl Search<'_> {
    /// Somebody in a package or in the browser who can have the members of the question's type. Those who say what an
    /// element takes come first.
    pub(super) fn extending(
        &self,
        compiler: &Compiler,
        graph: &Graph,
        names: &Names,
        subject: &Subject,
    ) -> Result<Option<String>, Failure> {
        // When none of these files can have the type, no name leads to it that holds for everyone.
        let files = graph.for_everyone().iter().filter(|_| names.for_everyone);
        let extends = |file: &ProjectPath| {
            !is_script(file.as_str()) && mixed::extends(self.texts.text(file).as_str())
        };
        if !files.clone().any(extends) {
            return Ok(None);
        }
        let mut read = Vec::new();
        for file in files {
            // In JavaScript only a comment can say so.
            if !is_script(file.as_str()) || self.texts.text(file).as_str().contains("@type") {
                read.push((file, compiler.tree_of(file)?));
            }
        }
        let (mut named, own) = (Named::<Said>::default(), Named::default());
        let mut added = Vec::new();
        for (file, read) in &read {
            for node in declared(read.tree.root()) {
                let one = Said {
                    home: Home { file, own: &own },
                    node,
                    is_local: read.tree.is_module() && !is_inside(node),
                };
                let has_bases = mixed::bases(node).next().is_some();
                if node.kind() == Kind::INTERFACE_DECLARATION && has_bases && !one.is_local {
                    added.push(one);
                }
                named.entry(name(node)).or_default().push(one);
            }
        }
        added.sort_by_key(|one| !mixed::is_of_elements(&name(one.node)));
        let mut trail = Trail {
            compiler,
            graph,
            names,
            subject,
            named: &named,
            is_wide: false,
            takes_out: false,
            seen: HashSet::default(),
            done: [HashSet::default(), HashSet::default()],
            left: MANY,
        };
        for one in added {
            if trail.leads(one)? {
                return Ok(Some(name(one.node)));
            }
        }
        Ok(None)
    }
}

/// A name in a file, and as what it counts there. A file as a whole has none.
type Step = (ProjectPath, String, As);

/// Goes from a type to those where it says that its members come from.
struct Trail<'t, 'c> {
    compiler: &'t Compiler<'c>,
    graph: &'t Graph<'t>,
    names: &'t Names,
    subject: &'t Subject,
    /// What the files declare that speak for everyone.
    named: &'t Named<Said<'t>>,
    /// Do all names in a declaration count?
    is_wide: bool,
    /// Has one of them taken a type out of another one, or can it have done so?
    takes_out: bool,
    /// Where it has been on its way from one type.
    seen: HashSet<Step>,
    /// Where no way from an earlier type leads to that of the question: when only some names count, and when all do.
    done: [HashSet<Step>; 2],
    /// How many modules it can still read.
    left: usize,
}

impl<'t> Trail<'t, '_> {
    /// Can this type have the members of the question's type?
    fn leads(&mut self, type_: Said) -> Result<bool, Failure> {
        (self.takes_out, self.left) = (false, MANY);
        for is_wide in [false, true] {
            self.is_wide = is_wide;
            self.seen.clear();
            for part in parts(type_.node) {
                if self.follow(part, As::Any, type_.home)? {
                    return Ok(true);
                }
            }
            if is_wide || !self.takes_out {
                self.done[usize::from(is_wide)].extend(self.seen.drain());
                break;
            }
        }
        Ok(false)
    }

    /// Does it come here for the first time?
    fn is_new(&mut self, file: &ProjectPath, name: String, as_: As) -> bool {
        let step = (file.clone(), name, as_);
        !self.done[usize::from(self.is_wide)].contains(&step) && self.seen.insert(step)
    }

    /// The same for the names in a part of a declaration. `otherwise`: as in [`As::of`].
    fn follow(&mut self, part: Node, otherwise: As, home: Home) -> Result<bool, Failure> {
        let (mut names, mut imports) = (BTreeMap::<_, bool>::new(), Vec::new());
        part.visit(|one| {
            let of = one.parent();
            // In `{ [Key in keyof Cart]: Row }` it is `Cart` that says which members there are.
            let is_new = one.kind() == Kind::TYPE_LITERAL
                || of.kind() == Kind::MAPPED_TYPE && of.child(Part::Type) == one;
            if is_new && !self.is_wide {
                return false;
            }
            match one.kind() {
                Kind::IDENTIFIER => {
                    let name = (one.text().into_owned(), As::of(one, otherwise));
                    *names.entry(name).or_default() |= has_types(one);
                }
                Kind::IMPORT_TYPE => imports.push(one),
                // `Shop["cart"]`, `T extends { cart: infer C } ? C : never`, `typeof cart`, and `make(Cart)` behind the
                // `extends` of a class.
                Kind::CALL_EXPRESSION
                | Kind::CONDITIONAL_TYPE
                | Kind::INDEXED_ACCESS_TYPE
                | Kind::TYPE_QUERY => self.takes_out = true,
                _ => {}
            }
            true
        });
        for one in imports {
            self.takes_out |= has_types(one);
            let mut all = one.below();
            let path = all.find(|one| one.is_quoted()).map(Node::text);
            let name = all.find(|one| one.kind() == Kind::IDENTIFIER);
            let name = name.map(Node::text);
            let path = path.unwrap_or_default();
            if self.import(&path, name.as_deref(), As::Any, home)? {
                return Ok(true);
            }
        }
        for ((name, as_), has_types) in names {
            if self.name(&name, as_, has_types, home)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The same for a name in a file. `has_types`: as in `Row<Cart>`.
    fn name(&mut self, name: &str, as_: As, has_types: bool, home: Home) -> Result<bool, Failure> {
        let all = self.meant(name, as_, home);
        // Only the package knows what `RowOf<Shop>` takes out of a `Shop`.
        let is_here = |one: &Said| !PASSING.contains(&one.node.kind());
        self.takes_out |= has_types && !SAME.contains(&name) && !all.iter().any(is_here);
        if !self.is_new(home.file, name.to_owned(), as_) {
            return Ok(false);
        }
        if all.is_empty() {
            // `export as namespace Shop` gives the name to a whole file.
            for file in self.graph.adding_to(name) {
                if self.module(file, None, As::Any)? {
                    return Ok(true);
                }
            }
        }
        for one in all {
            if self.declaration(one, as_)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// What a name can mean in a file.
    fn meant<'h>(&self, name: &str, as_: As, home: Home<'h>) -> Vec<Said<'h>>
    where
        't: 'h,
    {
        let named = self.named.get(name).into_iter().flatten().copied();
        let named = named.filter(|one| as_.fits(one.node));
        let (here, others) = named.partition::<Vec<_>, _>(|one| one.home.file == home.file);
        let mut out: Vec<Said<'h>> = match self.graph.speaks_for_everyone(home.file) {
            true => here,
            false => {
                let own = home.own.get(name).into_iter().flatten();
                let own = own.filter(|node| as_.fits(**node)).map(|node| Said {
                    home,
                    node: *node,
                    is_local: !is_inside(*node),
                });
                own.collect()
            }
        };
        // A type of the module hides the one that holds for everyone, but not the `Row` in `Shop.Row`.
        if as_ != As::Type || !out.iter().any(|one| one.is_local) {
            out.extend(others.into_iter().filter(|one| !one.is_local));
        }
        out
    }

    fn declaration(&mut self, said: Said, as_: As) -> Result<bool, Failure> {
        let Said { home, node, .. } = said;
        let is_space = node.kind() == Kind::MODULE_DECLARATION;
        let is_around = node.begin() < self.subject.end && self.subject.end <= node.end();
        if is_around && !is_space && *home.file == self.subject.file {
            return Ok(true);
        }
        if PASSING.contains(&node.kind()) {
            return match import_path(node) {
                Some(path) => {
                    let whole = [
                        Kind::IMPORT_EQUALS_DECLARATION,
                        Kind::NAMESPACE_EXPORT,
                        Kind::NAMESPACE_IMPORT,
                    ];
                    let name = (!whole.contains(&node.kind())).then(|| there(node));
                    self.import(&path, name.as_deref(), as_, home)
                }
                // `import Row = Shop.Row`, `export { Row as Line }`
                None => self.follow(node, as_, home),
            };
        }
        if as_ == As::Front {
            return Ok(false);
        }
        if self.is_wide {
            // `const { cart } = shop`
            let whole = [Kind::VARIABLE_DECLARATION];
            let of = node.above().find(|of| whole.contains(&of.kind()));
            let of = of.filter(|_| node.kind() == Kind::BINDING_ELEMENT);
            return self.follow(of.unwrap_or(node), As::Any, home);
        }
        if !TYPES.contains(&node.kind()) {
            // Who names a value takes its type out of the declaration.
            self.takes_out = true;
            return Ok(false);
        }
        for part in parts(node) {
            if self.follow(part, As::Any, home)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The same for what an import path gives by this name. Without one it is all that stands there.
    fn import(
        &mut self,
        path: &str,
        name: Option<&str>,
        as_: As,
        home: Home,
    ) -> Result<bool, Failure> {
        // No name here means what stands in a namespace from elsewhere.
        let as_ = if as_ == As::Front { As::Any } else { as_ };
        let graph = self.graph;
        let files = graph.targets(path, home.file);
        if files.is_empty() {
            if graph.is_lost(path, home.file) || graph.is_hidden(path, home.file) {
                return Ok(true);
            }
            let step = format!("{} from {path}", name.unwrap_or_default());
            if !self.is_new(home.file, step, as_) {
                return Ok(false);
            }
            // `declare module "kit" { interface Row extends Cart {} }` adds to what a package has.
            let named = name.and_then(|name| self.named.get(name));
            let is_it = |one: &&Said| !one.is_local && as_.fits(one.node);
            for one in named.into_iter().flatten().filter(is_it) {
                if self.declaration(*one, as_)? {
                    return Ok(true);
                }
            }
            let kits = self.named.get(path).into_iter().flatten();
            for kit in kits.filter(|one| one.node.kind() == Kind::MODULE_DECLARATION) {
                if self.stars(kit.node, name, as_, kit.home)? {
                    return Ok(true);
                }
            }
        }
        for file in files {
            if self.module(file, name, as_)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The same for what a file exports by this name.
    fn module(&mut self, file: &ProjectPath, name: Option<&str>, as_: As) -> Result<bool, Failure> {
        if self.names.is_held(file) || self.names.behind_lost.contains(file) {
            return Ok(true);
        }
        let name = name.filter(|name| *name != DEFAULT);
        self.takes_out |= name.is_none();
        let step = name.map_or_else(String::new, |name| format!("export {name}"));
        let is_open = name.is_some() || self.is_wide;
        if !is_open || !self.is_new(file, step, as_) {
            return Ok(false);
        }
        // A page has names of its own only for its compiler.
        let Some(left) = self.left.checked_sub(1).filter(|_| !is_mixed(file)) else {
            return Ok(true);
        };
        self.left = left;
        let read = self.compiler.tree_of(file)?;
        let root = read.tree.root();
        let mut own = Named::<Node>::default();
        for node in declared(root) {
            own.entry(self::name(node)).or_default().push(node);
        }
        let home = Home { file, own: &own };
        let Some(name) = name else {
            return self.follow(root, As::Any, home);
        };
        if self.name(name, as_, false, home)? {
            return Ok(true);
        }
        self.stars(root, Some(name), as_, home)
    }

    /// The same for what `export * from "./cart"` passes on.
    fn stars(
        &mut self,
        of: Node,
        name: Option<&str>,
        as_: As,
        home: Home,
    ) -> Result<bool, Failure> {
        for one in of.below() {
            let is_name = |one: Node| PASSING.contains(&one.kind());
            if one.kind() == Kind::EXPORT_DECLARATION && !one.below().any(is_name) {
                let path = one.child(Part::ModuleSpecifier).text();
                if self.import(&path, name, as_, home)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// Where the declaration of a type says from where its members come.
fn parts(type_: Node) -> impl Iterator<Item = Node> {
    let parameters = type_.children();
    let parameters = parameters.filter(|one| one.kind() == Kind::TYPE_PARAMETER);
    let is = type_.child(Part::Type);
    let is = std::iter::once(is).filter(|is| !is.is_missing());
    mixed::bases(type_).chain(is).chain(parameters)
}

/// Is it the name in `Row<Cart>`?
fn has_types(name: Node) -> bool {
    let inside = [Kind::PROPERTY_ACCESS_EXPRESSION, Kind::QUALIFIED_NAME];
    let mut of = name.above().filter(|of| !inside.contains(&of.kind()));
    let has = |of: Node| !of.child(Part::TypeArguments).is_missing();
    has(name) || of.next().is_some_and(has)
}

fn name(declared: Node) -> String {
    declared.child(Part::Name).text().into_owned()
}

/// Does it stand in a namespace, or in `declare global {}`?
fn is_inside(declared: Node) -> bool {
    declared
        .above()
        .any(|of| of.kind() == Kind::MODULE_DECLARATION)
}

/// All that the statements of a file give a name to, also those in `declare module "kit" {}`.
fn declared(of: Node) -> Vec<Node> {
    let mut out = Vec::new();
    for one in of.children() {
        match one.kind() {
            Kind::MODULE_DECLARATION => {
                out.push(one);
                out.extend(declared(one));
            }
            Kind::MODULE_BLOCK => out.extend(declared(one)),
            Kind::ENUM_DECLARATION | Kind::FUNCTION_DECLARATION => out.push(one),
            kind if TYPES.contains(&kind) => out.push(one),
            _ => {
                let values = [Kind::BINDING_ELEMENT, Kind::VARIABLE_DECLARATION];
                let is_one =
                    |one: &Node| values.contains(&one.kind()) || PASSING.contains(&one.kind());
                out.extend(std::iter::once(one).chain(one.below()).filter(is_one));
            }
        }
    }
    out
}
