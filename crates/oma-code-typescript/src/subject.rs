//! What a question is about: a declaration, and who can use it. Read from the syntax tree of its file.

use oma_code_core::{Position, ProjectPath, Reason, Refusal, SourceText};

use crate::graph::is_script;
use crate::names::Reach;
use crate::pinned::{Kind, Part};
use crate::role::loaded_path;
use crate::statements::{DEFAULT, Reader, Statements};
use crate::tree::{Node, Tree};

/// Declarations that others get to by a value of a type.
const MEMBERS: [Kind; 10] = [
    Kind::PROPERTY_SIGNATURE,
    Kind::PROPERTY_DECLARATION,
    Kind::METHOD_SIGNATURE,
    Kind::METHOD_DECLARATION,
    Kind::GET_ACCESSOR,
    Kind::SET_ACCESSOR,
    Kind::PROPERTY_ASSIGNMENT,
    Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
    Kind::ENUM_MEMBER,
    Kind::JSX_ATTRIBUTE,
];

/// Declarations that only the text inside of their function, class or type knows.
const INNER: [Kind; 4] = [
    Kind::PARAMETER,
    Kind::TYPE_PARAMETER,
    Kind::FUNCTION_EXPRESSION,
    Kind::CLASS_EXPRESSION,
];

/// Whatever is declared in one of these belongs to it.
const HOMES: [Kind; 10] = [
    Kind::SOURCE_FILE,
    Kind::MODULE_BLOCK,
    Kind::FUNCTION_DECLARATION,
    Kind::FUNCTION_EXPRESSION,
    Kind::ARROW_FUNCTION,
    Kind::METHOD_DECLARATION,
    Kind::CONSTRUCTOR,
    Kind::GET_ACCESSOR,
    Kind::SET_ACCESSOR,
    Kind::CLASS_STATIC_BLOCK_DECLARATION,
];

/// A declaration, by a name that other places use for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub file: ProjectPath,
    /// Where this name begins and ends, in UTF-16 units and without quotes.
    pub begin: u32,
    pub end: u32,
    pub name: String,
    pub reach: Reach,
    /// Others get to it by a value of its type, as to a property, a method or a key of an object.
    pub is_member: bool,
    /// It adds something to another module, or to what everyone has.
    pub adds: bool,
    /// The path of the module around it when many imports fit that: `declare module "*.svg"`.
    pub pattern: Option<String>,
    /// Everyone knows it by its name: it stands at the top of a script, or of `declare global`. Then a package can say
    /// more about the same name.
    pub is_global: bool,
}

impl Subject {
    /// Is it a member like `#total`?
    pub fn is_hidden(&self) -> bool {
        self.is_member && self.reach == Reach::File
    }
}

/// What a question asks for.
#[derive(Debug, PartialEq, Eq)]
pub struct Asked {
    /// One declaration. For a constructor each name of its class.
    pub subjects: Vec<Subject>,
    /// Only `new Cart()` and `super()` are uses then.
    pub is_constructor: bool,
}

/// A file as far as it is known without its imports.
#[derive(Clone, Copy)]
pub struct Source<'s> {
    pub path: &'s ProjectPath,
    pub text: &'s SourceText,
    pub tree: &'s Tree,
    pub statements: &'s Statements,
}

impl<'s> Source<'s> {
    /// Finds the declaration whose name stands at a place.
    ///
    /// # Errors
    /// There is none, or nobody can find its uses by a name.
    pub fn asked(&self, at: Position) -> Result<Asked, Refusal> {
        let refuse = |reason, message: &str| {
            let (path, line, column) = (self.path, at.line(), at.column());
            Refusal::new(reason, format!("{path}:{line}:{column}: {message}"))
        };
        let nothing = || refuse(Reason::NoSymbol, "no declaration has its name here");
        let begin = self.text.offset(at).ok_or_else(nothing)?;
        let begin = self.text.to_utf16(begin);
        let node = self.tree.around(begin);

        let is_constructor = node.kind() == Kind::CONSTRUCTOR;
        if is_constructor || node.kind() == Kind::CLASS_EXPRESSION {
            let class = if is_constructor { node.parent() } else { node };
            let subjects = self.class(class);
            if subjects.is_empty() {
                let nameless = "this class has no name by which its uses could be found";
                return Err(refuse(Reason::Unsupported, nameless));
            }
            return Ok(Asked {
                subjects,
                is_constructor,
            });
        }
        let computed = node.kind() == Kind::COMPUTED_PROPERTY_NAME;
        let name = match node.kind() {
            Kind::COMPUTED_PROPERTY_NAME => node.child(Part::Expression),
            _ => node,
        };
        let subject = match name.kind() {
            // `export default () => 1` has no node for the word.
            Kind::EXPORT_ASSIGNMENT => Some(self.default(name, begin)),
            Kind::DEFAULT_KEYWORD => Some(self.default(name.parent(), begin)),
            Kind::IDENTIFIER if computed => None,
            _ if self.is_path(name) => {
                let message = "this is an import path, so its uses cannot be found by a name";
                return Err(refuse(Reason::Unsupported, message));
            }
            _ => self.named(name),
        };
        match subject {
            Some(subject) => {
                let others = self.others(name, &subject);
                Ok(Asked {
                    subjects: std::iter::once(subject).chain(others).collect(),
                    is_constructor,
                })
            }
            None if computed => {
                let message = "the name is computed, so its uses cannot be found by it";
                Err(refuse(Reason::Unsupported, message))
            }
            None => Err(nothing()),
        }
    }

    /// Is it the name in `declare module "./cart"`, `declare module "*.svg"`, or one with which a module adds to a
    /// package? Others write a path of their own for it, or mean the package.
    fn is_path(&self, name: Node) -> bool {
        let is_module = name.is_quoted() && name.parent().kind() == Kind::MODULE_DECLARATION;
        let text = name.text();
        is_module && (text.starts_with('.') || text.contains('*') || self.is_module())
    }

    /// The names by which others call a class: its own, that of a variable which holds it, or `default`.
    pub fn class(&self, class: Node<'s>) -> Vec<Subject> {
        let holder = class.parent();
        let holds =
            class.kind() == Kind::CLASS_EXPRESSION && holder.kind() == Kind::VARIABLE_DECLARATION;
        let variable = holds.then(|| self.named(holder.child(Part::Name)));
        let mut names: Vec<_> = self.named(class.child(Part::Name)).into_iter().collect();
        names.extend(variable.flatten());
        let (given, variable) = self.given(class);
        names.extend(given.into_iter().chain(variable));
        let modifiers = class.child(Part::Modifiers);
        let mut modifiers = modifiers.children();
        if names.is_empty()
            && let Some(word) = modifiers.find(|word| word.kind() == Kind::DEFAULT_KEYWORD)
        {
            names.push(self.default(class, self.begin(word)));
        }
        names
    }

    /// The other names of what goes by this one. A file can give a value to others right where it makes it:
    /// `const sum = module.exports = function total() {}`, `module.exports = { sum: function total() {} }`,
    /// `export = class Total {}`. The name in there is only for the function or class itself, and the variable for this file,
    /// so who asks by one of these two means all of them. Who asks by a name for others means no other one of these.
    fn others(&self, name: Node<'s>, asked: &Subject) -> Vec<Subject> {
        let mut declared = match name.kind() {
            Kind::EXPORT_ASSIGNMENT => name,
            _ => name.parent(),
        };
        let is_own = is_nested(declared);
        let is_for_all = is_own || declared.kind() == Kind::VARIABLE_DECLARATION;
        if declared.parent().child(Part::Left) == declared {
            declared = declared.parent();
        }
        let value = match is_own {
            true => declared,
            false => value_in(declared),
        };
        let (mut given, variable) = match value.is_missing() {
            true => (self.exported(declared), None),
            false => self.given(value),
        };
        given.retain(|one| is_for_all || one.begin == asked.begin);
        if given.is_empty() {
            return given;
        }
        let own = is_nested(value).then(|| self.named(value.child(Part::Name)));
        given.extend(variable.into_iter().chain(own.flatten()));
        given.retain(|one| one != asked);
        given
    }

    /// What others get to a value by when it is given to them right there, and the variable that keeps it, too.
    fn given(&self, value: Node<'s>) -> (Vec<Subject>, Option<Subject>) {
        let mut given = Vec::new();
        for outer in value.above() {
            match outer.kind() {
                Kind::PARENTHESIZED_EXPRESSION => {}
                Kind::EXPORT_ASSIGNMENT => {
                    given.push(self.default(outer, self.word(outer)));
                    break;
                }
                Kind::PROPERTY_ASSIGNMENT => {
                    given.extend(self.exported(outer));
                    break;
                }
                Kind::VARIABLE_DECLARATION if !given.is_empty() => {
                    return (given, self.named(outer.child(Part::Name)));
                }
                _ if !assigns(outer) => break,
                _ if is_of_module(outer) => {
                    given.extend(self.named(outer.child(Part::Left).child(Part::Name)));
                }
                _ => {}
            }
        }
        (given, None)
    }

    /// A key in `module.exports = { total: () => 1 }` is a name of the module, and a property of what this is as an object.
    fn exported(&self, entry: Node<'s>) -> Vec<Subject> {
        let Some(key) = self.named(entry.child(Part::Name)) else {
            return Vec::new();
        };
        if !is_all(entry.parent()) {
            return Vec::new();
        }
        let name = Subject {
            reach: Reach::Importers,
            is_member: false,
            ..key.clone()
        };
        vec![key, name]
    }

    /// The word at which the compiler knows what is exported: `default`, and `export` in `export = cart`.
    fn word(&self, export: Node) -> u32 {
        let begin = self.begin(export);
        let (text, at) = (self.text.as_str(), self.text.from_utf16(begin));
        let mut reader = Reader { text, at };
        reader.token();
        reader.skip();
        match text[reader.at..].starts_with(DEFAULT) {
            true => self.text.to_utf16(reader.at),
            false => begin,
        }
    }

    /// What is exported without a name is called by the word that says so.
    fn default(&self, declared: Node<'s>, begin: u32) -> Subject {
        self.subject(declared, DEFAULT, begin..begin + 7)
    }

    /// The declaration with this name; nothing when the name only uses something.
    fn named(&self, name: Node<'s>) -> Option<Subject> {
        let quoted = u32::from(name.is_quoted());
        if quoted == 0 && !name.is_word() {
            return None;
        }
        let mut declared = name.parent();
        let mut own = name;
        if declared.kind() == Kind::COMPUTED_PROPERTY_NAME {
            (declared, own) = (declared.parent(), declared);
        }
        let place = self.begin(name) + quoted..name.end() - quoted;
        // `module.exports = () => 1` says the same as `export default () => 1`.
        let text = match is_whole(declared) {
            true => DEFAULT.into(),
            false => name.text(),
        };
        (declared.child(Part::Name) == own).then(|| self.subject(declared, &text, place))
    }

    /// Where the text of a node begins, behind the space and the comments in front of it.
    fn begin(&self, node: Node) -> u32 {
        let (text, at) = (self.text.as_str(), self.text.from_utf16(node.begin()));
        let mut reader = Reader { text, at };
        reader.skip();
        self.text.to_utf16(reader.at)
    }

    fn subject(&self, declared: Node<'s>, name: &str, place: std::ops::Range<u32>) -> Subject {
        let modules = declared
            .above()
            .filter(|at| at.kind() == Kind::MODULE_DECLARATION && is_addition(*at));
        let paths = modules.map(|module| module.child(Part::Name).text().into_owned());
        let paths: Vec<_> = paths.collect();
        let reach = self.reach(declared, name);
        Subject {
            file: self.path.clone(),
            begin: place.start,
            end: place.end,
            name: name.to_owned(),
            is_member: is_member(declared),
            adds: !paths.is_empty(),
            pattern: paths.into_iter().find(|path| path.contains('*')),
            is_global: reach == Reach::Importers && self.is_global(declared),
            reach,
        }
    }

    fn is_global(&self, declared: Node<'s>) -> bool {
        let home = declared.above().find(|at| HOMES.contains(&at.kind()));
        home.is_some_and(|home| match home.kind() {
            Kind::SOURCE_FILE => !self.is_module(),
            _ => is_addition(home.parent()) && !home.parent().child(Part::Name).is_quoted(),
        })
    }

    fn reach(&self, declared: Node<'s>, name: &str) -> Reach {
        if is_member(declared) {
            return match declared.child(Part::Name).kind() {
                Kind::PRIVATE_IDENTIFIER => Reach::File,
                _ if has_modifier(declared, Kind::PRIVATE_KEYWORD) => Reach::Private,
                _ => Reach::Holders,
            };
        }
        if declared.kind() == Kind::PROPERTY_ACCESS_EXPRESSION {
            // `exports.total = 1`, wherever it stands
            return Reach::Importers;
        }
        if INNER.contains(&declared.kind()) {
            return Reach::File;
        }
        let home = declared.above().find(|at| HOMES.contains(&at.kind()));
        let Some(home) = home else {
            return Reach::File;
        };
        match home.kind() {
            // A script gives everyone what it declares.
            Kind::SOURCE_FILE if !self.is_module() => Reach::Importers,
            Kind::SOURCE_FILE => self.importers(home, declared, name),
            Kind::MODULE_BLOCK if is_addition(home.parent()) => Reach::Importers,
            // `Shop.total`
            Kind::MODULE_BLOCK if self.importers(home, declared, name) != Reach::File => {
                Reach::Holders
            }
            _ => Reach::File,
        }
    }

    fn is_module(&self) -> bool {
        let mut nodes = self.tree.root().below();
        self.tree.is_module() || is_script(self.path.as_str()) && nodes.any(is_of_module)
    }

    /// Can others import this, and by its own name? In a file that only describes, all is exported if nothing says what
    /// is. The same holds inside of `declare global { namespace Shop {} }`.
    fn importers(&self, home: Node<'s>, declared: Node<'s>, name: &str) -> Reach {
        let passed = self.statements.exports.iter();
        let passed = passed.filter(|passed| passed.from.is_none() && passed.there == name);
        let passed = passed.map(|passed| passed.here == name);
        let mut statement = std::iter::once(declared).chain(declared.above());
        let mut statement = statement
            .by_ref()
            .take_while(|at| *at == declared || !HOMES.contains(&at.kind()));
        let says = |at: Node| {
            let exports = [Kind::EXPORT_ASSIGNMENT, Kind::EXPORT_DECLARATION];
            exports.contains(&at.kind()) || has_modifier(at, Kind::EXPORT_KEYWORD)
        };
        let is_told = |at: Node| {
            at.kind() == Kind::MODULE_DECLARATION && has_modifier(at, Kind::DECLARE_KEYWORD)
        };
        let describes = [".d.ts", ".d.mts", ".d.cts"];
        let describes = describes.iter().any(|end| self.path.name().ends_with(end));
        if describes || declared.above().any(is_told) {
            return Reach::Importers;
        }
        // `export default class Cart {}`
        let is_default = |at: Node| name != DEFAULT && has_modifier(at, Kind::DEFAULT_KEYWORD);
        let own = statement.find(|at| says(*at)).map(|at| !is_default(at));
        // Another declaration of the same name can export it, as in `interface Cart {} export class Cart {}`.
        let siblings = home
            .children()
            .filter(|at| has_modifier(*at, Kind::EXPORT_KEYWORD) && declares_name(*at, name))
            .map(|at| !is_default(at));
        match passed.chain(own).chain(siblings).max() {
            Some(true) => Reach::Importers,
            Some(false) => Reach::Renamed,
            None => Reach::File,
        }
    }
}

/// Does a statement of a module or namespace declare this name?
fn declares_name(statement: Node, name: &str) -> bool {
    let own = statement.child(Part::Name);
    if !own.is_missing() && own.text() == name {
        return true;
    }
    let list = statement
        .children()
        .find(|child| child.kind() == Kind::VARIABLE_DECLARATION_LIST);
    let Some(list) = list else {
        return false;
    };
    list.children()
        .any(|var| binds_name(var.child(Part::Name), name))
}

/// Does a variable name or binding pattern declare this name?
fn binds_name(pattern: Node, name: &str) -> bool {
    match pattern.kind() {
        Kind::IDENTIFIER => pattern.text() == name,
        Kind::OBJECT_BINDING_PATTERN | Kind::ARRAY_BINDING_PATTERN => pattern
            .children()
            .filter(|child| child.kind() == Kind::BINDING_ELEMENT)
            .any(|element| binds_name(element.child(Part::Name), name)),
        _ => false,
    }
}

/// Is it something that others get to by a value of a type? `this.total = 1` and `Page.layout = wide` declare such a
/// thing as well, and `exports.total = 1` a name of the module.
pub fn is_member(declared: Node) -> bool {
    let is_assigned = declared.kind() == Kind::PROPERTY_ACCESS_EXPRESSION;
    // `constructor(private total: number)`
    let is_property = declared.kind() == Kind::PARAMETER
        && declared.parent().kind() == Kind::CONSTRUCTOR
        && !declared.child(Part::Modifiers).is_missing();
    is_property
        || is_assigned && !is_of_module(declared.parent())
        || MEMBERS.contains(&declared.kind())
}

/// `require("x")`, `exports.a = 1` or `module.exports = 1`: these make a module of a JavaScript file.
fn is_of_module(node: Node) -> bool {
    match node.kind() {
        Kind::CALL_EXPRESSION => {
            let arguments = node.child(Part::Arguments).children();
            is_name(node.child(Part::Expression), "require") && arguments.count() == 1
        }
        Kind::BINARY_EXPRESSION => {
            let left = node.child(Part::Left);
            let of = left.child(Part::Expression);
            assigns(node) && (is_whole(left) || is_whole(of) || is_name(of, "exports"))
        }
        _ => false,
    }
}

fn is_name(node: Node, name: &str) -> bool {
    node.kind() == Kind::IDENTIFIER && node.text() == name
}

/// `module.exports`
fn is_whole(node: Node) -> bool {
    let (of, name) = (node.child(Part::Expression), node.child(Part::Name));
    is_name(of, "module") && is_name(name, "exports")
}

fn assigns(node: Node) -> bool {
    let sign = node.child(Part::OperatorToken);
    node.kind() == Kind::BINARY_EXPRESSION && sign.kind() == Kind::EQUALS_TOKEN
}

/// Is it a function or class whose name is only for itself?
fn is_nested(value: Node) -> bool {
    [Kind::FUNCTION_EXPRESSION, Kind::CLASS_EXPRESSION].contains(&value.kind())
}

/// Is this object all that a module gives to others, as in `module.exports = exports = { total }` and `export = { total }`?
fn is_all(object: Node) -> bool {
    if object.kind() != Kind::OBJECT_LITERAL_EXPRESSION {
        return false;
    }
    let is_inner = |outer: &Node| {
        outer.kind() == Kind::PARENTHESIZED_EXPRESSION
            || assigns(*outer) && !is_whole(outer.child(Part::Left))
    };
    let outer = object.above().find(|outer| !is_inner(outer));
    outer.is_some_and(|outer| assigns(outer) || outer.is_export_equals())
}

/// What a declaration has as its value: the class in `module.exports = exports = (class Cart {})`.
fn value_in(declared: Node) -> Node {
    let mut value = match declared.kind() {
        Kind::EXPORT_ASSIGNMENT => declared.child(Part::Expression),
        Kind::BINARY_EXPRESSION => declared.child(Part::Right),
        _ => declared.child(Part::Initializer),
    };
    loop {
        value = match value.kind() {
            Kind::PARENTHESIZED_EXPRESSION => value.child(Part::Expression),
            _ if assigns(value) => value.child(Part::Right),
            _ => return value,
        }
    }
}

/// The path of the module that this one is the same as, in `module.exports = require("./cart")`.
pub fn passed_module(assignment: Node) -> Option<Node> {
    let is_it = is_whole(assignment.child(Part::Left));
    is_it.then(|| loaded_path(value_in(assignment))).flatten()
}

/// What else the compiler can have as the declaration for others: the assignment in `exports.total = 1`, and the class in
/// `module.exports = class Cart {}` and `export = class Cart {}`.
pub fn given_by<'t>(tree: &'t Tree, subject: &Subject) -> Vec<Node<'t>> {
    let assignment = tree.name_at(subject.end).parent().parent();
    if is_of_module(assignment) {
        return vec![assignment, value_in(assignment)];
    }
    let export = (subject.name == DEFAULT).then(|| tree.around(subject.begin));
    let export = export.filter(|export| export.kind() == Kind::EXPORT_ASSIGNMENT);
    export.map_or(Vec::new(), |export| vec![value_in(export)])
}

pub fn has_modifier(declared: Node, kind: Kind) -> bool {
    let words = declared.child(Part::Modifiers);
    words.children().any(|word| word.kind() == kind)
}

/// `declare module "x"` or `declare global`
fn is_addition(module: Node) -> bool {
    let name = module.child(Part::Name);
    name.is_quoted() || name.text() == "global"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::tree;

    /// What is asked for at the only `|` of a text.
    fn asked(name: &str, marked: &str) -> Result<Asked, Refusal> {
        let at = marked.find('|').expect("a place is marked");
        let text = SourceText::new(marked.replacen('|', "", 1));
        let source = Source {
            path: &ProjectPath::new(name).unwrap(),
            text: &text,
            tree: &tree(name, text.as_str()),
            statements: &Statements::read(text.as_str()),
        };
        let asked = source.asked(text.position(at))?;
        for subject in &asked.subjects {
            let from = text.from_utf16(subject.begin);
            let written = &text.as_str()[from..text.from_utf16(subject.end)];
            let is_whole = written.starts_with("export") && subject.name == DEFAULT;
            assert!(is_whole || written == subject.name, "{marked}");
        }
        Ok(asked)
    }

    fn reach(name: &str, marked: &str) -> Reach {
        let asked = asked(name, marked).unwrap();
        let [subject] = asked.subjects.as_slice() else {
            panic!("{asked:?}");
        };
        subject.reach
    }

    #[test]
    fn who_can_use_a_name_of_a_module() {
        for (marked, wanted) in [
            ("export const |total = 1;", Reach::Importers),
            ("export const { a: [|total] } = b;", Reach::Importers),
            ("const |total = 1; export { total };", Reach::Importers),
            ("const |total = 1; export { total as sum };", Reach::Renamed),
            ("export default class |Cart {}", Reach::Renamed),
            ("class |Cart {} export default Cart;", Reach::Renamed),
            ("class |Cart {} export = Cart;", Reach::Renamed),
            (
                "export const |total = 1; export default total;",
                Reach::Importers,
            ),
            (
                "const |total = 1; export { total }; export default total;",
                Reach::Importers,
            ),
            (
                "const |theme = { dark: true }; export type theme = typeof theme; export default theme;",
                Reach::Importers,
            ),
            (
                "interface |Cart {} export class Cart {} export default Cart;",
                Reach::Importers,
            ),
            (
                "export const theme = { dark: true }; type |theme = typeof theme; export default theme;",
                Reach::Importers,
            ),
            (
                "export const { a: [theme] } = config; type |theme = typeof theme; export default theme;",
                Reach::Importers,
            ),
            (
                "const |theme = { dark: true }; export const other = theme; export default theme;",
                Reach::Renamed,
            ),
            (
                "interface |Cart {} export default class Cart {}",
                Reach::Renamed,
            ),
            ("export import |total = Shop.total;", Reach::Importers),
            ("export * as |shop from \"./shop\";", Reach::Importers),
            ("export {}; const |total = 1;", Reach::File),
            ("import { |total } from \"./gone\";", Reach::File),
            ("export function f(|total: number) {}", Reach::File),
            ("export function f({ |total }) {}", Reach::File),
            ("export function f() { const |total = 1; }", Reach::File),
            ("export const f = () => { class |Cart {} };", Reach::File),
            ("export type A<|Total> = Total;", Reach::File),
            ("export const f = function |total() {};", Reach::File),
        ] {
            assert_eq!(reach("a.ts", marked), wanted, "{marked}");
        }
        assert_eq!(reach("a.d.ts", "export {}; type |A = 1;"), Reach::Importers);
        let told = "declare module \"x\" { const |total: 1; export default total; }";
        assert_eq!(reach("a.ts", told), Reach::Importers);
        for (text, wanted) in [
            ("module.exports = { close };", Reach::Importers),
            ("exports.close = close;", Reach::Importers),
            ("module.exports = { shut: close };", Reach::Renamed),
            ("module.exports = close;", Reach::Renamed),
        ] {
            let common = format!("function |close() {{}} {text}");
            assert_eq!(reach("a.js", &common), wanted, "{text}");
        }
        for marked in [
            "exports.|total = 1;",
            "module.exports.|total = () => 1;",
            "function f() { exports.|total = 1; }",
        ] {
            assert_eq!(reach("a.js", marked), Reach::Importers, "{marked}");
        }
        for (text, wanted) in [
            ("exports.open = 1;", Reach::File),
            ("function f() { module.exports = 1; }", Reach::File),
            ("module.exports.open = 1;", Reach::File),
            ("require(\"./x\");", Reach::File),
            // The compiler takes none of these for a module.
            ("// require(\"./x\"); exports.open = 1;", Reach::Importers),
            ("exports = { open: 1 };", Reach::Importers),
            ("exports.open == 1; exports.open;", Reach::Importers),
            ("a.require(\"./x\"); require(1, 2);", Reach::Importers),
        ] {
            let common = format!("function |close() {{}} {text}");
            assert_eq!(reach("a.js", &common), wanted, "{text}");
        }
    }

    #[test]
    fn who_can_use_a_name_of_a_script() {
        for marked in [
            "const |total = 1;",
            "interface |Cart {}",
            "if (a) { var |total = 1; }",
        ] {
            assert_eq!(reach("a.ts", marked), Reach::Importers, "{marked}");
        }
        assert_eq!(reach("a.ts", "function f(|total: 1) {}"), Reach::File);
        assert_eq!(reach("a.ts", "function f() { let |total; }"), Reach::File);
    }

    #[test]
    fn who_can_use_a_name_of_a_namespace() {
        let shop = "export namespace Shop { export const |total = 1; }";
        assert_eq!(reach("a.ts", shop), Reach::Holders);
        let shop = "export namespace Shop { const |total = 1; }";
        assert_eq!(reach("a.ts", shop), Reach::File);
        let shop = "export declare namespace Shop { const |total: 1; }";
        assert_eq!(reach("a.d.ts", shop), Reach::Holders);
        assert_eq!(reach("a.ts", shop), Reach::Holders);
        let shop = "declare global { namespace Shop { interface |Cart {} } } export {};";
        assert_eq!(reach("a.ts", shop), Reach::Holders);
        let shop = "declare function f(): 1; export namespace Shop { interface |Cart {} }";
        assert_eq!(reach("a.ts", shop), Reach::File);
        for (marked, wanted) in [
            (
                "declare global { interface |Cart {} } export {};",
                Reach::Importers,
            ),
            (
                "declare module \"x\" { const |total: 1; }",
                Reach::Importers,
            ),
            (
                "declare module \"x\" { interface Cart { |total: 1 } }",
                Reach::Holders,
            ),
        ] {
            let asked = asked("a.ts", marked).unwrap();
            assert_eq!(asked.subjects[0].reach, wanted, "{marked}");
            assert!(asked.subjects[0].adds, "{marked}");
        }
    }

    #[test]
    fn whom_everyone_knows_by_the_name() {
        for (marked, expected) in [
            ("declare const |total: 1;", true),
            ("interface |Cart {}", true),
            ("export {}; declare global { const |total: 1 }", true),
            ("declare module \"x\" { const |total: 1 }", false),
            ("export const |total = 1;", false),
            ("export {}; const |total = 1;", false),
            ("function f() { const |total = 1; }", false),
            ("namespace Shop { export const |total = 1; }", false),
            ("interface Cart { |total: 1 }", false),
        ] {
            let asked = asked("a.ts", marked).unwrap();
            assert_eq!(asked.subjects[0].is_global, expected, "{marked}");
        }
    }

    /// Another file can say something about the same imports only when many fit the path.
    #[test]
    fn what_stands_in_a_module_with_a_pattern() {
        for (marked, expected) in [
            (
                "declare module \"*.png\" { const |src: string; export default src; }",
                Some("*.png"),
            ),
            (
                "declare module \"*\" { export interface Frame { |edge: 1 } }",
                Some("*"),
            ),
            ("declare module \"x\" { export const |src: string; }", None),
            ("export {}; declare global { const |src: string; }", None),
            ("export const |src = \"*.png\";", None),
        ] {
            let asked = asked("a.ts", marked).unwrap();
            let pattern = asked.subjects[0].pattern.as_deref();
            assert_eq!(pattern, expected, "{marked}");
        }
    }

    #[test]
    fn who_can_use_a_member() {
        for (marked, wanted) in [
            ("class Cart { |total = 1 }", Reach::Holders),
            ("class Cart { get |total() { return 1 } }", Reach::Holders),
            ("class Cart { \"|total\" = 1 }", Reach::Holders),
            ("class Cart { |\"total\" = 1 }", Reach::Holders),
            ("class Cart { [|\"total\"] = 1 }", Reach::Holders),
            ("class Cart { |[\"total\"] = 1 }", Reach::Holders),
            ("class Cart { private |total = 1 }", Reach::Private),
            ("class Cart { |#total = 1 }", Reach::File),
            (
                "class Cart { constructor(private |total: 1) {} }",
                Reach::Private,
            ),
            (
                "class Cart { constructor(readonly |total: 1) {} }",
                Reach::Holders,
            ),
            ("enum Color { |red }", Reach::Holders),
            ("interface Cart { |total(): 1 }", Reach::Holders),
            ("const cart = { |total: 1 };", Reach::Holders),
            ("const cart = { |1: 1 };", Reach::Holders),
            ("function Cart() { this.|total = 1; }", Reach::Holders),
            ("export function Cart() {} Cart.|total = 1;", Reach::Holders),
        ] {
            let asked = asked("a.ts", marked).unwrap();
            assert_eq!(asked.subjects[0].reach, wanted, "{marked}");
            assert!(asked.subjects[0].is_member, "{marked}");
            assert!(!asked.is_constructor, "{marked}");
        }
        let plain = asked("a.ts", "class A { constructor(|total: 1) {} }").unwrap();
        assert!(!plain.subjects[0].is_member);
    }

    #[test]
    fn a_constructor_goes_by_the_names_of_its_class() {
        for (marked, wanted) in [
            ("export class Cart { |constructor() {} }", &["Cart"][..]),
            ("export class Cart { private |constructor() {} }", &["Cart"]),
            ("export default class { |constructor() {} }", &["default"]),
            ("const A = class { |constructor() {} };", &["A"]),
            ("const A = class B { |constructor() {} };", &["B", "A"]),
        ] {
            let asked = asked("a.ts", marked).unwrap();
            let names: Vec<_> = asked.subjects.iter().map(|one| &one.name).collect();
            assert_eq!(names, wanted, "{marked}");
            assert!(asked.is_constructor, "{marked}");
        }
    }

    /// The name of such a function or class is only for itself. Others know it by what it is assigned to.
    #[test]
    fn what_a_javascript_file_gives_to_others() {
        for (marked, wanted) in [
            ("module.exports = class |Cart {}", &["Cart", "default"][..]),
            ("module.exports = class { |constructor() {} }", &["default"]),
            ("module.|exports = () => 1", &["default"]),
            (
                "module.|exports = function total() {}",
                &["default", "total"],
            ),
            ("exports.|sum = function total() {}", &["sum", "total"]),
            (
                "exports = module.exports = function |total() {}",
                &["total", "default"],
            ),
            (
                "module.exports = exports = (function |total() {})",
                &["total", "default"],
            ),
            (
                "exports.sum = exports.total = function |total() {}",
                &["total", "total", "sum"],
            ),
            (
                "function f() { exports.cart = class |Cart {} }",
                &["Cart", "cart"],
            ),
            ("exports.total = wrap(function |total() {})", &["total"]),
            ("exports.cart = { total: function |total() {} }", &["total"]),
            (
                "module.exports = { sum: function |total() {} }",
                &["total", "sum", "sum"],
            ),
            (
                "module.exports = { |sum: function total() {} }",
                &["sum", "sum", "total"],
            ),
            (
                "exports = module.exports = ({ |sum() {} })",
                &["sum", "sum"],
            ),
            ("export = { |sum }", &["sum", "sum"]),
            ("export default { |sum }", &["sum"]),
            ("exports = { |sum: 1 }", &["sum"]),
            (
                "const |cart = module.exports = class Cart {}",
                &["cart", "default", "Cart"],
            ),
            (
                "const cart = module.exports = class |Cart {}",
                &["Cart", "default", "cart"],
            ),
            (
                "const cart = exports.shop = module.|exports = {}",
                &["default", "cart"],
            ),
            ("const |cart = function total() {}", &["cart"]),
            ("exports.total = function sum(|total) {}", &["total"]),
            ("export = class |Cart {}", &["Cart", "default"]),
            ("export = (class { |constructor() {} })", &["default"]),
            (
                "/** The cart. */ export default (function |total() {})",
                &["total", "default"],
            ),
            ("export default wrap(class |Cart {})", &["Cart"]),
            ("|export = class Cart {}", &["default", "Cart"]),
            (
                "export |default (function total() {})",
                &["default", "total"],
            ),
            (
                "const cart = function |total() {}; exports.cart = cart",
                &["total"],
            ),
        ] {
            let asked = asked("a.js", marked);
            let subjects = asked.unwrap().subjects;
            let names: Vec<_> = subjects.iter().map(|one| &one.name).collect();
            assert_eq!(names, wanted, "{marked}");
            for one in subjects {
                let is_own =
                    ["Cart", "cart", "total"].contains(&&*one.name) && one.reach == Reach::File;
                let is_for_others = one.reach == Reach::Importers && !one.is_member
                    || one.reach == Reach::Holders && one.is_member;
                assert!(is_own || is_for_others, "{marked}");
            }
        }
    }

    #[test]
    fn what_is_exported_without_a_name() {
        for marked in [
            "export |default function () {}",
            "export |default class {}",
            "export |default () => 1;",
            "/** says it */ export /* a */ |default async () => 1;",
        ] {
            let asked = asked("a.ts", marked).unwrap();
            assert_eq!(asked.subjects[0].name, "default", "{marked}");
            assert_eq!(asked.subjects[0].reach, Reach::Importers, "{marked}");
        }
    }

    #[test]
    fn where_nothing_is_declared() {
        for (marked, reason) in [
            ("let a = |b;", Reason::NoSymbol),
            ("let a = b|;", Reason::NoSymbol),
            ("|let a;", Reason::NoSymbol),
            ("let a = \"|b\";", Reason::NoSymbol),
            ("class A { |[b] = 1 }", Reason::Unsupported),
            ("class A { |[Symbol.iterator]() {} }", Reason::Unsupported),
            ("run(class { |constructor() {} });", Reason::Unsupported),
            ("declare module \"|./b\" {}", Reason::Unsupported),
            ("declare module |\"*.svg\" {}", Reason::Unsupported),
            ("export {}; declare module \"|b\" {}", Reason::Unsupported),
        ] {
            let refusal = asked("a.ts", marked).unwrap_err();
            assert_eq!(refusal.reason, reason, "{marked}: {refusal:?}");
        }
        // Whoever imports this one writes the same.
        let whole = "declare module \"|b\" {}";
        assert_eq!(reach("a.d.ts", whole), Reach::Importers);
    }
}
