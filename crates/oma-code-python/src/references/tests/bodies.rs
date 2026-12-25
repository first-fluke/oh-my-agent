//! The body of a class, which has names of its own and reads those of the module as long as it has not made them.

use super::check;

#[test]
fn a_name_that_the_class_does_not_have_yet() {
    check(&[
        (
            "shop.py",
            r"from dataclasses import dataclass, field

def total(how=None): ...  # is:total@shop

class Cart: ...  # is:Cart@shop

LIMIT = 3  # is:LIMIT@shop

@dataclass
class Held:
    total: object = field(default=total)  # is:Held/total use:total@shop
    Cart = Cart  # is:Held/Cart use:Cart@shop
    LIMIT = LIMIT + 1  # is:Held/LIMIT use:LIMIT@shop
    other = (total, Cart, LIMIT)  # use:Held/total use:Held/Cart use:Held/LIMIT

    def run(self):
        total(LIMIT)  # use:total@shop use:LIMIT@shop
        return self.total, self.Cart  # use:Held/total use:Held/Cart

class Made:
    first = total  # use:total@shop
    @total  # use:total@shop
    def total(self, how=total): ...  # is:Made/total use:total@shop
    last = total  # use:Made/total
    for Cart in [Cart]:  # use:Cart@shop
        Cart.name
    class LIMIT(total(LIMIT)): ...  # is:Made/LIMIT use:Made/total use:LIMIT@shop

class Grown:
    LIMIT += 1  # is:Grown/LIMIT use:LIMIT@shop
    LIMIT += 1

class Typed:
    Cart: Cart  # is:Typed/Cart use:Cart@shop
    carts: list[Cart] = [Cart]  # use:Cart@shop
    Cart = Cart  # use:Typed/Cart use:Cart@shop
    last: Cart  # use:Typed/Cart

def make(Cart):
    total = 1
    class Inner:
        total = total  # use:total@shop
        Cart = [Cart]  # use:Cart@shop
        class More: total = total  # use:total@shop
    return Inner, total, Cart
",
        ),
        (
            "app.py",
            r"from shop import Cart, total  # use:Cart@shop use:total@shop

class Shown:
    total = staticmethod(total)  # use:total@shop
    def make(self, cart: Cart) -> Cart: ...  # use:Cart@shop
    class Cart: ...  # is:Shown/Cart
    def back(self) -> Cart: ...  # use:Shown/Cart
    def late(self) -> Basket: ...  # use:Shown/Basket
    class Basket: ...  # is:Shown/Basket

Shown.total, Shown.Cart  # use:Shown/Cart
",
        ),
        (
            "late.py",
            r"from __future__ import annotations
from shop import Cart, total  # use:Cart@shop use:total@shop

class Late:
    def make(self, cart: list[Cart] = total) -> Cart: ...  # use:Late/Cart use:total@shop
    class Cart: ...  # is:Late/Cart
    total: total = {1: total}  # is:Late/total use:total@shop
",
        ),
        (
            "stub.pyi",
            r"from shop import Cart  # use:Cart@shop

class Stub:
    def make(self) -> Cart: ...  # use:Stub/Cart
    class Cart: ...  # is:Stub/Cart
",
        ),
    ]);
}

/// From a call `ty` also leads to the function that is called in the end, and it hides that the class holds this one.
#[test]
fn a_call_of_what_a_class_holds() {
    check(&[
        (
            "shop.py",
            r"def total(): ...  # is:total@shop

class Held:
    total = total  # is:Held/total use:total@shop
    def run(self):
        total()  # use:total@shop
        self.total()  # use:Held/total

class Loop:
    for total in [total]:  # use:total@shop
        total()

Held.total()  # use:Held/total
Held().total()  # use:Held/total
",
        ),
        (
            "app.py",
            r"from shop import total  # use:total@shop

class Shown:
    total = staticmethod(total)  # is:Shown/total use:total@shop

Shown.total()  # use:Shown/total
total()  # use:total@shop
",
        ),
    ]);
}
