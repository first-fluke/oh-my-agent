//! Code that the program never comes to, as `ty` sees it. A use there is a use: a new name changes it as well.

use super::check;

const SHOP: (&str, &str) = (
    "shop.py",
    r"def refill(): ...  # is:refill

class Cart:
    total = 0  # is:Cart/total
    def close(self): ...  # is:Cart/close
",
);

#[test]
fn behind_a_call_that_never_returns() {
    check(&[
        SHOP,
        (
            "app.py",
            r#"import os, shop, sys, unittest
from argparse import ArgumentParser
from typing import NoReturn
from shop import Cart

def leave() -> NoReturn:
    raise SystemExit

async def wait() -> NoReturn: ...

class Tool:
    def stop(self) -> NoReturn:
        raise SystemExit
    def run(self, cart: Cart):
        self.stop()
        cart.total  # use:Cart/total

class Test(unittest.TestCase):
    def test_skipped(self):
        self.skipTest("not now")
        shop.refill()  # use:refill
        self.fail()
        Cart().total  # use:Cart/total

def ends(cart: Cart, parser: ArgumentParser):
    sys.exit(cart.close())  # use:Cart/close
    cart.total  # use:Cart/total
    os._exit(1); cart.total  # use:Cart/total
    if cart: exit(1)
    else: quit()
    shop.refill()  # use:refill
    parser.error(
        f"no {cart.total}",  # use:Cart/total
    )
    cart.close()  # use:Cart/close
    try:
        leave()
    finally:
        cart.close()  # use:Cart/close
    made = Cart()
    made.close()  # use:Cart/close

async def waits(cart: Cart):
    await wait()
    cart.total  # use:Cart/total
"#,
        ),
    ]);
}

#[test]
fn the_name_of_an_argument() {
    check(&[(
        "shop.py",
        r"import sys

class Cart:
    def add(
        self,
        count,  # is:count
    ): ...

def run(cart: Cart):
    sys.exit()
    cart.add(count=1)  # use:count
    if cart is None:
        cart.add(count=1).gone(count=2)  # open:count
",
    )]);
}

/// Nobody comes to what stands behind an exit, so nothing there says what a value is further down.
#[test]
fn a_value_from_behind_an_exit() {
    check(&[(
        "shop.py",
        r"import sys

class New:
    def close(self): ...  # is:New/close

class Old:
    def close(self): ...  # is:Old/close

def run():
    tool = New()
    with caught():
        sys.exit()
        tool = Old()
    tool.close()  # open:New/close open:Old/close

def ends():
    tool = New()
    with caught():
        if tool: raise Lost
        sys.exit()
    tool.close()  # use:New/close
",
    )]);
}

#[test]
fn behind_a_loop_that_never_ends() {
    check(&[
        SHOP,
        (
            "app.py",
            r#"import shop
from shop import Cart

FOREVER = True

def loops(cart: Cart, way: int):
    if way == 1:
        while (True):
            for one in range(3): break
        cart.total  # use:Cart/total
    if way == 2:
        while not False:
            pass
        shop.refill()  # use:refill
    if way == 3:
        while FOREVER: cart.close()  # use:Cart/close
        cart.total  # use:Cart/total
    if way == 4:
        while "always":
            yield cart
        cart.total  # use:Cart/total
    for one in range(3):
        break
        cart.close()  # use:Cart/close
"#,
        ),
    ]);
}

#[test]
fn in_a_branch_that_is_decided() {
    check(&[
        SHOP,
        (
            "app.py",
            r#"import shop, sys
from typing import TYPE_CHECKING, Literal, assert_never
from shop import Cart

PY2 = sys.version_info[0] == 2

if sys.version_info < (3, 8):
    shop.refill()  # use:refill
    class Old:
        def run(self, cart: Cart): cart.total  # use:Cart/total

if PY2: shop.refill()  # use:refill
elif not TYPE_CHECKING:
    Cart().total  # use:Cart/total

def versions(cart: Cart):
    if (sys.version_info
            >= (3, 8)):
        cart.total  # use:Cart/total
    elif sys.version_info >= (3, 7) \
            and PY2:
        cart.close()  # use:Cart/close
    else:
        made = Cart()
        made.total  # use:Cart/total
        shop.refill()  # use:refill
    old = cart.total if PY2 else cart.close()  # use:Cart/total use:Cart/close
    return True or [PY2 and shop.refill()]  # use:refill

def defaults(cart: Cart = None, other: Cart = None):
    if cart is None:
        shop.refill()  # use:refill
        cart = shop.Cart()  # use:Cart
    if not isinstance(other, Cart):  # use:Cart
        raise TypeError(cart.total)  # use:Cart/total
    other = other if other is not None else shop.refill()  # use:refill

def ways(way: Literal["a", "b"], cart: Cart):
    if way == "a":
        return cart.total  # use:Cart/total
    elif way == "b":
        return cart.close()  # use:Cart/close
    else:
        assert_never(way)
        cart.total  # use:Cart/total
    match way:
        case "a": pass
        case "b": pass
        case _:
            cart.close()  # use:Cart/close
    while False:
        cart.total  # use:Cart/total
"#,
        ),
    ]);
}

#[test]
fn a_new_value_in_a_branch_that_is_decided() {
    check(&[
        SHOP,
        (
            "app.py",
            r"from shop import Cart

class Held:
    cart: Cart
    def run(self, cart: Cart = None):
        if cart is None:
            cart = Cart()
            if self:
                cart.total  # use:Cart/total
        if self.cart is None:
            self.cart = Cart()
            self.cart.close()  # use:Cart/close
        if not isinstance(cart, Cart):
            Cart().total  # use:Cart/total
            if cart:
                cart = Cart()
            cart.close()  # open:Cart/close
",
        ),
    ]);
}

/// Without its condition nobody knows what such a value is.
#[test]
fn a_value_that_a_condition_tells_about() {
    check(&[(
        "app.py",
        r#"from typing import final

@final
class Cart:
    total = 0  # is:Cart/total

@final
class Order:
    total = 0  # is:Order/total

class Held:
    order: Order
    def run(self):
        if isinstance(self.order, Cart):
            self.order.total  # open:Cart/total open:Order/total
            Cart().total  # use:Cart/total

def run(order: Order, orders: list[Order]):
    if isinstance(order, Cart):
        order.total  # open:Cart/total open:Order/total
        orders[0].total  # use:Order/total
    if not isinstance(order, Order): print(order.total)  # open:Cart/total open:Order/total
    isinstance(order, Cart) and order.total  # open:Cart/total open:Order/total
"#,
    )]);
}
