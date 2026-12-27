//! Members that override the asked one, and those that it overrides.

use oma_code_core::UseKind;
use oma_code_core::testing::Project;

use super::{ask, check, check_by};
use crate::testing::without_ty;

/// The text alone tells it, and `ty` tells the same.
fn check_both(files: &[(&str, &str)]) {
    check(files);
    let project = Project::new(files);
    check_by(|| without_ty(&project), files);
}

const STORES: &str = r"
from abc import ABC, abstractmethod
class Store(ABC):
    @abstractmethod
    def save(self, n): ...  # is:Store/save use:Disk/save use:Fast/save use:Memory/save
    def twice(self):
        self.save(2)  # use:Store/save use:Disk/save use:Fast/save use:Memory/save
class Disk(Store):
    def save(self, n):  # is:Disk/save use:Store/save use:Fast/save
        super().save(n)  # use:Store/save
class Fast(Disk):
    def save(self, n):  # is:Fast/save use:Store/save use:Disk/save
        super().save(n)  # use:Store/save use:Disk/save
        Store.save(self, n)  # use:Store/save
class Memory(Store):
    def save(self, n): ...  # is:Memory/save use:Store/save
class Other:
    def save(self, n): ...  # is:Other/save
";

/// A call of one can end in the other, at any depth. Two that only override the same third one have nothing to do with each
/// other.
#[test]
fn members_above_and_below() {
    let app = r"
from shop import Disk, Fast, Memory, Other, Store
def run(store: Store, disk: Disk, fast: Fast, memory: Memory, other: Other):
    store.save(1)  # use:Store/save use:Disk/save use:Fast/save use:Memory/save
    disk.save(1)  # use:Store/save use:Disk/save use:Fast/save
    fast.save(1)  # use:Store/save use:Disk/save use:Fast/save
    memory.save(1)  # use:Store/save use:Memory/save
    other.save(1)  # use:Other/save
    disk.twice()
";
    check_both(&[("shop.py", STORES), ("app.py", app)]);
}

/// The value is a `Disk`, whatever stands behind the name. So its call never ends in `Memory.save`.
#[test]
fn a_value_that_is_known_better_than_its_type() {
    check(&[
        ("shop.py", STORES),
        (
            "app.py",
            r"
from shop import Disk, Store
store: Store = Disk()
store.save(1)  # use:Store/save use:Disk/save use:Fast/save
",
        ),
    ]);
}

/// Whatever takes a member from a class by the name of this class means the member that this class has.
#[test]
fn what_means_exactly_one_member() {
    check_both(&[
        ("shop.py", STORES),
        (
            "test_shop.py",
            r"
from unittest.mock import patch
import shop
from shop import Disk, Store
Store.save(Disk(), 1)  # use:Store/save
shop.Store.save(Disk(), 1)  # use:Store/save
Disk.save(Disk(), 1)  # use:Store/save use:Disk/save
patch.object(Store, 'save')  # use:Store/save
patch.object(Disk, 'save')  # use:Store/save use:Disk/save
patch('shop.Store.save')  # use:Store/save
patch('shop.Disk.save')  # use:Store/save use:Disk/save
patch('shop.Fast.save')  # use:Store/save use:Disk/save use:Fast/save
",
        ),
    ]);
}

/// Attributes and properties override each other as well.
#[test]
fn attributes_and_properties() {
    check_both(&[(
        "shop.py",
        r"
class Cart:
    total: int = 0  # is:Cart/total use:Order/total use:Deal/total
    @property
    def size(self): return 1  # is:Cart/size use:Order/size
    def show(self):
        self.total = 1  # use:Cart/total use:Order/total use:Deal/total
        return self.size  # use:Cart/size use:Order/size
class Order(Cart):
    total = 1  # is:Order/total use:Cart/total
    size = 2  # is:Order/size use:Cart/size
class Bill(Cart):
    def __init__(self):
        self.total = 2  # use:Cart/total use:Order/total use:Deal/total
class Deal(Cart):
    @property
    def total(self): return 3  # is:Deal/total use:Cart/total
    @total.setter  # use:Cart/total use:Deal/total
    def total(self, total): ...  # use:Cart/total use:Deal/total
class Last(Order): ...
Last().total  # use:Cart/total use:Order/total
Order().size  # use:Cart/size use:Order/size
",
    )]);
}

/// The name of an argument sets the field of the class that is called, and never that of a class below it.
#[test]
fn fields_that_a_call_sets() {
    let shop = r"
from dataclasses import dataclass
@dataclass
class Item:
    price: int = 0  # is:Item/price use:Offer/price
    @classmethod
    def free(cls): return cls(price=0)  # use:Item/price use:Offer/price
@dataclass
class Offer(Item):
    price: int = 1  # is:Offer/price use:Item/price
@dataclass
class Cheap(Item): ...
Item(price=1)  # use:Item/price
Cheap(price=1)  # use:Item/price
Offer(price=1).price  # use:Item/price use:Offer/price
";
    let app = r"
from shop import Item
def show(item: Item):
    match item:
        case Item(price=1): ...  # use:Item/price use:Offer/price
";
    check(&[("shop.py", shop), ("app.py", app)]);
    check_both(&[("shop.py", shop)]);
}

/// Whoever calls a constructor says which class it makes. And `__total` in a class `Cart` is called `_Cart__total`.
#[test]
fn members_that_belong_to_one_class() {
    super::check(&[(
        "shop.py",
        r"
class Cart:
    __size = 1  # is:Cart/__size
    def __init__(self): ...  # is:Cart/__init__
class Order(Cart):
    __size = 2  # is:Order/__size
    def __init__(self):  # is:Order/__init__
        super().__init__()  # use:Cart/__init__
class Bill(Order):
    def __init__(self):
        super().__init__()  # use:Order/__init__
",
    )]);
}

/// A class counts for what it is made from, whatever name an import gives that, and however many of them there can be.
#[test]
fn where_the_class_above_comes_from() {
    check_both(&[
        (
            "shop/cart.py",
            r"
from typing import Protocol
class Cart:
    def total(self): ...  # is:Cart/total use:Order/total use:Bill/total use:Near/total use:Deal/total
class Shape(Protocol):
    def area(self): ...  # is:Shape/area use:Square/area
class One:
    def run(self): ...  # is:One/run use:Both/run
class Two:
    def run(self): ...  # is:Two/run use:Both/run
",
        ),
        ("shop/__init__.py", "from .cart import Cart as Basket\n"),
        (
            "app.py",
            r"
import shop.cart
import shop as store
from shop.cart import One, Shape, Two
class Order(shop.cart.Cart):
    def total(self): ...  # is:Order/total use:Cart/total
class Bill(store.Basket):
    async def total(self): ...  # is:Bill/total use:Cart/total
Alias = shop.cart.Cart
class Between(Alias): ...
class Near(Between):
    def total(self): ...  # is:Near/total use:Cart/total
class Square(Shape):
    def area(self): ...  # is:Square/area use:Shape/area
class Loose:
    def area(self): ...  # is:Loose/area
class Both(One, Two):
    def run(self): ...  # is:Both/run use:One/run use:Two/run
",
        ),
        (
            "old.py",
            r"
try:
    from shop.cart import Cart
except ImportError:
    from far import Cart
class Deal(Cart):
    def total(self): ...  # is:Deal/total use:Cart/total
",
        ),
    ]);
}

/// What a class of a package does with its members stays out, and so does a class that nobody knows.
#[test]
fn a_class_above_that_is_not_of_the_project() {
    check_both(&[(
        "shop.py",
        r"
from threading import Thread
from far import Base, make
class Work(Thread):
    def run(self): ...  # is:Work/run
class Unknown(Base):
    def run(self): ...  # is:Unknown/run
class Made(make()):
    def run(self): ...  # is:Made/run
",
    )]);
}

/// Whichever form the question names, every other one belongs to the answer.
#[test]
fn other_declarations_of_a_member() {
    let project = Project::new(&[(
        "shop.py",
        r"from typing import overload
class Cart:
    @overload
    def add(self, n: int) -> int: ...
    @overload
    def add(self, n: str) -> str: ...
    def add(self, n): ...
    if enabled:
        def total(self): ...
    else:
        def total(self): ...
class Other:
    def add(self, n): ...
    def total(self): ...
",
    )]);
    for (name, lines) in [("Cart/add", &[4, 6, 7][..]), ("Cart/total", &[9, 11])] {
        for &line in lines {
            let (uses, open) = ask(&project, "shop.py", name, Some(line));
            assert!(open.is_empty(), "{open:?}");
            let found: Vec<_> = uses
                .iter()
                .map(|one| (one.place.at.line(), one.kind))
                .collect();
            let others = lines.iter().copied().filter(|other| *other != line);
            let expected: Vec<_> = others.map(|other| (other, UseKind::Declaration)).collect();
            assert_eq!(found, expected, "{name} at {line}");
        }
    }
}

/// A stub says the same as its module.
#[test]
fn members_in_a_stub() {
    check_both(&[
        (
            "shop.py",
            "class Cart:\n    def total(self): ...  # use:Cart/total use:Order/total\n",
        ),
        (
            "shop.pyi",
            "class Cart:\n    def total(self) -> int: ...  # is:Cart/total use:Order/total\n",
        ),
        (
            "app.py",
            r"
from shop import Cart
class Order(Cart):
    def total(self): ...  # is:Order/total use:Cart/total
Order().total()  # use:Order/total use:Cart/total
",
        ),
    ]);
}

/// `match` is a part of the language in some places and a name in all others.
#[test]
fn a_name_that_is_also_a_word_of_python() {
    super::check(&[(
        "shop.py",
        r"
class Rule:
    def match(self, text): ...  # is:Rule/match use:Exact/match
class Exact(Rule):
    def match(self, text): ...  # is:Exact/match use:Rule/match
def run(rule: Rule):
    rule.match('a')  # use:Rule/match use:Exact/match
",
    )]);
}

/// A class in a class, and what a test gets from a fixture.
#[test]
fn classes_and_fixtures_in_classes() {
    super::check(&[
        (
            "shop.py",
            r"
class Cart:
    class Meta:  # is:Cart/Meta use:Order/Meta
        size = 1
class Order(Cart):
    class Meta(Cart.Meta):  # is:Order/Meta use:Cart/Meta
        size = 2
",
        ),
        (
            "test_shop.py",
            r"
import pytest
class TestCart:
    @pytest.fixture(name='order')
    def make(self): ...  # is:TestCart/make
    @pytest.fixture
    def cart(self): ...  # is:TestCart/cart use:TestOrder/cart
    def test_one(self, cart): ...  # use:TestCart/cart use:TestOrder/cart
class TestOrder(TestCart):
    @pytest.fixture
    def cart(self): ...  # is:TestOrder/cart use:TestCart/cart
    def test_two(self, cart): ...  # use:TestOrder/cart use:TestCart/cart
",
        ),
    ]);
}

/// The syntax of a declaration says that it is one.
#[test]
fn the_kinds_of_declarations() {
    let project = Project::new(&[(
        "shop.py",
        r"
class Cart:
    total = 0
    def __init__(self): self.size = 1
class Order(Cart):
    total: int = 1
    size = 2
class Bill(Cart):
    @property
    def total(self): ...
",
    )]);
    for (name, line, kinds) in [
        ("Cart/total", 3, [(6, "Declaration"), (10, "Declaration")]),
        ("Order/size", 7, [(4, "Write"), (4, "Write")]),
    ] {
        let (uses, open) = ask(&project, "shop.py", name, Some(line));
        assert!(open.is_empty());
        let found: Vec<_> = uses
            .iter()
            .map(|one| (one.place.at.line(), format!("{:?}", one.kind)))
            .collect();
        let mut kinds: Vec<_> = kinds.map(|(line, kind)| (line, kind.to_owned())).into();
        kinds.dedup();
        assert_eq!(found, kinds, "{name}");
    }
}

/// The asked member and the one above it in one file. What means exactly the one above is no use, also when `ty` has to say
/// it for the whole file.
#[test]
fn what_means_exactly_one_member_in_one_file() {
    let shop = r"
class Store:
    def save(self): ...  # is:Store/save use:Disk/save use:Plain/save
class Disk(Store):
    first = Store.save  # use:Store/save
    def save(self):  # is:Disk/save use:Store/save
        super().save()  # use:Store/save
        Store.save(self)  # use:Store/save
        self.save  # use:Store/save use:Disk/save
class Plain(Store):
    save = Store.save  # is:Plain/save use:Store/save
class Taking(Store):
    from helpers import save  # use:Store/save
Store.save  # use:Store/save
hasattr(Store, 'save')  # use:Store/save
getattr(Disk, 'save')  # use:Store/save use:Disk/save
def open(disk: Disk): getattr(disk, 'save')  # use:Store/save use:Disk/save
def run(store: Store): getattr(store, 'save')  # use:Store/save use:Disk/save use:Plain/save
";
    check(&[("shop.py", shop), ("helpers.py", "def save(self): ...\n")]);
}

/// `partial(Item, price=1)` makes an `Item`, and `replace(item, price=1)` what the item is.
#[test]
fn fields_that_a_function_sets() {
    check(&[(
        "shop.py",
        r"
from dataclasses import dataclass, replace
from functools import partial
@dataclass
class Item:
    price: int = 0  # is:Item/price use:Offer/price
@dataclass
class Offer(Item):
    price: int = 1  # is:Offer/price use:Item/price
partial(Item, price=1)  # use:Item/price
partial(Offer, price=1)  # use:Offer/price use:Item/price
def run(item: Item, offer: Offer):
    replace(item, price=2)  # use:Item/price use:Offer/price
    replace(offer, price=2)  # use:Offer/price use:Item/price
",
    )]);
}

/// A class above can be one of several. Then each of them counts.
#[test]
fn a_class_above_that_is_one_of_several() {
    let uses = "use:One/total use:Two/total use:Three/total use:Four/total use:Five/total";
    let cart = |name: &str| {
        format!("class Cart:\n    def total(self): ...  # is:Cart/total@{name} {uses}\n")
    };
    let (fast, slow) = (cart("fast"), cart("slow"));
    check_both(&[
        ("shop/__init__.py", ""),
        ("shop/fast.py", &fast),
        ("shop/slow.py", &slow),
        (
            "compat.py",
            r"
try:
    from shop.fast import Cart
except ImportError:
    from shop.slow import Cart
",
        ),
        (
            "app.py",
            r"
import sys
from compat import Cart
from shop import fast, slow
class One(Cart):
    def total(self): ...  # is:One/total use:Cart/total@fast use:Cart/total@slow
Base = fast.Cart if sys.argv else slow.Cart
class Two(Base):
    def total(self): ...  # is:Two/total use:Cart/total@fast use:Cart/total@slow
if sys.argv:
    Other = fast.Cart
else:
    Other = slow.Cart
class Three(Other):
    def total(self): ...  # is:Three/total use:Cart/total@fast use:Cart/total@slow
class Four(object, (fast.Cart or slow.Cart), metaclass=type):
    def total(self): ...  # is:Four/total use:Cart/total@fast use:Cart/total@slow
",
        ),
        (
            "old.py",
            r"
try:
    from shop.fast import *
except ImportError:
    from shop.slow import *
class Five(Cart):
    def total(self): ...  # is:Five/total use:Cart/total@fast use:Cart/total@slow
",
        ),
    ]);
}

/// A name that leads to itself ends the search.
#[test]
fn classes_above_in_a_circle() {
    check_both(&[
        (
            "shop.py",
            r"
from app import *
from app import Late
class First(Second):
    def total(self): ...  # is:First/total use:Second/total
class Second(First):
    def total(self): ...  # is:Second/total use:First/total
Base = Base or Late
class Third(Base):
    def total(self): ...  # is:Third/total
",
        ),
        (
            "app.py",
            "from shop import *\nfrom shop import Late\nclass Fourth(Late):\n    def total(self): ...  # is:Fourth/total\n",
        ),
    ]);
}
