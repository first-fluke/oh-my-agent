use oma_code_core::testing::Project;
use oma_code_core::{Position, Why};

use super::{Declaration, Location, Open, Question, package, reason};
use crate::testing::{at, parts, path};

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
