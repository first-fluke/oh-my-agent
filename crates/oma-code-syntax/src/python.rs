//! What Python declares, as the parser of ruff reads it. `ty` has the same one.
//!
//! That parser never gives up: it notes a mistake where it notices it, and goes on with the next statement. What stands in
//! front of the statement with a mistake was read as what it is.

use std::collections::HashSet;
use std::ops::Range;

use oma_code_core::{Flag, SymbolKind};
use ruff_python_ast::{
    Decorator, ExceptHandler, Expr, PySourceType, Stmt, StmtClassDef, StmtFunctionDef, StmtGlobal,
    StmtNonlocal,
};
use ruff_python_parser::{LexicalErrorType, ParseError, ParseErrorType, parse_unchecked_source};
use ruff_text_size::Ranged;

use crate::collect::{Collector, Flags, Gap, Owner, with};

/// Hands in what the text declares, and where the parser met a mistake.
pub(crate) fn read(out: &mut Collector) {
    let kind = match out.path().extension() {
        Some("pyi") => PySourceType::Stub,
        _ => PySourceType::Python,
    };
    let parsed = parse_unchecked_source(out.whole_text(), kind);
    // First the mistakes: what a class declares behind one is not as sure.
    mistakes(parsed.suite(), parsed.errors(), out);
    let scope = Scope {
        owner: None,
        of: Of::Module,
        flags: Flags::new(),
    };
    block(parsed.suite(), &scope, &mut Names::default(), out);
}

/// Hands in where the parser met a mistake.
fn mistakes(body: &[Stmt], mistakes: &[ParseError], out: &mut Collector) {
    let mut gaps = Vec::new();
    for mistake in mistakes {
        let Range { start, end } = range(mistake);
        let around = around(body, start, out);
        let before = out.text(around.start..start).trim_end();
        if is_older(&mistake.error, before) {
            continue;
        }
        // It can be the end of the line that comes too early.
        let end = start + out.text(start..end).trim_end().len();
        let gap = Gap {
            range: start..end,
            begin: around.start,
            end: around.end.max(end),
        };
        gap.add_to(&mut gaps);
    }
    let is_open = |mistake| is_open_string(mistake, out.whole_text());
    out.miss(gaps, !mistakes.iter().any(is_open));
}

/// Python 2 has statements that are mistakes now: `print a`, `exec a` and `raise a, b`. They declare nothing.
fn is_older(mistake: &ParseErrorType, before: &str) -> bool {
    match mistake {
        ParseErrorType::SimpleStatementsOnSameLine => matches!(before, "print" | "exec"),
        ParseErrorType::UnparenthesizedTupleExpression => before == "raise",
        _ => false,
    }
}

/// A string that goes to the end of the text can come of a quote that is missing far in front of it. From there on code was
/// read as strings, and what stands in strings as code.
fn is_open_string(mistake: &ParseError, text: &str) -> bool {
    use LexicalErrorType::{FStringError, TStringError, UnclosedStringError};
    let ParseErrorType::Lexical(kind) = &mistake.error else {
        return false;
    };
    let is_string = matches!(
        kind,
        UnclosedStringError | FStringError(_) | TStringError(_)
    );
    is_string && range(mistake).end == text.len()
}

fn range(node: &impl Ranged) -> Range<usize> {
    let range = node.range();
    range.start().to_usize()..range.end().to_usize()
}

/// The lines of a declaration with a body. The comments behind its last statement belong to it when they stand as far to the
/// right as the body does.
fn whole(node: &impl Ranged, body: &[Stmt], out: &Collector) -> Range<usize> {
    let (text, mut whole) = (out.source(), range(node));
    let line_at = |at| text.line_range(text.position(at).line());
    let first = body.first().map(|first| range(first).start);
    let before = first.and_then(|first| Some(&text.as_str()[line_at(first)?.start..first]));
    // A body in the line of its `def` has no lines of its own.
    let Some(before) = before.filter(|before| before.trim().is_empty()) else {
        return whole;
    };
    let behind = text.position(whole.end).line() + 1..;
    for line in behind.map_while(|line| text.line_range(line)) {
        let said = &text.as_str()[line.clone()];
        match said.trim_start() {
            "" => {}
            code if code.starts_with('#') && width(said) >= width(before) => whole.end = line.end,
            _ => break,
        }
    }
    whole
}

/// How far to the right a line begins.
fn width(line: &str) -> usize {
    let blanks = line.bytes().take_while(u8::is_ascii_whitespace);
    blanks.map(|sign| if sign == b'\t' { 8 } else { 1 }).sum()
}

/// The statement that stands around a mistake, or in front of it. Behind the mistake the parser goes on as if another one
/// began there: in the same line that is a part of it as well.
fn around(body: &[Stmt], at: usize, out: &Collector) -> Range<usize> {
    let (mut begin, mut body) = (0, body);
    let is_rest = |next: &&Stmt| {
        let between = out.text(at..range(*next).start);
        inner(next).is_empty() && between.trim_matches([' ', '\t']).is_empty()
    };
    loop {
        // There can be thousands of them, and as many mistakes.
        let before = body.partition_point(|one| range(one).start < at);
        let rest = body.get(before).filter(is_rest);
        let end = rest.map_or(at, |rest| range(rest).end);
        let Some(last) = before.checked_sub(1).map(|last| &body[last]) else {
            return begin..end;
        };
        let place = range(last);
        begin = place.start;
        let bodies = inner(last);
        if place.end < at || bodies.is_empty() {
            return begin..end.max(place.end);
        }
        let is_before = |body: &&[Stmt]| body.first().is_some_and(|one| range(one).start < at);
        let Some(inner) = bodies.into_iter().rfind(is_before) else {
            return begin..end;
        };
        body = inner;
    }
}

/// The statements in a statement.
fn inner(node: &Stmt) -> Vec<&[Stmt]> {
    match node {
        Stmt::FunctionDef(node) => vec![&node.body],
        Stmt::ClassDef(node) => vec![&node.body],
        _ => bodies(node),
    }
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

fn block<'a>(body: &[Stmt], scope: &Scope, names: &mut Names<'a>, out: &mut Collector<'a>) {
    let (Some(first), Some(last)) = (body.first(), body.last()) else {
        return;
    };
    out.enter(range(first).start..range(last).end, |out| {
        for one in body {
            statement(one, scope, names, out);
        }
    });
}

fn statement<'a>(node: &Stmt, scope: &Scope, names: &mut Names<'a>, out: &mut Collector<'a>) {
    match node {
        Stmt::ClassDef(node) => class(node, scope, out),
        Stmt::FunctionDef(node) => function(node, scope, names, out),
        Stmt::TypeAlias(node) => {
            let (owner, flags) = (scope.owner, scope.flags.clone());
            out.add(
                range(&*node.name),
                SymbolKind::Type,
                owner,
                range(node),
                flags,
            );
        }
        Stmt::Assign(_) | Stmt::AnnAssign(_) => {
            let kind = match scope.of {
                Of::Class => SymbolKind::Field,
                Of::Module | Of::Function => SymbolKind::Variable,
            };
            for name in assigned(node) {
                if names.assigned.insert(out.text(name.clone())) {
                    let (owner, flags) = (scope.owner, scope.flags.clone());
                    out.add(name, kind, owner, range(node), flags);
                }
            }
        }
        // These names belong to another scope, whatever is assigned to them here.
        Stmt::Global(StmtGlobal { names: others, .. })
        | Stmt::Nonlocal(StmtNonlocal { names: others, .. }) => {
            let others = others.iter().map(|name| out.text(range(name)));
            names.assigned.extend(others);
        }
        _ => {
            let is_conditional = matches!(node, Stmt::If(_) | Stmt::Try(_) | Stmt::Match(_));
            let scope = Scope {
                flags: with(&scope.flags, is_conditional.then_some(Flag::Conditional)),
                ..*scope
            };
            for body in bodies(node) {
                block(body, &scope, names, out);
            }
        }
    }
}

/// The statements in a statement that has no scope of its own.
fn bodies(node: &Stmt) -> Vec<&[Stmt]> {
    match node {
        Stmt::If(node) => {
            let others = node.elif_else_clauses.iter().map(|clause| &clause.body);
            [&node.body]
                .into_iter()
                .chain(others)
                .map(|body| &body[..])
                .collect()
        }
        Stmt::Try(node) => {
            let handlers = node
                .handlers
                .iter()
                .map(|ExceptHandler::ExceptHandler(one)| &one.body);
            let bodies = [&node.body].into_iter().chain(handlers);
            let bodies = bodies.chain([&node.orelse, &node.finalbody]);
            bodies.map(|body| &body[..]).collect()
        }
        Stmt::With(node) => vec![&node.body],
        Stmt::For(node) => vec![&node.body, &node.orelse],
        Stmt::While(node) => vec![&node.body, &node.orelse],
        Stmt::Match(node) => node.cases.iter().map(|case| &case.body[..]).collect(),
        _ => vec![],
    }
}

/// The names that an assignment binds: `a = b, (c, *d) = …` binds four.
fn assigned(node: &Stmt) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    match node {
        Stmt::Assign(node) => node.targets.iter().for_each(|one| targets(one, &mut parts)),
        Stmt::AnnAssign(node) => targets(&node.target, &mut parts),
        _ => {}
    }
    let names = parts.into_iter().filter(|part| part.is_name_expr());
    names.map(range).collect()
}

/// What stands on the left, each part of a pattern alone.
fn targets<'t>(node: &'t Expr, into: &mut Vec<&'t Expr>) {
    let mut left = vec![node];
    while let Some(node) = left.pop() {
        match node {
            Expr::Tuple(many) => left.extend(many.elts.iter().rev()),
            Expr::List(many) => left.extend(many.elts.iter().rev()),
            Expr::Starred(one) => left.push(&one.value),
            _ => into.push(node),
        }
    }
}

/// What a decorator is called, without module and arguments: `cached_property`, `setter`.
fn called<'a>(decorator: &Decorator, out: &Collector<'a>) -> &'a str {
    let name = match &decorator.expression {
        Expr::Call(call) => &*call.func,
        name => name,
    };
    out.text(match name {
        Expr::Attribute(name) => range(&name.attr),
        name => range(name),
    })
}

fn class<'a>(node: &StmtClassDef, scope: &Scope, out: &mut Collector<'a>) {
    let is_decorated = !node.decorator_list.is_empty();
    let flags = with(&scope.flags, is_decorated.then_some(Flag::Decorated));
    let (kind, whole) = (SymbolKind::Class, whole(node, &node.body, out));
    let class = out.add(range(&node.name), kind, scope.owner, whole, flags);
    let bases = node.arguments.as_ref();
    let has_bases = bases.is_some_and(|bases| !bases.is_empty());
    // Whether the class around it has bases says nothing about this one.
    let mut flags = scope.flags.clone();
    flags.remove(&Flag::Heritage);
    let scope = Scope {
        owner: Some(class),
        of: Of::Class,
        flags: with(&flags, has_bases.then_some(Flag::Heritage)),
    };
    let mut names = Names::default();
    own_names(&node.body, &mut names.attributes, out);
    block(&node.body, &scope, &mut names, out);
}

/// The names that the body of a class declares, wherever in it they stand.
fn own_names<'a>(body: &[Stmt], into: &mut HashSet<&'a str>, out: &Collector<'a>) {
    for node in body {
        // Without its `def` a method is a part of that body, and its variables look like fields.
        if out.is_behind_gap(range(node).start) {
            return;
        }
        match node {
            Stmt::ClassDef(node) => into.extend([out.text(range(&node.name))]),
            Stmt::FunctionDef(node) => into.extend([out.text(range(&node.name))]),
            Stmt::Assign(_) | Stmt::AnnAssign(_) => {
                into.extend(assigned(node).into_iter().map(|name| out.text(name)));
            }
            _ => bodies(node)
                .into_iter()
                .for_each(|body| own_names(body, into, out)),
        }
    }
}

fn function<'a>(
    node: &StmtFunctionDef,
    scope: &Scope,
    names: &mut Names<'a>,
    out: &mut Collector<'a>,
) {
    let decorators = node.decorator_list.iter().map(|one| called(one, out));
    let decorators: Vec<_> = decorators.collect();
    let is = |any: &[&str]| decorators.iter().any(|name| any.contains(name));
    let mut flags = scope.flags.clone();
    flags.extend((!decorators.is_empty()).then_some(Flag::Decorated));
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
    let whole = whole(node, &node.body, out);
    let function = out.add(range(&node.name), kind, scope.owner, whole, flags);
    // The first parameter is the object itself in a method.
    let mut parameters = node
        .parameters
        .posonlyargs
        .iter()
        .chain(&node.parameters.args);
    if scope.of == Of::Class
        && !is(&["staticmethod"])
        && let Some(this) = parameters.next()
    {
        let this = out.text(range(&this.parameter.name));
        attributes(&node.body, this, scope, names, out);
    }
    let inner = Scope {
        owner: Some(function),
        of: Of::Function,
        flags: Flags::from([Flag::Local]),
    };
    block(&node.body, &inner, &mut Names::default(), out);
}

/// `self.name = …` in a method declares `name` when nothing did before.
fn attributes<'a>(
    body: &[Stmt],
    this: &str,
    scope: &Scope,
    names: &mut Names<'a>,
    out: &mut Collector<'a>,
) {
    for node in body {
        // Each target with the lines that the declaration has.
        let bound: Vec<(&Expr, Range<usize>)> = match node {
            Stmt::Assign(node) => {
                let targets = node.targets.iter();
                targets.map(|target| (target, range(node))).collect()
            }
            Stmt::AnnAssign(node) => vec![(&*node.target, range(node))],
            Stmt::For(node) => vec![(&*node.target, range(node))],
            Stmt::With(node) => {
                let items = node.items.iter();
                let bound =
                    items.filter_map(|item| Some((item.optional_vars.as_deref()?, range(item))));
                bound.collect()
            }
            _ => vec![],
        };
        for (target, whole) in bound {
            let mut parts = Vec::new();
            targets(target, &mut parts);
            for part in parts {
                if let Expr::Attribute(part) = part
                    && let Expr::Name(object) = &*part.value
                    && out.text(range(object)) == this
                    && names.attributes.insert(out.text(range(&part.attr)))
                {
                    let flags = with(&scope.flags, [Flag::SelfAttribute]);
                    let (name, kind) = (range(&part.attr), SymbolKind::Field);
                    out.add(name, kind, scope.owner, whole.clone(), flags);
                }
            }
        }
        match node {
            // A class has a `self` of its own.
            Stmt::ClassDef(_) => {}
            Stmt::FunctionDef(node) => attributes(&node.body, this, scope, names, out),
            _ => {
                for body in bodies(node) {
                    attributes(body, this, scope, names, out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::Symbol;

    use crate::testing::{check, outline};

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

    /// Forms that not every parser knows.
    #[test]
    fn newer_forms() {
        let text = r#"
lazy import json
if True:
    lazy from . import (one,
        two as three)
class Box[T: str = int, U: (int, str) = str, *Ts = *tuple[int, ...]]: ...  #: Class Box
def make[  #: Function make
    T: list[dict[str, int]] = list[int],
](a: T, b: int = 3) -> T: ...
type Call[T = int, **P = [int, str]] = Callable[P, T]  #: Type Call
type(one).two = 1
type = type(one)  #: Variable type
def take(*rest: *Ts): ...  #: Function take
taken = one[*two, 1:2], [*part for part in parts], {**part for part in parts}  #: Variable taken
said = t"{one!r:>{two}} and {f'{three}'}"  #: Variable said
try: pass
except ValueError, TypeError: failed = 1  #: Variable failed Conditional
"#;
        check("a.py", text);
    }

    /// Each of its names has the lines of the whole statement.
    #[test]
    fn a_statement_with_several_lines() {
        let text = "class A:\n  def b(self):\n    c = \\\n      self.d = (\n        1\n      )\ntype \\\n  E = int\n";
        let lines = |symbol: &Symbol| {
            let (from, to) = (symbol.start_line, symbol.end_line);
            format!("{} {from}-{to}", symbol.name)
        };
        let outline = outline("a.py", text);
        let found: Vec<_> = outline.all().iter().map(lines).collect();
        assert_eq!(found, ["A 1-6", "A/b 2-6", "A/b/c 3-6", "A/d 3-6", "E 7-8"]);
    }

    /// The comments behind the last statement of a body belong to it as long as they are indented like it.
    #[test]
    fn where_a_body_ends() {
        let last = |text: &str| -> Vec<String> {
            let last = |symbol: &Symbol| format!("{} {}", symbol.name, symbol.end_line);
            outline("a.py", text).all().iter().map(last).collect()
        };
        let text = "class A:\n  def b(self):\n    c\n\n    # 5\n  # 6\n    # 7\n\n# 9\n  # 10\n";
        assert_eq!(last(text), ["A 7", "A/b 5"]);
        for (text, line) in [
            ("def a():\n\tb\n        # as wide as a tab\n", 3),
            ("def a():\n\tb\n    # 3\n", 2),
            ("def a():\r\n    b  # 2\r\n\r\n    # 4\r\n", 4),
            ("def a():\n    b\n    # 3", 3),
            ("def a():\n    b\nc\n    # 4\n", 2),
            // Such a body has no lines of its own.
            ("def a(): b\n    # 2\n", 1),
            ("def a(\n    b): c\n    # 3\n", 2),
        ] {
            assert_eq!(last(text), [format!("a {line}")], "{text:?}");
        }
    }

    /// What Python 2 knows and Python 3 does not.
    #[test]
    fn older_forms() {
        let text = r#"
class Shop:  #: Class Shop
    size = 1  #: Field Shop/size
    def total(self):  #: Method Shop/total
        print "total", self.size
        print >>out, "%s" % self.size,
        exec "size = 1" in {}
        if self.size: print 'a'; tax = 1  #: Variable Shop/total/tax Local Conditional
        try: raise KeyError, "size"
        except KeyError, error: last = 1  #: Variable Shop/total/last Local Conditional
last = 1  #: Variable last
"#;
        check("a.py", text);
    }

    /// The parser notes a mistake and goes on with the next statement.
    #[test]
    fn what_is_not_understood() {
        for (text, lines, names) in [
            // What a line lacks at its end belongs to it.
            (
                "class A\n    b = 1\nc = 1\n",
                "line 1",
                &["A", "A/b", "c"][..],
            ),
            ("def a(b c): d = 1\ne = 1\n", "line 1", &["a", "a/d", "e"]),
            ("a = {\n    1: 2\n    3: 4,\n}\n", "line 3", &["a"]),
            ("a = 'b\nc = 1\n", "line 1", &["a", "c"]),
            ("a = b(\ndef c(): pass\n", "line 1", &["a", "c"]),
            ("print 'a' b\nc = 1\n", "line 1", &["c"]),
            // Without its `def` a method is a part of the class, and its variables do not hide those of others.
            (
                "class A:\n    def b(self): self.c = 1\n    d(self):\n        c = 2\n",
                "lines 3 to 4",
                &["A", "A/b", "A/c", "A/c"],
            ),
        ] {
            let outline = outline("a.py", text);
            let found: Vec<_> = outline.all().iter().map(|symbol| &*symbol.name).collect();
            assert_eq!(found, names, "{text}");
            let open = outline.open();
            assert_eq!(open.len(), 1, "{text}");
            let message = format!("not understood: {lines}. ");
            assert!(
                open[0].message.starts_with(&message),
                "{text}{}",
                open[0].message
            );
        }
    }
}
