//! Names of modules, for which the text alone is enough.

use oma_code_core::Reason;
use oma_code_core::testing::Project;

use super::{answer, check_by};
use crate::testing::without_ty;

fn check(files: &[(&str, &str)]) {
    let project = Project::new(files);
    check_by(|| without_ty(&project), files);
}

/// Does `ty` have to help with the uses of what this file declares?
fn needs_ty(project: &Project, file: &str, name: &str, line: u32) -> bool {
    let answer = answer(&without_ty(project), file, name, Some(line));
    answer.is_err_and(|refusal| refusal.reason == Reason::NotInstalled)
}

#[test]
fn every_way_to_a_name() {
    check(&[
        (
            "shop/__init__.py",
            r"
from . import cart
from .cart import Cart, total as sum  # use:Cart use:total
from .order import *
__all__ = ['Cart', 'sum', 'cart', 'late']  # use:Cart use:total use:late
",
        ),
        (
            "shop/cart.py",
            r"
from __future__ import annotations
from typing import TypeAlias, TypeVar, cast

def total(one=1): ...  # is:total

@total  # use:total
class Cart:  # is:Cart
    size = total()  # use:total
    def join(self, other: Cart, more: 'Cart' = None) -> 'list[Cart]':  # use:Cart
        one = [total(one) for one in other if total]  # use:total
        return f'{total(one)!r:>{total()}} total', lambda: total, cast('Cart', one)  # use:total use:Cart

Some = TypeVar('Some', bound='Cart')  # use:Cart
Other: TypeAlias = 'Cart | None'  # use:Cart
",
        ),
        (
            "shop/order.py",
            "from .cart import total  # use:total\n\ndef late():  # is:late\n    global late  # use:late\n    late = total  # use:late use:total\n",
        ),
        (
            "app.py",
            r"
import shop
import shop.cart
import shop.cart as c
from shop import cart, late, sum  # use:late use:total
from shop.cart import Cart, total  # use:Cart use:total

shop.Cart, shop.cart.Cart, c.Cart, cart.Cart, Cart  # use:Cart
shop.sum(), shop.cart.total(), c.total(), cart.total(), sum(), total()  # use:total
shop.late, late  # use:late

def test(monkeypatch):
    from shop import cart as other
    other.total  # use:total
    monkeypatch.setattr(other, 'total', None)  # open:total
    monkeypatch.setattr('shop.cart.total', None)  # open:total
    del other.total  # use:total
",
        ),
    ]);
}

/// The name belongs to somebody else at all of these places.
#[test]
fn other_things_with_the_name() {
    check(&[
        (
            "cart.py",
            "def total(): ...  # is:total\nclass Item: ...  # is:Item\n",
        ),
        ("order.py", "def total(): ...\nclass Item: ...\n"),
        (
            "app.py",
            r"
from typing import Literal
import cart, far, order
from cart import total  # use:total
from order import Item

class Cart:
    total = 1
    def price(self, given):
        self.total
        return super().total(), order.total(), far.total(), ''.total, given(total=1)
    @property
    def total(self): ...

def first(total): return total
def second():
    total = 1
    def inner(): return total
    return [total for total in range(total)], lambda total: total
def third(one: Item, two: 'Item', three: Literal['Item']) -> 'order.Item': ...
Cart.total, first.total, Item.total
carts = {'total': 1, 'Item': 2}
print('total', 'Item')
",
        ),
        (
            "late.py",
            "from far import total, Item\n\ntotal(Item)\n__all__ = ['total', 'Item']\n",
        ),
        (
            "own.py",
            "total = 1\ntotal\n\ndef one():\n    from order import total\n    total()\n",
        ),
    ]);
}

/// A value stands in front of the name, or the way of the program decides what it is.
#[test]
fn places_that_need_more() {
    for text in [
        "def one(given): given.total\n",
        "make().total\n",
        "one = cart\none.total\n",
        "class One:\n    cart = cart\n    def two(self): self.cart.total\n",
        "[one.total for one in (cart, cart)]\n",
        "getattr(make(), 'total')\n",
        "try:\n    from cart import total\nexcept ImportError:\n    total = None\ntotal()\n",
        "from cart import total\nclass One:\n    total = total\n",
        "from .gone import total\n",
        "from far import *\ntotal()\n",
        "carts['total']\nfrom cart import total\n",
        "cart.total((1)\n",
    ] {
        let text = format!("import cart\n{text}");
        let project = Project::new(&[("cart.py", "def total(): ...\n"), ("app.py", &text)]);
        assert!(needs_ty(&project, "cart.py", "total", 1), "{text}");
    }
}

/// A name can become a class attribute. A module can also be stored on a
/// class, a nested class, a function, or an enum member.
#[test]
fn imports_and_modules_held_by_classes() {
    for text in [
        "class Cart:\n    from shop.cart import Item\n    def price(self): return self.Item()",
        "class Cart:\n    from shop.cart import Item\nCart.Item()",
        "class Cart:\n    from shop.cart import Item\nclass Order(Cart):\n    def price(self): return super().Item()",
        "class Cart:\n    from shop.cart import Item as Thing\n    def price(self): return self.Thing()",
        "class Cart:\n    from shop.cart import Item as Thing\nCart.Thing()",
        "class Settings:\n    backend = shop.cart\nSettings.backend.Item()",
        "class Settings:\n    import shop.cart as backend\nSettings.backend.Item()",
        "class Outer:\n    class Inner:\n        mod = cart\nOuter.Inner.mod.Item()",
        "def run(): ...\nrun.mod = cart; run.mod.Item()",
        "import enum\nclass Kind(enum.Enum): B = cart\nKind.B.value.Item()",
        "class Cart:\n    backend = cart\n    def get(self): return getattr(self.backend, 'Item')",
    ] {
        let text = format!("import shop.cart\nfrom shop import cart\n{text}\n");
        let project = Project::new(&[
            ("shop/__init__.py", ""),
            ("shop/cart.py", "class Item: ...\n"),
            ("app.py", &text),
        ]);
        assert!(needs_ty(&project, "shop/cart.py", "Item", 1), "{text}");
    }
}

#[test]
fn an_imported_member_in_another_file() {
    super::check(&[
        ("shop.py", "class Item: ...  # is:Item\n"),
        (
            "cart.py",
            "class Cart:\n    from shop import Item as Thing  # use:Item\n",
        ),
        (
            "order.py",
            "from cart import Cart\nclass Order(Cart):\n    def new(self): return self.Thing()  # use:Item\nCart.Thing()  # use:Item\n",
        ),
    ]);
}

#[test]
fn an_import_inside_a_method_stays_local() {
    check(&[
        ("shop.py", "class Item: ...  # is:Item\n"),
        (
            "cart.py",
            "class Cart:
    def make(self):
        from shop import Item as Thing  # use:Item
        return Thing()  # use:Item
",
        ),
    ]);
}

#[test]
fn the_first_class_update_reads_the_module_name() {
    for op in [
        "+=", "-=", "*=", "**=", "/=", "//=", "<<=", ">>=", "|=", "&=", "^=", "%=", "@=",
    ] {
        let text = format!(
            "LIMIT = 3  # is:LIMIT\nclass Grown:\n    LIMIT {op} 1  # use:LIMIT\n    LIMIT {op} 1\n"
        );
        super::check(&[("shop.py", &text)]);
    }
}

#[test]
fn an_import_with_an_extra_prefix_can_still_belong_to_the_project() {
    super::check(&[
        ("plugins/cart.py", "class Cart: ...  # is:Cart\n"),
        (
            "plugins/app.py",
            "from all.our.plugins import cart\ncart.Cart()  # open:Cart\n",
        ),
    ]);
}

/// These are more than names of a module that makes them.
#[test]
fn other_questions() {
    let text = "\
import pytest
from far import total

class Cart:
    size = 1

@pytest.fixture
def cart(): ...
";
    let project = Project::new(&[("a.py", text)]);
    for (name, line) in [("total", 2), ("Cart/size", 5), ("cart", 8)] {
        assert!(needs_ty(&project, "a.py", name, line), "{name}");
    }
}
