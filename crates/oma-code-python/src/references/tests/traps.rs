//! The traps of the prototype: every form in which Python can name something.

use super::check;

#[test]
fn every_form_of_a_name() {
    check(&[
        (
            "pyproject.toml",
            r#"[project]
name = "traps"
version = "0"
"#,
        ),
        (
            "shop/__init__.py",
            r#"from .engine import ignite as start  # use:ignite
from .cart import *

__all__ = ["start", "Cart"]  # use:ignite use:Cart
"#,
        ),
        (
            "shop/engine.py",
            r"def ignite(level: int = 0) -> int:  # is:ignite
    return level


def twice() -> int:
    return ignite() + ignite(1)  # use:ignite
",
        ),
        (
            "shop/cart.py",
            r#"from dataclasses import dataclass, field


@dataclass
class Cart:  # is:Cart
    total: int = 0  # is:Cart/total
    items: list[str] = field(default_factory=list)

    def close(self) -> "Cart":  # is:Cart/close use:Cart
        self.total = 0  # use:Cart/total
        return self


def make(total: int) -> Cart:  # use:Cart
    return Cart(total=total)  # use:Cart/total use:Cart


def loose(cart):
    return cart.total  # open:Cart/total


class Sub(Cart):  # use:Cart
    def close(self) -> "Cart":  # use:Cart/close use:Cart
        return super().close()  # use:Cart/close
"#,
        ),
        (
            "app/first.py",
            r"from shop import start  # use:ignite

print(start(2))  # use:ignite
",
        ),
        (
            "app/second.py",
            r"from shop import start as go  # use:ignite

print(go(3))  # use:ignite
",
        ),
        (
            "app/third.py",
            r"from app.second import go as run  # use:ignite

run()  # use:ignite
",
        ),
        (
            "app/module.py",
            r"import shop.engine as e
from shop import engine

e.ignite()  # use:ignite
engine.ignite()  # use:ignite
",
        ),
        (
            "app/homonym.py",
            r"def ignite():
    pass


ignite()
",
        ),
        (
            "app/lazy.py",
            r"def late():
    from shop.engine import ignite  # use:ignite
    return ignite()  # use:ignite


try:
    from shop.engine import ignite as maybe  # use:ignite
except ImportError:
    maybe = None  # use:ignite

if maybe:  # use:ignite
    maybe()  # use:ignite
",
        ),
        (
            "app/typed.py",
            r#"from __future__ import annotations

from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from shop.cart import Cart  # use:Cart


def total(cart: Cart) -> int:  # use:Cart
    return cart.total  # use:Cart/total


def quoted(value: object) -> "Cart":  # use:Cart
    return cast("Cart", value)  # use:Cart


def through(carts: "dict[str, list[Cart]]") -> int:  # use:Cart
    return sum(c.total for many in carts.values() for c in many)  # use:Cart/total


def narrowed(value: object) -> int:
    from shop import Cart as Basket  # use:Cart

    if isinstance(value, Basket):  # use:Cart
        return value.total  # use:Cart/total
    return 0


class Box:
    total = 1


print(Box().total)
"#,
        ),
        (
            "app/flow.py",
            r#"from shop.cart import make


def helper(n):
    return make(n)


print(helper(1).total)  # use:Cart/total
print(make(1).close().total)  # use:Cart/total use:Cart/close
print(f"{make(2).total}")  # use:Cart/total
"#,
        ),
        (
            "shop/label.py",
            r#"class Label:
    __slots__ = (
        "colour",  # use:Label/colour
        "size",
    )

    def __init__(self, colour: str) -> None:
        self.colour = colour  # is:Label/colour
        self.size = 1

    def draw(self) -> str:
        return paint(
            self.colour,  # use:Label/colour
            self.size,
        )


def paint(colour: str, size: int) -> str:
    return "".join([
        colour,
        str(size),
    ])


def first(found: list[object]) -> str:
    if isinstance(found[0], Label) and found[0].colour:  # use:Label/colour
        return found[0].colour  # use:Label/colour
    return ""
"#,
        ),
        (
            "tests/conftest.py",
            r#"import pytest

from shop.label import Label


@pytest.fixture
def red_label() -> Label:  # is:red_label
    return Label("red")
"#,
        ),
        (
            "tests/test_label.py",
            r#"from shop.label import Label


def test_draw(red_label: Label) -> None:  # use:red_label
    assert red_label.draw()  # use:red_label
    assert red_label.colour == "red"  # use:Label/colour use:red_label


def red() -> int:
    red_label = 1
    return red_label
"#,
        ),
        (
            "app/star.py",
            r"from shop import *

start()  # use:ignite
Cart().close()  # use:Cart/close use:Cart
",
        ),
        (
            "shop/forms.py",
            r#"from __future__ import annotations

import enum
import sys
from collections import namedtuple
from dataclasses import dataclass
from typing import NamedTuple, Protocol, TypedDict


@dataclass
class Order:  # is:Order
    weight: int = 0  # is:Order/weight
    note: str = ""

    __match_args__ = ("weight", "note")  # use:Order/weight


class Point(NamedTuple):
    depth: int  # is:Point/depth
    wide: int = 0


class Movie(TypedDict):
    title: str  # is:Movie/title


class Film(Movie, total=False):
    length: int  # is:Film/length


class Colour(enum.Enum):
    RED = 1  # is:Colour/RED
    BLUE = 2


class Named(Protocol):
    nick: str  # is:Named/nick


class Meter:
    _level = 0
    unit = "m"  # is:Meter/unit

    @property
    def level(self) -> int:  # is:Meter/level
        return self._level

    @level.setter  # use:Meter/level
    def level(self, value: int) -> None:  # use:Meter/level
        self._level = value

    @classmethod
    def build(cls) -> Meter:
        cls.unit = "km"  # use:Meter/unit
        return cls()

    def raise_(self) -> None:
        self.level += 1  # use:Meter/level
        type(self).unit = "cm"  # use:Meter/unit
        del self.unit  # use:Meter/unit


if sys.version_info >= (3, 12):
    def pick(n: int) -> int:  # is:pick
        return n
else:
    def pick(n: int) -> int:
        return -n


counter = 0  # is:counter


def bump() -> None:
    global counter  # use:counter
    counter += 1  # use:counter


Pair = namedtuple("Pair", "left right")
type Orders = list[Order]  # use:Order


class Shelf[T: Order]:  # use:Order
    content: T
"#,
        ),
        (
            "app/forms.py",
            r#"from dataclasses import replace
from functools import partial, reduce
from operator import attrgetter

import shop.forms
import shop.forms as forms
from shop import forms as again
from shop.forms import Colour, Meter, Movie, Named, Order, Point, Shelf, bump, counter, pick  # use:Order use:pick use:counter


def matched(value: object) -> int:
    match value:
        case Order(weight=w):  # use:Order use:Order/weight
            return w
        case Point(depth=d):  # use:Point/depth
            return d
        case Colour.RED:  # use:Colour/RED
            return 1
        case {"weight": other}:
            text = {"weight": 1}["weight"]
            return other
    return 0


order = Order(weight=1)  # use:Order use:Order/weight
heavier = replace(order, weight=2)  # use:Order/weight
heavier.weight += 1  # use:Order/weight
point = Point(depth=1)  # use:Point/depth
point.depth  # use:Point/depth
point._replace(depth=2)  # use:Point/depth
getattr(order, "weight")  # use:Order/weight
attrgetter("weight")(order)  # open:Order/weight
movie: Movie = {"title": "a"}  # open:Movie/title
movie["title"]  # use:Movie/title
movie.get("title")  # use:Movie/title
Movie(title="b")  # use:Movie/title
film: forms.Film = {
    "title": "a",  # open:Movie/title
    "length": 3,  # open:Film/length
}
film[
    "length"  # use:Film/length
]
print("length", len("length"), {"length"})
Colour["RED"]  # use:Colour/RED
Colour.RED.value  # use:Colour/RED
meter = Meter.build()
meter.level = 3  # use:Meter/level
print(f"{meter.level!r:>{meter.level}}")  # use:Meter/level
print(f"{meter.unit}")  # use:Meter/unit
shop.forms.pick(1)  # use:pick
forms.pick(2)  # use:pick
again.pick(3)  # use:pick
partial(pick, 1)()  # use:pick
[pick(n) for n in range(3) if pick(n)]  # use:pick
(lambda n=pick(1): pick(n))()  # use:pick
if (chosen := pick(4)) > 1:  # use:pick
    print(chosen)


def named(one: Named) -> str:
    return one.nick  # use:Named/nick


def boxed(shelf: Shelf[Order]) -> int:  # use:Order
    return shelf.content.weight  # use:Order/weight


def summed(orders: forms.Orders) -> int:
    return reduce(lambda all_, one: all_ + one.weight, orders, 0)  # use:Order/weight


def nested() -> int:
    total = pick(1)  # use:pick

    def inner() -> int:
        nonlocal total
        total += pick(2)  # use:pick
        return total

    return inner()


@partial(pick)  # use:pick
def decorated() -> None: ...


class Loud(Meter):
    unit = "dB"  # use:Meter/unit

    def raise_(self) -> None:
        super().raise_()
        for self.level in range(3):  # use:Meter/level
            pass
        with open("x") as self.unit:  # use:Meter/unit
            pass


print(counter)  # use:counter
"#,
        ),
        (
            "app/sub/__init__.py",
            r"from ...shop import forms
",
        ),
        (
            "app/sub/deep.py",
            r"from .. import forms as sibling
from ..forms import order

print(order.weight, sibling.order.weight)  # use:Order/weight
",
        ),
        (
            "shop/models.py",
            r"from functools import cached_property, lru_cache, wraps

from pydantic import BaseModel, Field
from somewhere import Foreign, deco
from sqlalchemy.orm import Mapped, mapped_column


class Item(BaseModel):
    price: int = Field(default=0)  # is:Item/price


class Row(Foreign):
    code: Mapped[str] = mapped_column()  # is:Row/code

    @cached_property
    def item(self) -> Item:
        return Item(price=1)  # use:Item/price


@deco
def make_item() -> Item:
    return Item()


@lru_cache
def cached() -> Item:
    return Item()


@deco
class Wrapped:
    size: int = 0  # is:Wrapped/size


def mine(function):
    @wraps(function)
    def inner(*args):
        return function(*args)
    return inner


@mine
def through_mine() -> Item:
    return Item()
",
        ),
        (
            "app/models.py",
            r#"from somewhere import call, select, session

from shop.models import Item, Row, Wrapped, cached, make_item, through_mine

Item(price=1).price  # use:Item/price
make_item().price  # open:Item/price
cached().price  # use:Item/price
through_mine().price  # open:Item/price
Item.model_validate({"price": 1}).price  # open:Item/price
Item().model_copy(update={"price": 1}).price  # open:Item/price
Wrapped().size  # use:Wrapped/size
Wrapped(size=2)  # use:Wrapped/size
select(Row).where(Row.code == "a").order_by(Row.code.desc())  # use:Row/code
session.scalars(select(Row)).first().code  # open:Row/code
Row().item.price  # use:Item/price
call(Item).price  # open:Item/price
for item in [make_item(), cached()]:
    item.price  # use:Item/price
with call(Item) as opened:
    opened.price  # open:Item/price


async def later() -> int:
    async def load() -> Item: ...

    return (await load()).price  # use:Item/price


def either(one: Item | Wrapped) -> int:
    if isinstance(one, Wrapped):
        return one.size  # use:Wrapped/size
    return one.price  # use:Item/price


rows: list[Row] = list(session.query(Row))
print(max(rows, key=lambda row: row.code), {row.code: row for row in rows})  # use:Row/code
"#,
        ),
        (
            "app/dynamic.py",
            r#"import importlib

mod = importlib.import_module("shop.forms")
mod.pick(1)  # use:pick
"#,
        ),
        (
            "app/stub.pyi",
            r"from shop.forms import Order  # use:Order

def weigh(order: Order) -> int: ...  # use:Order
",
        ),
    ]);
}
