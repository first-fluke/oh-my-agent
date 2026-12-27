//! What answers are made of.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize, Serializer};

use crate::{Language, Line, Place, Position, ProjectPath, Span};

/// A line in which `search` found the pattern. Several matches in one line are one item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Match {
    /// Where the first match of the line begins.
    #[serde(flatten)]
    pub place: Place,
    /// The line, or all lines of a match that goes over several.
    pub text: String,
    /// Lines in front of it, as many as the question asked for.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<String>,
    /// Lines behind it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<String>,
}

/// A declaration in a file of the project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Symbol {
    /// What a question calls it: the names of all that encloses it, then its own, like `Cart/total`.
    pub name: String,
    /// Its own name as it is written, like `total`.
    #[serde(skip)]
    pub own_name: String,
    pub kind: SymbolKind,
    /// Where its own name stands.
    #[serde(flatten)]
    pub place: Place,
    /// The first line of the whole declaration, with its decorators and modifiers.
    pub start_line: u32,
    /// The last line of it.
    pub end_line: u32,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub flags: BTreeSet<Flag>,
}

impl Symbol {
    /// Can a question mean it with this name? For `Cart/total` that is the whole name and `total`.
    pub fn is_called(&self, name: &str) -> bool {
        let before = self.name.strip_suffix(name);
        before.is_some_and(|before| before.is_empty() || before.ends_with('/'))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SymbolKind {
    Namespace,
    Class,
    Interface,
    Mixin,
    Extension,
    ExtensionType,
    Enum,
    EnumMember,
    Type,
    Function,
    Method,
    Constructor,
    /// Written as `get name()`, or as a property in Python.
    Getter,
    /// Written as `set name(value)`.
    Setter,
    /// A property of a class or an interface in TypeScript, a field in Dart, an attribute in Python.
    Field,
    Variable,
}

/// What the text of a declaration says about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Flag {
    /// `export` stands in front of it.
    Exported,
    /// `export default`.
    Default,
    /// Inside `declare`, or declared so itself.
    Ambient,
    /// Inside `declare global`.
    Global,
    /// `private` or `#name`.
    Private,
    Static,
    Readonly,
    Abstract,
    Override,
    /// It has a decorator or an annotation.
    Decorated,
    /// A form without a body: an overload.
    Signature,
    /// Declared by a pattern, like `a` in `const { a } = b`.
    Destructured,
    /// The name in such a pattern is a property at the same time.
    Shorthand,
    /// Its class or interface extends, implements or mixes in others.
    Heritage,
    /// Declared inside a function.
    Local,
    /// A parameter that declares a field as well.
    Parameter,
    /// Declared only under a condition, like in `if` or `try`.
    Conditional,
    /// Declared by `self.name = …` in a method.
    SelfAttribute,
    /// A constructor with a name of its own.
    Named,
}

/// A symbol with its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Body {
    #[serde(flatten)]
    pub symbol: Symbol,
    /// The lines from `startLine` to `endLine`.
    pub text: String,
}

/// A place that means the symbol that was asked about. Its declaration is none.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Use {
    #[serde(flatten)]
    pub place: Place,
    pub kind: UseKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UseKind {
    /// Its value is taken or handed on: `cart.total`, `sort(total)`, `const { total } = cart`.
    Read,
    /// It gets a value or loses it: `cart.total = 1`, `total += 1`, `{ total: 1 }`, `<Cart total={1} />`, `del cart.total`.
    Write,
    /// It is called, or something is made of it: `total()`, `new Cart()`, `@total`, `<Cart />`.
    Call,
    /// It says what something is: `let cart: Cart`, `class Order extends Cart`.
    Type,
    /// The name of an argument that sets the symbol, like `y` in Dart's `Corner(1, y: 2)`.
    Label,
    /// A parameter that gives the symbol its value, like `this.y` in Dart, or that asks for it, like the one with the name
    /// of a fixture of pytest.
    Parameter,
    /// Another declaration of it, or one that overrides it.
    Declaration,
    /// An import, or an export that passes the symbol on.
    Import,
    /// A text that names it, like `"total"` in TypeScript's `Pick<Cart, "total">` and in Python's `getattr(cart, "total")`.
    Text,
    /// A key of what a test puts in the place of the module of the symbol, like `total` in
    /// `vi.mock("./cart", () => ({ total: 1 }))`.
    Mock,
    /// None of the others, like the end of an element, `</Cart>`, or a name in a comment.
    Use,
}

/// Where something is declared.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Declaration {
    pub path: Location,
    #[serde(flatten)]
    pub at: Position,
}

/// Something with the line it stands in, as an answer shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown<T> {
    #[serde(flatten)]
    pub item: T,
    /// Nothing for what concerns a whole file, or when this line cannot be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Line>,
}

/// A file of the project, or one that lies elsewhere: in a package, an SDK or beside a compiler.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Location {
    Project(ProjectPath),
    /// An absolute path.
    Outside(PathBuf),
}

impl Serialize for Location {
    /// Both are text: relative to the root, or absolute. With `/` on every system.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Project(path) => path.serialize(serializer),
            Self::Outside(path) => with_slashes(path, serializer),
        }
    }
}

fn with_slashes<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        serializer.serialize_str(&text.replace('\\', "/"))
    } else {
        serializer.serialize_str(&text)
    }
}

/// Something a compiler says about a stretch of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub path: ProjectPath,
    #[serde(flatten)]
    pub span: Span,
    pub severity: Severity,
    /// What the compiler calls this kind of message, like `2322` or `unresolved-import`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    pub message: String,
    /// Only some settings make a problem of it, and nobody can say whether these count for the file. This says which, as
    /// the beginning of a sentence. The answer then names the place as open, and nothing as wrong there.
    #[serde(skip)]
    pub doubt: Option<String>,
}

/// What a compiler says, as an answer has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    #[serde(flatten)]
    pub found: Diagnostic,
    /// Nobody asked about its file. It uses something of those in the question.
    #[serde(skip_serializing_if = "is_false")]
    pub elsewhere: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

/// The worst comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    Error,
    Warning,
    Info,
    Hint,
}

/// What `status` tells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// The version of oma-code.
    pub version: String,
    /// The root of the project, absolute.
    #[serde(serialize_with = "with_slashes")]
    pub project: PathBuf,
    pub engines: Vec<EngineStatus>,
    pub memory: MemoryStatus,
}

/// The program that answers what needs types in one language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EngineStatus {
    pub language: Language,
    /// Its name, like `ty`.
    pub engine: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub ready: bool,
    /// Why it is not ready, or what else is good to know about it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// The memory that all questions on this computer share, in MB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryStatus {
    pub total_mb: u32,
    pub used_mb: u32,
}
