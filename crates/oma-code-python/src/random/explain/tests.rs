use std::collections::BTreeSet;

use oma_code_core::testing::Project;
use oma_code_core::{Position, Why};

use super::{Declaration, Location, Open, Question, package, reason, silent};
use crate::testing::{at, environment, parts, path};

#[test]
fn every_jump_must_be_explained_by_a_binding_here() {
    let project = Project::new(&[
        ("shop/__init__.py", ""),
        ("shop/cart/__init__.py", ""),
        ("shop/items.py", ""),
        ("shop/other.py", ""),
        (
            "app.py",
            "import shop.cart\nimport shop.items\nprint(shop.items)\ndef local(): import shop.other\n",
        ),
        (
            "both.py",
            "import shop\nimport shop.cart\nprint(shop.cart)\n",
        ),
    ]);
    let context = project.context();
    let question = Question::Definition(at(&project, "app.py", "print(|shop.items)"));
    let modules = |files: &[&str]| {
        let names = files.iter().map(|file| Declaration {
            path: Location::Project(path(file)),
            at: Position::new(1, 1).unwrap(),
        });
        (names.collect(), vec![])
    };
    let usual = modules(&["shop/__init__.py"]);
    let children = modules(&["shop/cart/__init__.py", "shop/items.py"]);
    assert!(package(&context, &question, &usual, &children).is_some());
    let other = modules(&["shop/items.py", "shop/other.py"]);
    assert!(package(&context, &question, &usual, &other).is_none());
    let question = Question::Definition(at(&project, "both.py", "print(|shop.cart)"));
    let children = modules(&["shop/__init__.py", "shop/cart/__init__.py"]);
    assert!(package(&context, &question, &usual, &children).is_some());
}

fn explanation(
    project: &Project,
    name: &str,
    marked: &str,
    why: Why,
    found: bool,
) -> Option<String> {
    let context = project.context();
    let declarations = parts(oma_code_syntax::outline(&context, &path("shop.py")).unwrap()).0;
    let symbol = declarations.into_iter().find(|s| s.name == name).unwrap();
    let place = at(project, "app.py", marked);
    let open = Open::at(place.path, place.at, why, "unknown");
    reason(&context, &Question::References(symbol), &open, found)
}

#[test]
fn a_dynamic_module_attribute_is_still_a_lookup_on_the_module() {
    let project = Project::new(&[
        (
            "shop.py",
            "import native as core\nclass Cart:\n    def total(self): ...\n",
        ),
        (
            "native.pyi",
            "from typing import Any\ndef __getattr__(name: str) -> Any: ...\n",
        ),
        (
            "app.py",
            "import shop\nfrom shop import core\ncore.total()\nshop.core.total()\ndef run(cart): cart.total()\n",
        ),
    ]);
    let check = |place| explanation(&project, "Cart/total", place, Why::Untyped, false);
    for place in ["core.|total()", "shop.core.|total()"] {
        assert!(check(place).unwrap().contains("native"));
    }
    assert!(check("cart.|total()").is_none());
}

#[test]
fn the_patch_must_lead_back_to_the_declaration() {
    let project = Project::new(&[
        ("shop.py", "def total(): ...\n"),
        ("cart.py", "from shop import total\n"),
        ("other.py", "def total(): ...\n"),
        (
            "app.py",
            "def test_cart(monkeypatch):\n    monkeypatch.setattr('cart.total', None)\n    monkeypatch.setattr('other.total', None)\ndef fake(monkeypatch): monkeypatch.setattr('shop.total', None)\n",
        ),
    ]);
    let check = |place| explanation(&project, "total", place, Why::Text, true);
    assert!(check("cart.|total").unwrap().contains("shop.py"));
    assert!(check("other.|total").is_none());
    assert!(check("shop.|total").is_none());
}

/// `# NAME: PART` behind a text says that it names something else than `NAME` of shop.py, and that the reason has this part.
/// `# NAME?` says that nobody can tell, or that it is this very `NAME`.
#[test]
fn a_text_that_names_something_else() {
    let app = r#"
import sys
from unittest.mock import patch
import requests
import shop
from store import size, order as late

patch("store.size.total")  # size: store/size.py
patch("store.size.Basket.__init__")  # Cart/__init__: store/size.py:4:9
patch("store.app.total")  # total: store/size.py:2:5
patch("sys.stdout")  # Cart/stdout: sys
patch("requests.total")  # total: no requests
patch.object(requests, "total")  # total: no requests
mocker.spy(size, "total")  # total: store/size.py:2:5
patch.object(size, "total")  # total: store/size.py:2:5
setattr(late.Order, "size", 0)  # Cart/size: store/order.py:2:5
register("store.size.total")  # total: store/size.py:2:5
register("csv.total")  # total: csv

patch("shop.total")  # total?
patch("store.again.total")  # total?
patch.object(shop, "total")  # total?
patch("store.size.Crate.size")  # Cart/size?
setattr(size.Crate, "size", 0)  # Cart/size?
patch("store.nothing.total")  # total?
register("store.order.Order.size")  # Cart/size?
patch("twice.total")  # total?
register("twice.total")  # total?
register("json.total")  # total?

def test_total(basket):
    setattr(basket, "total", 0)  # total?
"#;
    let project = Project::new(&[
        (
            "shop.py",
            "size = 0\nclass Cart:\n    size = 0\n    stdout = None\n    def __init__(self): ...\ndef total(): ...\n",
        ),
        ("store/__init__.py", ""),
        (
            "store/size.py",
            "from shop import Cart\ndef total(): ...\nclass Basket:\n    def __init__(self): ...\nclass Crate(Cart): ...\n",
        ),
        ("store/order.py", "class Order:\n    size = 0\n"),
        ("store/app.py", "from store.size import total\n"),
        ("store/again.py", "from shop import total\n"),
        ("twice.py", "def total(): ...\n"),
        ("old/twice.py", "from shop import total\n"),
        ("old/json.py", "from shop import total\n"),
        ("old/csv.py", "from store.size import total\n"),
        ("app.py", app),
    ]);
    for line in app.lines() {
        let Some((code, marked)) = line.trim().split_once("  # ") else {
            continue;
        };
        let (name, reason) = marked.split_once(": ").unwrap_or((marked, ""));
        let name = name.trim_end_matches('?');
        let own = name.rsplit('/').next().unwrap();
        let at = code.rfind(own).unwrap();
        let place = format!("{}|{}", &code[..at], &code[at..]);
        let found = explanation(&project, name, &place, Why::Text, false);
        match &found {
            Some(found) => assert!(
                !reason.is_empty() && found.contains(reason),
                "{line}: {found}"
            ),
            None => assert!(reason.is_empty(), "{line}: nothing"),
        }
    }
}

/// No `Cart` comes behind `if not hasattr(cart, "total")`, so `ty` knows nothing about the next line.
#[test]
fn a_line_that_never_runs() {
    let app = r#"
from shop import Cart
def run(cart: Cart):
    """Behind this one"""
    if not hasattr(cart, "total"):
        cart.total = 0
def fill(cart: Cart, far):
    if not hasattr(cart, "total"):
        cart.total = 1
    cart = far
def rows(carts: list[Cart]):
    return [str(one.total) if isinstance(one.total, int) else one.total for one in carts]
def both(carts: list[Cart], far):
    return [str(two.total) if isinstance(two.total, int) else two.total for two in carts for two in far]
class Bag:
    total: int
    def __init__(self):
        if not hasattr(self, "total"):
            self.total = 3
        if not hasattr(self, "size"):
            self.size = 4
    size: int
"#;
    let project = Project::new(&[
        ("shop.py", "class Cart:\n    total: int = 0\n"),
        ("app.py", app),
    ]);
    let check = |place, found| explanation(&project, "Cart/total", place, Why::Untyped, found);
    let found = check("cart.|total = 0", true).unwrap();
    assert_eq!(
        found,
        "at the begin of run, cart.total leads to shop.py:2:5"
    );
    let found = check("self.|total = 3", false).unwrap();
    assert_eq!(
        found,
        "at the begin of __init__, self.total leads to app.py:16:5"
    );
    let found = check("else one.|total", true).unwrap();
    assert_eq!(found, "beside, one.total leads to shop.py:2:5");
    // The answer has missed it, it is another one, or the name can mean something else.
    assert!(check("else one.|total", false).is_none());
    assert!(check("else two.|total", true).is_none());
    assert!(check("cart.|total = 0", false).is_none());
    assert!(check("self.|total = 3", true).is_none());
    assert!(check("cart.|total = 1", true).is_none());

    let context = project.context();
    let check = |place, line| {
        let asked = at(&project, "app.py", place);
        let open = Open::at(asked.path.clone(), asked.at, Why::Untyped, "unknown");
        let found = Declaration {
            path: Location::Project(path("app.py")),
            at: Position::new(line, 5).unwrap(),
        };
        let usual = (BTreeSet::from([found]), vec![]);
        let full = (BTreeSet::new(), vec![open]);
        silent(&context, &Question::Definition(asked), &usual, &full)
    };
    assert!(check("self.|total = 3", 16).is_some());
    assert!(check("self.|total = 3", 22).is_none());
    assert!(check("self.|size = 4", 22).is_some());
    assert!(check("cart.|total = 0", 16).is_none());
}

/// An import or `super()` says what stands in front of a name, also when a package is not there.
#[test]
fn an_attribute_of_something_else() {
    let app = r#"
from far.engine import Base
from far import parts
from near.engine import tools
from near import wheels
from wide.engine import belts
from store import item
from shop import cart
class Big(Base):
    def total(self): return super().total()
parts.Cart.size
tools.Cart.size
wheels.Cart.size
belts.Cart.size
item.size
cart.size
def run(cart): return cart
"#;
    let shop = "def total(): ...\nclass Cart:\n    size = 0\ncart = Cart()\n";
    let project = Project::new(&[
        ("shop.py", shop),
        ("store.py", "class Item:\n    size = 1\nitem = Item()\n"),
        ("old/near/__init__.py", ""),
        (
            "old/wide/__init__.py",
            "import sys\nsys.modules['wide.engine'] = sys\n",
        ),
        ("app.py", app),
    ]);
    let check = |name, place: &str, found| explanation(&project, name, place, Why::Missing, found);
    let found = check("total", "super().|total()", false).unwrap();
    assert!(found.starts_with("super() has"));
    assert!(check("total", "super().|total()", true).is_none());
    let found = check("Cart/size", "parts.Cart.|size", false).unwrap();
    assert_eq!(found, "the project has no far");
    let found = check("Cart/size", "tools.Cart.|size", false).unwrap();
    assert_eq!(found, "the project has no near.engine");
    // A module of the project can have these.
    assert!(check("Cart/size", "wheels.Cart.|size", false).is_none());
    assert!(check("Cart/size", "belts.Cart.|size", false).is_none());
    let found = check("Cart/size", "item.|size", false).unwrap();
    assert_eq!(found, "store.item.size leads to store.py:2:5");
    // A parameter has the name as well.
    assert!(check("Cart/size", "\ncart.|size", true).is_none());
}

/// The project has two packages that are called like an installed one, and they do not have what the import takes.
#[test]
fn a_module_that_only_the_installed_package_can_have() {
    let app = r"
from far.parts.engine import wheels
from far.engine import belts
wheels.Cart.size
belts.Cart.size
";
    let project = Project::new(&[
        ("shop.py", "class Cart:\n    size = 0\n"),
        ("one/far/__init__.py", ""),
        ("two/far/__init__.py", ""),
        ("two/far/engine/__init__.py", ""),
        ("app.py", app),
    ]);
    environment(&project, ".venv", "far/__init__.py", "");
    let check = |place| explanation(&project, "Cart/size", place, Why::Missing, false);
    assert!(check("wheels.Cart.|size").unwrap().contains("far"));
    assert_eq!(check("belts.Cart.|size"), None);
}

#[test]
fn an_assignment_must_come_before_the_missing_base() {
    let project = Project::new(&[
        ("shop.py", "class Cart:\n    total = 0\n"),
        (
            "app.py",
            r"import absent
class Order:
    def __init__(self):
        self.total = 1
class First(Order, absent.Form): ...
class Last(absent.Form, Order): ...
First().total
Last().total
",
        ),
    ]);
    let check = |place| explanation(&project, "Cart/total", place, Why::Missing, false);
    assert!(check("First().|total").unwrap().contains("app.py:4:"));
    assert!(check("Last().|total").is_none());
}

#[test]
fn only_the_import_itself_can_stand_for_a_namespace() {
    let app = "from shop.parts.wheel import Wheel\n";
    let project = Project::new(&[
        ("shop/parts/wheel.py", "class Wheel: ...\n"),
        ("app.py", app),
    ]);
    let context = project.context();
    let question = Question::Definition(at(&project, "app.py", "shop.|parts"));
    let usual = parts(question.ask(&context, false).unwrap());
    let full = parts(question.ask(&context, true).unwrap());
    let check = |context: &_, full: &_| super::namespace(context, &question, &usual, full);
    assert!(check(&context, &full).is_some(), "{usual:?} {full:?}");
    let concrete = Project::new(&[
        ("app.py", app),
        ("shop/parts/wheel.py", "class Wheel: ...\n"),
        ("other/shop/parts/__init__.pyi", ""),
    ]);
    assert!(check(&concrete.context(), &full).is_none());
    let mut other = full.clone();
    other.0.insert(Declaration {
        path: Location::Project(path("shop/parts/wheel.py")),
        at: Position::START,
    });
    assert!(check(&context, &other).is_none());
    let mut other = full.clone();
    other.1.clear();
    assert!(check(&context, &other).is_none());
}

#[test]
fn a_forwarded_keyword_must_reach_a_written_parameter() {
    let project = Project::new(&[
        (
            "shop.py",
            "from dataclasses import dataclass\n@dataclass\nclass Cart:\n    total: int\n",
        ),
        (
            "app.py",
            r#"
from shop import Cart
class Order:
    def __init__(self, *, total): self.total = total
class Forward:
    def __init__(self, **kw): super().__init__(**kw)
class Special(Forward, Order): pass
class Basket(Forward, Cart): pass
def make(**kw): return Special(**kw)
def both(**kw):
    Cart(**kw)
    return Order(**kw)
def escape(**kw):
    Cart(**locals()["kw"])
    return Order(**kw)
def drop(**kw):
    kw.pop("total")
    return Order(**kw)
Special(total=1)
make(total=2)
Basket(total=3)
both(total=4)
drop(total=5)
escape(total=6)
"#,
        ),
    ]);
    let check = |place, found| explanation(&project, "Cart/total", place, Why::Untyped, found);
    for place in ["Special(|total", "make(|total"] {
        assert!(check(place, false).unwrap().contains("app.py:4:"));
        assert!(check(place, true).is_none());
    }
    for place in [
        "Basket(|total",
        "both(|total",
        "drop(|total",
        "escape(|total",
    ] {
        assert!(check(place, false).is_none());
    }
}

#[test]
fn a_text_lookup_must_lead_outside_the_project() {
    let project = Project::new(&[
        (
            "shop.py",
            "from typing import IO\nclass Cart:\n    name = 'Cart'\nclass File(IO[bytes]):\n    name = 'File'\n",
        ),
        (
            "app.py",
            r#"
from typing import IO
from shop import Cart
def read(fp: IO[bytes], cart: Cart, other):
    hasattr(fp, "name")
    hasattr(cart, "name")
    hasattr(other, "name")
def shadow(fp: IO[bytes], hasattr):
    return hasattr(fp, 'name')
"#,
        ),
    ]);
    let check = |place, found| explanation(&project, "Cart/name", place, Why::Text, found);
    assert!(
        check("fp, \"|name", false)
            .unwrap()
            .contains("typing.IO.name")
    );
    assert!(check("fp, \"|name", true).is_none());
    assert!(explanation(&project, "File/name", "fp, \"|name", Why::Text, false).is_none());
    for place in ["cart, \"|name", "other, \"|name", "fp, '|name"] {
        assert!(check(place, false).is_none());
    }
}
