//! Module names and members that the text alone resolves.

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
fn a_keyword_bound_to_a_signature_is_a_parameter() {
    check(&[(
        "app.py",
        r"import inspect as tools
from inspect import signature as sig

class Cart:
    total: int  # is:Cart/total

def add(total): ...
def price():
    params = tools.signature(add)
    params.bind(total=1)
    sig(add).bind_partial(total=1)
    Cart(total=1)  # use:Cart/total
",
    )]);
}

/// In front of `/` a parameter only gets what stands at its place. The keyword is one of the others, which can make a `Cart`.
#[test]
fn a_keyword_does_not_get_to_a_parameter_in_front_of_a_slash() {
    super::check(&[(
        "app.py",
        r"
from functools import partial
from inspect import signature

class Cart:
    total: int = 0  # is:Cart/total

class Order:
    def __init__(self, total, /, **more): self.cart = Cart(**more)

def make(total, /, **more): return Cart(**more)
def add(size=1/2, /, total=0): ...

make(1, total=2)  # use:Cart/total
Order(1, total=2)  # use:Cart/total
partial(make, 1, total=2)  # open:Cart/total
signature(make).bind(1, total=2)  # open:Cart/total
add(1, total=2), partial(add, 1, total=2)
",
    )]);
}

#[test]
fn binding_a_class_signature_uses_the_constructor_parameters() {
    check(&[(
        "app.py",
        r"import inspect
from dataclasses import dataclass

@dataclass
class Cart:
    total: int  # is:Cart/total

@dataclass
class Other:
    total: int  # is:Other/total

inspect.signature(Cart).bind(total=1)  # use:Cart/total
params = inspect.signature(Other)
params.bind_partial(total=1)  # use:Other/total
",
    )]);
}

#[test]
fn a_signature_can_belong_to_a_class_even_when_the_name_is_a_function() {
    super::check(&[(
        "app.py",
        r"import inspect
from dataclasses import dataclass
from functools import partial

@dataclass
class Cart:
    total: int  # is:Cart/total

def run(func):
    inspect.signature(func).bind(total=1)  # open:Cart/total

@replace
def make(total): ...
inspect.signature(make).bind_partial(total=1)  # open:Cart/total
inspect.signature(partial(Cart)).bind(total=1)  # open:Cart/total
",
    )]);
}

#[test]
fn a_method_named_bind_can_make_a_cart() {
    for code in [
        "def run(sig): sig.bind(total=1)",
        "def signature(f): ...\nsignature(add).bind_partial(total=1)",
        "def run(other):\n    sig = inspect.signature(add)\n    sig = other\n    sig.bind(total=1)",
        "sig = inspect.signature(add)\nsig.bind = Cart\nsig.bind(total=1)",
        "inspect.signature = other\ninspect.signature(add).bind(total=1)",
    ] {
        let text =
            format!("import inspect\nclass Cart:\n    total: int\ndef add(total): ...\n{code}\n");
        let project = Project::new(&[("app.py", &text)]);
        assert!(needs_ty(&project, "app.py", "Cart/total", 3), "{code}");
    }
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
    monkeypatch.setattr(other, 'total', None)  # use:total
    monkeypatch.setattr('shop.cart.total', None)  # use:total
    del other.total  # use:total
",
        ),
    ]);
}

#[test]
fn a_function_that_takes_the_object_later() {
    super::check(&[
        (
            "cart.py",
            "class Cart:\n    size = 1  # is:Cart/size\n    def total(self): ...  # is:Cart/total\ncart = Cart()\n",
        ),
        (
            "app.py",
            r"
import operator
from cart import cart
setattr(cart, 'size', 1)  # use:Cart/size
operator.attrgetter('size')(cart)  # open:Cart/size
operator.methodcaller('total')(cart)  # open:Cart/total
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

/// A `lambda` in the head of a function has parameters of its own.
#[test]
fn a_lambda_in_the_head_of_a_function() {
    check(&[(
        "cart.py",
        r"
total = 1  # is:total
def price(one=lambda a, total: total, two=lambda a, **total: total):
    return total  # use:total
",
    )]);
}

#[test]
fn a_keyword_does_not_get_into_a_lambda() {
    super::check(&[(
        "cart.py",
        r"
class Cart:
    def __init__(self, one=lambda a, total: a, **more):
        self.total = 1  # is:Cart/total
class Box:
    def __init__(self, one=lambda a, total: a, **more):
        self.total = more  # is:Box/total
Cart(total=1)
Box(total=1)  # open:Cart/total open:Box/total

def add(size, one=lambda a, /: a): ...  # is:size
add(size=1)  # use:size
",
    )]);
}

/// What no parameter takes, a function can hand on.
#[test]
fn a_keyword_that_a_function_hands_on() {
    check(&[
        (
            "shop.py",
            r"
class Cart:
    total: int = 0  # is:Cart/total

class Order:
    def __init__(self, total): ...
",
        ),
        (
            "make.py",
            r"
import shop
from shop import Cart, Order

def cart(**rest): return Cart(**rest)
def order(name, **rest): return Order(**rest)
def far(**rest): return shop.Cart(1, **rest)
def either(name, **rest):
    if name:
        return order(name, **rest)
    return cart(size=1, **rest)
def later(**rest):
    def run(): return cart(**rest)
    return lambda: run()
def again(count, **rest):
    return again(count - 1, **rest) if count else order(count, **rest)
async def wait(**rest): return cart(**rest)
def shadow(**rest):
    def inner(**rest): return rest
    return cart(**rest)
def look(**rest):
    if 'size' not in rest and not rest or any(one in rest for one in ('name', 'owner')):
        rest['size'] = rest.pop('length', None)
    rest.setdefault('owner', rest.get('name'))
    rest.update(name='')
    print(rest)
    if rest:
        raise TypeError(f'{len(rest)} are too many: {rest!r}')
",
        ),
        (
            "app.py",
            r"
import make
from make import cart, order as other
cart(total=1), make.cart(total=1)  # use:Cart/total
make.far(total=1)  # use:Cart/total
make.either('', total=1)  # use:Cart/total
make.later(total=1)()()  # use:Cart/total
make.wait(total=1)  # use:Cart/total
make.shadow(total=1)  # use:Cart/total
other('', total=1)
make.again(2, total=1)
make.look(total=1)
",
        ),
    ]);
}

#[test]
fn a_keyword_in_a_dictionary_that_anybody_can_read() {
    use std::fmt::Write as _;

    let mut text = "from far import show, wrap\nfrom typing import Unpack\n".to_owned();
    text += "class Cart:\n    total: int = 0  # is:Cart/total\n";
    for (number, line) in [
        "return rest",
        "return dict(rest)",
        "return [name for name in rest]",
        "return {name: 1 for name, _ in rest.items()}",
        "return rest['total']",
        "return rest.get(name)",
        "return rest.pop('total')",
        "return rest.get('to\\x74al')",
        "return show(**rest)",
        "return Cart, {**rest}",
        "rest.pop('total', None); return Cart(**rest)",
        "rest.pop(name); return Cart(**rest)",
        "rest.update(name); return Cart(**rest)",
        "rest.update(**name); return Cart(**rest)",
        "return rest.get('to' 'tal')",
        "show(rest); return Cart(**rest)",
        "rest = show(); return print(rest)",
        "del rest",
        "return locals()",
        "return rest or None",
    ]
    .into_iter()
    .enumerate()
    {
        let call = format!("make{number}(name='', total=1)  # open:Cart/total");
        writeln!(text, "def make{number}(name, **rest): {line}\n{call}").unwrap();
    }
    text += r"
@wrap
def wrapped(**rest): ...
def listed(**rest: Unpack[Cart]): pass
from typing import Unpack as Packed
def alias(**rest: Packed[Cart]): pass
def local(**rest):
    class Small(Cart, **rest): ...
wrapped(total=1)  # open:Cart/total
listed(total=1)  # open:Cart/total
alias(total=1)  # open:Cart/total
local(total=1)  # open:Cart/total
";
    super::check(&[("shop.py", &text)]);
}

/// For `cls` and `super()` the class counts that is made, and not the one around the method.
#[test]
fn a_keyword_that_goes_through_the_methods_of_a_class() {
    check(&[(
        "shop.py",
        r"
class Top:
    total: int = 0  # is:Top/total
class Left(Top):
    def __init__(self, **rest): super().__init__(**rest)
class Right(Top):
    def __init__(self, total): ...
class Both(Left, Right): ...

class Cart:
    total: int = 0  # is:Cart/total use:Large/total
    @classmethod
    def make(cls, **rest): return cls(**rest)
    @classmethod
    def more(cls, **rest): return cls.make(**rest)
    @staticmethod
    def top(**rest): return Left(**rest)
class Small(Cart):
    def __init__(self, total): ...
class Large(Cart):
    total: int = 1  # is:Large/total use:Cart/total

Left(total=1)  # use:Top/total
Both(total=1)
Cart.make(total=1)  # use:Cart/total
Cart.more(total=1)  # use:Cart/total
Cart.top(total=1)  # use:Top/total
Small.make(total=1)
Small.more(total=1)
Large.make(total=1)  # use:Cart/total use:Large/total
",
    )]);
}

/// Only the first parameter of a method is its class or its object, and what stands above a class can run before it.
#[test]
fn a_keyword_that_a_method_hands_to_something_else() {
    super::check(&[(
        "shop.py",
        r"
class Cart:
    total: int = 0  # is:Cart/total
    @staticmethod
    def other(cls, **rest): return cls(**rest)
    @classmethod
    def changed(cls, kind, **rest):
        cls = kind
        return cls(**rest)
Cart.other(dict, total=1), Cart.changed(dict, total=1)  # open:Cart/total

class Called:
    size: int = 0  # is:Called/size
    def __init__(self, **rest): self(**rest)
    def __call__(self, **rest): self.size = rest  # use:Called/size
Called(size=1)  # open:Called/size

class Kind(type):
    def __call__(cls, **rest): return super().__call__()
class Made(metaclass=Kind):
    count: int = 0  # is:Made/count
    def __init__(self, **rest): pass
    @classmethod
    def make(cls, **rest): return cls(**rest)
Made(count=1)  # open:Made/count
Made.make(count=1)  # open:Made/count
",
    )]);
}

/// What an object or a variable stands for can be a class below, with methods of its own.
#[test]
fn a_keyword_for_a_method_of_an_object() {
    super::check(&[(
        "shop.py",
        r"
class Cart:
    total: int = 0  # is:Cart/total
    def __init__(self, **rest): pass
    def show(self, **rest): pass
    @classmethod
    def make(cls, **rest): pass
class Small(Cart):
    def __init__(self, **rest): self.total = rest  # use:Cart/total
    def show(self, **rest): self.total = rest  # use:Cart/total
    @classmethod
    def make(cls, **rest): return Small(**rest)

def run(cart: Cart, kind: type[Cart]):
    cart.show(total=1)  # open:Cart/total
    cart.make(total=1)  # open:Cart/total
    kind.make(total=1)  # open:Cart/total
    kind(total=1)  # open:Cart/total
Cart(total=1)
Cart.make(total=1)
Cart.show(Small(), total=1)  # open:Cart/total
Small(total=1)  # open:Cart/total
",
    )]);
}

/// These write the names in a text, or compare them with their own.
#[test]
fn a_keyword_for_a_function_of_python_that_takes_any() {
    super::check(&[(
        "test_shop.py",
        r"
from importlib.metadata import entry_points
from string import Template
from types import SimpleNamespace
from unittest import TestCase

class Cart:
    total: int = 0  # is:Cart/total

class TestShop(TestCase):
    def test_total(self):
        with self.subTest(total=1): ...
        '{total}'.format(total=1), Template('$total').substitute(total=1)
        entry_points(total=1).select(total=2)
        SimpleNamespace(total=1)  # open:Cart/total
        self.addCleanup(Cart, total=1)  # open:Cart/total

def format(**names): return names
class TestOther:
    def subTest(self, **names): return Cart(**names)
    def test_total(self):
        self.subTest(total=1), format(total=1)  # open:Cart/total
",
    )]);
}

/// `ty` looks for the uses of a parameter, and does not follow what a function hands on.
#[test]
fn a_parameter_that_gets_what_another_function_takes() {
    super::check(&[(
        "shop.py",
        r"
from far import wrap

def price(total): return 1  # is:total
def other(total): ...
@wrap
def wrapped(total): ...  # is:total@wrapped

def make(**rest): return price(**rest)
def makes(**rest): return other(**rest)
def look(**rest): print(rest)
def give(**rest): return rest
def wraps(**rest): return wrapped(**rest)

make(total=1)  # use:total
makes(total=1)
look(total=1)
give(total=1)  # open:total open:total@wrapped
wraps(total=1)  # open:total open:total@wrapped
",
    )]);
}

/// A forwarded keyword still belongs to the inherited parameter, even when a subclass has an attribute with the same name.
#[test]
fn a_keyword_handed_to_an_inherited_constructor() {
    super::check(&[(
        "shop.py",
        r"
class Base:
    def __init__(self, total): ...  # is:total
class Cart(Base):
    total: int = 0  # is:Cart/total
def make(**rest): return Cart(**rest)
make(total=1)  # use:total
",
    )]);
}

/// What a class makes, behind values whose class the text says.
#[test]
fn members_of_plain_values() {
    check(&[
        (
            "cart.py",
            r"
from __future__ import annotations
from dataclasses import dataclass
from typing import Optional

class Base:
    total = 1  # is:Base/total use:Cart/total use:Bag/total
    size: int  # is:Base/size

    @property
    def price(self): return self.size  # is:Base/price use:Base/size

    @price.setter  # use:Base/price
    def price(self, given): self.size = given  # use:Base/size use:Base/price

class Bag(Base):
    total = 3  # is:Bag/total use:Base/total

class Cart(Base):
    total = 2  # is:Cart/total use:Base/total
    more = total  # use:Cart/total use:Base/total

    def __init__(self, owner: 'Owner'):
        self.owner = owner  # is:Cart/owner
        self.next: Cart | None = None  # is:Cart/next
        super().total, super().price  # use:Base/total use:Base/price

    def join(self, other: Cart, more: Optional['Cart'] = None) -> Cart:  # is:Cart/join
        self.total = other.total + more.total  # use:Cart/total use:Base/total
        self.owner.total, self.next.total, self.join().total  # use:Cart/total use:Base/total use:Owner/total use:Cart/owner use:Cart/next use:Cart/join
        return lambda: self.total  # use:Cart/total use:Base/total

    @classmethod
    def make(cls) -> Cart:  # is:Cart/make
        return cls(cls.total)  # use:Cart/total use:Base/total

@dataclass
class Owner:
    total: int = 0  # is:Owner/total
",
        ),
        (
            "app.py",
            r"
import cart
from cart import Base, Cart, Owner

made = Cart.make()  # use:Cart/make
made.total, made.price, cart.Cart.total  # use:Cart/total use:Base/total use:Base/price
first: Base
first.total, first.size  # use:Base/total use:Cart/total use:Bag/total use:Base/size
getattr(made, 'total')  # use:Cart/total use:Base/total
Owner(total=1).total, Owner.total  # use:Owner/total

def given(one: cart.Cart, two: type[Cart], *more: Cart, **others):
    one.total, two.total, Cart(others['total']).total  # use:Cart/total use:Base/total
    for total in range(one.size): total  # use:Base/size
",
        ),
    ]);
}

#[test]
fn a_member_after_narrowing_or_descriptor_access() {
    super::check(&[(
        "app.py",
        r"
class Cart:
    size = 1  # is:Cart/size use:Big/size use:Small/size
class Big(Cart):
    size = 2  # is:Big/size use:Cart/size
class Small(Cart):
    size = 4  # is:Small/size use:Cart/size

def show(cart: Cart, carts: list[Cart], by_name: dict[str, Cart]):
    print(cart.size)  # use:Cart/size use:Big/size use:Small/size
    if Big is type(cart):
        print(cart.size)  # use:Big/size use:Cart/size
    if cart.__class__ is Big:
        print(cart.size)  # use:Big/size use:Cart/size
    if Big is cart.__class__:
        print(cart.size)  # use:Big/size use:Cart/size
    if isinstance(carts[0], Big):
        print(carts[0].size)  # use:Big/size use:Cart/size
    if isinstance(by_name['a'], Big):
        print(by_name['a'].size)  # use:Big/size use:Cart/size
    carts[0] = Big()
    print(carts[0].size)  # use:Big/size use:Cart/size

class Descriptor:
    size = 3
    def __get__(self, instance, owner) -> Big: return Big()
class Order:
    cart = Descriptor()
print(Order().cart.size)  # use:Big/size use:Cart/size
",
    )]);
}

/// A value stands in front of the name, or the way of the program decides what it is.
#[test]
fn places_that_need_more() {
    for text in [
        "make().total\n",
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
        "def run(): ...\nrun.mod = cart; run.mod.Item()",
        "import enum\nclass Kind(enum.Enum): B = cart\nKind.B.value.Item()",
        "class Cart:\n    backend = cart\n    def get(self): return getattr(self.backend, 'Item')",
    ] {
        let text = format!("import shop.cart\nfrom shop import cart\n{text}.size\n");
        let project = Project::new(&[
            ("shop/__init__.py", ""),
            ("shop/cart.py", "class Item:\n    size = 3\n"),
            ("app.py", &text),
        ]);
        assert!(needs_ty(&project, "shop/cart.py", "Item", 1), "{text}");
        // The text tells what an import gives to a class.
        let is_told = text.contains("import Item");
        let needs = needs_ty(&project, "shop/cart.py", "Item/size", 2);
        assert_eq!(needs, !is_told, "{text}");
    }
}

/// An import in a class makes a member of it.
#[test]
fn a_class_that_another_one_imports() {
    check(&[
        ("shop/__init__.py", ""),
        (
            "shop/cart.py",
            "class Item:\n    size = 3  # is:Item/size\nclass Other:\n    size = 3\n",
        ),
        (
            "app.py",
            r"
class Cart:
    from shop.cart import Item
    from shop.cart import Item as Thing, Other as More
    def price(self): return self.Item().size  # use:Item/size
    def other(self): return self.Thing().size  # use:Item/size
    def more(self): return self.More().size
class Order(Cart):
    def price(self): return super().Item().size  # use:Item/size
Cart.Item().size  # use:Item/size
Cart().Thing().size  # use:Item/size
Cart.More().size
",
        ),
    ]);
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
        (
            "plugins/cart.py",
            "class Cart:  # is:Cart\n    total = 1  # is:Cart/total\n",
        ),
        (
            "plugins/app.py",
            "from all.our.plugins import cart\ncart.Cart.total  # open:Cart open:Cart/total\n",
        ),
    ]);
}

#[test]
fn super_in_a_local_class_with_a_shadowed_base() {
    super::check(&[(
        "shop.py",
        r"
class Base:
    size = 1  # is:Base/size

def make():
    class Base:
        size = 2
    class Child(Base):
        def get(self): return super().size  # open:Base/size
",
    )]);
}

/// These are more than names of a module that makes them.
#[test]
fn other_questions() {
    let text = "\
import pytest
from far import total

@pytest.fixture
def cart(): ...
";
    let project = Project::new(&[("a.py", text)]);
    for (name, line) in [("total", 2), ("cart", 5)] {
        assert!(needs_ty(&project, "a.py", name, line), "{name}");
    }
}

/// A project can have both plain uses and uses whose receiver is a call.
/// An alias and a quoted type may occur outside the files that need types.
#[test]
fn uses_in_separate_files_with_and_without_types() {
    super::check(&[
        (
            "shop.py",
            "class Cart:  # is:Cart\n    size = 1  # is:Cart/size\n",
        ),
        (
            "plain.py",
            r"
from shop import Cart as Basket  # use:Cart
order: 'Basket' = Basket()  # use:Cart
print(order.size)  # use:Cart/size
",
        ),
        (
            "factory.py",
            r"
from typing import TypeVar
T = TypeVar('T')
def keep(value: T) -> T: return value
",
        ),
        (
            "main.py",
            r"
from factory import keep
from shop import Cart  # use:Cart
import shop
print(keep(Cart()).size)  # use:Cart use:Cart/size
print(keep(shop).Cart())  # use:Cart
",
        ),
    ]);
}

fn told(project: &Project, name: &str) -> Option<crate::references::alone::Told> {
    use crate::environment::{Environments, ROUNDS};
    use crate::files::Files;
    use crate::mentions::{Asked, Mentions};
    use crate::references::alone;
    use crate::testing::path;
    use oma_code_core::ProjectPath;

    let context = without_ty(project);
    let files = Files::new(&context);
    let outline = super::Outline::of(&context, &path("shop.py")).unwrap();
    let symbol = outline.one(name, None).unwrap();
    let mut asked = Asked::new(&files, symbol).unwrap();
    let environments = Environments::new(&files);
    let mentions = Mentions::find(&files, &mut asked, &environments).unwrap();
    let alike = environments
        .alike(&files, &mentions.files, &ProjectPath::root(), ROUNDS[0].0)
        .unwrap();
    alone::told(&files, &asked, &mentions, &alike)
}

#[test]
fn only_the_quoted_name_needs_a_type() {
    use crate::mentions::Look;
    use crate::testing::path;

    let project = Project::new(&[
        ("shop.py", "class Cart: ...\n"),
        (
            "app.py",
            "from typing import cast\nfrom shop import Cart\nconvert = cast\nconvert('Cart', value)\nCart()\n",
        ),
    ]);
    let known = told(&project, "Cart").unwrap();
    assert_eq!(known.unclear.len(), 1);
    assert_eq!(known.unclear[0].look, Look::Quoted);
    let app = path("app.py");
    assert_eq!(known.uses.iter().filter(|spot| spot.path == app).count(), 2);
}

/// Python makes a type of `"Cart"`, but never of `b"Cart"`. So nobody has to look at what the function around it does.
#[test]
fn bytes_are_no_type() {
    check(&[
        ("cart.py", "class Cart: ...  # is:Cart\n"),
        (
            "app.py",
            r#"
from typing import Optional, TypeAlias, cast
from cart import Cart  # use:Cart
from far import Mapped, send
read = cast

def show(one: b"Cart", two: Optional[b"Cart"] = None) -> b"list[Cart]": ...
Other: TypeAlias = b"Cart"
class Order:
    cart: Mapped[b"Cart"]
    size = send(b"Cart\x00", rb"Cart", {b"Cart": 1})
cast(b"Cart", 1), read(b"Cart", 1), send.read(Rb'Cart')
cast("Cart", 1)  # use:Cart
"#,
        ),
    ]);
    // Bytes also say nothing about which of two imports gives the name.
    check(&[
        ("cart.py", "class Cart: ...  # is:Cart\n"),
        ("order.py", "class Cart: ...\n"),
        (
            "app.py",
            r#"
from typing import cast
if print():
    from cart import (
        Cart  # use:Cart
        as Own  # use:Cart
    )
else:
    from order import Cart as Own

read = cast
def show(one: b"Own"): return read(b"Own", one)
"#,
        ),
    ]);
}

#[test]
fn a_quoted_name_from_another_module_only_needs_one_check() {
    use crate::mentions::Look;
    use crate::testing::path;

    let project = Project::new(&[
        ("shop.py", "class Cart: ...\n"),
        ("other.py", "class Cart: ...\n"),
        ("app.py", "from shop import Cart\nCart()\n"),
        (
            "use.py",
            "from other import Cart\nfrom typing import cast\nconvert = cast\nconvert('Cart', value)\n",
        ),
    ]);
    let known = told(&project, "Cart").unwrap();
    assert_eq!(known.unclear.len(), 1);
    assert_eq!(known.unclear[0].look, Look::Quoted);
    assert_eq!(known.unclear[0].spot.path, path("use.py"));
    assert_eq!(
        known
            .uses
            .iter()
            .filter(|spot| spot.path == path("app.py"))
            .count(),
        2
    );
}

#[test]
fn a_quoted_name_with_competing_bindings_needs_every_place() {
    for body in [
        "from shop import Cart\nclass Cart: ...\ndef call(): return convert('Cart', value)",
        "if flag:\n    from shop import Cart as A\nelse:\n    from other import Cart as A\nconvert('A', value)",
        "if flag:\n    from shop import Cart as A\nelse:\n    from other import Cart as A\ndef call(A): return convert('A', value)",
    ] {
        let text = format!("from typing import cast\nconvert = cast\n{body}\n");
        let project = Project::new(&[
            ("shop.py", "class Cart: ...\n"),
            ("other.py", "class Cart: ...\n"),
            ("app.py", &text),
        ]);
        assert!(told(&project, "Cart").is_none(), "{body}");
    }
}

#[test]
fn only_the_unknown_receiver_is_open() {
    use crate::testing::path;

    let project = Project::new(&[
        ("shop.py", "class Cart:\n    size = 1\n"),
        (
            "plain.py",
            r"
from shop import Cart
print(Cart().size)
class Box:
    @classmethod
    def make(cls, *, size):
        return cls()
Box.make(size=1)
",
        ),
        (
            "mixed.py",
            "from shop import Cart\ndef show(other): return Cart().size, other.size, other.size\n",
        ),
    ]);
    let known = told(&project, "Cart/size").unwrap();
    for file in ["plain.py", "mixed.py"] {
        assert_eq!(
            known
                .uses
                .iter()
                .filter(|spot| spot.path == path(file))
                .count(),
            1
        );
    }
    assert!(known.unclear.is_empty());
    assert_eq!(known.open.len(), 2);
    let place = &known.open[0].mention.spot;
    assert_eq!(place.path, path("mixed.py"));
    assert_eq!(
        place.offset,
        "from shop import Cart\ndef show(other): return Cart().size, other.".len()
    );
}

#[test]
fn whole_names_and_attributes_in_texts() {
    check(&[
        ("shop/__init__.py", "from .cart import total  # use:total\n"),
        (
            "shop/cart.py",
            "def total(): ...  # is:total\nclass Cart:  # is:Cart\n    size = 1  # is:Cart/size\n",
        ),
        (
            "app.py",
            r"
from shop import cart
from unittest.mock import patch
patch('shop.cart.total')  # use:total
patch('shop.total')  # use:total
patch('shop.cart.Cart')  # use:Cart
registry['shop.cart.total']  # use:total
if key == 'shop.cart.total': pass  # use:total
if key in ('shop.cart.total', 'other'): pass  # use:total
getattr(cart, 'total')  # use:total
setattr(cart, 'total', None)  # use:total
",
        ),
    ]);
}

/// What a path goes through has to keep its name as well.
#[test]
fn a_path_through_a_class_and_an_object() {
    check(&[
        (
            "shop/cart.py",
            r"
class Owner:
    name = 'one'  # is:Owner/name
class Cart:  # is:Cart
    size = 1  # is:Cart/size
    owner = Owner()  # is:Cart/owner
    sizes = {}  # is:Cart/sizes
    def add(self): ...
cart = Cart()  # is:cart use:Cart
prices = {}  # is:prices
",
        ),
        (
            "test_cart.py",
            r"
from unittest import mock
from unittest.mock import patch

@patch('shop.cart.Cart.add')  # use:Cart
@patch('shop.cart.Cart.size', 2)  # use:Cart use:Cart/size
@mock.patch('shop.cart.cart.size', 2)  # use:cart use:Cart/size
@patch('shop.cart.cart.owner.name', '')  # use:cart use:Cart/owner use:Owner/name
@patch.dict('shop.cart.prices', {})  # use:prices
@patch.dict('shop.cart.cart.sizes', {})  # use:cart use:Cart/sizes
@patch.multiple('shop.cart.cart.owner', other=1)  # use:cart use:Cart/owner
def test_cart(add, monkeypatch, mocker):
    monkeypatch.setattr('shop.cart.Cart.add', None)  # use:Cart
    monkeypatch.setattr('shop.cart.cart.size', None)  # use:cart use:Cart/size
    mocker.patch('shop.cart.cart.size', 3)  # use:cart use:Cart/size
    mocker.patch.dict('shop.cart.cart.sizes', {})  # use:cart use:Cart/sizes

@patch('shop.cart.size')
@patch('shop.cart.owner', None)
@patch('far.owner.size')
@patch('size.owner.add')
def test_others(): ...
",
        ),
    ]);
}

/// The position of a name in the answer is in the piece that contains it, even on another line.
#[test]
fn a_path_in_pieces() {
    check(&[
        ("shop/__init__.py", ""),
        (
            "shop/cart.py",
            r"
class Cart:
    size = 1  # is:Cart/size
cart = Cart()  # is:cart
class Other:
    size = 2
other = Other()
",
        ),
        (
            "test_cart.py",
            r"
from unittest.mock import patch as replace
replace('shop.cart' '.cart.size')  # use:cart use:Cart/size
replace(
    'shop.'  # first the package
    'cart.cart'  # use:cart
    '.size', 1  # use:Cart/size
)
replace('sho' + 'p.cart.' + 'cart.size')  # use:cart use:Cart/size
replace('shop.cart' '.other.size')
replace('shop.cart' '.cart.size' 's')  # use:cart
replace('shop.cart' f'.other' '.cart.size')
replace('shop.cart', '.cart.size')
",
        ),
    ]);
}

#[test]
fn a_path_that_begins_with_the_name_of_this_module() {
    check(&[
        (
            "test_first.py",
            r"
from unittest.mock import patch
class Cart:
    size = 1  # is:Cart/size
cart = Cart()  # is:cart
patch(f'{__name__}.cart.size')  # use:cart use:Cart/size
patch(f'{__name__}.cart' '.size')  # use:cart use:Cart/size
def test_cart(monkeypatch):
    monkeypatch.setattr(f'{__name__}.cart.size', 2)  # use:cart use:Cart/size
print(f'{__name__}.cart.size')
patch(f'other.{__name__}.cart.size')
patch(f'{__name__!r}.cart.size')
patch(f'{__name__}.cart.size{suffix}')
def change(__name__):
    patch(f'{__name__}.cart.size')  # open:cart open:Cart/size
",
        ),
        (
            "test_second.py",
            r"
from unittest.mock import patch
class Cart:
    size = 2
cart = Cart()
patch(f'{__name__}.cart.size')
",
        ),
    ]);
}

/// The first names of a path are modules, and these are no members of anything.
#[test]
fn a_package_with_the_name_of_a_member() {
    check(&[
        (
            "shop/cart.py",
            "class Cart:\n    owner = 1  # is:Cart/owner\n    size = 1  # is:Cart/size\n",
        ),
        ("shop/owner/first.py", "total = 1\n"),
        ("other/owner/second.py", "total = 1\n"),
        ("tests/far/api.py", "total = 1\n"),
        (
            "test_cart.py",
            r"
from unittest.mock import patch

@patch('owner.total')
@patch('shop.owner.first.total')
@patch('far.owner.total')
def test_cart(): ...
",
        ),
    ]);
    check(&[
        (
            "shop/cart/__init__.py",
            "class Cart:\n    size = 1  # is:Cart/size\n",
        ),
        ("shop/cart/size.py", "total = 1\n"),
        (
            "shop/near.py",
            "from .cart import Cart\ncart = Cart()  # is:cart\n",
        ),
        ("shop/__init__.py", "from .near import cart  # use:cart\n"),
        (
            "test_cart.py",
            r"
from unittest.mock import patch

@patch('shop.cart.size')  # open:cart open:Cart/size
@patch('shop.cart.size.total')  # open:cart open:Cart/size
def test_cart(): ...
",
        ),
    ]);
}

/// Nobody knows what these get, and `ty` does not know it either.
#[test]
fn a_path_through_something_unknown() {
    let shop = r"
from far import make
class Cart:
    size = 1  # is:Cart/size
cart = make()
";
    check(&[
        ("shop/cart.py", shop),
        (
            "test_cart.py",
            r"
from operator import attrgetter
from unittest.mock import patch

@patch('shop.cart.cart.size')  # open:Cart/size
def test_cart(orders, mocker):
    mocker.patch('shop.cart.cart.size')  # open:Cart/size
    sorted(orders, key=attrgetter('cart.size'))  # open:Cart/size
",
        ),
    ]);
}

/// Whoever puts a folder in front finds its files before the modules of Python and before all that is installed.
#[test]
fn a_path_to_a_file_that_only_a_test_finds() {
    let shop = r"
class Cart:  # is:Cart
    size = 1  # is:Cart/size
cart = Cart()  # is:cart use:Cart
def total(): ...  # is:total
";
    let paths = r"
from unittest.mock import patch
patch('NAME.Cart.size')  # open:Cart open:Cart/size
patch('NAME.cart.size')  # open:cart open:Cart/size
patch('NAME.total')  # open:total
patch('NAME.Order.size'), patch('NAME.size'), patch('far.Cart.size'), patch('far.total')
";
    let changed = "import sys\nsys.path.insert(0, 'app')\n";
    let known = paths
        .replace("open:", "use:")
        .replace("'NAME.Order.size'", "'NAME'");
    for name in ["stock", "sched"] {
        let [file, inner] = ["app", "app/inner"].map(|folder| format!("{folder}/{name}.py"));
        // Python can have read its own module before.
        let told = if name == "sched" { paths } else { &*known };
        let [paths, told] = [paths, told].map(|paths| paths.replace("NAME", name));
        let test = format!("{changed}{told}");
        check(&[(&file, shop), ("test_cart.py", &test)]);
        check(&[(&file, shop), ("test_cart.py", &paths)]);
        check(&[(&inner, shop), ("app/test_cart.py", &paths)]);
        // The files of a package have its name in front, as long as nobody says something else.
        let package = ("app/__init__.py", "");
        check(&[package, (&file, shop), ("test_cart.py", &test)]);
        let settings = ("tests/conftest.py", changed);
        let test = ("tests/far/test_cart.py", &*told);
        check(&[package, (&file, shop), settings, test]);
        let test = format!("import sys\nsys.path.insert(0, far)\n{paths}");
        check(&[package, (&file, shop), ("test_cart.py", &test)]);
        let test = paths.replace("open:", "");
        let shop = "class Cart:\n    size = 1  # is:Cart/size\ncart = Cart()\n";
        check(&[package, (&file, shop), ("test_cart.py", &test)]);
    }
}

/// When two files have the name of a module, `sys.path` decides which of them an import means, and a path in a text.
#[test]
fn two_files_and_a_folder_that_a_test_puts_in_front() {
    let shop = |at: &str| {
        let shop = "class Cart:  # is:Cart@AT\n    size = 1  # is:Cart/size@AT\n";
        shop.replace("AT", at)
    };
    let (root, app) = (shop("root"), shop("app"));
    let files = [("stock.py", &*root), ("app/stock.py", &*app)];
    let test = |folder: &str, both: &str| {
        let test = r"
from unittest.mock import patch
import sys
sys.path.insert(0, FOLDER)
from stock import Cart  # Cart
Cart.size  # Cart Cart/size
patch('stock.Cart.size')  # Cart Cart/size
def test_cart():
    import stock
    stock.Cart  # Cart
";
        let test = test.replace(" Cart/size", &both.replace('*', "Cart/size"));
        let test = test.replace("# Cart", &format!("#{}", both.replace('*', "Cart")));
        test.replace("FOLDER", folder)
    };
    let unknown = test("far", " open:*@root open:*@app");
    super::check(&[files[0], files[1], ("test_cart.py", &unknown)]);
    for (folder, both) in [("'app'", " use:*@app"), ("'.'", " use:*@root")] {
        check(&[files[0], files[1], ("test_cart.py", &test(folder, both))]);
    }
}

/// The settings of pytest and tox do that as well, also with the folder of a package.
#[test]
fn two_files_and_a_folder_that_the_settings_put_in_front() {
    let shop = |at: &str| {
        let shop = "class Cart:  # is:Cart@AT\n    size = 1  # is:Cart/size@AT\n";
        shop.replace("AT", at)
    };
    let (root, app) = (shop("root"), shop("app"));
    let (root, app) = (("stock.py", &*root), ("app/stock.py", &*app));
    let package = ("app/__init__.py", "");
    let pytest = ("pytest.ini", "[pytest]\npythonpath = app\n");
    let tox = ("tox.ini", "[testenv]\nsetenv = PYTHONPATH = app\n");
    let test = |both: &str| {
        let test = r"
from unittest.mock import patch
from stock import Cart  # Cart
patch('stock.Cart.size')  # Cart Cart/size
";
        let test = test.replace(" Cart/size", &both.replace('*', "Cart/size"));
        test.replace("# Cart", &format!("#{}", both.replace('*', "Cart")))
    };
    let unknown = test(" open:*@root open:*@app");
    let unknown = ("tests/test_cart.py", &*unknown);
    super::check(&[root, app, package, tox, unknown]);
    // In this mode only `python -m pytest` looks into the root before it comes to the folder of the test.
    let append = ("pytest.ini", "[pytest]\naddopts = --import-mode=append\n");
    let beside = ("tests/stock.py", app.1);
    super::check(&[root, beside, append, unknown]);
    let known = test(" use:*@app");
    let known = ("tests/test_cart.py", &*known);
    check(&[root, app, package, pytest, known]);
    check(&[app, package, tox, known]);
    // The folder of a `conftest.py` comes before that, but not in every import mode.
    let conftest = ("conftest.py", "");
    let mode = format!("{}addopts = --import-mode=importlib\n", pytest.1);
    check(&[root, app, package, conftest, ("pytest.ini", &mode), known]);
    let first = test(" use:*@root");
    let first = ("tests/test_cart.py", &*first);
    check(&[root, app, package, conftest, pytest, first]);
}

/// `ty` follows the name of a module in a call, and has to find the right one.
#[test]
fn a_module_that_a_call_gets_by_its_name() {
    let shop = |at: &str| format!("class Cart:  # is:Cart@{at}\n    size = 1\n");
    let (root, app) = (shop("root"), shop("app"));
    for call in [
        "importlib.import_module('stock')",
        "load('stock')",
        "load(name='st' 'ock')",
        "importlib.import_module(NAME + 'ock')",
        "importlib.import_module(f'{NAME}ock')",
        "importlib.import_module('stock' if sys else 'far')",
        "get(LAST)",
    ] {
        for (folder, uses) in [
            ("'app'", "use:Cart@app"),
            ("far", "open:Cart@root open:Cart@app"),
        ] {
            let test = r"
import importlib
import sys
from importlib import import_module as load
get = load
NAME, LAST = 'st', 'stock'
sys.path.insert(0, FOLDER)
stock = CALL
stock.Cart.size  # USES
def test_cart():
    CALL.Cart  # USES
";
            let test = test.replace("FOLDER", folder).replace("CALL", call);
            super::check(&[
                ("stock.py", &root),
                ("app/stock.py", &app),
                ("test_cart.py", &test.replace("USES", uses)),
            ]);
        }
    }
}

/// The text of a module does not say everything that it has: another object stands in its place, or it hands on.
#[test]
fn a_path_to_something_that_a_module_only_gets() {
    check(&[
        ("shop/__init__.py", ""),
        (
            "shop/settings.py",
            r"
import sys
class Settings:
    size = 1  # is:Settings/size
    def show(self): ...  # is:Settings/show
sys.modules[__name__] = Settings()
",
        ),
        (
            "shop/state.py",
            r"
from .cart import cart  # use:cart
count = 1
def __getattr__(name): return getattr(cart, name)  # use:cart
",
        ),
        (
            "shop/cart.py",
            r"
class Cart:
    count = 1  # is:Cart/count
    def add(self): ...  # is:Cart/add
    def show(self): ...  # is:Cart/show
cart = Cart()  # is:cart
",
        ),
        (
            "test_cart.py",
            r"
from unittest.mock import patch
patch('shop.settings.size')  # use:Settings/size
patch('shop.settings.show.other')  # use:Settings/show
patch('shop.state.add')  # open:Cart/add
patch('shop.state.count')
patch('shop.cart.count')
patch('shop.cart.cart.count')  # use:cart use:Cart/count
patch('shop.cart')
",
        ),
    ]);
}

#[test]
fn a_path_for_something_that_is_called_patch() {
    super::check(&[
        (
            "shop/cart.py",
            "class Cart:\n    size = 1  # is:Cart/size\ncart = Cart()\n",
        ),
        (
            "helper.py",
            "def change(mocks):\n    mocks.patch('shop.cart.cart.size')  # open:Cart/size\n",
        ),
        (
            "test_cart.py",
            "def test_cart(client):\n    client.patch('shop.cart.cart.size')  # open:Cart/size\n    client.patch('/shop.cart/size')\n    client.patch('carts.cart.size')\n",
        ),
    ]);
}

/// `patch` looks at what the package has under the name before it looks for the module.
#[test]
fn a_class_with_the_name_of_its_module() {
    check(&[
        (
            "shop/Item.py",
            "price = 1  # is:price\nclass Item:\n    price = 1  # is:Item/price\n",
        ),
        ("shop/__init__.py", "from .Item import Item\n"),
        (
            "test_item.py",
            r"
from unittest.mock import patch
@patch('shop.Item.price')  # use:price open:Item/price
@patch('shop.Item.Item.price')  # use:Item/price
def test_item(): ...
",
        ),
    ]);
    check(&[
        ("tools.py", "cart = 1  # is:cart\n"),
        (
            "shop/__init__.py",
            "def __getattr__(name):\n    from tools import cart  # use:cart\n    return cart  # use:cart\n",
        ),
        ("shop/cart.py", "total = 1\n"),
        (
            "far/__init__.py",
            "def show():\n    from tools import cart  # use:cart\n",
        ),
        ("far/cart.py", "total = 1\n"),
        (
            "test_cart.py",
            r"
from unittest.mock import patch
@patch('shop.cart.total')  # open:cart
@patch('far.cart.total')
def test_cart(): ...
",
        ),
    ]);
}

/// The import in the class makes `ty` look at every place. It says nothing about texts.
#[test]
fn a_text_that_names_something_of_a_module() {
    super::check(&[
        ("shop.py", "def size(): ...\n"),
        (
            "test_cart.py",
            r"
import shop
class Cart:
    size = 1  # is:Cart/size
class Other:
    from shop import size
def test_cart(monkeypatch):
    monkeypatch.setattr(shop, 'size', None)
    monkeypatch.setattr('shop.size', None)
    monkeypatch.setattr(Cart, 'size', None)  # use:Cart/size
",
        ),
    ]);
}

#[test]
fn a_path_to_something_else_is_no_use() {
    check(&[
        ("shop/cart.py", "class Item: ...  # is:Item\n"),
        ("shop/far.py", "class Item: ...\n"),
        ("shop/app/__init__.py", ""),
        ("shop/app/Item.py", "price = 1\n"),
        ("shop/other.py", "from .far import Item\n"),
        ("shop/near.py", "from .cart import Item  # use:Item\n"),
        ("shop/__init__.py", "from .app import Item\n"),
        (
            "app.py",
            r"
from unittest.mock import patch
patch('shop.other.Item')
patch('shop.near.Item')  # use:Item
patch('shop.Item.price')
if name == 'shop.other.Item': ...
all = ['shop.other.Item', 'shop.other:Item', 'shop.app.Item.price']
show('shop.near.Item')  # open:Item
show('near.Item')  # open:Item
",
        ),
    ]);
}

/// The path begins where nobody sees it, or Django puts the name of the package in front of it.
#[test]
fn a_path_that_can_be_read_in_two_ways() {
    super::check(&[
        ("cart.py", "size = 1\n"),
        (
            "shop.py",
            r"
from operator import attrgetter
class Cart:
    size = 1  # is:Cart/size
class Order:
    cart = Cart()
sizes = map(attrgetter('cart.size'), orders)  # open:Cart/size
",
        ),
    ]);
    super::check(&[
        ("shop/cart.py", "def total(): ...  # is:total\n"),
        ("tools/far.py", "def total(): ...\n"),
        ("tools/cart.py", "from far import total\n"),
        (
            "tools/run.py",
            "show('cart.total')  # open:total\nshow('cart.other')\n",
        ),
    ]);
    super::check(&[
        ("shop/models.py", "class Order: ...  # is:Order\n"),
        ("shop/far.py", "class Order: ...\n"),
        ("shop/__init__.py", "from .far import Order\n"),
        (
            "app.py",
            "ForeignKey('shop.Order')  # open:Order\nlabel == 'shop.Order'  # open:Order\n",
        ),
    ]);
    super::check(&[
        ("shop/typing.py", "class Extra: ...  # is:Extra\n"),
        ("app.py", "show('typing.Extra')  # open:Extra\n"),
    ]);
    super::check(&[
        ("test_typing.py", "class Extra: ...  # is:Extra\n"),
        ("shop/typing.py", "from typing_extensions import Extra\n"),
        ("app.py", "show('typing.Extra')\n"),
    ]);
}

#[test]
fn text_that_does_not_establish_a_use() {
    check(&[
        ("shop.py", "total = 1  # is:total\n"),
        (
            "app.py",
            r"
import shop
print('shop.total')  # open:total
if key == 'shop.total' + suffix: pass  # open:total
if key in ('shop.total' + suffix,): pass  # open:total
from typing import Literal as Choice
choice = Choice['shop.total']  # open:total
getattr(shop, 'missing', 'total')
setattr(shop, 'label', 'total')
def run(getattr):
    getattr(shop, 'total')  # open:total
",
        ),
    ]);
}

/// With a parameter or an imported callable, a text may also be a type.
/// The server still has to leave a potential runtime lookup open.
#[test]
fn text_in_an_indirect_call() {
    super::check(&[
        ("shop.py", "total = 1  # is:total\n"),
        (
            "app.py",
            r"
import shop
from unittest.mock import patch
def fake(patch):
    patch('shop.total')  # open:total
patch('shop.other', 'shop.total')  # open:total
def helper(monkeypatch):
    monkeypatch.setattr(shop, 'total', None)  # open:total
    monkeypatch.setattr('shop.total', None)  # open:total
@pytest.mark.parametrize('monkeypatch', [other])
def test_price(monkeypatch):
    monkeypatch.setattr(shop, 'total', None)  # open:total
",
        ),
    ]);
}

#[test]
fn a_string_after_the_attribute_name_is_a_value() {
    check(&[(
        "shop.py",
        r"
class Cart:
    size = 1  # is:Cart/size
cart = Cart()
getattr(cart, 'size', 0)  # use:Cart/size
getattr(cart, 'label', 'size')
setattr(cart, 'label', 'size')
",
    )]);
}

#[test]
fn a_method_decorator_can_look_up_the_method_later() {
    super::check(&[(
        "app.py",
        r"
registry = []
def expose(name):
    def keep(f):
        registry.append(lambda obj: getattr(obj, name))
        return f
    return keep
class Shop:
    @expose('price')  # open:Shop/price
    def price(self): ...  # is:Shop/price
",
    )]);
}

#[test]
fn a_qualified_member_with_an_imported_alias_for_patch() {
    check(&[
        (
            "shop.py",
            "class Cart:\n    size = 1  # is:Cart/size use:Basket/size\nclass Basket(Cart): size = 2  # is:Basket/size use:Cart/size\n",
        ),
        (
            "app.py",
            r"
from unittest.mock import patch as replace
replace('shop.Cart.size')  # use:Cart/size
replace('shop.Basket.size')  # use:Basket/size use:Cart/size
",
        ),
    ]);
}

#[test]
fn checks_on_another_local_name_leave_the_receiver_alone() {
    check(&[(
        "cart.py",
        r"
class Cart:
    size = 1  # is:Cart/size
    def show(self):
        return self.size  # use:Cart/size

class Other:
    def show(self):
        return isinstance(self, Other)

def choose(cart):
    match cart:
        case Cart(): return True

def size_of(cart: Cart):
    return cart.size  # use:Cart/size
",
    )]);
}

#[test]
fn a_check_in_the_loop_cannot_narrow_its_iterable() {
    check(&[(
        "cart.py",
        r"
class Cart:
    size = 1  # is:Cart/size use:Big/size use:Small/size
class Big(Cart):
    size = 2  # is:Big/size use:Cart/size
class Small(Cart):
    size = 3  # is:Small/size use:Cart/size

def show(cart: Cart):
    for i in range(cart.size):  # use:Cart/size use:Big/size use:Small/size
        if isinstance(cart, Big): return i
",
    )]);
}

#[test]
fn narrowing_in_a_closure_still_applies_to_the_outer_parameter() {
    let project = Project::new(&[(
        "cart.py",
        "class Cart:\n    size = 1\nclass Big(Cart):\n    size = 2\ndef show(cart: Cart):\n    def inner():\n        if isinstance(cart, Big): return cart.size\n    return inner()\n",
    )]);
    assert!(needs_ty(&project, "cart.py", "Big/size", 4));
}

#[test]
fn a_class_has_its_own_member_even_with_an_unknown_base() {
    check(&[(
        "cart.py",
        r"
class Cart(base()):
    def total(self): ...  # is:Cart/total
    def show(self):
        return self.total()  # use:Cart/total

class Order(base()):
    def total(self): ...
    def show(self):
        return self.total()
",
    )]);
}

#[test]
fn super_skips_the_declaration_on_an_unknown_base_chain() {
    let project = Project::new(&[(
        "cart.py",
        r"class Cart(base()):
    def total(self):
        return super().total()
",
    )]);
    assert!(needs_ty(&project, "cart.py", "Cart/total", 2));
}

#[test]
fn plain_text_beside_a_member_reference() {
    check(&[(
        "app.py",
        r#"class Cart:
    class Item: ...  # is:Cart/Item

Alias = Cart
message = "Alias.Item"
print("Alias.Item")
cart = Cart.Item()  # use:Cart/Item
"#,
    )]);
}

#[test]
fn a_quoted_member_in_a_type_still_needs_ty() {
    for example in [
        "def make() -> 'Alias.Item': ...",
        "from typing import TypeAlias\nEntry: TypeAlias = 'Alias.Item'",
        "from typing import cast as check\nx = check('Alias.Item', value)",
        "from typing import TypedDict as T\nData = T('Data', {'x': 'Alias.Item'})",
        "registry['Alias.Item']",
    ] {
        let text = format!("class Cart:\n    class Item: ...\nAlias = Cart\n{example}\n");
        let project = Project::new(&[("app.py", &text)]);
        assert!(needs_ty(&project, "app.py", "Cart/Item", 2), "{example}");
    }
}

/// Each example must work on its own. An uncertain call elsewhere in
/// the same project could make the server find all of them at once.
#[test]
fn quoted_types_in_fields_and_calls_through_an_alias() {
    for example in [
        "from typing import TypedDict\nData = TypedDict('Data', {'a': 'Cart'})",
        "from typing import TypedDict as T\nData = T('Data', {'a': 'Cart'})",
        "from typing_extensions import TypedDict as T\nData = T('Data', {'a': 'Cart'})",
        "from typing import TypedDict\nT = TypedDict\nData = T('Data', {'a': 'Cart'})",
        "from typing import TypedDict\nData = TypedDict('Data', {'a': ('Cart')})",
        "from typing import TypedDict\nData = TypedDict('Data', {'a': 'list[Cart]'})",
        "from typing import NamedTuple\nN = NamedTuple\nPair = N('Pair', [('a', 'Cart')])",
        "from typing import TypeVar\nvar = TypeVar\nV = var('V', bound='Cart')",
        "from typing import cast\nc = cast\nx = c('Cart', None)",
        "from typing import cast\ntools = (cast,)\nx = tools[0]('Cart', None)",
        "from typing import cast\nc = cast\nclass A:\n    def pick(self): return c('Cart', None)",
        "from typing import TypeAlias as Marker\nX: Marker = 'Cart'",
        "from typing import TypeAlias\nMarker = TypeAlias\nX: Marker = 'Cart'",
        "from typing import TypeAlias\nX: (TypeAlias) = 'Cart'",
        "from typing import TypeAlias\nif True: X: TypeAlias = 'Cart'",
        "from typing import cast\nx = (cast)('Cart', None)",
        "from typing import cast\ndef f():\n    c = cast\n    return c('Cart', None)",
        "from typing import cast\n(c,) = (cast,)\nx = c('Cart', None)",
        "from typing import TypedDict\nData = TypedDict('Data', {'a': 'Cart | None'})",
        "from typing import cast\na = cast\nb = a\nx = b('Cart', None)",
        "from typing import cast\nx = {'f': cast}['f']('Cart', None)",
        "from typing import cast\nfrom functools import partial\nx = partial(cast)('Cart', None)",
        "from typing import cast\nif True: c = cast\nx = c('Cart', None)",
    ] {
        let text = format!("class Cart: ...  # is:Cart\n{example}  # use:Cart\n");
        super::check(&[("shop.py", &text)]);
        let qualified = example.replace("Cart", "shop.Cart");
        let text = format!("import shop\n{qualified}  # use:Cart\n");
        super::check(&[
            ("shop.py", "class Cart: ...  # is:Cart\n"),
            ("app.py", &text),
        ]);
    }
}

#[test]
fn a_quoted_type_does_not_hide_a_patch_of_a_known_module() {
    super::check(&[
        ("cart.py", "class Item: ...  # is:Item\n"),
        (
            "test_cart.py",
            r"
from typing import cast
import cart
from cart import Item  # use:Item

convert = cast
item = convert('Item', None)  # use:Item

async def test_cart(monkeypatch):
    monkeypatch.setattr(cart, 'Item', object)  # use:Item

def helper(monkeypatch):
    monkeypatch.setattr(cart, 'Item', object)  # open:Item
",
        ),
    ]);
}

#[test]
fn a_string_passed_to_a_plain_function_does_not_hide_an_attribute_lookup() {
    check(&[
        ("cart.py", "size = 1  # is:size\n"),
        (
            "test_cart.py",
            r"
import cart
from cart import size  # use:size

def show(value): ...
show('size')

async def test_cart(monkeypatch):
    monkeypatch.setattr(cart, 'size', 2)  # use:size
",
        ),
    ]);
}

#[test]
fn a_test_parameter_does_not_affect_a_patch_in_another_file() {
    check(&[
        ("cart.py", "size = 1  # is:size\n"),
        ("box.py", "size = 2\n"),
        (
            "test_box.py",
            "import box\ndef test_box(monkeypatch):\n    monkeypatch.setattr(box, 'size', 3)\n",
        ),
        (
            "test_cart.py",
            "import pytest\n@pytest.mark.parametrize('size', [1])\ndef test_cart(size): assert size\n",
        ),
    ]);
}

#[test]
fn quoted_types_through_another_module() {
    for (name, assignment) in [
        ("cast", "item = use('Cart', None)"),
        ("TypedDict", "Data = use('Data', {'item': 'Cart'})"),
        ("NamedTuple", "Pair = use('Pair', [('item', 'Cart')])"),
        ("TypeVar", "T = use('T', bound='Cart')"),
        ("TypeAlias", "Items: use = 'Cart'"),
    ] {
        let imported = format!("from typing import {name} as use\n");
        let assigned = format!("from typing import {name}\nuse = {name}\n");
        for (helper, import) in [
            (&imported, "from helper import use"),
            (&imported, "from helper import *"),
            (&assigned, "from helper import use"),
            (&assigned, "import helper"),
        ] {
            let prefix = if import == "import helper" {
                "helper.use"
            } else {
                "use"
            };
            let assignment = assignment.replace("use", prefix);
            for scope in ["", "class Box:\n    ", "def make():\n    ", "if True: "] {
                let text = format!(
                    "class Cart: ...  # is:Cart\n{import}\n{scope}{assignment}  # use:Cart\n"
                );
                super::check(&[("helper.py", helper), ("shop.py", &text)]);
            }
        }
    }
}

/// A class without a constructor hands an argument to the one above it. When that has a parameter for it, the argument is no
/// attribute of the class.
#[test]
fn an_argument_for_an_inherited_constructor() {
    check(&[(
        "shop.py",
        r"
from dataclasses import dataclass
from typing import overload
from far import Base
class Cart(Exception):
    def __init__(self, total=0, **more): ...
class Big(Cart):
    total = 1  # is:Big/total
    size = 2  # is:Big/size
class Huge(Big): ...
class Bag:
    @overload
    def __init__(self, total: int): ...
    @overload
    def __init__(self, size: int): ...
    def __init__(self, total=0, size=0): ...
class Pocket(Bag):
    total = 3  # is:Pocket/total
class Row:
    total = 4  # is:Row/total
@dataclass
class Item(Cart):
    total: int = 5  # is:Item/total
class Model(metaclass=far):
    def __init__(self, total=0, **more): ...
class Kind(Model):
    total: int = 6  # is:Kind/total
class Form(Base):
    def __init__(self, total=0, **more): ...
class Login(Form):
    total: int = 7  # is:Login/total
def run():
    Big(total=1).total  # use:Big/total
    Huge(total=1)
    Pocket(total=1)
    Big(size=1)  # use:Big/size
    Row(total=1)  # use:Row/total
    Item(total=1)  # use:Item/total
    Kind(total=1)  # use:Kind/total
    Login(total=1)  # use:Login/total
",
    )]);
}

/// A name in front of the dot can stand for another module, or hold one.
#[test]
fn a_path_through_a_name_that_holds_a_module() {
    check(&[
        ("shop/tools.py", "def total(): ...  # is:total\nsize = 1\n"),
        (
            "shop/cart.py",
            r"
from . import tools
from far import other
class Cart:
    backend = tools
    either = tools if other else other
    size = 1  # is:Cart/size
    def __init__(self):
        self.last = tools
cart = Cart()  # is:cart
backend = tools
either = tools if other else other
number = 1
",
        ),
        (
            "shop/__init__.py",
            r"
import sys
from . import cart as basket, tools
sys.modules['shop.crate'] = basket
sys.modules['shop.far'] = tools
",
        ),
        (
            "test_cart.py",
            r"
from unittest.mock import patch
patch('shop.basket.cart.size')  # use:cart use:Cart/size
patch('shop.basket.size')
patch('shop.crate.cart.size')  # open:cart open:Cart/size
patch('shop.far.total')  # open:total
patch('shop.cart.backend.total')  # use:total
patch('shop.cart.Cart.backend.total')  # use:total
patch('shop.cart.cart.last.total')  # use:total use:cart
patch('shop.cart.either.total')  # open:total
patch('shop.cart.Cart.either.total')  # open:total
patch('shop.cart.number.total')
patch('shop.cart.Cart.size.total')  # use:Cart/size
patch('shop.cart.backend.size')
patch('shop.cart.Cart.backend.size')
patch('far.cart.backend.total')
show('shop.basket.cart.size')  # open:cart open:Cart/size
show('basket.cart.size')
show('cart.backend.total')  # open:total
show('cart.backend.size')
",
        ),
    ]);
}

/// The same with each other way to give something a module.
#[test]
fn a_path_through_a_name_that_gets_a_module() {
    check(&[
        ("shop/tools.py", "def total(): ...  # is:total\n"),
        (
            "shop/cart.py",
            r"
from . import tools
from far import LazyLoader, lazy_import, make, wrap
class Cart:
    name, given = 1, tools
    from . import tools as inside
    @property
    def held(self): return tools
    @property
    def loaded(self):
        from . import tools as last
        return last
    def plain(self): return tools
cart = Cart()
if (walrus := tools): ...
one, other = tools, 1
for each in [tools]: ...
lazy = LazyLoader('lazy', globals(), 'shop.tools')
relative = lazy_import('.tools', __package__)
wrapped = wrap(tools)
made = make('tool')
def run():
    from . import tools as backend
    here = tools
",
        ),
        (
            "test_cart.py",
            r"
from unittest.mock import patch
patch('shop.cart.Cart.inside.total')  # use:total
patch('shop.cart.Cart.given.total')  # open:total
patch('shop.cart.cart.held.total')  # open:total
patch('shop.cart.cart.loaded.total')  # open:total
patch('shop.cart.walrus.total')  # open:total
patch('shop.cart.one.total')  # open:total
patch('shop.cart.each.total')  # use:total
patch('shop.cart.lazy.total')  # open:total
patch('shop.cart.relative.total')  # open:total
patch('shop.cart.wrapped.total')  # open:total
patch('shop.cart.made.total')
patch('shop.cart.cart.plain.total')
patch('shop.cart.run.backend.total')
patch('shop.cart.run.here.total')
",
        ),
    ]);
}

/// An alias in a package and a file with the same name: the import that comes last counts, and the text does not say which one
/// that is.
#[test]
fn a_path_through_an_alias_beside_a_file() {
    check(&[
        ("shop/__init__.py", "from . import cart as basket\n"),
        (
            "shop/cart.py",
            r"
class Cart:
    size = 1  # is:Cart/size@cart
cart = Cart()  # is:cart@cart
def total(): ...  # is:total@cart
",
        ),
        (
            "shop/basket.py",
            r"
class Cart:
    size = 1  # is:Cart/size@basket
cart = Cart()  # is:cart@basket
def total(): ...  # is:total@basket
",
        ),
        (
            "test_cart.py",
            r"
from unittest.mock import patch
patch('shop.basket.total')  # use:total@basket open:total@cart
patch('shop.basket.cart.size')  # use:cart@basket use:Cart/size@basket open:cart@cart open:Cart/size@cart
patch('shop.cart.total')  # use:total@cart
",
        ),
    ]);
}

/// A module whose names nobody knows can have each of them from elsewhere.
#[test]
fn a_path_to_what_a_module_hands_on() {
    check(&[
        (
            "shop/__init__.py",
            "def __getattr__(name):\n    from . import cart\n    return getattr(cart, name)\n",
        ),
        ("shop/cart.py", "def total(): ...  # is:total\n"),
        (
            "store/__init__.py",
            "from . import cart\nglobals().update(vars(cart))\n",
        ),
        ("store/cart.py", "def size(): ...  # is:size\n"),
        (
            "store/state.py",
            "from far import *\ndef __getattr__(name):\n    from . import cart\n    return getattr(cart, name)\n",
        ),
        ("plain/__init__.py", "from . import cart\n"),
        ("plain/cart.py", "def total(): ...\ndef size(): ...\n"),
        (
            "test_cart.py",
            r"
from unittest.mock import patch
patch('shop.total')  # open:total
patch('shop.cart.total')  # use:total
patch('store.size')  # open:size
patch('store.state.size')  # open:size
patch('plain.total')
patch('plain.size')
patch('store.total')  # open:total
",
        ),
    ]);
}

/// A text means the module that an import of the same file takes, also when two services have one with this name.
#[test]
fn a_path_to_one_of_two_services() {
    let test = |own: &str| {
        format!(
            "from unittest.mock import patch
patch('config.total')  # use:total@{own}
patch('config.cart.size')  # use:cart@{own} use:Cart/size@{own}
show('config.total')  # open:total@a open:total@b
"
        )
    };
    let config = |own: &str| {
        format!(
            "class Cart:
    size = 1  # is:Cart/size@{own}
cart = Cart()  # is:cart@{own}
def total(): ...  # is:total@{own}
"
        )
    };
    check(&[
        ("a/pyproject.toml", "[project]\nname = 'a'\n"),
        ("a/src/config.py", &config("a")),
        ("a/tests/test_a.py", &test("a")),
        ("b/pyproject.toml", "[project]\nname = 'b'\n"),
        ("b/src/config.py", &config("b")),
        ("b/tests/test_b.py", &test("b")),
        (
            "tools/helper.py",
            "from unittest.mock import patch\npatch('config.total')  # open:total@a open:total@b\n",
        ),
    ]);
}

/// An object in the place of a module comes before what the module makes under the same name.
#[test]
fn a_path_to_an_object_in_the_place_of_a_module() {
    check(&[
        ("shop/__init__.py", ""),
        (
            "shop/settings.py",
            r"
import sys
size = 2  # is:size
total = 3  # is:total
class Settings:
    size = 1  # is:Settings/size
sys.modules[__name__] = Settings()
",
        ),
        (
            "shop/state.py",
            r"
import sys
count = 2  # is:count
class State:
    count = 1  # is:State/count
if sys.argv:
    sys.modules[__name__] = State()
",
        ),
        (
            "test_settings.py",
            r"
from unittest.mock import patch
patch('shop.settings.size')  # use:Settings/size
patch('shop.settings.total')  # use:total
patch('shop.state.count')  # open:State/count open:count
",
        ),
    ]);
}
