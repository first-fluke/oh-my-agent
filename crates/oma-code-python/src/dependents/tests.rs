use std::sync::Arc;

use oma_code_core::testing::Project;
use oma_code_core::{Before, Change, Engine, SourceText};

use crate::Python;
use crate::testing::{parts, path, without_ty};

fn change(file: &str, before: &str) -> Change {
    Change {
        path: path(file),
        before: Before::Text(Arc::new(SourceText::new(before))),
    }
}

fn reached(project: &Project, changes: &[Change]) -> Vec<String> {
    let (paths, open) = parts(Python.dependents(&without_ty(project), changes).unwrap());
    assert!(open.is_empty(), "{open:?}");
    let mut files: Vec<_> = paths.into_iter().map(|path| path.to_string()).collect();
    files.sort();
    files
}

#[test]
fn a_body_does_not_require_a_list_of_files() {
    let project = Project::new(&[
        (
            "cart.py",
            "class Cart:\n    def pay(self, x: int) -> int:\n        return x + 1\n\ndef make(): return Cart()\n",
        ),
        ("shop.py", "from cart import make\nmake().pay(1)\n"),
    ]);
    let old =
        "class Cart:\n    def pay(self, x: int) -> int: return x\n\ndef make(): return None\n";
    let context = without_ty(&project);
    let (paths, open) = parts(
        Python
            .dependents(&context, &[change("cart.py", old)])
            .unwrap(),
    );
    assert!(paths.is_empty() && open.is_empty());
    assert!(!context.is_listed());
}

#[test]
fn aliases_and_members_follow_only_the_changed_name() {
    let project = Project::new(&[
        ("shop/__init__.py", ""),
        ("shop/cart.py", "total = 'all'\ncount = 2\n"),
        (
            "shop/user.py",
            "from .cart import total as due\nprint(due)\n",
        ),
        ("other/cart.py", "total = 3\n"),
        ("other/__init__.py", ""),
        ("other/user.py", "from .cart import total\nprint(total)\n"),
        ("show.py", "import shop.cart\nprint(shop.cart.total)\n"),
        (
            "count.py",
            "import shop.cart as basket\nprint(basket.count)\n",
        ),
        ("only.py", "from shop.cart import total\n"),
        (
            "pay.py",
            "from shop import cart as basket\nprint(basket.total)\n",
        ),
        (
            "test.py",
            "def f():\n    import shop.cart as basket\n    return basket.total\n",
        ),
    ]);
    let old = change("shop/cart.py", "total = 1\ncount = 2\n");
    assert_eq!(
        reached(&project, &[old]),
        ["pay.py", "shop/user.py", "show.py", "test.py"]
    );
}

#[test]
fn reexports_and_quoted_types_pass_a_change_on() {
    let project = Project::new(&[
        ("shop/__init__.py", "from .cart import Cart as Basket\n"),
        ("shop/cart.py", "class Cart:\n    total: str\n"),
        (
            "api.py",
            "from shop import Basket\n\ndef make() -> 'Basket': ...\n",
        ),
        ("use.py", "from api import make\nprint(make().total)\n"),
        (
            "inside.py",
            "from shop import Basket\ndef log() -> None:\n    print(Basket())\n",
        ),
        ("last.py", "from inside import log\nlog()\n"),
    ]);
    let old = change("shop/cart.py", "class Cart:\n    total: int\n");
    assert_eq!(reached(&project, &[old]), ["api.py", "inside.py", "use.py"]);
}

#[test]
fn a_star_import_can_use_and_pass_on_the_same_name() {
    let project = Project::new(&[
        ("cart.py", "def pay(amount: str): ...\n"),
        ("api.py", "from cart import *\npay(1)\n"),
        ("use.py", "from api import pay\npay(2)\n"),
        ("other.py", "from cart import *\nprint(1)\n"),
    ]);
    let old = change("cart.py", "def pay(amount: int): ...\n");
    assert_eq!(reached(&project, &[old]), ["api.py", "use.py"]);
}

#[test]
fn decorators_and_instance_fields_belong_to_a_class() {
    let project = Project::new(&[
        (
            "cart.py",
            "class Cart:\n    @property\n    def total(self) -> int: ...\n    def __init__(self): self.count: str = 'a'\n",
        ),
        (
            "use.py",
            "from cart import Cart\nprint(Cart().count, Cart().total)\n",
        ),
    ]);
    let old = "class Cart:\n    @property\n    def total(self) -> int: ...\n    def __init__(self): self.count: str = 'a'\n";
    for before in [
        old.replace("    @property\n", ""),
        old.replace("str", "int"),
    ] {
        assert_eq!(reached(&project, &[change("cart.py", &before)]), ["use.py"]);
    }
}

#[test]
fn a_removed_name_and_a_removed_file_reach_unused_imports() {
    let project = Project::new(&[
        ("shop/__init__.py", ""),
        ("shop/cart.py", "count = 2\n"),
        ("shop/show.py", "from .cart import total\n"),
        ("shop/show_count.py", "from .cart import count\n"),
        ("shop/order.py", "from . import gone\n"),
        ("page.py", "import shop.gone\n"),
        ("alias.py", "from shop.gone import name as another\n"),
    ]);
    let changes = [
        change("shop/cart.py", "total = 1\ncount = 2\n"),
        change("shop/gone.py", "name = 3\n"),
    ];
    assert_eq!(
        reached(&project, &changes),
        ["alias.py", "page.py", "shop/order.py", "shop/show.py"]
    );
}

#[test]
fn a_changed_declaration_can_depend_on_another_in_the_same_file() {
    let project = Project::new(&[
        ("cart.py", "Amount = str\ndef total() -> Amount: ...\n"),
        ("show.py", "from cart import total\nprint(total())\n"),
    ]);
    let old = change("cart.py", "Amount = int\ndef total() -> Amount: ...\n");
    assert_eq!(reached(&project, &[old]), ["show.py"]);
}

#[test]
fn an_import_in_a_body_is_a_use_only_when_its_name_is_used() {
    let project = Project::new(&[
        ("cart.py", "total = 'all'\n"),
        (
            "used.py",
            "def f():\n    from cart import total\n    print(total)\n",
        ),
        ("unused.py", "def f():\n    from cart import total\n"),
        ("call.py", "from used import f\nf()\n"),
    ]);
    assert_eq!(
        reached(&project, &[change("cart.py", "total = 1\n")]),
        ["used.py"]
    );
}

#[test]
fn a_method_returning_an_imported_type_passes_on_its_changes() {
    let project = Project::new(&[
        ("models.py", "class Cart:\n    total: str\n"),
        (
            "api.py",
            "from models import Cart\nclass Store:\n    def get(self) -> Cart: ...\n",
        ),
        (
            "use.py",
            "from api import Store\nprint(Store().get().total)\n",
        ),
    ]);
    let old = change("models.py", "class Cart:\n    total: int\n");
    assert_eq!(reached(&project, &[old]), ["api.py", "use.py"]);
}

#[test]
fn an_async_generator_and_a_coroutine_have_different_results() {
    let project = Project::new(&[
        ("cart.py", "async def items():\n    yield 1\n"),
        ("use.py", "from cart import items\nvalue = items()\n"),
    ]);
    let old = change("cart.py", "async def items():\n    return 1\n");
    assert_eq!(reached(&project, &[old]), ["use.py"]);
}

#[test]
fn an_import_module_call_reaches_the_file_that_loads_it() {
    let project = Project::new(&[
        ("cart.py", "total = 'all'\n"),
        (
            "use.py",
            "import importlib\nprint(importlib.import_module('cart').total)\n",
        ),
    ]);
    assert_eq!(
        reached(&project, &[change("cart.py", "total = 1\n")]),
        ["use.py"]
    );
}

#[test]
fn a_qualifier_without_a_type_still_needs_the_value() {
    for (annotation, visible) in [
        ("TypeAlias", true),
        ("typing.TypeAlias", true),
        ("typing_extensions.TypeAlias", true),
        ("Marker", true),
        ("Final", true),
        ("typing.ClassVar", true),
        ("Final[int]", false),
        ("ClassVar[int]", false),
        ("int", false),
    ] {
        let (before, after) = if annotation.ends_with("TypeAlias") || annotation == "Marker" {
            ("int", "str")
        } else if visible {
            ("1", "'x'")
        } else {
            ("1", "2")
        };
        let source = |value: &str| {
            format!("from typing import TypeAlias as Marker\nAmount: {annotation} = {value}\n")
        };
        let project = Project::new(&[
            ("cart.py", &source(after)),
            ("use.py", "from cart import Amount\nprint(Amount)\n"),
        ]);
        let users = reached(&project, &[change("cart.py", &source(before))]);
        assert_eq!(users == ["use.py"], visible, "{annotation}: {users:?}");
    }
}
