//! Projects as the compiler has them loaded for one question, and what it says about them.
//!
//! Each project is given to it as a config that exists only in this conversation: it extends the real one
//! and lists the files that matter. When these do not answer the question, more is loaded. The compiler
//! stays the same and parses no text twice.

use std::cell::{OnceCell, RefCell};
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{Context, ProjectPath, Refusal, Severity, SourceText, own_memory_mb};
use oma_code_memory::free_mb;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde_json::{Value, json};
use tsrs_ast::{Diagnostic, SourceFile, SymbolFlags};
use tsrs_checker::{
    AccessFlags, AliasArg, ContextFlags, ElementFlags, MappedType, ObjectFlags, SignatureFlags,
    SignatureKind, SubstitutionType, TypeDataTag, TypeFacts, TypeFlags,
};
use tsrs_core::stringutil::{encode_js_string, js_string_for_json};
use tsrs_core::tspath::Path;
use tsrs_core::{CheckerLifetime, P, with_checker_lifetime};
use tsrs_diagnostics::Category;
use tsrs_vfs::bundled;

use crate::config::Options;
use crate::disk::{Disk, folder, is_below, is_installed, join, name};
use crate::engine::{Each, Engine, Failure, Load, Loaded, Parsed};
use crate::given::{Files, Written};
use crate::inferred::{About, Asks};
use crate::late::{Demand, Late};
use crate::pinned::{Flags, Kind, checks, symbols, types};
use crate::service::{Meaning, Service};
use crate::trail::{Parts, Tools};
use crate::tree::{self, At, Node, Tree};
use crate::walk::guards::Guards;

/// How much of a project is loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// The files that the question names, and the small library in `src/library`.
    Files,
    /// The same with the real library, but without the part of the browser.
    Library,
    /// The same with that part.
    Browser,
    /// All of the project, with every file from the beginning, as long as that is not much, see [`Compiler::at_once`].
    Small,
    /// All of the project, but most of its files come only when the checker asks for them, see [`crate::late`].
    Late,
    /// All of the project, with every file from the beginning.
    Everything,
    /// The same with all options that the project has. The others change some that say nothing about names, and
    /// what is wrong in a file depends on each of them.
    Errors,
}

impl Level {
    /// The memory that this process needs as a rule, in MB.
    fn usual_mb(self) -> u32 {
        match self {
            Self::Files => 15,
            Self::Library => 30,
            Self::Browser | Self::Late => 60,
            Self::Small | Self::Everything => 120,
            Self::Errors => 200,
        }
    }

    fn options(self) -> Value {
        match self {
            Self::Files => json!({ "noResolve": true, "noLib": true, "types": [] }),
            Self::Library => {
                json!({ "noResolve": true, "noLib": false, "lib": ["esnext"], "types": [] })
            }
            Self::Browser => {
                let library = ["esnext", "dom"];
                json!({ "noResolve": true, "noLib": false, "lib": library, "types": [] })
            }
            Self::Small | Self::Late | Self::Everything | Self::Errors => json!({}),
        }
    }

    /// Is every file of a project there from the beginning?
    fn is_whole(self) -> bool {
        self == Self::Small || self >= Self::Everything
    }
}

/// What the compiler is told for every question but one about errors, whatever a config says.
pub const TOLD: [(&str, bool); 7] = [
    ("allowJs", true),
    ("composite", false),
    ("disableReferencedProjectLoad", true),
    ("disableSolutionSearching", true),
    ("incremental", false),
    ("noEmit", true),
    ("skipLibCheck", true),
];

/// What the compiler needs instead of the real library when it sees only some files. The first part stays
/// also beside the real one, because the browser's is not there.
const LIBRARY: [(&str, &str); 3] = [
    ("oma-browser.d.ts", include_str!("library/browser.d.ts")),
    ("oma-basics.d.ts", include_str!("library/basics.d.ts")),
    (STAND_INS, include_str!("library/names.d.ts")),
];

/// This part of the small library declares names that the real one has with more members.
const STAND_INS: &str = "oma-names.d.ts";

/// A project as a question needs it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Project {
    /// The real config, when there is one.
    pub config: Option<Rc<str>>,
    /// Is another config nearer to the files that the question is about? Then they are in both projects.
    pub is_elsewhere: bool,
    /// One group of a large project. Drop the previous compiler before loading this one.
    pub separate: bool,
    /// The files that the question is about in this project.
    pub files: BTreeSet<ProjectPath>,
    /// It is about so many places in them, see [`Compiler::room`].
    pub places: usize,
    /// More files without which it cannot be answered.
    pub others: BTreeSet<ProjectPath>,
    /// All of these in the order in which the compiler gets them, see [`crate::graph::Graph::arrange`]. When it is empty, they
    /// come by their names.
    pub order: Vec<ProjectPath>,
    /// Files for which a checker has asked, and that have no place in this order, by their absolute paths. They come before
    /// the file that they stand at, or behind all others, see [`crate::graph::Graph::bring`].
    pub brought: BTreeMap<Option<ProjectPath>, Vec<String>>,
    /// Files of packages, by their absolute paths.
    pub outside: BTreeSet<String>,
    /// Options that count more than those of the config.
    pub options: Options,
    /// Import paths of packages that hold for everyone, although none of these files imports them.
    pub packages: Vec<String>,
    /// The configs of the projects that this one builds upon. An import of what they build leads to their source.
    pub references: Vec<String>,
    /// Those of its files whose imports another config explains.
    pub guests: Vec<Guests>,
    /// For [`Level::Errors`]: it is not loaded when its files have so much text that nobody loads them at once, see
    /// [`Compiler::at_once`].
    pub has_limit: bool,
    /// For the same: the compiler begins with these files, and not with all from above. Most of the others come only when its
    /// checker asks for them.
    pub demand: Option<Arc<Demand>>,
}

/// Files of other projects by the config that says what their imports mean, see
/// [`Configs::deciding`](crate::config::Configs::deciding).
#[derive(Debug, Clone, PartialEq)]
pub struct Guests {
    pub config: Rc<str>,
    pub files: BTreeSet<ProjectPath>,
    /// Options that count more than those of the config.
    pub options: Options,
}

impl Project {
    /// So much text its places are worth. When files come on demand, the checker looks at each place at least twice. That takes
    /// about as long as to load so much text of files that are parsed already.
    fn worth(&self) -> usize {
        const TEXT_OF_PLACE: usize = 32 << 10;
        self.places.saturating_mul(TEXT_OF_PLACE)
    }

    /// Its config when that is not the nearest one of its files.
    pub fn elsewhere(&self) -> Option<&Rc<str>> {
        self.config.as_ref().filter(|_| self.is_elsewhere)
    }
}

/// A file that a project needs, see [`crate::demand`].
#[derive(Debug, Clone)]
pub struct Came {
    /// Its absolute path.
    pub full: String,
    pub key: String,
    /// Its path from the root. A file of a package has none.
    pub path: Option<ProjectPath>,
    /// Those that lead there.
    pub by: Vec<Importer>,
}

#[derive(Debug, Clone)]
pub struct Importer {
    pub key: String,
    /// See [`Came::path`].
    pub path: Option<ProjectPath>,
}

/// A call or a value, what stands beside each other there, and the name of a property.
type Asked = (P<tsrs_ast::Node>, About, String);

/// A project that is loaded.
pub struct Program {
    loaded: Rc<Loaded>,
    /// The path of the config that was written for it.
    path: String,
    pub level: Level,
    project: Project,
    /// The keys of the files that it had from the beginning, each with its place in the order in which the compiler has read
    /// them, for those who ask.
    files: OnceCell<HashMap<String, usize>>,
    /// The types for which somebody has asked, by their nodes. For a list with very many objects the compiler makes the types of
    /// all of them, each time, and each of the objects asks for the list.
    types: RefCell<HashMap<P<tsrs_ast::Node>, P<tsrs_checker::Type>>>,
    /// What is asked there of this property of the objects.
    asks: RefCell<HashMap<Asked, Rc<Asks>>>,
}

impl Program {
    pub fn project(&self) -> &Project {
        &self.project
    }

    /// Does it have only these files, with nothing that they import and no config?
    fn is_only(&self, wanted: &BTreeSet<ProjectPath>) -> bool {
        let Project {
            config,
            files,
            others,
            outside,
            ..
        } = &self.project;
        let is_small = self.level == Level::Files && config.is_none();
        is_small && others.is_empty() && outside.is_empty() && files == wanted
    }
}

/// Why a question has no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoAnswer {
    /// The question is over, see [`Compiler::decide`].
    Yet,
    /// The compiler fails at it.
    Failed(String),
}

pub type Reply<T> = Result<T, NoAnswer>;

/// A declaration, a name, or another node of a file.
///
/// The compiler parses a file again for a project with other options that change its tree, so a node can be there more
/// than once. All of these are the same place.
#[derive(Clone)]
pub struct Handle {
    node: At,
    parsed: Arc<Parsed>,
}

impl Handle {
    pub fn new(file: &File, node: Node) -> Self {
        let (node, parsed) = (node.at(), file.tree.parsed().clone());
        Self { node, parsed }
    }

    /// The node in its own tree, see [`File::node`]. Nothing for a word that has no node of its own; the compiler makes one
    /// for editors, which stands outside of the tree.
    fn at(&self) -> At {
        self.node.filter(|node| self.parsed.has(*node))
    }

    /// `Kind::UNKNOWN` for a missing node.
    pub fn kind(&self) -> Kind {
        self.node
            .map_or(Kind::UNKNOWN, |node| Kind(node.kind() as u32))
    }

    /// The path of the file, see [`File`].
    pub fn file(&self) -> &str {
        self.parsed.file.path().as_str()
    }

    /// Does it stand somewhere in the other one?
    pub fn is_inside(&self, other: &Self) -> bool {
        let (file, begin, Reverse(end), _) = self.place();
        let (outer, from, Reverse(to), _) = other.place();
        file == outer && from <= begin && end <= to
    }

    fn place(&self) -> (&str, u32, Reverse<u32>, u32) {
        let (begin, end) = self.node.map_or((0, 0), tree::range);
        (self.file(), begin, Reverse(end), self.kind().0)
    }
}

impl PartialEq for Handle {
    fn eq(&self, other: &Self) -> bool {
        self.node.is_some() && self.node == other.node || self.place() == other.place()
    }
}

impl Eq for Handle {}

impl PartialOrd for Handle {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Handle {
    fn cmp(&self, other: &Self) -> Ordering {
        self.place().cmp(&other.place())
    }
}

impl Hash for Handle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.place().hash(state);
    }
}

impl fmt::Debug for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.place().fmt(f)
    }
}

/// What the compiler knows about a name.
#[derive(Clone)]
pub struct Symbol {
    it: P<tsrs_ast::Symbol>,
    /// The project that it belongs to. It lies in the memory of that one.
    of: Rc<Loaded>,
    /// As somebody has written it, also `__typename`. What the compiler has named itself begins with a character that no name
    /// has.
    pub name: String,
    pub flags: Flags,
    checks: Flags,
    pub declarations: Vec<Handle>,
}

impl Symbol {
    /// Is it the same one? Then its type is the same, too.
    pub fn is(&self, other: &Self) -> bool {
        self.it == other.it
    }

    /// Does it only stand for a type that the compiler does not find? That is how it answers at `Cart` in
    /// `let cart: Shop.Cart` and `class Order extends Shop.Cart` as long as nobody knows `Shop`.
    pub fn is_made_up(&self) -> bool {
        let stands_in = self.flags.has(symbols::TYPE_ALIAS) || self.name == "unknown";
        stands_in && self.declarations.is_empty()
    }

    /// Has the compiler made it from members of other types? `Pick<Cart, "total">`, `Cart & Order` and `{ ...cart }`
    /// have such ones. Their declarations are those of all the others, as far as the compiler knows them. What
    /// `Array<Cart>` has is declared for every array.
    pub fn is_combined(&self) -> bool {
        let is_made = self.flags.has(symbols::TRANSIENT) && !self.checks.has(checks::INSTANTIATED);
        is_made || self.declarations.is_empty()
    }
}

impl fmt::Debug for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:?}", self.name, self.declarations)
    }
}

/// How many values stand in a list: one or two in `[string, Cart?]`, and two or more in `[string, ...Cart[], string]`.
#[derive(Clone, Copy)]
pub struct Size {
    /// So many have to stand at the begin.
    pub begin: usize,
    /// So many have to stand at the end, behind any number of others.
    pub end: usize,
    /// So many can stand there, if it says so.
    pub most: Option<usize>,
}

impl Size {
    /// Can so many values stand there?
    pub fn can_be(&self, count: usize) -> bool {
        self.begin + self.end <= count && self.most.is_none_or(|most| count <= most)
    }

    /// Can any number of values stand at its end, as in `Cart[]` and `[Order, ...Cart[]]`?
    pub fn is_endless(&self) -> bool {
        self.most.is_none() && self.end == 0
    }

    /// Does it take a list of that size, however many values that one has? What has to stand at one end here has to do so there.
    pub fn takes(&self, other: &Self) -> bool {
        match (self.most, other.most) {
            (Some(own), Some(most)) => self.begin <= other.begin && most <= own,
            (Some(_), None) => false,
            (None, None) => self.begin <= other.begin && self.end <= other.end,
            (None, Some(most)) => {
                self.begin + self.end <= other.begin && (self.end == 0 || other.begin == most)
            }
        }
    }
}

#[derive(Clone)]
pub struct Type {
    it: P<tsrs_checker::Type>,
    of: Rc<Loaded>,
    pub flags: Flags,
}

impl fmt::Debug for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "type {:?}", self.flags)
    }
}

impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        self.it == other.it
    }
}

impl Eq for Type {}

impl Hash for Type {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.it.hash(state);
    }
}

impl Type {
    fn new(it: P<tsrs_checker::Type>, of: &Rc<Loaded>) -> Self {
        let flags = Flags(it.flags().bits());
        let of = of.clone();
        Self { it, of, flags }
    }

    pub fn intrinsic_name(&self) -> &str {
        match self.it.data_tag() {
            TypeDataTag::Intrinsic => self.it.as_intrinsic_type().intrinsic_name(),
            _ => "",
        }
    }

    /// The name that somebody has given to it.
    fn alias(&self) -> Option<P<tsrs_ast::Symbol>> {
        self.it.alias().and_then(|alias| alias.symbol())
    }

    /// Is it written down somewhere? The text `"full"` is the same everywhere.
    pub fn has_origin(&self) -> bool {
        self.alias().is_some() || self.it.symbol().is_some()
    }

    /// `[Cart, string]`
    pub fn is_tuple(&self) -> bool {
        self.it.is_tuple_type()
    }

    /// How many values stand in it. All but a tuple that is complete can have any number.
    pub fn size(&self) -> Size {
        let Some(list) = self.target().filter(|_| self.is_tuple()) else {
            return Size {
                begin: 0,
                end: 0,
                most: None,
            };
        };
        let list = list.as_tuple_type();
        let infos = list.element_infos();
        let has_any_number = list.combined_flags().intersects(ElementFlags::Variable);
        let end = tsrs_checker::get_end_element_count_exported(list, ElementFlags::Fixed);
        let end = if has_any_number { end } else { 0 };
        let begin = infos
            .iter()
            .take_while(|one| one.tuple_element_flags().intersects(ElementFlags::Required))
            .count();
        Size {
            begin,
            end,
            most: (!has_any_number).then_some(infos.len()),
        }
    }

    /// Which of the types in its brackets says what stands at this one of so many places? In `[Cart, ...Order[], string]`
    /// the last one stands at the end, and in `Cart[]` the only one stands everywhere.
    pub fn place_for(&self, place: usize, count: usize) -> usize {
        let Some(list) = self.target().filter(|_| self.is_tuple()) else {
            return 0;
        };
        let list = list.as_tuple_type();
        let has_any_number = list.combined_flags().intersects(ElementFlags::Variable);
        if !has_any_number || place < list.fixed_length() {
            return place;
        }
        let behind = tsrs_checker::get_end_element_count_exported(list, ElementFlags::Fixed);
        let last = list.element_infos().len() - 1;
        let from_end = count.saturating_sub(1 + place);
        match from_end < behind {
            true => last - from_end,
            false => place.min(last - behind),
        }
    }

    /// Is the element at this place a spread of another tuple, as `...L` in `[...L, Cart]`?
    pub fn is_variadic_at(&self, place: usize) -> bool {
        let Some(list) = self.target().filter(|_| self.is_tuple()) else {
            return false;
        };
        let info = list.as_tuple_type().element_infos().get(place);
        info.is_some_and(|info| {
            info.tuple_element_flags()
                .intersects(ElementFlags::Variadic)
        })
    }

    /// Does only a call say what this is, like `T`, `T["box"]` or `[...T]`?
    pub fn is_left_to_calls(&self) -> bool {
        let left = TypeFlags::TypeParameter | TypeFlags::IndexedAccess;
        let list = self.target().filter(|_| self.is_tuple());
        let list = list.map(|list| list.as_tuple_type().combined_flags());
        self.it.flags().intersects(left)
            || list.is_some_and(|list| list.intersects(ElementFlags::Variadic))
    }

    /// Are both written at the same place, like all types that are made from one object?
    pub fn shares_origin(&self, other: &Self) -> bool {
        self.it.symbol().is_some() && self.it.symbol() == other.it.symbol()
    }

    /// Has somebody named both with the same `type Keys<T> = …`?
    pub fn shares_alias(&self, other: &Self) -> bool {
        self.alias().is_some() && self.alias() == other.alias()
    }

    /// Has the compiler made it from an object like `{ total: 1 }`?
    pub fn is_of_object(&self) -> bool {
        self.it
            .object_flags()
            .intersects(ObjectFlags::ObjectLiteral)
    }

    /// Is it the same one? The compiler makes a new type of an object, when it stands beside others in a list.
    pub fn is_same_as(&self, other: &Self) -> bool {
        let is_of_objects = self.is_of_object() && other.is_of_object();
        self == other || is_of_objects && self.shares_origin(other)
    }

    /// Is it a text, a number or something like that, or one of several of them? No object can stand in it.
    pub fn is_plain(&self) -> bool {
        self.it.flags().intersects(TypeFlags::Primitive)
            || self
                .it
                .object_flags()
                .intersects(ObjectFlags::PrimitiveUnion)
    }

    /// `void`: nobody looks at what the function gives back, or has to pass a value.
    pub fn is_void(&self) -> bool {
        self.it.flags().intersects(TypeFlags::Void)
    }

    /// Is it `object`, `any` or `unknown`? They take every object, whatever stands in it.
    pub fn takes_all(&self) -> bool {
        let kinds = TypeFlags::Any | TypeFlags::Unknown | TypeFlags::NonPrimitive;
        self.it.flags().intersects(kinds)
    }

    /// Has a call put types into the same declaration for both, as into `Row<T>`? The compiler does not count `Row<Cart>` where
    /// it stands like that in the code, and for `Partial<T>` it goes by what the `T` is.
    pub fn repeats(&self, other: &Self) -> bool {
        let written = ObjectFlags::FromTypeNode | ObjectFlags::Mapped;
        let is_filled_in = |one: &Self| !one.it.object_flags().intersects(written);
        let condition = |one: &Self| {
            let is_one = one.it.flags().intersects(TypeFlags::Conditional);
            is_one.then(|| one.it.as_conditional_type().root())?
        };
        self == other
            || condition(self).is_some_and(|mine| condition(other) == Some(mine))
            || self.shares_origin(other) && is_filled_in(self) && is_filled_in(other)
    }

    /// Has the compiler made it before the other one?
    pub fn is_older_than(&self, other: &Type) -> bool {
        self.it.id() < other.it.id()
    }

    /// `Promise<T>`, for `Promise<Cart>`.
    fn target(&self) -> Option<P<tsrs_checker::Type>> {
        let is_reference = self.it.object_flags().intersects(ObjectFlags::Reference);
        is_reference.then(|| self.it.target()).flatten()
    }

    /// Is it a class, an interface, or one of these with types put in, like `Array<Cart>`?
    pub fn is_named(&self) -> bool {
        let named = ObjectFlags::ClassOrInterface | ObjectFlags::Reference;
        self.it.object_flags().intersects(named)
    }
}

/// `{ [N in keyof S]: S[N] }`, as long as only a call says which names these are. Until then such a type has no member.
pub struct Mapped {
    /// The `N`.
    pub own: Type,
    pub names: Type,
    pub each: Type,
    /// What becomes of each name, as in `[N in keyof S as Uppercase<N>]`.
    pub renamed: Option<Type>,
}

#[derive(Clone)]
pub struct Signature {
    it: P<tsrs_checker::Signature>,
    of: Rc<Loaded>,
    /// Where it is written. Nothing for the constructor of a class that has none.
    pub declaration: Option<Handle>,
}

impl PartialEq for Signature {
    fn eq(&self, other: &Self) -> bool {
        self.it == other.it
    }
}

impl Signature {
    /// Does it end with `...carts`?
    pub fn has_rest(&self) -> bool {
        self.it.has_rest_parameter()
    }

    /// The function as it was written, before a call put types into it.
    pub fn written(&self) -> Self {
        let it = self.it.target().unwrap_or(self.it);
        Self { it, ..self.clone() }
    }
}

/// `[key: string]: number`
#[derive(Clone)]
pub struct Index {
    pub key_type: Type,
    pub value_type: Type,
    /// Where it is written. `Record<string, number>` has none.
    pub declaration: Option<Handle>,
}

impl Index {
    /// Does it say something about this name? `[index: number]: Cart` does so only for numbers.
    pub fn fits(&self, name: &str) -> bool {
        let is_number = name.starts_with(|one: char| one.is_ascii_digit());
        let key = self.key_type.flags;
        is_number || !key.has(types::NUMBER) && !key.has(types::ES_SYMBOL)
    }

    /// Does the compiler compare it with this one, which another type has?
    pub fn meets(&self, other: &Self) -> bool {
        let [one, other] = [self, other].map(|index| index.key_type.flags);
        let is_text = one.has(types::STRING) || other.has(types::STRING);
        one.has(types::ES_SYMBOL) == other.has(types::ES_SYMBOL)
            // `[id: number]: Cart` says nothing about ``[name: `cart${string}`]: Cart``.
            && (is_text || one.has(types::NUMBER) == other.has(types::NUMBER))
    }
}

/// Something that the compiler says about a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Where it begins and ends, in UTF-16 units.
    pub pos: u32,
    pub end: u32,
    pub code: u32,
    severity: Severity,
    pub message: Message,
}

impl Finding {
    fn new(file: P<SourceFile>, said: P<Diagnostic>) -> Self {
        let length = u32::try_from(file.text().len()).unwrap_or(u32::MAX);
        let begin = said.pos().unwrap_or(0).min(length);
        let end = said.end().unwrap_or(begin).min(length).max(begin);
        let places = file.get_position_map();
        Self {
            pos: places.utf8_to_utf16(begin),
            end: places.utf8_to_utf16(end),
            code: u32::try_from(said.code()).unwrap_or(0),
            severity: match said.category() {
                Category::Warning => Severity::Warning,
                Category::Error => Severity::Error,
                Category::Suggestion => Severity::Hint,
                Category::Message => Severity::Info,
            },
            message: Message::new(said),
        }
    }

    /// One for tests.
    #[cfg(test)]
    pub fn of(code: u32, text: String) -> Self {
        Self {
            pos: 0,
            end: 1,
            code,
            severity: Severity::Error,
            message: Message {
                text,
                message_chain: Vec::new(),
            },
        }
    }

    pub fn severity(&self) -> Severity {
        self.severity
    }
}

/// A text of the compiler, and the reasons behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    message_chain: Vec<Message>,
}

impl Message {
    fn new(said: P<Diagnostic>) -> Self {
        let reasons = tsrs_compiler::diagnosticwriter::diagnostic_message_chain(said);
        Self {
            text: said.localize(),
            message_chain: reasons.iter().map(|one| Self::new(*one)).collect(),
        }
    }

    /// The names of what it says is not there: `React` in `Cannot find name 'React'.`
    pub fn missing(&self) -> Vec<&str> {
        let says = |words: &str| self.text.contains(words);
        let quoted = |number: usize| self.text.split('\'').nth(2 * number + 1);
        let is_missing = [
            "Cannot find",
            "Could not find",
            "does not exist",
            "no interface",
        ];
        let own = if says("no exported member") {
            // `Module '"./cart"' has no exported member 'total'.` No package adds something to a file here.
            let is_near = quoted(0).is_some_and(|module| module.starts_with("\"."));
            quoted(1).filter(|_| !is_near)
        } else if is_missing.into_iter().any(says) {
            quoted(0)
        } else {
            None
        };
        // `Do you need to change your target library? Try changing the 'lib' compiler option`
        let library = self.text.contains("'lib'").then_some("lib");
        let is_apart = |sign: char| !sign.is_alphanumeric() && !matches!(sign, '_' | '$');
        let own = own.into_iter().flat_map(|names| names.split(is_apart));
        let own = own.chain(library).filter(|name| !name.is_empty());
        let reasons = self.message_chain.iter().flat_map(Self::missing);
        own.chain(reasons).collect()
    }

    fn rename(&mut self, path: &str, name: &str) {
        if self.text.contains(path) {
            self.text = self.text.replace(path, name);
        }
        for reason in &mut self.message_chain {
            reason.rename(path, name);
        }
    }

    /// The whole message, with each reason in a line of its own.
    pub fn whole(&self) -> String {
        let mut out = self.text.clone();
        let mut open: Vec<_> = self
            .message_chain
            .iter()
            .rev()
            .map(|one| (one, 1))
            .collect();
        while let Some((reason, depth)) = open.pop() {
            out.push('\n');
            out.extend(std::iter::repeat_n("  ", depth));
            out += &reason.text;
            open.extend(
                reason
                    .message_chain
                    .iter()
                    .rev()
                    .map(|one| (one, depth + 1)),
            );
        }
        out
    }
}

/// A file with its syntax tree.
pub struct File {
    /// Its absolute path. When the disk does not care about upper and lower case, it is in lower case.
    pub key: String,
    /// Nothing for a file that lies elsewhere.
    pub path: Option<ProjectPath>,
    pub tree: Tree,
    guards: OnceCell<Guards>,
    /// The nodes of names for which somebody has asked, by their places in UTF-16 units.
    touched: RefCell<HashMap<u32, P<tsrs_ast::Node>>>,
}

impl File {
    pub fn new(parsed: Arc<Parsed>, path: Option<ProjectPath>) -> Rc<Self> {
        Rc::new(Self {
            key: parsed.file.path().as_str().to_owned(),
            path,
            tree: Tree::new(parsed),
            guards: OnceCell::new(),
            touched: RefCell::default(),
        })
    }

    /// The node at the place of this one, which can be from another tree of the same file.
    pub fn node(&self, one: &Handle) -> Node<'_> {
        if Arc::ptr_eq(&one.parsed, self.tree.parsed()) {
            return self.tree.node(one.at());
        }
        let other = Tree::new(one.parsed.clone());
        self.tree.like(other.node(one.at()))
    }

    /// Its tests and assignments, read once for all who ask.
    pub fn guards(&self) -> &Guards {
        self.guards.get_or_init(|| Guards::read(&self.tree))
    }

    /// The node of the name at a place. The way down from the whole file is long, and many ask for the same names.
    fn touched(&self, place: u32) -> P<tsrs_ast::Node> {
        let mut known = self.touched.borrow_mut();
        let find = || touched(self.tree.parsed().file, place);
        *known.entry(place).or_insert_with(find)
    }
}

/// The node of the name at a place, which is given in UTF-16 units.
fn touched(file: P<SourceFile>, place: u32) -> P<tsrs_ast::Node> {
    let place = file.get_position_map().utf16_to_utf8(place);
    tsrs_astnav::get_touching_property_name(file, place)
}

pub struct Compiler<'q> {
    context: &'q Context,
    disk: &'q Disk<'q>,
    given: Arc<Files>,
    engine: Engine<'q>,
    /// Does the disk tell `A.ts` from `a.ts`?
    exact: bool,
    /// The folder with the library of the language, as the compiler calls it.
    library: String,
    /// The files of the project by their keys.
    paths: HashMap<String, ProjectPath>,
    /// The same for the files of packages that were loaded by their paths.
    outside: HashMap<String, String>,
    programs: Vec<Program>,
    /// So many projects were loaded. Each has a config with a name of its own.
    count: usize,
    /// The files of which the compiler has another text than the one that it gets next.
    hidden: Vec<String>,
    /// The modules that it reads in place of files like `cart.vue`, by these.
    pages: HashMap<ProjectPath, ProjectPath>,
    /// Those of the loaded projects for which somebody has asked.
    files: RefCell<HashMap<P<SourceFile>, Rc<File>>>,
    /// The files of a whole project can have so much text when they are to be there at once. Several threads parse them, and
    /// nobody has to ask twice, so that takes less time than files on demand. But the compiler needs about nine times as
    /// much memory as they have text. So here it takes about a quarter of what the question may have. All projects of a
    /// question share this, because it can need a hundred of them, see [`Compiler::room`].
    pub at_once: usize,
    /// So much of this the projects have used that were there.
    used: usize,
    /// When very many files have a name like `id`, files with so much text are looked at at a time. What the compiler needs
    /// for them it gives back before the next ones come. The more there are at a time, the fewer files of others it reads
    /// more than once.
    pub at_a_time: usize,
}

impl<'q> Compiler<'q> {
    /// # Errors
    /// The question is over.
    pub fn start(context: &'q Context, disk: &'q Disk<'q>) -> Result<Self, Failure> {
        let given = Arc::new(Files::new(context, disk.folders()));
        Ok(Self {
            context,
            disk,
            engine: Engine::start(context, &given, Level::Files.usual_mb())?,
            exact: given.is_exact(),
            given,
            library: bundled::lib_path(),
            paths: HashMap::default(),
            outside: HashMap::default(),
            programs: Vec::new(),
            count: 0,
            hidden: Vec::new(),
            pages: HashMap::default(),
            files: RefCell::default(),
            at_once: (context.limits().memory_mb as usize) << 15,
            used: 0,
            at_a_time: (context.limits().memory_mb as usize) << 13,
        })
    }

    /// Does the disk tell `A.ts` from `a.ts`?
    pub fn is_exact(&self) -> bool {
        self.exact
    }

    /// Says which files there are, to recognise them by the paths that the compiler writes. It knows those that
    /// a project names without this.
    pub fn know(&mut self, files: &[ProjectPath]) {
        let paths = files.iter().map(|path| (self.key(path), path.clone()));
        self.paths = paths.collect();
    }

    fn key(&self, path: &ProjectPath) -> String {
        self.key_of(&self.full(path))
    }

    /// Where the compiler finds a file of the repository, or the module that it reads in place of that.
    fn full(&self, path: &ProjectPath) -> String {
        self.disk.full(self.pages.get(path).unwrap_or(path))
    }

    /// The file of the repository with this key.
    pub fn path(&self, key: &str) -> Option<&ProjectPath> {
        self.paths.get(key)
    }

    fn key_of(&self, path: &str) -> String {
        key_of(path, self.exact)
    }

    /// From the next project on, this file has another text than on the disk.
    pub fn write(&mut self, path: &ProjectPath, text: &str) {
        let path = self.disk.full(path);
        self.given.write(&path, text);
        self.hidden.push(path);
    }

    /// From the next project on, the compiler reads this module in place of a file like `cart.vue`. Somebody has written
    /// it. It lies beside the file and has every name at the same place, so for all others it is that file.
    pub fn stand_in(&mut self, page: &ProjectPath, module: ProjectPath) {
        self.pages.insert(page.clone(), module);
        self.paths.insert(self.key(page), page.clone());
    }

    /// From the next project on, this file is not there.
    pub fn hide(&mut self, path: &ProjectPath) {
        let path = self.disk.full(path);
        self.given.hide(&path);
        self.hidden.push(path);
    }

    /// See [`Files::moves`].
    pub fn moves(&self) -> usize {
        self.given.moves()
    }

    /// So much text the files of this project can have when they are to be there at once: what the others have left, and what
    /// its places are worth.
    pub fn room(&self, project: &Project) -> usize {
        let left = self.at_once.saturating_sub(self.used);
        left.saturating_add(project.worth()).min(self.at_once)
    }

    /// Loads these projects in place of those that were loaded before. `false`: one is too large, and none is there. That can only
    /// be with [`Level::Small`] and [`Project::has_limit`].
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn load(&mut self, level: Level, projects: Vec<Project>) -> Result<bool, Failure> {
        let is_apart = projects.iter().any(|project| project.separate);
        let is_too_much = is_apart || self.is_too_much(level);
        let mut known = std::mem::take(self.files.get_mut());
        self.close();
        if is_too_much {
            known.clear();
            self.engine.clear();
        }
        if !self.engine.reserve(level.usual_mb()) {
            known.clear();
            self.restart(level)?;
        }
        for project in &projects {
            for path in project.files.union(&project.others) {
                let key = self.key(path);
                self.paths.entry(key).or_insert_with(|| path.clone());
            }
            for path in project
                .outside
                .iter()
                .chain(project.brought.values().flatten())
            {
                self.outside.insert(self.key_of(path), path.clone());
            }
        }

        let mut written = Written::default();
        let mut configs = Vec::new();
        for project in &projects {
            configs.push(self.config(level, project, &mut written));
            self.count += 1;
        }
        self.given.prepare(written);
        self.forget_changed();
        let mut is_there = true;
        for (path, project) in configs.into_iter().zip(projects) {
            let how = match level {
                Level::Small => Load::Small(self.room(&project)),
                Level::Late => Load::Late(project.brought.values().flatten().cloned().collect()),
                Level::Errors => match project.demand.clone() {
                    Some(demand) => Load::Demanded(demand),
                    None if project.has_limit => Load::ForErrors(self.at_once),
                    None => Load::ForErrors(usize::MAX),
                },
                _ => Load::Whole,
            };
            let Some(loaded) = self.engine.load(&path, how)? else {
                // Others with the same packages have too much text, too.
                self.used = self.at_once;
                is_there = false;
                self.programs.clear();
                break;
            };
            if level == Level::Small {
                self.used += loaded.length.saturating_sub(project.worth());
            }
            self.programs.push(Program {
                loaded,
                path,
                level,
                project,
                files: OnceCell::new(),
                types: RefCell::default(),
                asks: RefCell::default(),
            });
        }
        // What somebody has found out about a file holds as long as a project has the same tree of it.
        let (programs, paths) = (&self.programs, &self.paths);
        known.retain(|parsed, file| {
            let has_it = |one: &Program| one.loaded.parsed(*parsed).is_some();
            programs.iter().any(has_it) && file.path.as_ref() == paths.get(&file.key)
        });
        self.files = RefCell::new(known);
        self.engine.tidy();
        Ok(is_there)
    }

    /// The compiler has these files with another text.
    fn forget_changed(&mut self) {
        let changed = std::mem::take(&mut self.hidden);
        let changed: Vec<_> = changed.iter().map(|path| self.key_of(path)).collect();
        self.engine.forget(&changed);
    }

    /// Lets somebody go through files with the options that a project has for [`Level::Errors`], see
    /// [`Trail`](crate::trail::Trail). `asked`: those that the question is about.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn walk<T>(
        &mut self,
        project: &Project,
        asked: &HashSet<String>,
        parts: &mut Parts,
        go: impl FnOnce(&mut Tools) -> Result<T, Refusal>,
    ) -> Result<T, Failure> {
        let mut written = Written::default();
        let path = self.config(Level::Errors, project, &mut written);
        self.count += 1;
        self.given.prepare(written);
        self.forget_changed();
        self.engine.walk(&path, asked, parts, go)
    }

    /// Nobody asks about the projects any more that are loaded now.
    fn close(&mut self) {
        self.programs.clear();
        self.files.get_mut().clear();
    }

    /// Is it too much to keep the files of a whole project for the next whole one? They go first when this process already
    /// uses a quarter of what the question may have.
    fn is_too_much(&self, next: Level) -> bool {
        let has_whole = self.programs.iter().any(|one| one.level.is_whole());
        let uses_mb = || own_memory_mb().saturating_sub(free_mb());
        next.is_whole() && has_whole && uses_mb() > self.context.limits().memory_mb / 4
    }

    /// Ends the compiler and waits for memory for another one. Whoever holds some while waiting for more
    /// keeps others from ending.
    fn restart(&mut self, level: Level) -> Result<(), Failure> {
        self.close();
        self.engine.end();
        self.engine = Engine::start(self.context, &self.given, level.usual_mb())?;
        Ok(())
    }

    /// Loads these projects as they are, for tests that compare with everything. Each has a config, and perhaps options
    /// and guests.
    #[cfg(test)]
    pub fn open(&mut self, projects: Vec<Project>) -> Result<(), Failure> {
        let mut written = Written::default();
        let paths = projects.iter().map(|project| {
            let config = project.config.as_deref().expect("it has one");
            if project.options == Options::default() && project.guests.is_empty() {
                return config.to_owned();
            }
            self.count += 1;
            let references = self.invite(&project.guests, Options::clone, &mut written);
            let text = json!({
                "extends": format!("./{}", name(config)),
                "references": references,
            });
            let mut options = project.options.clone();
            // Nobody asks about the projects of the guests themselves.
            let alone = "disableReferencedProjectLoad".to_owned();
            options.others.insert(alone, true.into());
            let path = format!("{config}.whole.json");
            written.config(&path, text, options);
            path
        });
        let paths: Vec<_> = paths.collect();
        self.given.prepare(written);
        let programs = paths.into_iter().zip(projects).map(|(path, project)| {
            Ok::<_, Failure>(Program {
                loaded: self.engine.load(&path, Load::Whole)?.expect("it is there"),
                path,
                level: Level::Everything,
                project,
                files: OnceCell::new(),
                types: RefCell::default(),
                asks: RefCell::default(),
            })
        });
        self.programs = programs.collect::<Result<_, _>>()?;
        Ok(())
    }

    /// Writes configs for guests: the compiler follows the imports of a file by the config of a project to which the
    /// first one refers, when that has the file. `told` are all options that count more than those of a config.
    fn invite(
        &self,
        guests: &[Guests],
        told: impl Fn(&Options) -> Options,
        written: &mut Written,
    ) -> Vec<Value> {
        let configs = guests.iter().enumerate().map(|(number, guests)| {
            let files = guests.files.iter().map(|path| self.full(path));
            let text = json!({
                "extends": format!("./{}", name(&guests.config)),
                "files": files.collect::<Vec<_>>(),
                "include": [],
            });
            let home = folder(&guests.config).unwrap_or(self.disk.root());
            let path = join(home, &format!("tsconfig.oma{}.{number}.json", self.count));
            written.config(&path, text, told(&guests.options));
            json!({ "path": path })
        });
        configs.collect()
    }

    /// Writes the config of a project, and other files that it needs. Gives back its path.
    fn config(&self, level: Level, project: &Project, written: &mut Written) -> String {
        let config = project.config.as_deref();
        let home = config.and_then(folder).unwrap_or(self.disk.root());
        let full = |path| self.full(path);
        let mut files = Vec::new();
        if project.order.is_empty() {
            files.extend(project.files.union(&project.others).map(full));
        }
        let brought = |at| project.brought.get(&at).into_iter().flatten().cloned();
        for path in &project.order {
            files.extend(brought(Some(path.clone())));
            files.push(full(path));
        }
        files.extend(brought(None));
        files.extend(project.outside.iter().cloned());
        if let Some(demand) = &project.demand {
            files.clone_from(&demand.files);
        }
        let small = match level {
            Level::Files => &LIBRARY[..],
            Level::Library => &LIBRARY[..1],
            _ => &[],
        };
        for (name, text) in small {
            let path = join(self.disk.root(), name);
            written.texts.insert(path.clone(), (*text).to_owned());
            files.push(path);
        }
        if !project.packages.is_empty() {
            let import = |path: &String| format!("import {};\n", json!(path));
            let path = join(home, &format!("oma-packages{}.d.ts", self.count));
            let text = project.packages.iter().map(import).collect();
            written.texts.insert(path.clone(), text);
            files.push(path);
        }
        let told = |options: &Options| {
            let told = TOLD.iter().filter(|_| level != Level::Errors);
            let told = told.map(|(option, value)| ((*option).to_owned(), (*value).into()));
            // These can be all that a config says, see [`Config::is_pieced`](crate::config::Config::is_pieced).
            let mut others = options.others.clone();
            others.extend(told);
            others.extend(level.options().as_object().cloned().unwrap_or_default());
            Options {
                others,
                paths: options.paths.clone(),
            }
        };
        let mut references = self.invite(&project.guests, told, written);
        let named = project.references.iter();
        references.extend(named.map(|path| json!({ "path": path })));
        let mut text = json!({
            "files": files,
            "include": [],
            "references": references,
        });
        if let Some(config) = config {
            text["extends"] = json!(format!("./{}", name(config)));
        }
        let path = join(home, &format!("tsconfig.oma{}.json", self.count));
        written.config(&path, text, told(&project.options));
        path
    }

    pub fn programs(&self) -> &[Program] {
        &self.programs
    }

    /// Loads this file and nothing else, unless that is what is loaded.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn load_only(&mut self, file: &ProjectPath) -> Result<(), Failure> {
        self.load_just(&BTreeSet::from([file.clone()]))
    }

    fn load_just(&mut self, files: &BTreeSet<ProjectPath>) -> Result<(), Failure> {
        match self.programs.as_slice() {
            [program] if program.is_only(files) && self.hidden.is_empty() => Ok(()),
            _ => self.load_alone(files.clone()),
        }
    }

    /// Loads some files, and nothing that says what their imports mean.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn load_alone(&mut self, files: BTreeSet<ProjectPath>) -> Result<(), Failure> {
        let project = Project {
            files,
            ..Project::default()
        };
        self.load(Level::Files, vec![project]).map(drop)
    }

    /// The syntax tree of a file. The projects that are loaded stay.
    ///
    /// # Errors
    /// The question is over, or the compiler fails.
    pub fn tree_of(&self, path: &ProjectPath) -> Result<Rc<File>, Failure> {
        let known = self.files.borrow();
        if let Some(known) = known
            .values()
            .find(|known| known.path.as_ref() == Some(path))
        {
            return Ok(known.clone());
        }
        let parsed = self.engine.parse(&self.disk.full(path), &self.key(path))?;
        Ok(File::new(parsed, Some(path.clone())))
    }

    /// Looks at many places, one after the other. `look` asks the compiler what it needs to know about one of them,
    /// and stops when the question is over.
    ///
    /// # Errors
    /// The question is over.
    pub fn decide<P, T>(
        &self,
        places: &[P],
        look: impl Fn(&P) -> Reply<T>,
    ) -> Result<Each<T>, Refusal> {
        let looked = places.iter().map(|place| match look(place) {
            Ok(found) => Ok(Ok(found)),
            Err(NoAnswer::Failed(why)) => Ok(Err(why)),
            Err(NoAnswer::Yet) => {
                self.context.check()?;
                Ok(Err("nobody has asked the compiler".to_owned()))
            }
        });
        looked.collect()
    }

    /// Asks the compiler something. `what` says it in a message.
    fn ask<T>(&self, what: &str, work: impl FnOnce() -> T) -> Reply<T> {
        // Whoever looks at a place stops here, and `decide` says why.
        let answer = self.engine.ask(what, work).map_err(|_| NoAnswer::Yet)?;
        answer.map_err(NoAnswer::Failed)
    }
}

impl Drop for Compiler<'_> {
    fn drop(&mut self) {
        if self.context.ends_with_question() {
            // See the same for the compiler itself.
            std::mem::forget(std::mem::take(&mut self.programs));
        }
    }
}

/// The compiler as it sees one of the loaded projects.
#[derive(Clone, Copy)]
pub struct Checker<'c> {
    compiler: &'c Compiler<'c>,
    program: &'c Program,
}

impl<'c> Checker<'c> {
    pub fn new(compiler: &'c Compiler<'c>, program: &'c Program) -> Self {
        Self { compiler, program }
    }

    pub fn project(&self) -> &'c Project {
        &self.program.project
    }

    /// Is the whole project loaded, or comes when it is needed? Then nothing can be found that is not here.
    pub fn has_everything(&self) -> bool {
        self.program.level >= Level::Small
    }

    /// Do most files come only when somebody asks for them?
    pub fn is_on_demand(&self) -> bool {
        self.program.loaded.late.is_some()
    }

    /// The files of a program on demand that nobody has put into its project. Those come first to which the compiler has gone by
    /// itself, by way of `/// <reference path="./cart.ts" />`, and then those for which its checker has asked, one after the other.
    pub fn came(&self) -> Reply<Vec<Came>> {
        let Loaded { program, late, .. } = &*self.program.loaded;
        let Some(late) = late else {
            return Ok(Vec::new());
        };
        // One that nobody has asked anything begins now, and it can want files for that, too.
        self.ask("what it needs to begin", |_| ())?;
        let Project { files, others, .. } = self.project();
        let came = |file: P<SourceFile>, by: &[Path]| {
            let by = by.iter().map(|file| Importer {
                key: file.as_str().to_owned(),
                path: self.path(file.as_str()).cloned(),
            });
            let key = file.path().as_str();
            Came {
                full: file.file_name().to_owned(),
                key: key.to_owned(),
                path: self.path(key).cloned(),
                by: by.collect(),
            }
        };
        let is_new = |file: &P<SourceFile>| {
            let own = self.path(file.path().as_str());
            own.is_some_and(|own| !files.contains(own) && !others.contains(own))
        };
        let first = program.get_source_files().iter().copied();
        let first = first.filter(is_new).map(|file| came(file, &[]));
        let late = late.came().into_iter();
        let late = late.map(|one| came(one.file, &one.by));
        Ok(first.chain(late).collect())
    }

    /// Has the compiler read the files of the repository in the order in which it got them? With files on demand it follows no
    /// import, but at `/// <reference path="./cart.ts" />` it reads that file first. In the whole project somebody may have led
    /// there before, and from there to this one.
    pub fn keeps_order(&self) -> bool {
        let order = self.project().order.iter();
        let places = order.filter_map(|file| self.files_before(&self.compiler.key(file)));
        !self.is_on_demand() || places.is_sorted()
    }

    /// Has its checker asked for any?
    pub fn has_come(&self) -> bool {
        self.program.loaded.late.is_some_and(Late::has_come)
    }

    /// See [`Late::wants_scripts`].
    pub fn wants_scripts(&self) -> bool {
        self.program.loaded.late.is_some_and(Late::wants_scripts)
    }

    /// A file of a package to which this one of the repository leads, perhaps by way of others.
    pub fn led(&self, file: String, by: &ProjectPath) -> Came {
        Came {
            key: self.key(&file),
            full: file,
            path: None,
            by: vec![Importer {
                key: self.compiler.key(by),
                path: Some(by.clone()),
            }],
        }
    }

    /// All that the checker finds wrong by now: the text of each message, with `{0}` where its first word belongs, and its words.
    pub fn messages(&self) -> Reply<Vec<(&'static str, Vec<String>)>> {
        self.ask("messages", |checker| {
            // Some it puts off until then, like the one about a property that is not there.
            let mut said = checker.get_global_diagnostics();
            for file in self.program.loaded.files() {
                said.append(&mut checker.file_diagnostics_so_far(file));
            }
            let mut messages = Vec::new();
            while let Some(one) = said.pop() {
                let text = one.message().map(|message| message.text());
                messages.extend(text.map(|text| (text, one.message_args().to_vec())));
                said.extend(one.message_chain());
            }
            messages
        })
    }

    /// Does everyone know one of these names here, or does somebody say with `declare module "kit"` what one of these modules is?
    pub fn knows_any(&self, names: &[&str], modules: &[String]) -> Reply<bool> {
        let meaning = SymbolFlags::Value | SymbolFlags::Type | SymbolFlags::Namespace;
        self.ask("names", |checker| {
            let mut names = names.iter();
            let mut modules = modules.iter();
            names.any(|name| {
                let known = checker.get_global_symbol_exported(name, meaning, None);
                known.is_some()
            }) || modules.any(|path| checker.try_find_ambient_module_exported(path).is_some())
        })
    }

    /// The files with which the compiler has begun, in its order and without those of the library.
    pub fn first(&self) -> impl Iterator<Item = &'c str> {
        let files = self.program.loaded.program.get_source_files().iter();
        let names = files.map(|file| file.get().file_name());
        names.filter(|name| !name.starts_with("bundled:"))
    }

    /// Are these exactly the files of its [`Demand`]?
    pub fn begins_as_wanted(&self) -> bool {
        let demand = self.project().demand.as_ref();
        demand.is_some_and(|demand| demand.files.iter().eq(self.first()))
    }

    /// The files for which its checker has asked since then.
    pub fn late(&self) -> Vec<String> {
        let late = self.program.loaded.late.map(Late::files);
        let late = late.unwrap_or_default().into_iter();
        late.map(|file| file.file_name().to_owned()).collect()
    }

    /// See [`Late::named`].
    pub fn named(&self) -> HashSet<Path> {
        self.program
            .loaded
            .late
            .map(Late::named)
            .unwrap_or_default()
    }

    /// See [`Late::is_lost`].
    pub fn is_lost(&self) -> bool {
        self.program.loaded.late.is_some_and(Late::is_lost)
    }

    /// Is the real library there, and not only the small one?
    pub fn has_library(&self) -> bool {
        self.program.level != Level::Files
    }

    /// Asks the checker of this project something.
    fn ask<T>(&self, what: &str, work: impl FnOnce(&mut tsrs_checker::Checker) -> T) -> Reply<T> {
        self.compiler.ask(what, || {
            let context = tsrs_core::Context::background();
            let context = with_checker_lifetime(&context, CheckerLifetime::API);
            work(&mut self.program.loaded.program.get_type_checker(&context))
        })
    }

    /// The same about something that it has made. What belongs to another project says nothing here.
    fn ask_about<T>(
        &self,
        of: &Rc<Loaded>,
        what: &str,
        work: impl FnOnce(&mut tsrs_checker::Checker) -> T,
    ) -> Reply<T> {
        if !Rc::ptr_eq(of, &self.program.loaded) {
            return Err(NoAnswer::Failed(format!(
                "{what}: it belongs to another project"
            )));
        }
        self.ask(what, work)
    }

    fn handle(&self, node: P<tsrs_ast::Node>) -> Option<Handle> {
        let file = tsrs_ast::get_source_file_of_node(node)?;
        let parsed = self.program.loaded.parsed(file)?;
        let node = Some(node);
        Some(Handle { node, parsed })
    }

    fn symbol(&self, it: P<tsrs_ast::Symbol>) -> Symbol {
        let declarations = it.declarations().iter();
        Symbol {
            it,
            of: self.program.loaded.clone(),
            name: js_string_for_json(it.name()).into_owned(),
            flags: Flags(it.flags().bits()),
            checks: Flags(it.check_flags().bits()),
            declarations: declarations.filter_map(|one| self.handle(*one)).collect(),
        }
    }

    fn type_(&self, it: P<tsrs_checker::Type>) -> Type {
        // `NoInfer<Cart>` is a cart. Only for the compiler it is one from which it does not learn what a call means.
        let is_bare = |both: &&SubstitutionType| {
            let known = both.subst_constraint();
            known.is_some_and(|known| known.flags().intersects(TypeFlags::Unknown))
        };
        let both = it.flags().intersects(TypeFlags::Substitution);
        let both = both.then(|| it.as_substitution_type()).filter(is_bare);
        let bare = both.and_then(SubstitutionType::base_type);
        Type::new(bare.unwrap_or(it), &self.program.loaded)
    }

    fn signature(&self, it: P<tsrs_checker::Signature>) -> Signature {
        Signature {
            it,
            of: self.program.loaded.clone(),
            declaration: it.declaration().and_then(|node| self.handle(node)),
        }
    }

    fn all_types(&self, all: &[P<tsrs_checker::Type>]) -> Vec<Type> {
        all.iter().map(|it| self.type_(*it)).collect()
    }

    fn all_symbols(&self, all: &[P<tsrs_ast::Symbol>]) -> Vec<Symbol> {
        all.iter().map(|it| self.symbol(*it)).collect()
    }

    /// The file with this key as this project has it.
    fn parsed(&self, key: &str) -> Reply<P<SourceFile>> {
        let file = self.program.loaded.file(&Path::new(key));
        file.ok_or_else(|| NoAnswer::Failed(format!("{key} is not in the project")))
    }

    /// The same for a node, which can come from another project.
    fn node(&self, file: &File, node: Node) -> Reply<P<tsrs_ast::Node>> {
        let parsed = self.parsed(&file.key)?;
        let node = match parsed == file.tree.parsed().file {
            true => node.at(),
            false => {
                let own = self.program.loaded.parsed(parsed);
                let own = own.map(Tree::new);
                own.and_then(|own| own.like(node).at())
            }
        };
        node.ok_or_else(|| NoAnswer::Failed(format!("{} has no such node", file.key)))
    }

    /// See [`Compiler::decide`].
    ///
    /// # Errors
    /// The question is over.
    pub fn decide<P, T>(
        &self,
        places: &[P],
        look: impl Fn(&P) -> Reply<T>,
    ) -> Result<Each<T>, Refusal> {
        self.compiler.decide(places, look)
    }

    /// The same for one place. A text says why the compiler has no answer.
    ///
    /// # Errors
    /// The question is over.
    pub fn find<T>(&self, look: impl Fn() -> Reply<T>) -> Result<Result<T, String>, Refusal> {
        let found = self.decide(&[()], |()| look())?.pop();
        Ok(found.expect("there is one for each place"))
    }

    /// What the names at all of these places mean, for each file. Places are UTF-16 units.
    ///
    /// # Errors
    /// The question is over.
    pub fn symbols_at(
        &self,
        places: &BTreeMap<ProjectPath, Vec<Range<u32>>>,
    ) -> Result<Each<Vec<Option<Symbol>>>, Refusal> {
        let found = places.iter().map(|(path, places)| {
            let look = || {
                let file = self.parsed(&self.compiler.key(path))?;
                self.ask("symbols", |checker| {
                    let symbols = places.iter().map(|place| {
                        let node = touched(file, place.start);
                        let symbol = checker.get_symbol_at_location_exported(node);
                        symbol.map(|symbol| self.symbol(symbol))
                    });
                    symbols.collect()
                })
            };
            self.find(look)
        });
        found.collect()
    }

    pub fn symbol_at(&self, file: &File, position: u32) -> Reply<Option<Symbol>> {
        let own = self.parsed(&file.key)?;
        let found = self.ask("symbol", |checker| {
            let node = match own == file.tree.parsed().file {
                true => file.touched(position),
                false => touched(own, position),
            };
            checker.get_symbol_at_location_exported(node)
        })?;
        Ok(found.map(|symbol| self.symbol(symbol)))
    }

    /// What an import leads to in the end. Another symbol leads nowhere.
    pub fn aliased(&self, symbol: &Symbol) -> Reply<Option<Symbol>> {
        if !symbol.flags.has(symbols::ALIAS) {
            return Ok(None);
        }
        let ask = |checker: &mut tsrs_checker::Checker| checker.get_aliased_symbol(symbol.it);
        Ok(Some(self.symbol(self.ask_about(&symbol.of, "alias", ask)?)))
    }

    /// What it names, and that can be an import, too.
    pub fn next(&self, import: &Symbol) -> Reply<Option<Symbol>> {
        if !import.flags.has(symbols::ALIAS) {
            return Ok(None);
        }
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_immediate_aliased_symbol_exported(import.it)
        };
        Ok(self
            .ask_about(&import.of, "import", ask)?
            .map(|symbol| self.symbol(symbol)))
    }

    /// The variable that `{ total }` puts into an object.
    pub fn shorthand_value(&self, file: &File, node: Node) -> Reply<Option<Symbol>> {
        let node = self.node(file, node)?;
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_shorthand_assignment_value_symbol(Some(node))
        };
        Ok(self
            .ask("shorthand", ask)?
            .map(|symbol| self.symbol(symbol)))
    }

    pub fn type_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        let node = self.node(file, node)?;
        let types = &self.program.types;
        let known = types.borrow().get(&node).copied();
        let it = match known {
            Some(it) => it,
            None => self.ask("type", |checker| checker.get_type_at_location(node))?,
        };
        types.borrow_mut().insert(node, it);
        Ok(Some(self.type_(it)))
    }

    /// The type of a value, or of what a call calls. For a place that has no type at all the compiler says the same as for a name
    /// that nobody finds: for the `import` in `import("./cart")`, and for the text in `<Rows by="total" />`.
    pub fn type_of_value(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        match tsrs_ast::is_expression_node(self.node(file, node)?) {
            true => self.type_at(file, node),
            false => Ok(None),
        }
    }

    /// The type that the compiler expects of an expression, see [`expected_at`](Self::expected_at).
    pub fn said_at(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        self.said_by(file, node, ContextFlags::None)
    }

    /// The same if the expression said nothing itself, see [`Checker::is_led`].
    pub fn said_alone(&self, file: &File, node: Node) -> Reply<Option<Type>> {
        self.said_by(file, node, ContextFlags::IgnoreNodeInferences)
    }

    fn said_by(&self, file: &File, node: Node, by: ContextFlags) -> Reply<Option<Type>> {
        let node = self.node(file, node)?;
        let ask =
            |checker: &mut tsrs_checker::Checker| checker.get_contextual_type_exported(node, by);
        Ok(self.ask("expected type", ask)?.map(|it| self.type_(it)))
    }

    /// What it would expect of `one` in `[one, two]` when the whole has to have the type `list`.
    pub fn in_list(&self, list: &Type, file: &File, whole: Node, one: Node) -> Reply<Option<Type>> {
        let (whole, one) = (self.node(file, whole)?, self.node(file, one)?);
        let ask = |checker: &mut tsrs_checker::Checker| {
            let (begin, _) = tree::range(one);
            checker.get_contextual_type_for_array_literal_at_position(Some(list.it), whole, begin)
        };
        let found = self.ask_about(&list.of, "type in a list", ask)?;
        Ok(found.map(|it| self.type_(it)))
    }

    /// What `find` says about this property of the objects in a call or in a value. There can be very many, and it is the same for
    /// all of them.
    pub fn asks_at(
        &self,
        (file, value): (&File, Node),
        about: About,
        name: &str,
        find: impl FnOnce() -> Reply<Asks>,
    ) -> Reply<Rc<Asks>> {
        let place = (self.node(file, value)?, about, name.to_owned());
        let asks = &self.program.asks;
        if let Some(known) = asks.borrow().get(&place) {
            return Ok(known.clone());
        }
        let found = Rc::new(find()?);
        asks.borrow_mut().insert(place, found.clone());
        Ok(found)
    }

    /// What it would expect behind this key when the whole object has to have the type `object`.
    pub fn in_object(&self, object: &Type, key: &str) -> Reply<Option<Type>> {
        if key.starts_with(tsrs_ast::INTERNAL_SYMBOL_NAME_PREFIX) {
            return self.in_object_at(object, key);
        }
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker
                .get_type_of_property_of_contextual_type_exported(object.it, &encode_js_string(key))
        };
        let found = self.ask_about(&object.of, "type in an object", ask)?;
        Ok(found.map(|it| self.type_(it)))
    }

    /// The same when the object is no union. The key can be a symbol, too, see [`one_name`](Self::one_name).
    fn in_object_at(&self, object: &Type, key: &str) -> Reply<Option<Type>> {
        let key = encode_js_string(key);
        let ask = |checker: &mut tsrs_checker::Checker| {
            if let Some(property) = checker.get_property_of_type_exported(object.it, &key) {
                return Some(checker.get_type_of_symbol_exported(property));
            }
            // For a symbol only `[key: symbol]: number` holds.
            let index = checker.get_applicable_index_info_for_name(object.it, &key)?;
            Some(index.value_type())
        };
        let found = self.ask_about(&object.of, "type in an object", ask)?;
        Ok(found.map(|it| self.type_(it)))
    }

    /// Does the compiler compare what has this name with it? `[id: number]: Cart` holds for `1`, ``[name: `cart${string}`]: Cart``
    /// for `cartOne`, and `[key: symbol]: Cart` for no name that somebody writes.
    pub fn holds_for(&self, index: &Index, name: &str) -> Reply<bool> {
        let key = &index.key_type;
        let is_symbol = name.starts_with(tsrs_ast::INTERNAL_SYMBOL_NAME_PREFIX);
        if is_symbol || key.flags.has(types::ES_SYMBOL) {
            return Ok(is_symbol && key.flags.has(types::ES_SYMBOL));
        }
        if key.flags.has(types::STRING) {
            return Ok(true);
        }
        if key.flags.has(types::NUMBER) {
            return Ok(tsrs_core::jsnum::is_numeric_literal_name(name));
        }
        self.ask_about(&key.of, "pattern of a name", |checker| {
            let name = checker.get_string_literal_type_exported(&encode_js_string(name));
            checker.is_type_assignable_to_exported(name, key.it)
        })
    }

    /// One type for all of these.
    pub fn either(&self, all: &[Type]) -> Reply<Option<Type>> {
        let first = match all {
            [] => return Ok(None),
            [one] => return Ok(Some(one.clone())),
            [first, ..] => first,
        };
        let all: Vec<_> = all.iter().map(|one| one.it).collect();
        let ask = |checker: &mut tsrs_checker::Checker| checker.get_union_type_exported(&all);
        Ok(Some(self.type_(self.ask_about(&first.of, "union", ask)?)))
    }

    /// Can what stands behind `&&`, `||` or `??` come out there, with this value in front of it? In `add || pay` it cannot,
    /// because a function is always there.
    pub fn goes_on(&self, operator: Kind, front: &Type) -> Reply<bool> {
        let wanted = match operator {
            Kind::AMPERSAND_AMPERSAND_TOKEN => TypeFacts::Truthy,
            Kind::BAR_BAR_TOKEN => TypeFacts::Falsy,
            _ => TypeFacts::EQUndefinedOrNull,
        };
        self.ask_about(&front.of, "value in front", |checker| {
            checker.has_type_facts(front.it, wanted)
        })
    }

    /// What the compiler proposes to write at this place.
    ///
    /// # Errors
    /// It fails where it wants to propose names that no file has imported yet.
    pub fn proposed_at(&self, file: &File, position: u32) -> Reply<Vec<Symbol>> {
        let service = Service::new(self.program.loaded.program, &self.compiler.given);
        let file = self.parsed(&file.key)?;
        let found = self
            .compiler
            .ask("proposals", || service.proposed(file, position))?;
        let found = found.map_err(NoAnswer::Failed)?;
        Ok(self.all_symbols(&found))
    }

    /// What is wrong in a file: in its syntax, in its types, what could be better, and, when others get to see its
    /// declarations, what cannot be written there.
    pub fn findings(&self, path: &ProjectPath, is_declared: bool) -> Reply<Vec<Finding>> {
        let file = self.parsed(&self.compiler.key(path))?;
        let program = self.program.loaded.program;
        let context = tsrs_core::Context::background();
        let context = with_checker_lifetime(&context, CheckerLifetime::Diagnostics);
        self.compiler.ask("findings", || {
            let mut found = program.get_syntactic_diagnostics(&context, Some(file));
            found.extend(program.get_semantic_diagnostics(&context, Some(file)));
            found.extend(program.get_suggestion_diagnostics(&context, Some(file)));
            if is_declared {
                found.extend(program.get_declaration_diagnostics(&context, Some(file)));
            }
            self.all_findings(file, found)
        })
    }

    /// Files that should not be in the project, where this one imports them.
    pub fn misplaced(&self, path: &ProjectPath) -> Reply<Vec<Finding>> {
        let file = self.parsed(&self.compiler.key(path))?;
        let program = self.program.loaded.program;
        self.compiler.ask("misplaced", || {
            self.all_findings(file, program.get_include_processor_diagnostics(file))
        })
    }

    /// They name the real config, and not the one that was written for this conversation.
    fn all_findings(&self, file: P<SourceFile>, found: Vec<P<Diagnostic>>) -> Vec<Finding> {
        let found = found.into_iter().map(|one| {
            let mut finding = Finding::new(file, one);
            if let Some(config) = self.program.project.config.as_deref() {
                finding.message.rename(&self.program.path, config);
            }
            finding
        });
        found.collect()
    }

    /// The function that a call calls.
    pub fn called_at(&self, file: &File, node: Node) -> Reply<Option<Signature>> {
        let node = self.node(file, node)?;
        let it = self.ask("call", |checker| {
            checker.get_resolved_signature_exported(node)
        })?;
        Ok(Some(self.signature(it)))
    }

    /// The functions as which a value of this type can be called, or with `new`.
    pub fn signatures(&self, of: &Type, with_new: bool) -> Reply<Vec<Signature>> {
        let kind = match with_new {
            true => SignatureKind::Construct,
            false => SignatureKind::Call,
        };
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_signatures_of_type_exported(of.it, kind)
        };
        let found = self.ask_about(&of.of, "signatures", ask)?.iter();
        Ok(found.map(|it| self.signature(*it)).collect())
    }

    /// These forms in the order in which the compiler tries them. One for a certain text comes before all others, and what the last
    /// declaration of an interface says before what stands in the ones above it.
    pub fn tried(&self, forms: Vec<Signature>) -> Reply<Vec<Signature>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            let placed = forms.into_iter().map(|form| {
                let declared = form.it.declaration();
                let symbol =
                    declared.and_then(|one| checker.get_symbol_of_declaration_exported(one));
                (symbol, declared.and_then(|one| one.parent()), form)
            });
            Vec::from_iter(placed)
        };
        let forms = self.ask("the order of forms", ask)?;
        let parts = forms.chunk_by(|one, other| one.0 == other.0);
        let parts = parts.flat_map(|part| part.chunk_by(|one, other| one.1 == other.1).rev());
        let mut found: Vec<_> = parts.flatten().map(|(_, _, form)| form.clone()).collect();
        let of_text = SignatureFlags::HasLiteralTypes;
        found.sort_by_key(|form| !form.it.flags().intersects(of_text));
        Ok(found)
    }

    /// The type that a function finds in what it is given: `Text` for `node is Text`.
    pub fn tested(&self, by: &Signature) -> Reply<Option<Type>> {
        let found = self.ask_about(&by.of, "guard", |checker| {
            checker.get_type_predicate_of_signature_exported(by.it)
        })?;
        let found = found.and_then(|found| found.type_());
        Ok(found.map(|it| self.type_(it)))
    }

    /// The type that a class or another type declares.
    pub fn declared(&self, by: &Symbol) -> Reply<Option<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_declared_type_of_symbol_exported(by.it)
        };
        Ok(Some(self.type_(self.ask_about(
            &by.of,
            "declared type",
            ask,
        )?)))
    }

    /// The property with this name. A module can only hand it on, with `export { total } from "./cart"`. Then this
    /// is what it leads to, or that line as long as nobody knows more.
    pub fn property(&self, of: &Type, name: &str) -> Reply<Option<Symbol>> {
        let found = self.passed(of, name)?;
        let target = match &found {
            Some(found) if found.flags.has(symbols::ALIAS) => self.aliased(found)?,
            _ => None,
        };
        let target = target.filter(|target| !target.declarations.is_empty());
        Ok(target.or(found))
    }

    /// The same, but with the line of a module that hands it on.
    pub fn passed(&self, of: &Type, name: &str) -> Reply<Option<Symbol>> {
        let name = encode_js_string(name);
        let found = self.ask_about(&of.of, "property", |checker| {
            checker.get_property_of_type_exported(of.it, &name)
        })?;
        Ok(found.map(|symbol| self.symbol(symbol)))
    }

    /// All properties of a type. A union has those that all of its parts have.
    pub fn properties(&self, of: &Type) -> Reply<Vec<Symbol>> {
        Ok(self.all_symbols(self.members(of)?))
    }

    /// Has it any property of its own? `{}` and `object` have none.
    pub fn has_properties(&self, of: &Type) -> Reply<bool> {
        Ok(!self.members(of)?.is_empty())
    }

    fn members(&self, of: &Type) -> Reply<&'static [P<tsrs_ast::Symbol>]> {
        self.ask_about(&of.of, "properties", |checker| {
            checker.get_properties_of_type_exported(of.it)
        })
    }

    /// Is this the type of one name, like `"total"`?
    pub fn is_name(&self, of: &Type) -> bool {
        tsrs_checker::is_type_usable_as_property_name_exported(of.it)
    }

    /// This name, as in [`Symbol::name`]. `[Kind.Cart]` stands for `cart`.
    pub fn one_name(&self, of: &Type) -> Option<String> {
        let name = || tsrs_checker::get_property_name_from_type_exported(of.it);
        self.is_name(of)
            .then(|| js_string_for_json(&name()).into_owned())
    }

    /// The property that such a name means.
    pub fn property_by(&self, of: &Type, name: &Type) -> Reply<Option<Symbol>> {
        let name = tsrs_checker::get_property_name_from_type_exported(name.it);
        let found = self.ask_about(&of.of, "property", |checker| {
            checker.get_property_of_type_exported(of.it, &name)
        })?;
        Ok(found.map(|symbol| self.symbol(symbol)))
    }

    /// The shop and the key in `Shop[K]`, as long as only a call says what they are.
    pub fn indexed(&self, of: &Type) -> Option<[Type; 2]> {
        let is_indexed = of.it.flags().intersects(TypeFlags::IndexedAccess);
        let both = is_indexed.then(|| of.it.as_indexed_access_type())?;
        Some([both.object_type()?, both.index_type()?].map(|it| self.type_(it)))
    }

    /// The type `any`, for the program of this one.
    pub fn any(&self, of: &Type) -> Reply<Type> {
        let any = self.ask_about(&of.of, "any", |checker| checker.get_any_type())?;
        Ok(self.type_(any))
    }

    /// The type `number`, for the program of this one.
    pub fn number(&self, of: &Type) -> Reply<Type> {
        let number = self.ask_about(&of.of, "number", |checker| checker.get_number_type())?;
        Ok(self.type_(number))
    }

    /// What `Shop["cart"]` is, or `Shop["cart" | "gift"]`. Nothing when the shop has no such thing.
    pub fn access(&self, of: &Type, key: &Type) -> Reply<Option<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            let (flags, alias) = (AccessFlags::None, AliasArg::None);
            checker.get_indexed_access_type_or_undefined(of.it, key.it, flags, None, alias)
        };
        let found = self.ask_about(&of.of, "a key", ask)?;
        Ok(found.map(|it| self.type_(it)))
    }

    /// The parts of a condition: what it asks about, what that has to fit, what comes out then, and what comes out otherwise.
    pub fn condition(&self, of: &Type) -> Reply<Option<[Type; 4]>> {
        let one = self.is_undecided(of).then(|| of.it.as_conditional_type());
        let both = one.and_then(|one| one.check_type().zip(one.extends_type()));
        let Some((asked, fitting)) = both else {
            return Ok(None);
        };
        let [then, otherwise] = self.ask_about(&of.of, "a condition", |checker| {
            let then = checker.get_true_type_of_conditional_type(of.it);
            [then, checker.get_false_type_of_conditional_type(of.it)]
        })?;
        Ok(Some(
            [asked, fitting, then, otherwise].map(|it| self.type_(it)),
        ))
    }

    /// What stands in a type that somebody else has to complete, like the `T` in `<K extends keyof T>(key: K) => T[K]` and in
    /// `<S extends T>(one: S) => void`.
    pub fn waiting(&self, of: &Type) -> Reply<Vec<Type>> {
        if let Some([first, _]) = self.indexed(of).or_else(|| self.behind_condition(of)) {
            return Ok(vec![first]);
        }
        if of.flags.has(types::TYPE_PARAMETER) {
            return Ok(Vec::from_iter(self.at_least(of)?));
        }
        if let Some(parts) = self.condition(of)? {
            return Ok(parts.into());
        }
        Ok(Vec::from_iter(self.mapped(of)?.map(|of| of.each)))
    }

    /// The `S` of `keyof S`, as long as only a call says what it is.
    pub fn named_by(&self, of: &Type) -> Option<Type> {
        let is_named = of.it.flags().intersects(TypeFlags::Index);
        let it = is_named.then(|| of.it.as_index_type().target())??;
        Some(self.type_(it))
    }

    /// See [`Mapped`]. Nothing for a type that is complete already.
    pub fn mapped(&self, of: &Type) -> Reply<Option<Mapped>> {
        let found = self.ask_about(&of.of, "a mapped type", |checker| {
            if !checker.is_generic_mapped_type(of.it) {
                return None;
            }
            MappedType::resolve_components(checker, of.it);
            let mapped = of.it.as_mapped_type();
            let (names, each) = (mapped.constraint_type()?, mapped.template_type()?);
            Some(([mapped.type_parameter()?, names, each], mapped.name_type()))
        })?;
        Ok(found.map(|(parts, renamed)| {
            let [own, names, each] = parts.map(|it| self.type_(it));
            let renamed = renamed.map(|it| self.type_(it));
            Mapped {
                own,
                names,
                each,
                renamed,
            }
        }))
    }

    /// The type `S` where a condition stands around it, as in `S extends Shop ? S["cart"] : never`, and what that says about
    /// it.
    pub fn behind_condition(&self, of: &Type) -> Option<[Type; 2]> {
        let is_behind = of.it.flags().intersects(TypeFlags::Substitution);
        let both = is_behind.then(|| of.it.as_substitution_type())?;
        Some([both.base_type()?, both.subst_constraint()?].map(|it| self.type_(it)))
    }

    /// Does a type parameter still decide which of two types it is, as in `ReturnType<T>`?
    pub fn is_undecided(&self, of: &Type) -> bool {
        of.it.flags().intersects(TypeFlags::Conditional)
    }

    pub fn indexes(&self, of: &Type) -> Reply<Vec<Index>> {
        let ask =
            |checker: &mut tsrs_checker::Checker| checker.get_index_infos_of_type_exported(of.it);
        let found = self
            .ask_about(&of.of, "indexes", ask)?
            .iter()
            .map(|index| Index {
                key_type: self.type_(index.key_type()),
                value_type: self.type_(index.value_type()),
                declaration: index.declaration().and_then(|node| self.handle(node)),
            });
        Ok(found.collect())
    }

    /// The parts of a union or an intersection.
    pub fn parts(&self, of: &Type) -> Reply<Vec<Type>> {
        let has_parts = TypeFlags::UnionOrIntersection | TypeFlags::TemplateLiteral;
        match of.it.flags().intersects(has_parts) {
            true => Ok(self.all_types(of.it.types())),
            false => Err(NoAnswer::Failed("the type has no parts".to_owned())),
        }
    }

    /// What `look` finds in a type. Where it finds nothing in a union it looks at the parts. There can be
    /// hundreds, so all of them are asked at once.
    pub fn each<T>(&self, of: &Type, look: impl Fn(&Type) -> Reply<Option<T>>) -> Reply<Vec<T>> {
        let (mut found, mut layer) = (Vec::new(), vec![of.clone()]);
        while !layer.is_empty() {
            let looked: Vec<_> = layer.iter().map(&look).collect();
            let mut next = Vec::new();
            for (part, looked) in layer.iter().zip(looked) {
                match looked? {
                    Some(one) => found.push(one),
                    None if part.flags.has(types::UNION) => next.extend(self.parts(part)?),
                    None => {}
                }
            }
            layer = next;
        }
        Ok(found)
    }

    /// The cart in `Promise<Cart>`. There is none in `keyof T` and `Uppercase<T>`: their values are only names.
    pub fn arguments(&self, of: &Type) -> Reply<Vec<Type>> {
        if of.target().is_none() || of.it.try_as_type_reference().is_none() {
            return Ok(Vec::new());
        }
        let ask = |checker: &mut tsrs_checker::Checker| checker.get_type_arguments_exported(of.it);
        Ok(self.all_types(self.ask_about(&of.of, "arguments", ask)?))
    }

    /// Is it `Cart[]`? A tuple is none.
    pub fn is_list(&self, of: &Type) -> Reply<bool> {
        self.ask_about(&of.of, "a list", |checker| {
            checker.is_array_type_exported(of.it)
        })
    }

    /// The types of all that stands in `[Cart, string]`, when it has nothing like `...Cart[]`. None for everything else.
    pub fn each_place(&self, of: &Type) -> Reply<Option<Vec<Type>>> {
        let list = of.target().filter(|_| of.is_tuple());
        let list = list.map(|list| list.as_tuple_type().combined_flags());
        match list.is_some_and(|list| !list.intersects(ElementFlags::Variable)) {
            true => self.arguments(of).map(Some),
            false => Ok(None),
        }
    }

    /// The type parameters for which these arguments stand.
    pub fn written_for(&self, of: &Type) -> Vec<Type> {
        let written = of
            .target()
            .and_then(|target| target.try_as_interface_type());
        written.map_or(Vec::new(), |written| {
            self.all_types(written.type_parameters())
        })
    }

    /// The type parameters of a class, an interface or another name for a type.
    pub fn parameters_of(&self, of: &Symbol) -> Reply<Vec<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_local_type_parameters_of_class_or_interface_or_type_alias_exported(of.it)
        };
        Ok(self.all_types(&self.ask_about(&of.of, "type parameters", ask)?))
    }

    /// The type parameters of a function, and what the compiler has put in their place for a call.
    pub fn filled_in(&self, of: &Signature) -> Reply<[Vec<Type>; 2]> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_type_arguments_for_resolved_signature(of.it)
        };
        let given = self.ask_about(&of.of, "type arguments", ask)?;
        Ok([self.type_parameters(of), self.all_types(&given)])
    }

    /// The type parameters of a function, as somebody has written it.
    pub fn type_parameters(&self, of: &Signature) -> Vec<Type> {
        let written = of.it.target().unwrap_or(of.it);
        self.all_types(written.type_parameters())
    }

    /// The same for the function as it is here. For each `T` of a `type Reads<T> = <K extends keyof T>(key: K) => Reads<T[K]>` the
    /// compiler makes another `K`.
    pub fn own_parameters(&self, of: &Signature) -> Vec<Type> {
        self.all_types(of.it.type_parameters())
    }

    /// What comes back from a function.
    pub fn result(&self, of: &Signature) -> Reply<Option<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_return_type_of_signature_exported(of.it)
        };
        Ok(Some(self.type_(self.ask_about(&of.of, "result", ask)?)))
    }

    /// The cart in `(one: unknown) => one is Cart`.
    pub fn predicate(&self, of: &Signature) -> Reply<Option<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_type_predicate_of_signature_exported(of.it)
        };
        let found = self.ask_about(&of.of, "predicate", ask)?;
        Ok(found.and_then(|one| one.type_()).map(|it| self.type_(it)))
    }

    /// The type of a value that is handed on. Where an object has just been written, the compiler minds a key that the
    /// expected type does not have, and afterwards it does not.
    pub fn widened(&self, of: &Type) -> Reply<Type> {
        let ask = |checker: &mut tsrs_checker::Checker| checker.get_widened_type_exported(of.it);
        Ok(self.type_(self.ask_about(&of.of, "widened type", ask)?))
    }

    /// Does the first type go with the other one?
    pub fn is_assignable(&self, one: &Type, other: &Type) -> Reply<bool> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.is_type_assignable_to_exported(one.it, other.it)
        };
        match Rc::ptr_eq(&one.of, &other.of) {
            true => self.ask_about(&one.of, "comparison", ask),
            false => Err(NoAnswer::Failed(
                "the types belong to two projects".to_owned(),
            )),
        }
    }

    pub fn type_of(&self, symbol: &Symbol) -> Reply<Option<Type>> {
        let ask =
            |checker: &mut tsrs_checker::Checker| checker.get_type_of_symbol_exported(symbol.it);
        Ok(Some(self.type_(self.ask_about(
            &symbol.of,
            "type of a name",
            ask,
        )?)))
    }

    /// The class, the interface or the object that a type comes from.
    pub fn symbol_of(&self, of: &Type) -> Reply<Option<Symbol>> {
        Ok(of.it.symbol().map(|symbol| self.symbol(symbol)))
    }

    /// Where somebody has written a type without a name just like that. Nothing when something was put into it.
    pub fn written_as(&self, of: &Type) -> Reply<Vec<Handle>> {
        let is_filled_in = of.it.object_flags().intersects(ObjectFlags::Instantiated);
        let symbol = self.symbol_of(of)?;
        let symbol = symbol.filter(|_| !is_filled_in && !of.is_named());
        Ok(symbol.map_or(Vec::new(), |symbol| symbol.declarations))
    }

    /// The name that somebody gave to a type, with `type Cart = …`.
    pub fn alias_of(&self, of: &Type) -> Reply<Option<Symbol>> {
        Ok(of.alias().map(|symbol| self.symbol(symbol)))
    }

    /// The name by which the compiler sorts a type. `{ total: number }` and `typeof cart` have none.
    pub fn name_of(&self, of: &Type) -> Reply<Option<String>> {
        let named = match of.alias().is_some() {
            true => self.alias_of(of)?,
            false if of.is_named() => self.symbol_of(of)?,
            false => None,
        };
        Ok(named.map(|named| named.name))
    }

    /// How the compiler writes a type.
    #[cfg(test)]
    pub fn written(&self, of: &Type) -> Reply<String> {
        self.ask_about(&of.of, "text of a type", |checker| {
            checker.type_to_string_exported(of.it)
        })
    }

    /// What an interface or a class extends.
    pub fn bases(&self, of: &Type) -> Reply<Vec<Type>> {
        let written = of.target().unwrap_or(of.it);
        let ask = |checker: &mut tsrs_checker::Checker| checker.get_base_types_exported(written);
        Ok(self.all_types(self.ask_about(&of.of, "bases", ask)?))
    }

    /// What stands behind that name, as for `Record<string, Cart>`.
    pub fn alias_arguments(&self, of: &Type) -> Reply<Vec<Type>> {
        let alias = of.it.alias();
        Ok(alias.map_or(Vec::new(), |alias| self.all_types(alias.type_arguments())))
    }

    /// The same for each type parameter, also when nobody gives anything for it: the cart in `type Usual<T = Cart> = …`.
    pub fn in_brackets(&self, of: &Type) -> Reply<Vec<Type>> {
        let alias = of.it.alias();
        let Some((alias, symbol)) = alias.and_then(|alias| Some((alias, alias.symbol()?))) else {
            return Ok(Vec::new());
        };
        let ask = |checker: &mut tsrs_checker::Checker| {
            let written = checker
                .get_local_type_parameters_of_class_or_interface_or_type_alias_exported(symbol);
            let given = alias.type_arguments();
            checker.fill_missing_type_arguments_exported(given, &written, 0, false)
        };
        Ok(self.all_types(&self.ask_about(&of.of, "type arguments", ask)?))
    }

    /// What `T extends Action` says about `T`.
    pub fn constraint(&self, of: &Type) -> Reply<Option<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_constraint_of_type_parameter_exported(of.it)
        };
        Ok(self
            .ask_about(&of.of, "constraint", ask)?
            .map(|it| self.type_(it)))
    }

    /// What stands for a type parameter when nobody gives anything for it: `T = Cart`.
    pub fn default_of(&self, of: &Type) -> Reply<Option<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_default_from_type_parameter_exported(of.it)
        };
        Ok(self
            .ask_about(&of.of, "default", ask)?
            .map(|it| self.type_(it)))
    }

    /// What a type has at least that only a call makes complete: `Shop[K]`, `[...T]`, `T` in `T extends Cart`. There is
    /// none for a type that is complete already.
    pub fn at_least(&self, of: &Type) -> Reply<Option<Type>> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_base_constraint_of_type_exported(of.it)
        };
        Ok(self
            .ask_about(&of.of, "constraint", ask)?
            .map(|it| self.type_(it)))
    }

    /// What a function takes.
    pub fn parameters(&self, of: &Signature) -> Reply<Vec<Symbol>> {
        Ok(self.all_symbols(of.it.parameters()))
    }

    /// The parameters as the function was written, before a call put types into it.
    pub fn written_parameters(&self, of: &Signature) -> Reply<Vec<Symbol>> {
        let written = of.it.target().unwrap_or(of.it);
        Ok(self.all_symbols(written.parameters()))
    }

    /// What a function takes at this place, also behind `...carts: Cart[]` or `...all: [string, Cart]`. It is `any` where
    /// the function takes nothing.
    pub fn taken_at(&self, of: &Signature, place: usize) -> Reply<Type> {
        let ask = |checker: &mut tsrs_checker::Checker| {
            checker.get_type_at_position_exported(of.it, place)
        };
        Ok(self.type_(self.ask_about(&of.of, "a parameter", ask)?))
    }

    /// So many values a function needs at least: two for `...all: [string, Cart]`. The compiler does not count what one of several
    /// lists needs, nor what stands behind any number of values.
    pub fn needs(&self, of: &Signature) -> Reply<usize> {
        let parameters = self.parameters(of)?;
        let last = parameters.last().filter(|_| of.has_rest());
        let rest = last.map_or(Ok(None), |last| self.type_of(last))?;
        let mut needs = match rest.map_or(0, |rest| rest.size().begin) {
            0 => of.it.min_argument_count(),
            begin => parameters.len() - 1 + begin,
        };
        while needs > 0 {
            let last = self.something(&self.taken_at(of, needs - 1)?)?;
            if !last.iter().any(Type::is_void) {
                break;
            }
            needs -= 1;
        }
        Ok(needs)
    }

    /// The `this` that a function takes.
    pub fn this(&self, of: &Signature) -> Reply<Option<Type>> {
        let this = self.all_symbols(of.it.this_parameter().as_slice()).pop();
        this.map_or(Ok(None), |this| self.type_of(&this))
    }

    /// Everything that the compiler's own search finds for the name at a node.
    pub fn references(&self, file: &File, node: Node, position: u32) -> Reply<Vec<Handle>> {
        let found = self.searched(file, node, position)?.into_iter();
        let found = found.flat_map(|meaning| meaning.references);
        Ok(found.filter_map(|node| self.handle(node)).collect())
    }

    /// One declaration of each thing that the name at a node means, by that search.
    pub fn meant(&self, file: &File, node: Node) -> Reply<Vec<Handle>> {
        let found = self.searched(file, node, node.end() - 1)?.into_iter();
        let found = found.filter_map(|meaning| self.handle(meaning.declared));
        Ok(found.collect())
    }

    fn searched(&self, file: &File, node: Node, position: u32) -> Reply<Vec<Meaning>> {
        let node = self.node(file, node)?;
        let service = Service::new(self.program.loaded.program, &self.compiler.given);
        self.compiler
            .ask("search", || service.referenced(node, position))
    }

    /// An absolute path as it is in a [`Handle`].
    pub fn key(&self, path: &str) -> String {
        self.compiler.key_of(path)
    }

    /// Is the file with this key a part of the library, as the compiler has it?
    pub fn is_library(&self, key: &str) -> bool {
        is_below(key, &self.compiler.library)
    }

    /// Is it one of the small library that takes its place?
    pub fn is_small_library(&self, key: &str) -> bool {
        LIBRARY.iter().any(|(file, _)| name(key) == *file)
    }

    /// Is it one of either?
    pub fn is_built_in(&self, key: &str) -> bool {
        self.is_library(key) || self.is_small_library(key)
    }

    /// Does the file with this key only stand in for a part of the library?
    pub fn stands_in(&self, key: &str) -> bool {
        name(key) == STAND_INS
    }

    /// The absolute path of a file as it is written on the disk. For one of a package that nobody named it is
    /// the key.
    pub fn full(&self, file: &File) -> String {
        match (&file.path, self.compiler.outside.get(&file.key)) {
            (Some(path), _) => self.compiler.disk.full(path),
            (None, Some(path)) => path.clone(),
            (None, None) => file.key.clone(),
        }
    }

    /// The same with the spelling of the disk, also for a file that only the compiler has found.
    pub fn spelled(&self, file: &File) -> Reply<String> {
        let full = self.full(file);
        if self.compiler.exact || file.path.is_some() || full != file.key {
            return Ok(full);
        }
        let mut names = self.names()?.into_iter();
        let name = names.find(|name| self.key(name) == full);
        Ok(name.unwrap_or(full))
    }

    /// The file of the repository with this key.
    pub fn path(&self, key: &str) -> Option<&'c ProjectPath> {
        self.compiler.path(key)
    }

    /// Is this a file of the repository that a program has made? Git ignores it then. Only those with nothing but
    /// declarations are listed all the same; the compiler has found all others by itself.
    pub fn is_made(&self, key: &str) -> bool {
        let disk = self.compiler.disk;
        if let Some(path) = self.path(key) {
            return disk.is_ignored(path) || !disk.is_listed(path);
        }
        let is_ours = !is_installed(key) && !self.is_library(key);
        is_ours && is_below(key, &self.key(disk.root()))
    }

    /// The text of a file, as the compiler has got it. One that nobody can read counts as empty.
    pub fn text(&self, file: &ProjectPath) -> Arc<SourceText> {
        let text = self.compiler.context.read(file);
        text.unwrap_or_else(|_| Arc::new(SourceText::new("")))
    }

    /// The paths of all files that the project has by now.
    pub fn names(&self) -> Reply<Vec<String>> {
        let files = self.program.loaded.files().into_iter();
        Ok(files.map(|file| file.file_name().to_owned()).collect())
    }

    /// Does the project have the file with this absolute path?
    pub fn has(&self, path: &str) -> Reply<bool> {
        let project = self.project();
        let file = self.compiler.disk.inside(path);
        let files = || project.files.iter().chain(&project.others);
        if project.outside.contains(path)
            || file.is_some_and(|file| files().any(|one| *one == file))
        {
            return Ok(true);
        }
        if self.program.level < Level::Small {
            return Ok(false);
        }
        // From there on the compiler finds files by itself.
        Ok(self.files_before(&self.key(path)).is_some())
    }

    /// Has the compiler come to the file with this absolute path? One that it leaves out for another copy counts, too.
    pub fn knows(&self, path: &str) -> bool {
        let path = Path::new(self.key(path));
        let demand = self.project().demand.as_ref();
        match demand.and_then(|demand| demand.rest.as_ref()) {
            Some(rest) => rest.files.contains_key(&path),
            None => {
                let program = self.program.loaded.program;
                program.get_source_file_by_path(&path).is_some()
            }
        }
    }

    /// So many files the compiler has read before the one with this key. Nothing for one that it does not have, or that was not
    /// there from the beginning.
    pub fn files_before(&self, key: &str) -> Option<usize> {
        let files = self.program.files.get_or_init(|| {
            let files = self.program.loaded.program.get_source_files().iter();
            let keys = files.map(|file| self.key(file.file_name()));
            keys.zip(0..).collect()
        });
        files.get(key).copied()
    }

    /// Does the project have this file of the repository?
    pub fn has_own(&self, file: &ProjectPath) -> Reply<bool> {
        self.has(&self.compiler.disk.full(file))
    }

    /// The tree of a file of the project.
    pub fn file(&self, path: &ProjectPath) -> Reply<Rc<File>> {
        self.file_by(&self.compiler.key(path))
    }

    /// The tree of the file with this key.
    pub fn file_by(&self, key: &str) -> Reply<Rc<File>> {
        let parsed = self.parsed(key)?;
        let mut files = self.compiler.files.borrow_mut();
        if let Some(known) = files.get(&parsed) {
            return Ok(known.clone());
        }
        let own = self.program.loaded.parsed(parsed);
        let own = own.ok_or_else(|| NoAnswer::Failed(format!("{key} has no tree")))?;
        let file = File::new(own, self.compiler.paths.get(key).cloned());
        files.insert(parsed, file.clone());
        Ok(file)
    }
}

/// How the compiler writes the path of a file. When the disk does not care about upper and lower case it is in
/// lower case.
pub fn key_of(path: &str, exact: bool) -> String {
    if exact {
        return path.to_owned();
    }
    if path.is_ascii() {
        return path.to_ascii_lowercase();
    }
    let one = |sign: char| {
        let mut lower = sign.to_lowercase();
        match (lower.next(), lower.next()) {
            (Some(lower), None) => lower,
            // Only `İ` has a longer one, and the compiler leaves it as it is.
            _ => sign,
        }
    };
    path.chars().map(one).collect()
}

#[cfg(test)]
mod tests {
    use oma_code_core::Limits;
    use oma_code_core::testing::Project as Folder;

    use super::*;
    use crate::pinned::Part;
    use crate::testing::{self, tree};

    fn path(text: &str) -> ProjectPath {
        ProjectPath::new(text).unwrap()
    }

    #[test]
    fn a_node_of_another_tree_of_the_same_file() {
        let text = "/** says it */\nconst cart = { total: 1, of: [() => 2, 'a'] };\nexport default cart?.total;\n";
        let (own, other) = (
            testing::file("/shop/a.ts", text),
            testing::file("/shop/a.ts", text),
        );
        let all = |file: &Rc<File>| {
            let nodes = file.tree.root().below();
            nodes
                .map(|node| Handle::new(file, node))
                .collect::<Vec<_>>()
        };
        assert!(all(&own).len() > 20);
        for (here, there) in all(&own).iter().zip(&all(&other)) {
            assert_ne!(here.at(), there.at(), "{here:?}");
            assert_eq!(here, there);
            assert_eq!(own.node(there), own.node(here), "{here:?}");
        }
        let nothing = Handle::new(&other, other.tree.node(None));
        assert!(own.node(&nothing).is_missing());
    }

    #[test]
    fn a_type_only_counts_in_its_own_project() {
        let folder = Folder::new(&[("a.ts", "export const cart = { total: 1 };")]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let project = Project {
            files: BTreeSet::from([path("a.ts")]),
            ..Project::default()
        };
        let projects = vec![project.clone(), project];
        compiler.load(Level::Files, projects).unwrap();
        let [one, other] = compiler.programs() else {
            panic!("there are two");
        };
        let (one, other) = (Checker::new(&compiler, one), Checker::new(&compiler, other));
        let cart = one.find(|| {
            let file = one.file(&path("a.ts"))?;
            let name = file.tree.name_at(17);
            one.type_at(&file, name)
        });
        let cart = cart.unwrap().unwrap().unwrap();
        let total = |checker: Checker| checker.find(|| checker.property(&cart, "total")).unwrap();
        assert!(total(one).unwrap().is_some());
        assert!(total(other).unwrap_err().contains("another project"));
        let both = other.find(|| other.is_assignable(&cart, &cart)).unwrap();
        assert!(both.unwrap_err().contains("another project"));
    }

    /// Each of the objects asks for the type of the list, and for that the compiler makes the types of all of them.
    #[test]
    fn the_type_of_a_list_is_made_once() {
        let folder = Folder::new(&[("a.ts", "[{ total: 1 }, { total: 2 }];")]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        compiler.load_only(&path("a.ts")).unwrap();
        let checker = Checker::new(&compiler, &compiler.programs()[0]);
        let both = checker.find(|| {
            let file = checker.file(&path("a.ts"))?;
            let mut nodes = file.tree.root().below();
            let list = nodes.find(|node| node.kind() == Kind::ARRAY_LITERAL_EXPRESSION);
            let types = list.map(|list| [0, 1].map(|_| checker.type_at(&file, list)));
            let [one, other] = types.unwrap();
            Ok((one?, other?))
        });
        let (one, other) = both.unwrap().unwrap();
        assert!(one.is_some());
        assert_eq!(one, other);
    }

    /// All projects of a question share the text that can be there at once, except for those with many places.
    #[test]
    fn projects_that_are_there_at_once() {
        let text = "export const total = 1;";
        let folder = Folder::new(&[("a.ts", text), ("b.ts", text), ("c.ts", text)]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let (a, b, both) = (&["a.ts"][..], &["b.ts"][..], &["a.ts", "b.ts"][..]);
        // So many of these files can be there at once. The last number says how many can still be behind these projects.
        for (many, projects, left) in [
            (0, &[(a, 0, false), (a, 9, false)][..], 0),
            (
                1,
                &[
                    (a, 0, true),
                    (b, 0, false),
                    (b, 9, true),
                    (both, 9, false),
                    (b, 9, true),
                ],
                0,
            ),
            (
                2,
                &[(a, 0, true), (b, 0, true), (b, 0, false), (both, 9, true)],
                0,
            ),
            (3, &[(a, 0, true), (both, 9, true), (a, 0, true)], 1),
            // One that is too large takes the rest, because others mostly have the same packages.
            (1, &[(both, 0, false), (a, 0, false), (a, 9, true)], 0),
        ] {
            let mut compiler = Compiler::start(&context, &disk).unwrap();
            compiler.at_once = many * text.len();
            for (number, &(files, places, is_there)) in projects.iter().enumerate() {
                let project = Project {
                    files: files.iter().map(|file| path(file)).collect(),
                    places,
                    ..Project::default()
                };
                let late = compiler.load(Level::Late, vec![project.clone()]);
                assert!(late.unwrap());
                let found = compiler.load(Level::Small, vec![project]).unwrap();
                assert_eq!(found, is_there, "{many}: {number}");
            }
            let rest = compiler.room(&Project::default());
            assert_eq!(rest, left * text.len(), "{many}");
        }
    }

    /// Somebody can ask for its errors in another way then.
    #[test]
    fn a_project_with_too_much_text_for_its_errors() {
        let text = "export const total = 1;";
        let folder = Folder::new(&[("a.ts", text)]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        for (has_limit, at_once, is_there) in [
            (true, text.len() - 1, false),
            (true, text.len(), true),
            (false, 0, true),
        ] {
            compiler.at_once = at_once;
            let project = Project {
                files: [path("a.ts")].into(),
                has_limit,
                ..Project::default()
            };
            let found = compiler.load(Level::Errors, vec![project]).unwrap();
            assert_eq!(found, is_there, "{has_limit} {at_once}");
        }
    }

    /// Where the compiler does not find what a config extends, it is told all options of that one. Some hold for every question
    /// all the same, but what is wrong in a file depends on those of the project.
    #[test]
    fn what_the_compiler_is_told_for_every_question() {
        let folder = Folder::new(&[("a.ts", "export const total = 1;")]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let says =
            json!({"allowJs": false, "composite": true, "skipLibCheck": false, "strict": true});
        for level in [Level::Files, Level::Late, Level::Everything, Level::Errors] {
            let project = Project {
                files: [path("a.ts")].into(),
                options: says.as_object().unwrap().clone().into(),
                ..Project::default()
            };
            compiler.load(level, vec![project]).unwrap();
            let options = compiler.programs()[0].loaded.program.options();
            let is_own = level == Level::Errors;
            assert_eq!(options.allow_js.is_false(), is_own, "{level:?}");
            assert_eq!(options.composite.is_true(), is_own, "{level:?}");
            assert_eq!(options.skip_lib_check.is_false(), is_own, "{level:?}");
            assert!(options.strict.is_true(), "{level:?}");
        }
    }

    /// When the small library has fewer forms of a function than the real one, or one without its guard
    /// (`value is S`), the compiler takes another form and does not say so.
    #[test]
    fn the_small_library_has_every_form() {
        let mut probe = String::from("export {};\n");
        let mut names = Vec::new();
        let mut places = Vec::new();
        for (_, text) in LIBRARY {
            let tree = tree("a.d.ts", text);
            for member in tree.root().below() {
                let owner = member.parent();
                let is_named = [Kind::METHOD_SIGNATURE, Kind::PROPERTY_SIGNATURE];
                let is_made = member.kind() == Kind::CONSTRUCT_SIGNATURE;
                let (of, name) = (owner.child(Part::Name), member.child(Part::Name));
                if !(is_named.contains(&member.kind()) || is_made) || of.is_missing() {
                    continue;
                }
                let (of, name) = (of.text(), name.text());
                let types = owner
                    .below()
                    .filter(|node| node.kind() == Kind::TYPE_PARAMETER && node.parent() == owner);
                let types = vec!["any"; types.count()].join(", ");
                let types = if types.is_empty() {
                    types
                } else {
                    format!("<{types}>")
                };
                let number = names.len();
                probe += &format!("declare const a{number}: {of}{types}; ");
                // `new Promise(…)` has no name of its own: then the value itself is asked for.
                let (before, asked) = match is_made {
                    true => (String::new(), format!("a{number}")),
                    false => (format!("a{number}."), name.to_string()),
                };
                probe += &before;
                let begin = u32::try_from(probe.len()).unwrap();
                places.push(begin..begin + u32::try_from(asked.len()).unwrap());
                probe += &format!("{asked};\n");
                names.push(format!("{of}/{}", if is_made { "new" } else { &name }));
            }
        }
        let folder = Folder::new(&[("a.ts", &probe)]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let mut forms = |level, options: Value| {
            let project = Project {
                files: BTreeSet::from([path("a.ts")]),
                options: options.as_object().unwrap().clone().into(),
                ..Project::default()
            };
            compiler.load(level, vec![project]).unwrap();
            let checker = Checker::new(&compiler, &compiler.programs()[0]);
            let places = BTreeMap::from([(path("a.ts"), places.clone())]);
            let found = checker.symbols_at(&places).unwrap().remove(0).unwrap();
            let count = |symbol: &Option<Symbol>| {
                let symbol = symbol.as_ref();
                let forms = symbol.map_or(&[][..], |symbol| &symbol.declarations);
                if let Some(value) =
                    symbol.filter(|_| forms[0].kind() == Kind::VARIABLE_DECLARATION)
                {
                    let type_ = checker.type_of(value)?.unwrap();
                    return Ok((checker.signatures(&type_, true)?.len(), 0));
                }
                let mut guards = 0;
                for form in forms {
                    let file = checker.file_by(form.file())?;
                    let node = file.node(form);
                    let text = file.tree.root().text();
                    // Not the comment in front of it.
                    let begin = node.child(Part::Name).end();
                    let text = &text[begin as usize..node.end() as usize];
                    guards += usize::from(text.contains(" is "));
                }
                Ok((forms.len(), guards))
            };
            let found = compiler.decide(&found, count).unwrap();
            found.into_iter().map(Result::unwrap).collect::<Vec<_>>()
        };
        let small = forms(Level::Files, json!({}));
        let real = forms(Level::Everything, json!({ "lib": ["esnext"] }));
        let all = names.iter().zip(small.iter().zip(&real));
        for (name, (small, real)) in all {
            // The other form takes an `Iterable`, which is no name of the small library. Such a call has the
            // type `unknown` there, and then the question goes on. And whatever makes a date or an error, the same comes out.
            let known = [
                "PromiseConstructor/all",
                "DateConstructor/new",
                "ErrorConstructor/new",
            ];
            let less = usize::from(known.contains(&&**name));
            assert_eq!(
                (small.0 + less, small.1),
                *real,
                "forms and guards of {name}"
            );
        }
    }

    /// The compiler gets every text as the question has read it.
    #[test]
    fn a_file_that_changes_during_the_question() {
        let text = "export const total: string = 1;";
        let folder = Folder::new(&[("a.ts", text)]);
        let context = folder.context();
        context.read(&path("a.ts")).unwrap();
        folder.write("a.ts", &format!("\n\n{text}"));
        let disk = Disk::new(&context);
        let compiler = Compiler::start(&context, &disk).unwrap();
        let file = compiler.tree_of(&path("a.ts")).unwrap();
        assert_eq!(file.tree.root().text(), text);
        drop(compiler);

        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let project = Project {
            files: BTreeSet::from([path("a.ts")]),
            ..Project::default()
        };
        compiler.load(Level::Errors, vec![project]).unwrap();
        let checker = Checker::new(&compiler, &compiler.programs()[0]);
        let said = checker.find(|| checker.findings(&path("a.ts"), false));
        let said = said.unwrap().unwrap();
        assert_eq!(said[0].pos as usize, text.find("total").unwrap());
    }

    /// Packages are there when everything is loaded, and nothing of that stays. In between another compiler can take over.
    #[test]
    fn a_package_from_level_to_level() {
        let folder = Folder::new(&[
            ("a.ts", "import { cart } from 'kit';\ncart.total;"),
            (
                "node_modules/kit/index.d.ts",
                "export declare const cart: { total: 1 };",
            ),
        ]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let mut total = |(level, restart)| {
            if restart {
                compiler.restart(level).unwrap();
            }
            let project = Project {
                files: BTreeSet::from([path("a.ts")]),
                options: json!({ "moduleResolution": "bundler" })
                    .as_object()
                    .unwrap()
                    .clone()
                    .into(),
                ..Project::default()
            };
            compiler.load(level, vec![project]).unwrap();
            let checker = Checker::new(&compiler, &compiler.programs()[0]);
            let place = 33..38;
            let places = BTreeMap::from([(path("a.ts"), vec![place])]);
            let found = checker.symbols_at(&places).unwrap().remove(0);
            found.unwrap()[0].is_some()
        };
        let steps = [
            (Level::Files, false),
            (Level::Everything, false),
            (Level::Files, true),
            (Level::Library, false),
            (Level::Everything, true),
        ];
        assert_eq!(steps.map(&mut total), [false, true, false, false, true]);
    }

    /// What somebody has found out about a file stays until the compiler reads it again.
    #[test]
    fn a_file_from_project_to_project() {
        let folder = Folder::new(&[("a.ts", "export const cart = 1;"), ("b.ts", "cart;")]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        // It has the memory for all steps from here on. For more it would have to ask, and whenever another test has just
        // asked, too, it starts anew and reads every file again.
        compiler.restart(Level::Library).unwrap();
        let mut load = |level, files: &[&str], separate, text: Option<&str>| {
            if let Some(text) = text {
                compiler.write(&path("a.ts"), text);
            }
            let project = Project {
                files: files.iter().map(|file| path(file)).collect(),
                separate,
                ..Project::default()
            };
            compiler.load(level, vec![project]).unwrap();
            let checker = Checker::new(&compiler, &compiler.programs()[0]);
            let look = || {
                let file = checker.file(&path("a.ts"))?;
                // The second one asks for the same place in the same file.
                let names = [13, 13].map(|place| checker.symbol_at(&file, place));
                let [one, other] = names.map(|found| found.unwrap().unwrap());
                assert!(one.is(&other));
                Ok((file, one.name))
            };
            checker.find(look).unwrap().unwrap()
        };
        let (first, name) = load(Level::Files, &["a.ts"], false, None);
        assert_eq!(name, "cart");
        let (second, _) = load(Level::Library, &["a.ts", "b.ts"], false, None);
        assert!(Rc::ptr_eq(&first, &second));
        let (third, name) = load(
            Level::Library,
            &["a.ts"],
            false,
            Some("export const that = 1;"),
        );
        assert!(!Rc::ptr_eq(&second, &third));
        assert_eq!(
            (third.tree.root().text().as_ref(), &*name),
            ("export const that = 1;", "that")
        );
        let (fourth, _) = load(Level::Library, &["a.ts"], true, None);
        assert!(!Rc::ptr_eq(&third, &fourth));
    }

    /// The names in these files have the type that the name of the file says.
    fn typed_files(count: usize) -> Vec<(String, String)> {
        let files = (0..count).map(|number| {
            let type_ = ["string", "number"][number % 2];
            let rows = (0..100).map(|row| format!("export declare let name{row}: {type_};\n"));
            (format!("{type_}{number}.ts"), rows.collect())
        });
        files.collect()
    }

    /// Which of these files has strings, by one of its names?
    fn has_strings(compiler: &Compiler, files: &[ProjectPath], row: usize) -> Vec<bool> {
        let checker = Checker::new(compiler, &compiler.programs()[0]);
        let is_string = |path: &ProjectPath| {
            let file = checker.file(path)?;
            let names = file.tree.root().below();
            let mut names = names.filter(|node| node.kind() == Kind::IDENTIFIER);
            let type_ = checker.type_at(&file, names.nth(row).expect("it has so many"))?;
            Ok(type_.is_some_and(|type_| type_.flags.has(types::STRING)))
        };
        let found = compiler.decide(files, is_string).unwrap();
        found.into_iter().map(Result::unwrap).collect()
    }

    /// Two whole projects have no files in common when one of them already takes much.
    #[test]
    fn one_whole_project_after_the_other() {
        let files = typed_files(2);
        let texts: Vec<_> = files
            .iter()
            .map(|(name, text)| (&**name, &**text))
            .collect();
        let folder = Folder::new(&texts);
        for memory_mb in [0, u32::MAX] {
            let context = folder.context_with(Limits {
                memory_mb,
                ..Limits::default()
            });
            let disk = Disk::new(&context);
            let mut compiler = Compiler::start(&context, &disk).unwrap();
            for number in [0, 1, 0] {
                let files = [path(texts[number].0)];
                let project = Project {
                    files: BTreeSet::from(files.clone()),
                    ..Project::default()
                };
                compiler.load(Level::Everything, vec![project]).unwrap();
                assert_eq!(has_strings(&compiler, &files, 7), [number == 0]);
            }
        }
    }

    /// A tree is good for as long as somebody has it, also for another compiler and beside a project that has the same
    /// file in another way.
    #[test]
    fn trees_from_compiler_to_compiler() {
        let text = "export class Cart {}\nexport const cart = new Cart();";
        let folder = Folder::new(&[("a.ts", text), ("b.ts", text)]);
        let context = folder.context();
        let disk = Disk::new(&context);
        let mut compiler = Compiler::start(&context, &disk).unwrap();
        let trees = ["a.ts", "b.ts"].map(|file| compiler.tree_of(&path(file)).unwrap());
        // Every tree has a class of its own. What the next compiler says at a node of these has to be about the class that
        // it has itself, because no type of its files fits another one.
        let compare = |compiler: &Compiler| {
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            let cart = |file: &File| checker.type_at(file, file.tree.name_at(38));
            let both = |file: &Rc<File>| {
                let own = checker.file_by(&file.key)?;
                Ok((cart(file)?, cart(&own)?))
            };
            for found in compiler.decide(&trees, both).unwrap() {
                let (here, there) = found.unwrap();
                assert!(here.is_some());
                assert_eq!(here, there);
            }
        };
        let both = BTreeSet::from(["a.ts", "b.ts"].map(path));
        compiler.restart(Level::Files).unwrap();
        compiler.load_alone(both.clone()).unwrap();
        compare(&compiler);
        compiler.load_alone(BTreeSet::from([path("b.ts")])).unwrap();
        compiler.load_alone(both).unwrap();
        compare(&compiler);

        // And a text that was written before it came is there.
        compiler.write(&path("a.ts"), "export const other = 1;");
        compiler.restart(Level::Files).unwrap();
        compiler.load_only(&path("a.ts")).unwrap();
        let written = compiler.tree_of(&path("a.ts")).unwrap();
        assert_eq!(written.tree.root().text(), "export const other = 1;");
    }
}
