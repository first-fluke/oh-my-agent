//! What Python declares.

use std::collections::HashSet;

use oma_code_core::{Flag, SymbolKind};
use tree_sitter::Node;

use crate::collect::{Collector, Flags, Owner, with};
use crate::parse::{named, walk};

pub(crate) fn module(root: Node, out: &mut Collector) {
    let scope = Scope {
        owner: None,
        of: Of::Module,
        flags: Flags::new(),
    };
    block(root, &scope, &mut Names::default(), out);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Module,
    Class,
    Function,
}

struct Scope {
    owner: Option<Owner>,
    of: Of,
    flags: Flags,
}

/// Names that a scope has already.
#[derive(Default)]
struct Names<'a> {
    /// An assignment declares only the first time.
    assigned: HashSet<&'a str>,
    /// In a class: what `self.name = …` does not declare, because the class or an earlier line does.
    attributes: HashSet<&'a str>,
}

fn block<'a>(node: Node, scope: &Scope, names: &mut Names<'a>, out: &mut Collector<'a>) {
    out.enter(node, |out| {
        for child in named(node) {
            statement(child, child, scope, names, out);
        }
    });
}

/// `whole` is the statement with its decorators.
fn statement<'a>(
    node: Node,
    whole: Node,
    scope: &Scope,
    names: &mut Names<'a>,
    out: &mut Collector<'a>,
) {
    match node.kind() {
        "decorated_definition" => {
            if let Some(inner) = node.child_by_field_name("definition") {
                statement(inner, node, scope, names, out);
            }
        }
        "class_definition" => class(node, whole, scope, out),
        "function_definition" => function(node, whole, scope, names, out),
        "type_alias_statement" => {
            // type Pairs[T] = list[tuple[T, T]]: the name lies in the type on the left
            let mut name = node.named_child(0);
            while let Some(inner) = name.filter(|inner| inner.kind() != "identifier") {
                name = inner.named_child(0);
            }
            if let Some(name) = name {
                let (owner, flags) = (scope.owner, scope.flags.clone());
                out.add(name, SymbolKind::Type, owner, whole.byte_range(), flags);
            }
        }
        "expression_statement" => {
            let kind = match scope.of {
                Of::Class => SymbolKind::Field,
                Of::Module | Of::Function => SymbolKind::Variable,
            };
            for name in assigned(node) {
                if names.assigned.insert(out.text(name)) {
                    let (owner, flags) = (scope.owner, scope.flags.clone());
                    out.add(name, kind, owner, node.byte_range(), flags);
                }
            }
        }
        // These names belong to another scope, whatever is assigned to them here.
        "global_statement" | "nonlocal_statement" => {
            let others = named(node).into_iter().map(|name| out.text(name));
            names.assigned.extend(others);
        }
        kind if is_compound(kind) => {
            let conditional = matches!(kind, "if_statement" | "try_statement" | "match_statement");
            let scope = Scope {
                flags: with(&scope.flags, conditional.then_some(Flag::Conditional)),
                ..*scope
            };
            for child in named(node) {
                if child.kind() == "block" {
                    block(child, &scope, names, out);
                } else if is_compound(child.kind()) {
                    statement(child, child, &scope, names, out);
                }
            }
        }
        _ => {}
    }
}

/// Statements that hold other statements without a scope of their own, and their parts.
fn is_compound(kind: &str) -> bool {
    matches!(
        kind,
        "if_statement"
            | "elif_clause"
            | "else_clause"
            | "try_statement"
            | "except_clause"
            | "except_group_clause"
            | "finally_clause"
            | "with_statement"
            | "for_statement"
            | "while_statement"
            | "match_statement"
            | "case_clause"
    )
}

/// The names that an assignment statement binds: `a = b, (c, *d) = …` binds four.
fn assigned<'t>(statement: Node<'t>) -> Vec<Node<'t>> {
    let mut names = Vec::new();
    for item in named(statement) {
        let mut item = Some(item);
        while let Some(assignment) = item.filter(|item| item.kind() == "assignment") {
            if let Some(left) = assignment.child_by_field_name("left") {
                targets(left, &mut names);
            }
            item = assignment.child_by_field_name("right");
        }
    }
    names.retain(|name| name.kind() == "identifier");
    names
}

/// What stands on the left, each part of a pattern alone.
fn targets<'t>(node: Node<'t>, into: &mut Vec<Node<'t>>) {
    let mut left = vec![node];
    while let Some(node) = left.pop() {
        match node.kind() {
            "pattern_list" | "tuple_pattern" | "list_pattern" | "list_splat_pattern" | "tuple"
            | "as_pattern_target" => left.extend(named(node).into_iter().rev()),
            _ => into.push(node),
        }
    }
}

/// What the decorators are called, without module and arguments: `cached_property`, `setter`.
fn decorators<'a>(whole: Node, out: &Collector<'a>) -> Vec<&'a str> {
    let name = |decorator: Node| {
        let mut name = decorator.named_child(0)?;
        if name.kind() == "call" {
            name = name.child_by_field_name("function")?;
        }
        if name.kind() == "attribute" {
            name = name.child_by_field_name("attribute")?;
        }
        Some(out.text(name))
    };
    let all = named(whole).into_iter();
    all.filter(|child| child.kind() == "decorator")
        .filter_map(name)
        .collect()
}

fn class<'a>(node: Node, whole: Node, scope: &Scope, out: &mut Collector<'a>) {
    let (Some(name), Some(body)) = (
        node.child_by_field_name("name"),
        node.child_by_field_name("body"),
    ) else {
        return;
    };
    let decorated = whole != node;
    let flags = with(&scope.flags, decorated.then_some(Flag::Decorated));
    let (kind, range) = (SymbolKind::Class, whole.byte_range());
    let class = out.add(name, kind, scope.owner, range, flags);
    let bases = node.child_by_field_name("superclasses");
    let has_bases = bases.is_some_and(|bases| bases.named_child_count() > 0);
    // Whether the class around it has bases says nothing about this one.
    let mut flags = scope.flags.clone();
    flags.remove(&Flag::Heritage);
    let scope = Scope {
        owner: Some(class),
        of: Of::Class,
        flags: with(&flags, has_bases.then_some(Flag::Heritage)),
    };
    let mut names = Names::default();
    own_names(body, &mut names.attributes, out);
    block(body, &scope, &mut names, out);
}

/// The names that the body of a class declares, wherever in it they stand.
fn own_names<'a>(node: Node, into: &mut HashSet<&'a str>, out: &Collector<'a>) {
    for child in named(node) {
        match child.kind() {
            "class_definition" | "function_definition" => {
                into.extend(child.child_by_field_name("name").map(|name| out.text(name)));
            }
            "expression_statement" => {
                into.extend(assigned(child).into_iter().map(|name| out.text(name)));
            }
            "decorated_definition" | "block" => own_names(child, into, out),
            kind if is_compound(kind) => own_names(child, into, out),
            _ => {}
        }
    }
}

fn function<'a>(
    node: Node,
    whole: Node,
    scope: &Scope,
    names: &mut Names<'a>,
    out: &mut Collector<'a>,
) {
    let (Some(name), Some(body)) = (
        node.child_by_field_name("name"),
        node.child_by_field_name("body"),
    ) else {
        return;
    };
    let decorators = decorators(whole, out);
    let is = |any: &[&str]| decorators.iter().any(|name| any.contains(name));
    let mut flags = scope.flags.clone();
    flags.extend((whole != node).then_some(Flag::Decorated));
    flags.extend(is(&["overload"]).then_some(Flag::Signature));
    flags.extend(is(&["staticmethod"]).then_some(Flag::Static));
    flags.extend(is(&["abstractmethod"]).then_some(Flag::Abstract));
    flags.extend(is(&["override"]).then_some(Flag::Override));
    let kind = match scope.of {
        Of::Class if is(&["property", "cached_property", "getter"]) => SymbolKind::Getter,
        Of::Class if is(&["setter"]) => SymbolKind::Setter,
        Of::Class => SymbolKind::Method,
        Of::Module | Of::Function => SymbolKind::Function,
    };
    let function = out.add(name, kind, scope.owner, whole.byte_range(), flags);
    if scope.of == Of::Class
        && !is(&["staticmethod"])
        && let Some(this) = first_parameter(node)
    {
        attributes(body, out.text(this), scope, names, out);
    }
    let inner = Scope {
        owner: Some(function),
        of: Of::Function,
        flags: Flags::from([Flag::Local]),
    };
    block(body, &inner, &mut Names::default(), out);
}

/// The name of the first parameter, which is the object itself in a method.
fn first_parameter(function: Node) -> Option<Node> {
    let parameters = named(function.child_by_field_name("parameters")?);
    let first = parameters
        .into_iter()
        .find(|parameter| parameter.kind() != "comment")?;
    let name = match first.kind() {
        "identifier" => first,
        _ => first.named_child(0)?, // self: Self
    };
    (name.kind() == "identifier").then_some(name)
}

/// `self.name = …` in a method declares `name` when nothing did before.
fn attributes<'a>(
    body: Node,
    this: &str,
    scope: &Scope,
    names: &mut Names<'a>,
    out: &mut Collector<'a>,
) {
    walk(body, |node| {
        let bound = match node.kind() {
            "assignment" | "for_statement" => node.child_by_field_name("left"),
            "as_pattern" => node.child_by_field_name("alias"),
            "expression_statement" | "block" | "function_definition" | "decorated_definition" => {
                None
            }
            // `with (open(a) as self.a, open(b) as self.b):`
            "with_clause" | "with_item" | "tuple" | "parenthesized_expression" | "ERROR" => None,
            kind if is_compound(kind) => None,
            // A class has a `self` of its own. In all others, and that is most of a method, nothing is declared.
            _ => return false,
        };
        let mut parts = Vec::new();
        if let Some(bound) = bound {
            targets(bound, &mut parts);
        }
        for part in parts {
            let (Some(object), Some(name)) = (
                part.child_by_field_name("object"),
                part.child_by_field_name("attribute"),
            ) else {
                continue;
            };
            if object.kind() == "identifier"
                && out.text(object) == this
                && names.attributes.insert(out.text(name))
            {
                let flags = with(&scope.flags, [Flag::SelfAttribute]);
                let whole = node.byte_range();
                out.add(name, SymbolKind::Field, scope.owner, whole, flags);
            }
        }
        true
    });
}

#[cfg(test)]
mod tests {
    use crate::testing::check;

    #[test]
    fn statements() {
        let text = r#"
import os, json as j
from typing import overload
one = two = 1  #: Variable one; Variable two
three: int  #: Variable three
four: int = 1  #: Variable four
five, (six, *seven) = value  #: Variable five; Variable six; Variable seven
one = 2
one += 1
table["key"] = one.attribute = 1
type Pairs[T] = list[tuple[T, T]]  #: Type Pairs
type Plain = int  #: Type Plain
def function(a, b=1): pass  #: Function function
async def later(): pass  #: Function later
@overload
def over(a: int) -> int: ...  #: Function over Decorated Signature
@overload
def over(a: str) -> str: ...  #: Function over Decorated Signature
def over(a): return a  #: Function over
if os.name == "nt":
    path = 1  #: Variable path Conditional
    def pick(): return 1  #: Function pick Conditional
elif other:
    path = 2
else:
    def pick(): return 2  #: Function pick Conditional
try:
    import fast
except ImportError:
    fast = None  #: Variable fast Conditional
else:
    flag = True  #: Variable flag Conditional
finally:
    done = 1  #: Variable done Conditional
with open(path) as handle:
    content = handle.read()  #: Variable content
for item in items:
    last = item  #: Variable last
while True:
    turn = 1  #: Variable turn
match value:
    case [first, *rest]:
        matched = first  #: Variable matched Conditional
if (walrus := 1): pass
"#;
        check("a.py", text);
    }

    #[test]
    fn members() {
        let text = r#"
@dataclass(frozen=True)
class Order(Base, metaclass=Meta):  #: Class Order Decorated
    """Text."""
    total: int = 0  #: Field Order/total Heritage
    first, second = 1, 2  #: Field Order/first Heritage; Field Order/second Heritage
    __slots__ = ("a", "b")  #: Field Order/__slots__ Heritage
    class Meta:  #: Class Order/Meta Heritage
        ordering = ["total"]  #: Field Order/Meta/ordering
    def __init__(self, late):  #: Method Order/__init__ Heritage
        self.total = 1
        self.late = late  #: Field Order/late Heritage SelfAttribute
        self.one = self.two = 1  #: Field Order/one Heritage SelfAttribute; Field Order/two Heritage SelfAttribute
        self.three, (self.four, other.five) = 1, (2, 3)  #: Field Order/three Heritage SelfAttribute; Field Order/four Heritage SelfAttribute
        self.deep.attribute = 1
        if late:
            self.typed: int = 1  #: Field Order/typed Heritage SelfAttribute
        for self.each in late: pass  #: Field Order/each Heritage SelfAttribute
        with late as self.handle: pass  #: Field Order/handle Heritage SelfAttribute
        with (open(late) as self.a, late as self.b): pass  #: Field Order/a Heritage SelfAttribute; Field Order/b Heritage SelfAttribute
        match late:
            case 1: self.case = 1  #: Field Order/case Heritage SelfAttribute
            case _:
                try: pass
                except* Error: self.failed = 1  #: Field Order/failed Heritage SelfAttribute
                else: self.fine = 1  #: Field Order/fine Heritage SelfAttribute
                finally: self.done = 1  #: Field Order/done Heritage SelfAttribute
        def nested():  #: Function Order/__init__/nested Local
            self.from_nested = 1  #: Field Order/from_nested Heritage SelfAttribute
        class Other:  #: Class Order/__init__/Other Local
            def set(self): self.of_other = 1  #: Method Order/__init__/Other/set Local; Field Order/__init__/Other/of_other Local SelfAttribute
    @property
    def price(self) -> int: return self._price  #: Getter Order/price Decorated Heritage
    @price.setter
    def price(self, value): self._price = value  #: Setter Order/price Decorated Heritage; Field Order/_price Heritage SelfAttribute
    @functools.cached_property
    def cached(self): self.cached = 1  #: Getter Order/cached Decorated Heritage
    @staticmethod
    def make(self): self.not_an_attribute = 1  #: Method Order/make Static Decorated Heritage
    @classmethod
    def build(cls): cls.made = 1  #: Method Order/build Decorated Heritage; Field Order/made Heritage SelfAttribute
    @abstractmethod
    def area(this): this.other_name = 1  #: Method Order/area Abstract Decorated Heritage; Field Order/other_name Heritage SelfAttribute
    @override
    def last(self): self.after = 1  #: Method Order/last Override Decorated Heritage
    after: int  #: Field Order/after Heritage
    if True:
        conditional = 1  #: Field Order/conditional Heritage Conditional
"#;
        check("a.py", text);
    }

    #[test]
    fn inside_of_functions() {
        let text = r#"
def outer():  #: Function outer
    global counter, made
    counter = 1
    local = 1  #: Variable outer/local Local
    local = 2
    def inner():  #: Function outer/inner Local
        nonlocal local
        local = 3
        deep = 1  #: Variable outer/inner/deep Local
    class Inside:  #: Class outer/Inside Local
        value = 1  #: Field outer/Inside/value Local
        def method(self): self.found = 1  #: Method outer/Inside/method Local; Field outer/Inside/found Local SelfAttribute
    if local:
        branch = 1  #: Variable outer/branch Local Conditional
    return lambda: local
"#;
        check("a.py", text);
    }

    #[test]
    fn a_stub() {
        let text = r#"
class A:  #: Class A
    x: int  #: Field A/x
    def f(self) -> int: ...  #: Method A/f
    @property
    def g(self) -> int: ...  #: Getter A/g Decorated
def h(a: int = ...) -> None: ...  #: Function h
VERSION: str  #: Variable VERSION
"#;
        check("a.pyi", text);
    }
}
