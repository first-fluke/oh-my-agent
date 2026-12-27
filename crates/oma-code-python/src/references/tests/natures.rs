//! What stands in front of the name of a function: something that is no module, or a value that nobody knows. For both of them
//! nobody has to ask for types.

use oma_code_core::testing::Project;

use super::check_by;
use crate::testing::without_ty;

const CLOCK: &str = r"
from dataclasses import dataclass
from datetime import datetime
from typing import Any

class Clock:
    def total(self): ...
    def plain(self): ...
class Dull: ...
class Answering:
    def __getattr__(self, name): ...

@dataclass
class Row:
    at: datetime
    any: Any
    own: Clock
    opt: datetime | None
";

/// The same answers with `ty` and without it.
fn check(kinds: &str) {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/cart.py", "def total(): ...  # is:total\n"),
        ("shop/clock.py", CLOCK),
        ("shop/kinds.py", kinds),
    ];
    super::check(&files);
    let project = Project::new(&files);
    check_by(|| without_ty(&project), &files);
}

#[test]
fn values_that_are_no_modules() {
    check(
        r#"
from datetime import date, datetime, timedelta
from typing import Any, Callable, NewType, TypeVar
from unittest.mock import Mock
from shop.clock import Clock, Dull, Row

Bound = TypeVar("Bound", bound=Dull)
Name = NewType("Name", str)
When = date | None

class Shop:
    late = None
    def __init__(self, given, typed: Clock):
        self.typed = typed
        self.made = Clock()
        self.plain = datetime.now()
        self.said: Clock = typed
        self.none = None
    def run(self):
        self.typed.total()
        self.made.total()
        self.plain.total()
        self.said.total()
        self.none.total()
        self.late.total()
        self.prop.total()
        self.make().total()
        self.total()
        super().total()
    @property
    def prop(self) -> Dull: ...
    def make(self):
        return Dull()

def function(*all, **others):
    all.total()
    others.total()

def types(a: datetime, b: "date | None", c: Row, d: Bound, e: Name, f: Callable, g: type[Dull], h: When):
    a.total()
    b.total()
    c.at.total()
    c.own.total()
    c.opt.total()
    d.total()
    e.total()
    f.total()
    g.total()
    h.total()

def plain():
    return Clock()
def said() -> datetime: ...
async def later(one) -> Dull: ...

async def calls(a):
    plain().total()
    said().total()
    datetime.now().total()
    (datetime.now() - timedelta(days=1)).total()
    (datetime.now() - a).total()
    ("%s" % a).total()
    (-1).total()
    x = v = datetime.now()
    x.total()
    y = plain()
    y.total()
    (lambda: 1).total()
    plain.total()
    Clock.total()
    "".total()
    [a].total()
    {"a": a}.total()
    (a, a).total()
    (one for one in a).total()
    (not a).total()
    (a is None).total()
    (a in x).total()
    type(a).total()
    later(1).total()
    (await later(1)).total()
    Mock().call_args_list.total()
    with open("a") as file:
        file.total()
    try: ...
    except Exception as wrong:
        wrong.total()
"#,
    );
}

/// A mock can stand for anything. Each call in its list has a dictionary of keyword arguments.
#[test]
fn arguments_of_a_mock_call() {
    super::check(&[(
        "test_shop.py",
        r"
from unittest.mock import MagicMock

class Cart:
    def get(self, name): ...  # is:Cart/get

def test_item(run: MagicMock, cart: Cart):
    item = cart.get('item')  # use:Cart/get
    assert run.call_args_list[0].kwargs.get('item') == item
",
    )]);
}

/// What stands for the module is known from the text as well.
#[test]
fn modules_under_other_names() {
    check(
        r"
import shop.cart
from shop import cart

one = cart
one.total()  # use:total
class Settings:
    backend = shop.cart
    import shop.cart as other
    def two(self):
        self.backend.total()  # use:total
        self.other.total()  # use:total
Settings.backend.total()  # use:total
Settings.other.total()  # use:total
class Outer:
    class Inner:
        mod = cart
Outer.Inner.mod.total()  # use:total
def three():
    here = cart
    here.total()  # use:total
",
    );
}

#[test]
fn values_that_nobody_knows() {
    check(
        r#"
import json
from types import ModuleType
from typing import Any
from unittest.mock import Mock
from shop.clock import Clock, Dull, Row

class Shop:
    size: Any = None
    def __init__(self, given, late=None):
        self.given = given
        self.late = late
    def run(self):
        self.given.total()  # open:total
        self.late.total()  # open:total
        self.size.total()  # open:total
        self.prop.total()  # open:total
    @property
    def prop(self):
        return self.given

def function(a, b=None, *, c):
    a.total()  # open:total
    b.total()  # open:total
    c.total()  # open:total
    a.b.total()  # open:total
    a().total()  # open:total
    a[0].total()  # open:total
    (a - 1).total()  # open:total
    for one in a:
        one.total()  # open:total
    with a as two:
        two.total()  # open:total
    with a.b() as three:
        three.total()  # open:total
    [x.total() for x in a]  # open:total
    for x, y in a:
        y.total()  # open:total
    d = a
    d.total()  # open:total

def types(a: Any, b: object, c: Row):
    a.total()  # open:total
    b.total()  # open:total
    c.any.total()  # open:total

def same(a):
    return a

async def calls(a):
    same(Dull()).total()  # open:total
    json.loads("").total()  # open:total
    Mock().total()  # open:total
    (await a).total()  # open:total
    (await a.b()).total()  # open:total
"#,
    );
}

/// What can be a module after all is left to `ty`.
#[test]
fn values_that_can_be_modules() {
    super::check(&[
        ("shop/__init__.py", ""),
        ("shop/cart.py", "def total(): ...  # is:total\n"),
        ("shop/clock.py", CLOCK),
        (
            "shop/tools.py",
            r"
from shop import cart
backend = cart
late = None
def use():
    global late
    late = cart
",
        ),
        (
            "shop/kinds.py",
            r#"
import importlib
import sys
from contextlib import contextmanager
from types import ModuleType, SimpleNamespace
from typing import Generic, TypeVar
from absent import Base
from shop import cart, tools
from shop.clock import Dull

T = TypeVar("T")

class Holder:
    def __init__(self):
        self.tool = cart
        self.late = None
        self.both = Dull()
    def set(self):
        self.late = cart
        self.both = cart
    def run(self):
        self.tool.total()  # use:total
        self.late.total()  # use:total
        self.both.total()  # use:total
        self.prop.total()  # use:total
        self.make().total()  # use:total
        self.typed.total()  # open:total
    @property
    def prop(self):
        return cart
    def make(self):
        return cart
    @property
    def typed(self) -> ModuleType: ...

class Mixed(Base, Holder):
    plain = Dull()
    def go(self):
        self.gone.total()  # open:total
        self.plain.total()

class Later(Base, Mixed):
    def go(self):
        self.plain.total()  # open:total

class Box(Generic[T]):
    def __init__(self, one: T):
        self.one = one
    def get(self) -> T: ...

@contextmanager
def managed():
    yield cart

def pick(name):
    if name:
        return cart
    return tools

def give(name) -> ModuleType: ...

def generator():
    x = yield 1, 2
    x.total()  # open:total

def values(a, b=cart, c=tools, d=None):
    b.total()  # use:total
    c.total()  # open:total
    tools.backend.total()  # use:total
    tools.late.total()  # use:total
    pick(a).total()  # use:total
    give(a).total()  # open:total
    importlib.import_module(a).total()  # open:total
    sys.modules[a].total()  # open:total
    __import__(a).total()  # open:total
    Box(cart).get().total()  # use:total
    Box(cart).one.total()  # use:total
    SimpleNamespace(total=1).total()  # open:total
    getattr(tools, "backend").total()  # open:total
    vars(tools)["backend"].total()  # open:total
    (lambda: cart)().total()  # use:total
    next(iter([cart])).total()  # use:total
    max([cart, tools], key=id).total()  # use:total
    (e := cart).total()  # use:total
    f = cart if a else Dull()
    f.total()  # use:total
    g = cart or Dull()
    g.total()  # use:total
    h, i = cart, tools
    h.total()  # use:total
    j = {"cart": cart}
    j["cart"].total()  # use:total
    j.get("cart").total()  # use:total
    k = Dull()
    k.tool = cart
    k.tool.total()  # use:total
    m: ModuleType = Dull()
    m.total()  # open:total
    n: object = cart
    n.total()  # use:total
    if isinstance(a, ModuleType):
        a.total()  # open:total
    if d is None:
        d = cart
    d.total()  # use:total
    with managed() as o:
        o.total()  # use:total
    for p in [cart, tools]:
        p.total()  # use:total
    for q, r in [(1, cart)]:
        r.total()  # use:total
    [s.total() for s in (cart, tools)]  # use:total
"#,
        ),
    ]);
}

/// Of a member it is the same: whatever has it, nobody knows what this value is.
#[test]
fn members_of_values_that_nobody_knows() {
    let cart = "class Cart:\n    def total(self): ...  # is:Cart/total\n";
    let unknown = r#"
from typing import Any
from shop.cart import Cart

class Shop:
    size: Any = None
    def __init__(self, given, late=None):
        self.given = given
        self.late = late
    def run(self):
        self.given.total()  # open:Cart/total
        self.late.total()  # open:Cart/total
        self.size.total()  # open:Cart/total

def function(a, b=None, *, c):
    a.total()  # open:Cart/total
    b.total()  # open:Cart/total
    c.total()  # open:Cart/total
    a.b.total()  # open:Cart/total
    a().total()  # open:Cart/total
    a[0].total()  # open:Cart/total
    (a - 1).total()  # open:Cart/total
    for one in a:
        one.total()  # open:Cart/total
    d = a
    d.total()  # open:Cart/total
"#;
    let known = r#"
from shop.cart import Cart

class Shop:
    def __init__(self, given):
        self.cart: Cart = given
    def run(self):
        self.cart.total()  # use:Cart/total

def function(a, c):
    e: Cart = a
    e.total()  # use:Cart/total
    if isinstance(a, Cart):
        a.total()  # use:Cart/total
    a.b = Cart()
    a.b.total()  # use:Cart/total
"#;
    let mut files = vec![
        ("shop/__init__.py", ""),
        ("shop/cart.py", cart),
        ("shop/unknown.py", unknown),
        ("shop/known.py", known),
    ];
    super::check(&files);
    files.pop();
    let project = Project::new(&files);
    check_by(|| without_ty(&project), &files);
}

/// A broad annotation can leave the initializer visible to ty. A parameter can also be
/// supplied by the caller, so its default alone does not identify the receiver.
#[test]
fn initializers_under_broad_annotations() {
    super::check(&[
        ("shop/__init__.py", ""),
        (
            "shop/cart.py",
            r"
class Cart:
    def total(self): ...  # is:Cart/total

def mod_total(): ...  # is:mod_total
",
        ),
        (
            "shop/use.py",
            r"
from typing import Any
from shop.cart import Cart

class Clock: ...

def local():
    x: object = Cart()
    y: Any = Cart()
    z: object = Clock()
    w: Any = Clock()
    x.total()  # use:Cart/total
    y.total()  # use:Cart/total
    z.mod_total()
    w.mod_total()  # open:mod_total

class Shop:
    x: object = Cart()
    y: Any = Cart()
    z: object = Clock()
    w: Any = Clock()
    def __init__(self):
        self.a: object = Cart()
        self.b: Any = Cart()
        self.c: object = Clock()
        self.d: Any = Clock()
        self.a.total()  # use:Cart/total
        self.b.total()  # use:Cart/total
        self.c.mod_total()
        self.d.mod_total()  # open:mod_total
    def run(self):
        self.x.total()  # use:Cart/total
        self.y.total()  # use:Cart/total
        self.z.mod_total()  # open:mod_total
        self.w.mod_total()  # open:mod_total
        self.a.total()  # use:Cart/total
        self.b.total()  # use:Cart/total
        self.c.mod_total()  # open:mod_total
        self.d.mod_total()  # open:mod_total

Shop.x.total()  # use:Cart/total
Shop.y.total()  # use:Cart/total
Shop.z.mod_total()  # open:mod_total
Shop.w.mod_total()  # open:mod_total

x: object = Cart()
y: Any = Cart()
z: object = Clock()
w: Any = Clock()
x.total()  # use:Cart/total
y.total()  # use:Cart/total
z.mod_total()
w.mod_total()  # open:mod_total

def distant():
    x.total()  # use:Cart/total
    y.total()  # use:Cart/total
    z.mod_total()  # open:mod_total
    w.mod_total()  # open:mod_total

def defaults(x: object = Cart(), y: Any = Cart(), z: object = Clock(), w: Any = Clock()):
    x.total()  # open:Cart/total
    y.total()  # open:Cart/total
    z.mod_total()  # open:mod_total
    w.mod_total()  # open:mod_total
",
        ),
    ]);
}
