//! The syntax tree. Nodes point to their parents, because most questions go outwards: what does this name stand in?

use std::cell::{Cell, OnceCell};
use std::fmt;

use super::arena::Arena;
use super::token::T;

pub type N<'a> = &'a Node<'a>;
pub type Ns<'a> = &'a [N<'a>];

pub struct Node<'a> {
    /// A number of its own in the whole question.
    pub id: u32,
    /// The file it stands in.
    pub file: u32,
    /// Where it begins and ends in the text, in bytes.
    pub start: u32,
    pub end: u32,
    parent: Cell<Option<N<'a>>>,
    pub kind: Kind<'a>,
}

impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Node<'_> {}

impl fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}..{}", self.kind.title(), self.start, self.end)
    }
}

/// What is written in front of a declaration, and what its form says.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags(u32);

impl Flags {
    pub const NONE: Flags = Flags(0);
    pub const STATIC: Flags = Flags(1);
    pub const FINAL: Flags = Flags(1 << 1);
    pub const CONST: Flags = Flags(1 << 2);
    pub const LATE: Flags = Flags(1 << 3);
    pub const VAR: Flags = Flags(1 << 4);
    pub const GETTER: Flags = Flags(1 << 5);
    pub const SETTER: Flags = Flags(1 << 6);
    pub const OPERATOR: Flags = Flags(1 << 7);
    pub const FACTORY: Flags = Flags(1 << 8);
    pub const ASYNC: Flags = Flags(1 << 9);
    pub const GENERATOR: Flags = Flags(1 << 10);
    /// A parameter in `[…]` or `{…}`.
    pub const OPTIONAL: Flags = Flags(1 << 11);
    /// A parameter in `{…}`.
    pub const NAMED: Flags = Flags(1 << 12);
    /// `this.x`
    pub const THIS: Flags = Flags(1 << 13);
    /// `super.x`
    pub const SUPER: Flags = Flags(1 << 14);
    /// A parameter of a primary constructor that also declares a field.
    pub const DECLARING: Flags = Flags(1 << 15);
    /// The body of a primary constructor: `this : a = 1;`
    pub const PRIMARY_BODY: Flags = Flags(1 << 16);

    pub fn has(self, flag: Flags) -> bool {
        self.0 & flag.0 != 0
    }
}

impl std::ops::BitOr for Flags {
    type Output = Flags;
    fn bitor(self, other: Flags) -> Flags {
        Flags(self.0 | other.0)
    }
}

impl std::ops::BitOrAssign for Flags {
    fn bitor_assign(&mut self, other: Flags) {
        self.0 |= other.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassKind {
    Class,
    Mixin,
    Enum,
    Extension,
    ExtensionType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectiveKind {
    Library,
    Import,
    Export,
    Part,
    PartOf,
}

/// `library`, `import`, `export`, `part` or `part of`.
pub struct Directive<'a> {
    pub kind: DirectiveKind,
    pub meta: Ns<'a>,
    /// What stands between the quotation marks; empty when there are none, as in `part of a.b;`
    pub uri: &'a str,
    /// What conditions put in its place, each with its condition: `if (dart.library.io) 'other.dart'`.
    pub others: &'a [(&'a str, &'a str)],
    /// The words of the name of a library, and those of conditions.
    pub words: Ns<'a>,
    pub prefix: Option<N<'a>>,
    pub combinators: Ns<'a>,
}

/// A class, mixin, enum, extension or extension type.
pub struct Class<'a> {
    pub kind: ClassKind,
    /// Nothing for an extension without a name.
    pub name: Option<N<'a>>,
    pub type_params: Ns<'a>,
    /// `extends A`, and the `A` of `class B = A with M;`
    pub extends: Option<N<'a>>,
    /// Of a mixin or an extension.
    pub on: Ns<'a>,
    pub with: Ns<'a>,
    pub implements: Ns<'a>,
    /// The primary constructor.
    pub primary: Option<N<'a>>,
    pub meta: Ns<'a>,
    /// Where the opening brace stands.
    pub body: u32,
    /// Those of its members that were read with the file, because asked names stand in them. In the order of the text.
    pub asked: Ns<'a>,
    /// Nothing as long as nobody needed them; `parser::members_of` finds them then.
    pub members: OnceCell<&'a Members<'a>>,
}

impl<'a> Class<'a> {
    pub fn word(&self) -> &'a str {
        self.name.map_or("", |n| n.word())
    }
}

/// What stands between the braces of a class. The tree of a member is made when somebody needs it: a generated class can
/// have thousands of them, and nearly every question is about a few.
pub struct Members<'a> {
    /// In the order of the text, without those that were not understood.
    pub all: &'a [Member<'a>],
    /// The names that somebody can ask for, so none of constructors. Sorted.
    names: &'a [Named<'a>],
    /// Parts that were not understood.
    pub broken: &'a [(u32, u32)],
}

pub struct Member<'a> {
    /// Where it begins.
    pub start: u32,
    pub sort: Sort,
    pub tree: OnceCell<N<'a>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// One of an enum.
    Constant,
    /// Also the body of a primary constructor.
    Constructor,
    Other,
}

struct Named<'a> {
    name: &'a str,
    /// The numbers of the members: one, or a getter and a setter.
    members: &'a [u32],
    trees: OnceCell<Ns<'a>>,
}

impl<'a> Members<'a> {
    /// The trees in `list` may lie in another arena, because only what they say is kept. Those of `asked` are kept.
    pub fn new(arena: &'a Arena, list: &[N], asked: Ns<'a>) -> &'a Members<'a> {
        let mut found = Found::default();
        let mut asked = asked.iter().copied().peekable();
        let mut behind = 0;
        for member in list {
            while let Some(own) = asked.next_if(|own| own.start <= member.start) {
                behind = own.end;
                found.add(own, Some(own));
            }
            if member.start >= behind {
                found.add(member, None);
            }
        }
        asked.for_each(|own| found.add(own, Some(own)));
        let Found {
            all,
            mut names,
            broken,
        } = found;
        names.sort_by(|a, b| a.0.cmp(&b.0));
        let same = names.chunk_by(|a, b| a.0 == b.0);
        let names: Vec<Named> = same
            .map(|same| {
                let mut members: Vec<u32> = same.iter().map(|&(_, number)| number).collect();
                members.dedup();
                Named {
                    name: arena.text(&same[0].0),
                    members: arena.list(&members),
                    trees: OnceCell::new(),
                }
            })
            .collect();
        arena.alloc(Members {
            all: arena.row(all.into_iter()),
            names: arena.row(names.into_iter()),
            broken: arena.list(&broken),
        })
    }

    /// Nothing here is understood.
    pub fn lost(arena: &'a Arena, whole: (u32, u32)) -> &'a Members<'a> {
        arena.alloc(Members {
            all: &[],
            names: &[],
            broken: arena.list(&[whole]),
        })
    }

    /// The members with this name: one, or a getter and a setter. `read` makes the tree of one that has none.
    pub fn named(
        &'a self,
        arena: &'a Arena,
        name: &str,
        read: impl Fn(&'a Member<'a>) -> N<'a>,
    ) -> Ns<'a> {
        let Ok(at) = self.names.binary_search_by_key(&name, |one| one.name) else {
            return &[];
        };
        let one = &self.names[at];
        one.trees.get_or_init(|| {
            let trees = one.members.iter().filter_map(|&number| {
                let tree = read(&self.all[number as usize]);
                match tree.kind {
                    Kind::Fields(fields) => {
                        fields.list.iter().copied().find(|one| one.name() == name)
                    }
                    _ => Some(tree),
                }
            });
            arena.list(&trees.collect::<Vec<_>>())
        })
    }
}

/// What the members of a class say, before it is kept.
#[derive(Default)]
struct Found<'a> {
    all: Vec<Member<'a>>,
    names: Vec<(String, u32)>,
    broken: Vec<(u32, u32)>,
}

impl<'a> Found<'a> {
    fn add(&mut self, member: N, own: Option<N<'a>>) {
        let number = self.all.len() as u32;
        let mut name = |name: &str| self.names.push((name.to_owned(), number));
        let sort = match member.kind {
            Kind::Error => return self.broken.push((member.start, member.end)),
            Kind::Fields(fields) => {
                fields.list.iter().for_each(|field| name(field.name()));
                Sort::Other
            }
            Kind::Function(_) => {
                name(member.name());
                Sort::Other
            }
            Kind::EnumConstant(_) => {
                name(member.name());
                Sort::Constant
            }
            Kind::Constructor(_) => Sort::Constructor,
            _ => Sort::Other,
        };
        self.all.push(Member {
            start: member.start,
            sort,
            tree: own.map_or_else(OnceCell::new, OnceCell::from),
        });
    }
}

/// `typedef A = B;` or `typedef B A(C c);`
pub struct Alias<'a> {
    pub name: N<'a>,
    pub type_params: Ns<'a>,
    pub ty: N<'a>,
    pub meta: Ns<'a>,
}

/// Functions, methods, accessors, operators and closures.
pub struct Function<'a> {
    /// Of an operator its sign; closures have none.
    pub name: Option<N<'a>>,
    pub word: &'a str,
    pub flags: Flags,
    pub returns: Option<N<'a>>,
    pub type_params: Ns<'a>,
    pub params: Ns<'a>,
    pub body: Body<'a>,
    pub meta: Ns<'a>,
}

#[derive(Clone, Copy)]
pub enum Body<'a> {
    None,
    /// Nobody needed it.
    Skipped,
    Block(N<'a>),
    /// `=> value`
    Value(N<'a>),
}

impl<'a> Body<'a> {
    pub fn node(self) -> Option<N<'a>> {
        match self {
            Body::Block(n) | Body::Value(n) => Some(n),
            Body::None | Body::Skipped => None,
        }
    }
}

/// A constructor; also a primary one, which stands in the head of its class.
pub struct Constructor<'a> {
    /// `Circle` in `Circle.round(…)`, or the word `new`.
    pub head: Option<N<'a>>,
    pub name: Option<N<'a>>,
    /// Empty for the unnamed constructor, also when it is called `new`.
    pub word: &'a str,
    pub flags: Flags,
    pub params: Ns<'a>,
    /// `factory A() = B;`
    pub redirect: Option<N<'a>>,
    pub initializers: Ns<'a>,
    pub body: Body<'a>,
    pub meta: Ns<'a>,
}

pub struct Parameter<'a> {
    pub name: Option<N<'a>>,
    pub flags: Flags,
    pub ty: Option<N<'a>>,
    pub default: Option<N<'a>>,
    pub meta: Ns<'a>,
}

/// `final int a = 1, b;` in a class, at the top level or in a block.
pub struct Variables<'a> {
    pub flags: Flags,
    pub ty: Option<N<'a>>,
    pub list: Ns<'a>,
    pub meta: Ns<'a>,
}

pub struct EnumConstant<'a> {
    pub name: N<'a>,
    pub type_args: Ns<'a>,
    /// `one.of(1)`
    pub constructor: Option<N<'a>>,
    pub args: Ns<'a>,
    pub meta: Ns<'a>,
}

/// `if (x) …` and `if (x case Pattern() when y) …`, as a statement and in a collection.
pub struct If<'a> {
    pub subject: N<'a>,
    pub pattern: Option<N<'a>>,
    pub guard: Option<N<'a>>,
    pub then: N<'a>,
    pub other: Option<N<'a>>,
}

pub struct For<'a> {
    /// `await for`
    pub stream: bool,
    pub header: ForHeader<'a>,
    pub body: N<'a>,
}

#[derive(Clone, Copy)]
pub enum ForHeader<'a> {
    /// `for (final x in xs)`
    Each { target: N<'a>, of: N<'a> },
    /// `for (var i = 0; i < 9; i++)`
    Steps {
        first: Option<N<'a>>,
        test: Option<N<'a>>,
        step: Ns<'a>,
    },
}

pub struct Case<'a> {
    pub labels: Ns<'a>,
    /// `None`: `default`
    pub pattern: Option<N<'a>>,
    pub guard: Option<N<'a>>,
    /// Statements, or the one value of a switch expression.
    pub body: Ns<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Literal {
    Null,
    Bool,
    Int,
    Double,
}

#[derive(Clone, Copy)]
pub enum Kind<'a> {
    /// The file. Its declarations are listed by the file itself.
    Unit,
    /// Something that was not understood.
    Error,

    // declarations
    Directive(&'a Directive<'a>),
    /// `show a, b` or `hide a, b`
    Combinator {
        hides: bool,
        names: Ns<'a>,
    },
    Class(&'a Class<'a>),
    Alias(&'a Alias<'a>),
    Function(&'a Function<'a>),
    Constructor(&'a Constructor<'a>),
    Primary(&'a Constructor<'a>),
    Fields(&'a Variables<'a>),
    Variable {
        name: N<'a>,
        flags: Flags,
        value: Option<N<'a>>,
    },
    Parameter(&'a Parameter<'a>),
    TypeParameter {
        name: N<'a>,
        bound: Option<N<'a>>,
        meta: Ns<'a>,
    },
    EnumConstant(&'a EnumConstant<'a>),
    /// `: a = 1`
    FieldInitializer {
        name: N<'a>,
        value: N<'a>,
    },
    /// `: this.named(1)` or `: super(1)`
    ConstructorCall {
        of_super: bool,
        name: Option<N<'a>>,
        args: Ns<'a>,
    },
    Annotation {
        target: N<'a>,
        type_args: Ns<'a>,
        args: Ns<'a>,
    },

    // types
    /// `prefix.Name<Args>.constructor`; `prefix` may also be the class of a constructor `Name`.
    NamedType {
        prefix: Option<N<'a>>,
        name: N<'a>,
        args: Ns<'a>,
        constructor: Option<N<'a>>,
    },
    FunctionType {
        returns: Option<N<'a>>,
        type_params: Ns<'a>,
        params: Ns<'a>,
    },
    RecordType {
        fields: Ns<'a>,
    },
    RecordTypeField {
        named: bool,
        ty: N<'a>,
        name: Option<N<'a>>,
        meta: Ns<'a>,
    },

    // statements
    Block(Ns<'a>),
    Locals(&'a Variables<'a>),
    /// `final (a, b) = value;` The value is missing in a loop: `for (final (a, b) in …)`
    PatternDeclaration {
        pattern: N<'a>,
        value: Option<N<'a>>,
    },
    PatternAssignment {
        pattern: N<'a>,
        value: N<'a>,
    },
    Expression(N<'a>),
    If(&'a If<'a>),
    For(&'a For<'a>),
    While {
        test: N<'a>,
        body: N<'a>,
    },
    Do {
        body: N<'a>,
        test: N<'a>,
    },
    Switch {
        subject: N<'a>,
        cases: Ns<'a>,
    },
    Case(&'a Case<'a>),
    Try {
        body: N<'a>,
        catches: Ns<'a>,
        finally: Option<N<'a>>,
    },
    Catch {
        ty: Option<N<'a>>,
        params: Ns<'a>,
        body: N<'a>,
    },
    Return(Option<N<'a>>),
    /// `break`, `continue` or `rethrow`
    Jump {
        label: Option<N<'a>>,
    },
    Assert(Ns<'a>),
    /// `yield value;` or, with `all`, `yield* value;`
    Yield {
        value: N<'a>,
        all: bool,
    },
    Labeled {
        label: N<'a>,
        statement: N<'a>,
    },
    Empty,

    // expressions
    Name(&'a str),
    /// `a.b` and `a?.b`
    Member {
        target: N<'a>,
        name: N<'a>,
        null_aware: bool,
    },
    Call {
        callee: N<'a>,
        type_args: Ns<'a>,
        args: Ns<'a>,
    },
    /// Only with `new` or `const`; without a word in front it is a call.
    New {
        ty: N<'a>,
        args: Ns<'a>,
    },
    Index {
        target: N<'a>,
        index: N<'a>,
        null_aware: bool,
    },
    Cascade {
        target: N<'a>,
        sections: Ns<'a>,
    },
    /// What stands in front of the two dots, seen from behind them.
    CascadeTarget,
    /// `name: value`, in a call or a record
    Argument {
        name: N<'a>,
        value: N<'a>,
    },
    Closure(&'a Function<'a>),
    /// `-a`, `!a`, `~a`, `++a`, `--a`
    Unary {
        sign: T,
        operand: N<'a>,
    },
    /// `a++`, `a--`, `a!`
    Postfix {
        sign: T,
        operand: N<'a>,
    },
    Binary {
        sign: T,
        left: N<'a>,
        right: N<'a>,
    },
    Assignment {
        sign: T,
        target: N<'a>,
        value: N<'a>,
    },
    Conditional {
        test: N<'a>,
        then: N<'a>,
        other: N<'a>,
    },
    Is {
        value: N<'a>,
        ty: N<'a>,
        not: bool,
    },
    As {
        value: N<'a>,
        ty: N<'a>,
    },
    Await(N<'a>),
    Throw(N<'a>),
    Literal(Literal),
    /// `#a.b`
    Symbol(Ns<'a>),
    Text(Ns<'a>),
    ListLiteral {
        type_args: Ns<'a>,
        items: Ns<'a>,
    },
    SetOrMap {
        type_args: Ns<'a>,
        items: Ns<'a>,
    },
    Entry {
        key: N<'a>,
        value: N<'a>,
    },
    Spread(N<'a>),
    /// `?a`, left out when it is null
    NullElement(N<'a>),
    IfElement(&'a If<'a>),
    ForElement(&'a For<'a>),
    Record(Ns<'a>),
    This,
    Super,
    SwitchExpression {
        subject: N<'a>,
        cases: Ns<'a>,
    },
    /// `.name`, where the type is known from around it
    Shorthand {
        name: N<'a>,
    },
    /// `f<int>` without a call
    Instantiation {
        target: N<'a>,
        type_args: Ns<'a>,
    },

    // patterns
    /// Declares a variable, or with `assigns` gives a value to one that exists.
    VariablePattern {
        ty: Option<N<'a>>,
        name: N<'a>,
        assigns: bool,
    },
    ConstantPattern(N<'a>),
    ObjectPattern {
        ty: N<'a>,
        fields: Ns<'a>,
    },
    RecordPattern(Ns<'a>),
    /// `name: pattern`, `:pattern` (then `from_pattern`) or only a pattern
    FieldPattern {
        name: Option<N<'a>>,
        from_pattern: bool,
        pattern: N<'a>,
    },
    ListPattern {
        type_args: Ns<'a>,
        items: Ns<'a>,
    },
    MapPattern {
        type_args: Ns<'a>,
        entries: Ns<'a>,
    },
    RestPattern(Option<N<'a>>),
    /// `a || b`, `a && b`
    LogicalPattern {
        sign: T,
        left: N<'a>,
        right: N<'a>,
    },
    CastPattern {
        pattern: N<'a>,
        ty: N<'a>,
    },
    /// `a?`, `a!`
    NullPattern(N<'a>),
    /// `> 1`
    RelationalPattern(N<'a>),
}

impl<'a> Node<'a> {
    /// Makes a node and tells its children about it.
    pub fn new(arena: &'a Arena, file: u32, start: u32, end: u32, kind: Kind<'a>) -> N<'a> {
        let node = arena.alloc(Node {
            id: arena.number(),
            file,
            start,
            end,
            parent: Cell::new(None),
            kind,
        });
        node.each_child(|child| child.set_parent(node));
        node
    }

    pub fn parent(&self) -> Option<N<'a>> {
        self.parent.get()
    }

    pub fn set_parent(&self, parent: N<'a>) {
        self.parent.set(Some(parent));
    }

    /// The nodes around it, the nearest first.
    pub fn ancestors(&self) -> impl Iterator<Item = N<'a>> + use<'a> {
        std::iter::successors(self.parent(), |n| n.parent())
    }

    /// The word of a name, else nothing.
    pub fn word(&self) -> &'a str {
        match self.kind {
            Kind::Name(word) => word,
            _ => "",
        }
    }

    /// The node of the name that this declares.
    pub fn name_node(&self) -> Option<N<'a>> {
        match self.kind {
            Kind::Class(c) => c.name,
            Kind::Alias(a) => Some(a.name),
            Kind::Function(f) => f.name,
            Kind::Constructor(c) | Kind::Primary(c) => c.name,
            Kind::Parameter(p) => p.name,
            Kind::EnumConstant(c) => Some(c.name),
            Kind::Variable { name, .. }
            | Kind::TypeParameter { name, .. }
            | Kind::VariablePattern { name, .. } => Some(name),
            Kind::Directive(d) => d.prefix,
            _ => None,
        }
    }

    /// The name that this declares; empty when it has none.
    pub fn name(&self) -> &'a str {
        match self.kind {
            Kind::Function(f) => f.word,
            Kind::Constructor(c) | Kind::Primary(c) => c.word,
            _ => self.name_node().map_or("", |n| n.word()),
        }
    }

    pub fn flags(&self) -> Flags {
        match self.kind {
            Kind::Function(f) | Kind::Closure(f) => f.flags,
            Kind::Constructor(c) | Kind::Primary(c) => c.flags,
            Kind::Fields(v) | Kind::Locals(v) => v.flags,
            Kind::Variable { flags, .. } => flags,
            Kind::Parameter(p) => p.flags,
            Kind::EnumConstant(_) => Flags::STATIC | Flags::CONST,
            _ => Flags::NONE,
        }
    }

    pub fn has(&self, flag: Flags) -> bool {
        self.flags().has(flag)
    }

    /// Does this name stand in the place of `slot`?
    pub fn is(&self, slot: Option<N<'a>>) -> bool {
        slot.is_some_and(|n| n.id == self.id)
    }

    pub fn is_in(&self, list: Ns<'a>) -> bool {
        list.iter().any(|n| n.id == self.id)
    }

    /// Looks at this node and all below it in the order of the text. `look` says whether to go further down.
    pub fn walk(&'a self, mut look: impl FnMut(N<'a>) -> bool) {
        let mut open = vec![self];
        while let Some(node) = open.pop() {
            if look(node) {
                let first = open.len();
                node.each_child(|child| open.push(child));
                open[first..].reverse();
            }
        }
    }

    /// The nodes directly below this one, in the order of the text. What nobody has read yet is left out.
    pub fn each_child(&self, mut f: impl FnMut(N<'a>)) {
        let f = &mut f;
        match self.kind {
            Kind::Unit | Kind::Error | Kind::Empty | Kind::Name(_) | Kind::Literal(_) => {}
            Kind::CascadeTarget | Kind::This | Kind::Super => {}
            Kind::Combinator { names, .. } | Kind::Symbol(names) => all(names, f),
            Kind::Directive(d) => {
                all(d.meta, f);
                all(d.words, f);
                one(d.prefix, f);
                all(d.combinators, f);
            }
            Kind::Class(c) => {
                all(c.meta, f);
                one(c.name, f);
                all(c.type_params, f);
                one(c.primary, f);
                one(c.extends, f);
                all(c.on, f);
                all(c.with, f);
                all(c.implements, f);
                match c.members.get() {
                    Some(members) => {
                        let trees = members.all.iter().filter_map(|member| member.tree.get());
                        trees.for_each(|tree| f(tree));
                    }
                    None => all(c.asked, f),
                }
            }
            Kind::Alias(a) => {
                all(a.meta, f);
                f(a.name);
                all(a.type_params, f);
                f(a.ty);
            }
            Kind::Function(d) | Kind::Closure(d) => {
                all(d.meta, f);
                one(d.returns, f);
                one(d.name, f);
                all(d.type_params, f);
                all(d.params, f);
                one(d.body.node(), f);
            }
            Kind::Constructor(c) | Kind::Primary(c) => {
                all(c.meta, f);
                one(c.head, f);
                one(c.name, f);
                all(c.params, f);
                one(c.redirect, f);
                all(c.initializers, f);
                one(c.body.node(), f);
            }
            Kind::Fields(v) | Kind::Locals(v) => {
                all(v.meta, f);
                one(v.ty, f);
                all(v.list, f);
            }
            Kind::Variable { name, value, .. } => {
                f(name);
                one(value, f);
            }
            Kind::Parameter(p) => {
                all(p.meta, f);
                one(p.ty, f);
                one(p.name, f);
                one(p.default, f);
            }
            Kind::TypeParameter { name, bound, meta } => {
                all(meta, f);
                f(name);
                one(bound, f);
            }
            Kind::EnumConstant(c) => {
                all(c.meta, f);
                f(c.name);
                all(c.type_args, f);
                one(c.constructor, f);
                all(c.args, f);
            }
            Kind::FieldInitializer { name, value } | Kind::Argument { name, value } => {
                f(name);
                f(value);
            }
            Kind::ConstructorCall { name, args, .. } => {
                one(name, f);
                all(args, f);
            }
            Kind::Annotation {
                target,
                type_args,
                args,
            } => {
                f(target);
                all(type_args, f);
                all(args, f);
            }
            Kind::NamedType {
                prefix,
                name,
                args,
                constructor,
            } => {
                one(prefix, f);
                f(name);
                all(args, f);
                one(constructor, f);
            }
            Kind::FunctionType {
                returns,
                type_params,
                params,
            } => {
                one(returns, f);
                all(type_params, f);
                all(params, f);
            }
            Kind::RecordType { fields } => all(fields, f),
            Kind::RecordTypeField { ty, name, meta, .. } => {
                all(meta, f);
                f(ty);
                one(name, f);
            }
            Kind::Block(list)
            | Kind::Assert(list)
            | Kind::Text(list)
            | Kind::Record(list)
            | Kind::RecordPattern(list) => all(list, f),
            Kind::PatternDeclaration { pattern, value } => {
                f(pattern);
                one(value, f);
            }
            Kind::PatternAssignment { pattern, value } => {
                f(pattern);
                f(value);
            }
            Kind::Expression(n)
            | Kind::Yield { value: n, .. }
            | Kind::Await(n)
            | Kind::Throw(n)
            | Kind::Spread(n)
            | Kind::NullElement(n)
            | Kind::Shorthand { name: n }
            | Kind::ConstantPattern(n)
            | Kind::NullPattern(n)
            | Kind::RelationalPattern(n)
            | Kind::Unary { operand: n, .. }
            | Kind::Postfix { operand: n, .. } => f(n),
            Kind::If(i) | Kind::IfElement(i) => {
                f(i.subject);
                one(i.pattern, f);
                one(i.guard, f);
                f(i.then);
                one(i.other, f);
            }
            Kind::For(l) | Kind::ForElement(l) => {
                match l.header {
                    ForHeader::Each { target, of } => {
                        f(target);
                        f(of);
                    }
                    ForHeader::Steps { first, test, step } => {
                        one(first, f);
                        one(test, f);
                        all(step, f);
                    }
                }
                f(l.body);
            }
            Kind::While { test: a, body: b } | Kind::Do { body: a, test: b } => {
                f(a);
                f(b);
            }
            Kind::Switch { subject, cases } | Kind::SwitchExpression { subject, cases } => {
                f(subject);
                all(cases, f);
            }
            Kind::Case(c) => {
                all(c.labels, f);
                one(c.pattern, f);
                one(c.guard, f);
                all(c.body, f);
            }
            Kind::Try {
                body,
                catches,
                finally,
            } => {
                f(body);
                all(catches, f);
                one(finally, f);
            }
            Kind::Catch { ty, params, body } => {
                one(ty, f);
                all(params, f);
                f(body);
            }
            Kind::Return(n) | Kind::Jump { label: n } | Kind::RestPattern(n) => one(n, f),
            Kind::Labeled { label, statement } => {
                f(label);
                f(statement);
            }
            Kind::Member { target, name, .. } => {
                f(target);
                f(name);
            }
            Kind::Call {
                callee,
                type_args,
                args,
            } => {
                f(callee);
                all(type_args, f);
                all(args, f);
            }
            Kind::New { ty, args } => {
                f(ty);
                all(args, f);
            }
            Kind::Index {
                target: a,
                index: b,
                ..
            }
            | Kind::Binary {
                left: a, right: b, ..
            }
            | Kind::Assignment {
                target: a,
                value: b,
                ..
            }
            | Kind::Is {
                value: a, ty: b, ..
            }
            | Kind::As { value: a, ty: b }
            | Kind::Entry { key: a, value: b }
            | Kind::LogicalPattern {
                left: a, right: b, ..
            }
            | Kind::CastPattern { pattern: a, ty: b } => {
                f(a);
                f(b);
            }
            Kind::Cascade { target, sections } => {
                f(target);
                all(sections, f);
            }
            Kind::Conditional { test, then, other } => {
                f(test);
                f(then);
                f(other);
            }
            Kind::ListLiteral { type_args, items }
            | Kind::SetOrMap { type_args, items }
            | Kind::ListPattern { type_args, items }
            | Kind::MapPattern {
                type_args,
                entries: items,
            } => {
                all(type_args, f);
                all(items, f);
            }
            Kind::Instantiation { target, type_args } => {
                f(target);
                all(type_args, f);
            }
            Kind::VariablePattern { ty, name, .. } => {
                one(ty, f);
                f(name);
            }
            Kind::ObjectPattern { ty, fields } => {
                f(ty);
                all(fields, f);
            }
            Kind::FieldPattern { name, pattern, .. } => {
                one(name, f);
                f(pattern);
            }
        }
    }
}

fn one<'a>(node: Option<N<'a>>, f: &mut impl FnMut(N<'a>)) {
    if let Some(n) = node {
        f(n);
    }
}

fn all<'a>(nodes: Ns<'a>, f: &mut impl FnMut(N<'a>)) {
    for n in nodes {
        f(n);
    }
}

impl Kind<'_> {
    /// What a reader calls it, for messages.
    pub fn title(&self) -> &'static str {
        match self {
            Kind::Unit => "file",
            Kind::Error => "unknown syntax",
            Kind::Class(_) => "class",
            Kind::Alias(_) => "typedef",
            Kind::Function(_) => "function",
            Kind::Constructor(_) | Kind::Primary(_) => "constructor",
            Kind::Variable { .. } => "variable",
            Kind::Parameter(_) => "parameter",
            Kind::Name(_) => "name",
            _ => "syntax",
        }
    }
}
