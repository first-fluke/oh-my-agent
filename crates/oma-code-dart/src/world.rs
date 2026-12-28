//! The files that a question looks at: those of the project, of packages and of the SDK. Each is read when somebody
//! needs it, and only as far.

use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;
use std::sync::Arc;

use memchr::memmem;
use oma_code_core::{Answer, Context, Found, Place, ProjectPath, SourceText, parallel};
use rustc_hash::FxHashMap;

use crate::packages::{self, OwnPackages};
use crate::paths;
use crate::sdk::Search;
use crate::syntax::arena::Arena;
use crate::syntax::ast::{
    Class, ClassKind, Directive, DirectiveKind, Flags, Kind, Members, N, Node, Ns, Sort,
};
use crate::syntax::parser::{self, Header, Need, Parsed};
use crate::syntax::token::is_name_part;

pub type F<'a> = &'a File<'a>;
pub type L<'a> = &'a Library<'a>;

#[derive(Clone, Copy)]
enum Loaded<'a> {
    Unread,
    Missing,
    Text(&'a SourceText),
    /// It counts in place of the one on the disk, if there is one.
    Given(&'a SourceText),
}

/// A file, or a place where one was looked for.
pub struct File<'a> {
    pub id: u32,
    /// Absolute, with `/`.
    pub path: &'a str,
    /// Its path in the project. Nothing for a file of a package or the SDK.
    pub own: Option<&'a str>,
    /// Where asked names stand in it. Nothing for a file in which nobody looks for them.
    asked: OnceCell<&'a [u32]>,
    text: Cell<Loaded<'a>>,
    tree: OnceCell<&'a Parsed<'a>>,
    header: OnceCell<&'a Header<'a>>,
    top: OnceCell<&'a Top<'a>>,
    /// The library that it belongs to, the file that has it as a part, and the imports that it can use. The project
    /// finds them out.
    pub(crate) library: OnceCell<L<'a>>,
    pub(crate) whole: Cell<Option<F<'a>>>,
    pub(crate) imports: OnceCell<Ns<'a>>,
}

impl PartialEq for File<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// A file and its parts.
pub struct Library<'a> {
    pub main: F<'a>,
    /// All of them, the main one first.
    pub files: &'a [F<'a>],
    /// Parts that are not there, like generated files that nobody has generated yet.
    pub missing: Ns<'a>,
    /// The main file says that it is a part itself, and no library lists it.
    pub lonely: Option<N<'a>>,
}

impl PartialEq for Library<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.main == other.main
    }
}

/// Folders below the project that hold the files of others, or files that nobody wrote.
const NOT_OURS: [&str; 4] = [".dart_tool", ".pub-cache", "node_modules", ".git"];

/// What a file declares at its top level.
struct Top<'a> {
    /// In the order of the text.
    declarations: &'a [Declaration<'a>],
    /// Every name with the number of its declaration, sorted by name.
    names: &'a [(&'a str, u32)],
    /// Parts that were not understood.
    broken: &'a [Stretch],
}

struct Declaration<'a> {
    whole: Stretch,
    is_extension: bool,
    /// Its tree, as soon as somebody needed it.
    node: OnceCell<Option<N<'a>>>,
}

/// Where something begins and ends in a text.
type Stretch = (u32, u32);

fn cut(text: &str, (start, end): Stretch) -> &str {
    text.get(start as usize..end as usize).unwrap_or_default()
}

/// The same as [`Top`], as any thread can find it out.
#[derive(Default)]
struct Facts {
    declarations: Vec<(Stretch, bool)>,
    names: Vec<(Stretch, u32)>,
    broken: Vec<Stretch>,
}

impl Facts {
    fn of(parsed: &Parsed) -> Self {
        let mut facts = Self::default();
        for node in parsed.declarations {
            let number = facts.declarations.len() as u32;
            let mut declares = |name: Option<N>| {
                let place = name.map(|name| ((name.start, name.end), number));
                facts.names.extend(place);
            };
            match node.kind {
                Kind::Directive(_) | Kind::Error => continue,
                Kind::Fields(fields) => {
                    fields.list.iter().for_each(|one| declares(one.name_node()))
                }
                _ => declares(node.name_node()),
            }
            let is_extension =
                matches!(node.kind, Kind::Class(class) if class.kind == ClassKind::Extension);
            facts
                .declarations
                .push(((node.start, node.end), is_extension));
        }
        facts.broken = parsed.mistakes.iter().map(|m| (m.start, m.end)).collect();
        facts
    }
}

/// Everything that was read for one question.
pub struct World<'a> {
    pub arena: &'a Arena,
    pub context: &'a Context,
    /// The root of the project, without a slash at its end.
    root: String,
    /// The names that the question is about. Nothing: all of them.
    asked: Option<&'a [&'a str]>,
    seen: RefCell<Vec<F<'a>>>,
    by_path: RefCell<FxHashMap<&'a str, F<'a>>>,
    files: OnceCell<Vec<ProjectPath>>,
    /// For a definition, look for new packages around these places. A search for uses needs the whole list.
    pub(crate) near: &'a [Place],
    own_packages: OnceCell<OwnPackages<'a>>,
    /// The question is about a top-level name. Imports decide who sees it.
    pub(crate) top_level_only: bool,
    /// The `lib` folder of the SDK that somebody named, and of the one that was found.
    named_sdk: Option<&'a str>,
    found_sdk: OnceCell<Option<&'a str>>,
    /// Somebody looks for it already.
    search: Cell<Option<Search>>,
    /// The conditions on which it depends what a name means, and whether a file of the project says so.
    cases: RefCell<Vec<(&'a str, bool)>>,
}

impl<'a> World<'a> {
    pub fn new(
        arena: &'a Arena,
        context: &'a Context,
        asked: Option<&'a [&'a str]>,
        named_sdk: Option<&str>,
    ) -> Self {
        World {
            arena,
            context,
            root: paths::from_system(context.root().path()),
            asked,
            seen: RefCell::default(),
            by_path: RefCell::default(),
            files: OnceCell::new(),
            near: &[],
            own_packages: OnceCell::new(),
            top_level_only: false,
            named_sdk: named_sdk.map(|folder| arena.text(&paths::join(folder, "lib"))),
            found_sdk: OnceCell::new(),
            search: Cell::default(),
            cases: RefCell::default(),
        }
    }

    // ---- files

    /// The file at a path as [`paths`] makes them.
    pub fn file(&self, path: &str) -> F<'a> {
        if let Some(file) = self.by_path.borrow().get(path) {
            return file;
        }
        let path = self.arena.text(path);
        let mut seen = self.seen.borrow_mut();
        let file = self.arena.alloc(File {
            id: seen.len() as u32,
            path,
            own: self.own(path),
            asked: OnceCell::new(),
            text: Cell::new(Loaded::Unread),
            tree: OnceCell::new(),
            header: OnceCell::new(),
            top: OnceCell::new(),
            library: OnceCell::new(),
            whole: Cell::new(None),
            imports: OnceCell::new(),
        });
        seen.push(file);
        self.by_path.borrow_mut().insert(path, file);
        file
    }

    /// A file with this text that is not on the disk. From now on it is the one at its path.
    pub fn make(&self, path: &str, text: &str) -> F<'a> {
        let file = self.file(path);
        let text = Arc::new(SourceText::new(text));
        file.text.set(Loaded::Given(self.arena.keep(text)));
        file
    }

    /// This text counts in place of the one on the disk.
    pub fn put(&self, path: &ProjectPath, text: Arc<SourceText>) {
        let file = self.own_file(path);
        if matches!(file.text.get(), Loaded::Unread) {
            file.text.set(Loaded::Given(self.arena.keep(text)));
        }
    }

    /// The folder of the project.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// Does this lie in the folder of the project, whoever it belongs to?
    pub fn is_inside(&self, path: &str) -> bool {
        let inside = path.strip_prefix(self.root.as_str());
        inside.is_some_and(|inside| inside.starts_with('/'))
    }

    /// The path in the project, for a path that lies there and is not the business of others.
    pub fn own<'p>(&self, path: &'p str) -> Option<&'p str> {
        let inside = path.strip_prefix(self.root.as_str())?.strip_prefix('/')?;
        let is_ours = inside.split('/').all(|name| !NOT_OURS.contains(&name));
        is_ours.then_some(inside)
    }

    pub fn own_file(&self, path: &ProjectPath) -> F<'a> {
        self.file(&format!("{}/{}", self.root, path.as_str()))
    }

    /// The path from the root, for a file in the folder of the project, whoever it belongs to.
    pub fn inside(&self, file: F) -> Option<ProjectPath> {
        let inside = file.path.strip_prefix(self.root.as_str())?;
        ProjectPath::new(inside.strip_prefix('/')?).ok()
    }

    /// Does anybody know its text already, or that it is not there?
    pub fn is_loaded(&self, file: F<'a>) -> bool {
        !matches!(file.text.get(), Loaded::Unread)
    }

    /// The files in the folder of the project at which somebody has looked here. For each: was it on the disk?
    pub fn looked_at(&self) -> Vec<(ProjectPath, bool)> {
        let seen = self.seen.borrow();
        let those = seen.iter().filter(|file| self.is_loaded(file));
        let those = those.filter_map(|file| {
            let was_there = matches!(file.text.get(), Loaded::Text(_));
            Some((self.inside(file)?, was_there))
        });
        those.collect()
    }

    /// The file that a node stands in.
    pub fn file_of(&self, node: &Node) -> F<'a> {
        self.seen.borrow()[node.file as usize]
    }

    /// Asked names stand at these places of the file, so it is read completely.
    pub fn ask(&self, file: F<'a>, places: &[u32]) {
        file.asked.get_or_init(|| self.arena.list(places));
    }

    /// The text as it is on disk, if there is one.
    pub fn source(&self, file: F<'a>) -> Option<&'a SourceText> {
        match file.text.get() {
            Loaded::Text(text) | Loaded::Given(text) => Some(text),
            Loaded::Missing => None,
            Loaded::Unread => {
                let text = Lies::of(file).read(self.context);
                let text = text.map(|text| self.arena.keep(text));
                file.text.set(text.map_or(Loaded::Missing, Loaded::Text));
                text
            }
        }
    }

    pub fn text(&self, file: F<'a>) -> &'a str {
        self.source(file).map_or("", SourceText::as_str)
    }

    /// The whole tree of a file that has asked names.
    pub fn tree(&self, file: F<'a>) -> Option<&'a Parsed<'a>> {
        let &places = file.asked.get()?;
        Some(file.tree.get_or_init(|| {
            let need = match self.asked {
                Some(names) => Need::Names { names, places },
                None => Need::All,
            };
            let parsed = parser::file(self.arena, file.id, self.text(file), need);
            self.arena.alloc(parsed)
        }))
    }

    /// Its imports, exports and parts.
    pub fn header(&self, file: F<'a>) -> &'a Header<'a> {
        file.header.get_or_init(|| {
            let mut header = parser::header(self.arena, file.id, self.text(file));
            if let Some(tree) = self.tree(file) {
                // The same nodes, wherever somebody comes from.
                let is_directive = |node: &N| matches!(node.kind, Kind::Directive(_));
                let directives = tree.declarations.iter().copied().filter(is_directive);
                header.directives = self.arena.list(&directives.collect::<Vec<_>>());
            }
            self.arena.alloc(header)
        })
    }

    /// Those of these kinds.
    pub fn directives(&self, file: F<'a>, kinds: &[DirectiveKind]) -> impl Iterator<Item = N<'a>> {
        let all = self.header(file).directives.iter().copied();
        all.filter(|node| directive(node).is_some_and(|d| kinds.contains(&d.kind)))
    }

    // ---- what lies where

    /// Share the list already obtained for a scan with the package resolver.
    pub fn with_files(mut self, files: Vec<ProjectPath>) -> Self {
        self.files = OnceCell::from(files);
        self
    }

    /// All files that the project lists.
    pub fn files(&self) -> &[ProjectPath] {
        self.files
            .get_or_init(|| found(self.context.unignored_files()))
    }

    /// The packages in the project.
    pub fn own_packages(&self) -> &OwnPackages<'a> {
        self.own_packages.get_or_init(|| packages::own(self))
    }

    /// The `lib` folder of the SDK that somebody named.
    pub fn named_sdk(&self) -> Option<&'a str> {
        self.named_sdk
    }

    /// The same of the one that the project runs with.
    pub fn found_sdk(&self) -> Option<&'a str> {
        *self.found_sdk.get_or_init(|| {
            let search = self.search.take();
            let search = search.unwrap_or_else(|| Search::begin(self.context));
            let folder = search.end(self.context).ok()?;
            Some(self.arena.text(&paths::join(&folder, "lib")))
        })
    }

    /// From here on another program looks for it, if this file belongs to a project that does not say where it is.
    pub fn expect_sdk(&self, file: F<'a>) {
        if self.named_sdk.is_none() && !packages::name_sdk(self, file) {
            self.search.set(Some(Search::begin(self.context)));
        }
    }

    // ---- conditions

    /// A name can mean something else when this condition holds, by a directive in this file.
    pub fn note(&self, case: &'a str, by: F<'a>) {
        let case = (case, by.own.is_some());
        let mut cases = self.cases.borrow_mut();
        if !cases.contains(&case) {
            cases.push(case);
        }
    }

    /// The first condition that was noted and is not among these.
    pub fn case_besides(&self, known: &[&'a str], only_ours: bool) -> Option<&'a str> {
        let cases = self.cases.borrow();
        let mut cases = cases.iter().filter(|(_, is_ours)| *is_ours || !only_ours);
        let new = cases.find(|(case, _)| !known.contains(case));
        new.map(|&(case, _)| case)
    }

    // ---- what a file declares

    /// Finds out what these files declare, several at once.
    pub fn load(&self, files: &[F<'a>]) {
        let is_new = |file: &F| file.top.get().is_none() && file.asked.get().is_none();
        let new: Vec<F> = files.iter().copied().filter(is_new).collect();
        let lies: Vec<Lies> = new.iter().map(|file| Lies::of(file)).collect();
        let context = self.context;
        let found = parallel(&lies, |_, lies| {
            let text = lies.read(context)?;
            let parsed = Facts::of(&parser::file(
                &Arena::default(),
                0,
                text.as_str(),
                Need::Shape,
            ));
            Some((text, parsed))
        });
        for (file, found) in new.into_iter().zip(found) {
            let (text, facts) = found.unzip();
            if matches!(file.text.get(), Loaded::Unread) {
                let loaded =
                    text.map_or(Loaded::Missing, |text| Loaded::Text(self.arena.keep(text)));
                file.text.set(loaded);
            }
            file.top
                .get_or_init(|| self.top_of(file, facts.unwrap_or_default()));
        }
    }

    fn top_of(&self, file: F<'a>, facts: Facts) -> &'a Top<'a> {
        let text = self.text(file);
        let names = facts
            .names
            .iter()
            .map(|&(name, number)| (cut(text, name), number));
        let mut names: Vec<_> = names.collect();
        names.sort_unstable();
        let declarations =
            facts
                .declarations
                .into_iter()
                .map(|(whole, is_extension)| Declaration {
                    whole,
                    is_extension,
                    node: OnceCell::new(),
                });
        self.arena.alloc(Top {
            declarations: self.arena.row(declarations),
            names: self.arena.list(&names),
            broken: self.arena.list(&facts.broken),
        })
    }

    fn top(&self, file: F<'a>) -> &'a Top<'a> {
        if let Some(tree) = self.tree(file) {
            return file.top.get_or_init(|| self.top_of(file, Facts::of(tree)));
        }
        if file.top.get().is_none() {
            self.load(&[file]);
        }
        file.top.get_or_init(|| self.top_of(file, Facts::default()))
    }

    fn node(&self, file: F<'a>, declaration: &'a Declaration<'a>) -> Option<N<'a>> {
        *declaration.node.get_or_init(|| {
            let start = declaration.whole.0;
            match self.tree(file) {
                Some(tree) => tree
                    .declarations
                    .iter()
                    .copied()
                    .find(|node| node.start == start),
                None => parser::declaration_at(self.arena, file.id, self.text(file), start).ok(),
            }
        })
    }

    /// An imported file without the spelling cannot declare the name. If its declarations
    /// are already indexed or it has a tree for this question, use that directly.
    pub fn needs_declarations(&self, file: F<'a>, name: &str) -> bool {
        // For a definition, check only the one requested spelling. When several names
        // need the same file it pays to index it once.
        let single = !self.near.is_empty() && self.asked.is_some_and(|names| names == [name]);
        !(self.top_level_only || single)
            || file.asked.get().is_some()
            || file.top.get().is_some()
            || memmem::find(self.text(file).as_bytes(), name.as_bytes()).is_some()
    }

    /// The declarations of a name at the top level: one, or a getter and a setter.
    pub fn declared(&self, file: F<'a>, name: &str) -> impl Iterator<Item = N<'a>> {
        let top = self.top(file);
        let first = top.names.partition_point(|&(other, _)| other < name);
        let same = top.names[first..]
            .iter()
            .take_while(move |&&(other, _)| other == name);
        same.filter_map(move |&(name, number)| {
            let node = self.node(file, &top.declarations[number as usize])?;
            match node.kind {
                Kind::Fields(fields) => fields.list.iter().copied().find(|one| one.name() == name),
                _ => Some(node),
            }
        })
    }

    /// The names that a file declares.
    pub fn names(&self, file: F<'a>) -> impl Iterator<Item = &'a str> {
        self.top(file).names.iter().map(|&(name, _)| name)
    }

    pub fn is_broken(&self, file: F<'a>) -> bool {
        !self.top(file).broken.is_empty()
    }

    pub fn has_extensions(&self, file: F<'a>) -> bool {
        let all = self.top(file).declarations;
        all.iter().any(|declaration| declaration.is_extension)
    }

    /// The extensions of a file that have a member with this name.
    pub fn extensions_with(&self, file: F<'a>, member: &str) -> impl Iterator<Item = N<'a>> {
        let text = self.text(file);
        let extensions = self
            .top(file)
            .declarations
            .iter()
            .filter(|one| one.is_extension);
        extensions
            .filter(move |one| has_name(cut(text, one.whole), member))
            .filter_map(move |one| self.node(file, one))
            .filter(move |node| !self.member(node, member).is_empty())
    }

    /// Can the name be declared in a part of the file that was not understood?
    pub fn may_declare(&self, file: F<'a>, name: &str) -> bool {
        let text = self.text(file);
        self.top(file)
            .broken
            .iter()
            .any(|&part| has_name(cut(text, part), name))
    }

    // ---- members of classes

    fn members(&self, node: N<'a>, class: &'a Class<'a>) -> &'a Members<'a> {
        parser::members_of(self.arena, self.text(self.file_of(node)), node, class)
    }

    /// The members of a class with this name, without constructors: one, or a getter and a setter. The class is not
    /// read when its text does not have the name.
    pub fn member(&self, node: N<'a>, name: &str) -> Ns<'a> {
        let Kind::Class(class) = node.kind else {
            return &[];
        };
        if self.mentions(node, class, name) {
            let members = self.members(node, class);
            let text = self.text(self.file_of(node));
            let found = members.named(self.arena, name, |member| {
                parser::member_of(self.arena, text, node, class, member)
            });
            if !found.is_empty() {
                return found;
            }
        }
        let field = primary_fields(class).find(|field| field.name() == name);
        field.map_or(&[], |field| self.arena.list(&[field]))
    }

    /// Can the class have a member with this name in a part that was not understood?
    pub fn may_have(&self, node: N<'a>, name: &str) -> bool {
        let Kind::Class(class) = node.kind else {
            return false;
        };
        let text = self.text(self.file_of(node));
        self.mentions(node, class, name)
            && self
                .members(node, class)
                .broken
                .iter()
                .any(|&part| has_name(cut(text, part), name))
    }

    /// The constructors of a class, also the primary one.
    pub fn constructors(&self, node: N<'a>) -> impl Iterator<Item = N<'a>> {
        let primary = match node.kind {
            Kind::Class(class) => class.primary,
            _ => None,
        };
        let others = self.like_constructors(node);
        let others = others.filter(|member| !member.has(Flags::PRIMARY_BODY));
        others.chain(primary)
    }

    /// The body of a primary constructor, `this : a = 1;`
    pub fn primary_body(&self, node: N<'a>) -> Option<N<'a>> {
        let mut all = self.like_constructors(node);
        all.find(|member| member.has(Flags::PRIMARY_BODY))
    }

    fn like_constructors(&self, node: N<'a>) -> impl Iterator<Item = N<'a>> {
        let class = match node.kind {
            Kind::Class(class) => Some(class),
            _ => None,
        };
        let all = class.into_iter().flat_map(move |class| {
            let text = self.text(self.file_of(node));
            let all = self.members(node, class).all.iter();
            all.filter(|member| member.sort == Sort::Constructor)
                .map(move |member| parser::member_of(self.arena, text, node, class, member))
        });
        all.filter(|member| matches!(member.kind, Kind::Constructor(_)))
    }

    /// Does the name stand between the braces of the class? Also yes when they were read already.
    fn mentions(&self, node: N<'a>, class: &Class<'a>, name: &str) -> bool {
        if class.members.get().is_some() {
            return true;
        }
        // The tree of a class whose braces nobody needed ends with the first of them.
        let file = self.file_of(node);
        let whole = self.top(file).declarations.iter().map(|one| one.whole);
        let end = whole
            .clone()
            .find(|&(start, _)| start == node.start)
            .map_or(node.end, |(_, end)| end);
        has_name(cut(self.text(file), (class.body, end)), name)
    }
}

/// What was found, for a step on the way: whoever misses something in it says so. When the question is over, nothing.
pub fn found<T: Default>(answer: Answer<T>) -> T {
    match answer {
        Ok(Found::Complete(found)) => found.into_items(),
        Ok(Found::Incomplete(found)) => found.into_items(),
        Err(_) => T::default(),
    }
}

pub fn directive<'a>(node: N<'a>) -> Option<&'a Directive<'a>> {
    match node.kind {
        Kind::Directive(directive) => Some(directive),
        _ => None,
    }
}

/// The parameters of a primary constructor that are fields of the class.
fn primary_fields<'a, 'c>(class: &'c Class<'a>) -> impl Iterator<Item = N<'a>> + use<'a, 'c> {
    let params: Ns = match class.primary.map(|primary| primary.kind) {
        Some(Kind::Primary(primary)) => primary.params,
        _ => &[],
    };
    let params = params.iter().copied();
    params.filter(|param| is_field(class, param))
}

/// Does this parameter of the primary constructor also declare a field?
pub fn is_field(class: &Class, param: N) -> bool {
    class.kind == ClassKind::ExtensionType || param.has(Flags::DECLARING)
}

/// Can nobody give this variable or field another value?
pub fn is_final(node: N) -> bool {
    let is_primary = matches!(node.parent().map(|node| node.kind), Some(Kind::Primary(_)));
    node.has(Flags::FINAL) || node.has(Flags::CONST) || is_primary && !node.has(Flags::VAR)
}

/// Does the text have this name, between characters that belong to no name? Signs count wherever they stand.
fn has_name(text: &str, name: &str) -> bool {
    let bytes = text.as_bytes();
    let is_word = name.bytes().all(is_name_part);
    memmem::find_iter(bytes, name).any(|at| {
        // `$` in front of it: a use inside of a text.
        let before = at.checked_sub(1).map(|at| bytes[at]);
        let behind = bytes.get(at + name.len());
        !is_word
            || before.is_none_or(|c| c == b'$' || !is_name_part(c))
                && behind.is_none_or(|&c| !is_name_part(c))
    })
}

/// Where a file lies, for any thread.
enum Lies {
    Inside(ProjectPath),
    Outside(PathBuf),
}

impl Lies {
    fn of(file: F) -> Self {
        match file.own.map(ProjectPath::new) {
            Some(Ok(path)) => Lies::Inside(path),
            _ => Lies::Outside(PathBuf::from(file.path)),
        }
    }

    fn read(&self, context: &Context) -> Option<Arc<SourceText>> {
        match self {
            Lies::Inside(path) => context.read(path).ok(),
            Lies::Outside(path) => context.read_outside(path).ok(),
        }
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    #[test]
    fn a_library_without_the_name_can_export_it_from_a_part() {
        for definition in [false, true] {
            through_a_part(definition);
        }
    }

    fn through_a_part(definition: bool) {
        use crate::project::Whose;
        use oma_code_core::{Limits, Position, Root, Tools};

        let root = Root::open(std::path::Path::new(".")).unwrap();
        let context = Context::new(root, Tools::in_folder("."), Limits::default());
        let arena = Arena::default();
        let mut world = World::new(&arena, &context, Some(&["Box"]), None);
        let places = [Place {
            path: ProjectPath::new("use.dart").unwrap(),
            at: Position::new(1, 20).unwrap(),
        }];
        if definition {
            world.near = &places;
        } else {
            world.top_level_only = true;
        }
        let make = |name: &str, text: &str| world.make(&format!("{}/{name}", world.root()), text);
        let exports = make("all.dart", "export 'lib.dart';");
        let library = make("lib.dart", "part 'item.dart';");
        let part = make("item.dart", "part of 'lib.dart'; class Box {}");
        world.ask(part, &[26]);

        let mut project = crate::project::Project::new(&world, Default::default());
        let found = if definition {
            assert!(world.needs_declarations(exports, "Other"));
            let user = make("use.dart", "import 'all.dart'; Box b;");
            world.ask(user, &[19]);
            project.top_level(user, "Box", Whose::Anybody)
        } else {
            project.exported(exports, "Box", Whose::Ours)
        }
        .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(world.file_of(found[0]).id, part.id);
        assert!(exports.top.get().is_none());
        assert!(library.top.get().is_none());
    }

    #[test]
    fn made_file_reuses_entry() {
        let project = Project::new(&[("pubspec.yaml", "name: app\n")]);
        let context = project.context();
        let arena = Arena::default();
        let world = World::new(&arena, &context, None, None);
        let path = format!("{}/.dart_tool/package_config.json", world.root());
        let missing = world.file(&path);
        assert!(world.source(missing).is_none());
        let made = world.make(&path, "{}");
        assert_eq!(made.id, missing.id);
        assert_eq!(world.seen.borrow().len(), 1);
        assert_eq!(world.text(missing), "{}");
        assert_eq!(world.text(world.file(&path)), "{}");
    }
}
