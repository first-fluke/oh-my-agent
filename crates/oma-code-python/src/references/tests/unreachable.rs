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

/// A value that comes out of a branch that `ty` takes for unreachable, while its use stands in living code or in a
/// branch with the same or a differently spelled condition.
#[test]
fn a_value_from_a_branch_that_is_decided() {
    check(&[(
        "shop.py",
        r"import sys

class New:
    def close(self): ...  # is:New/close

class Old:
    def close(self): ...  # is:Old/close

PY2 = sys.version_info[0] == 2

def ternary_dead():
    tool = Old() if PY2 else New()
    if PY2:
        tool.close()  # use:Old/close

def ternary_negated_dead():
    tool = New() if not PY2 else Old()
    if PY2:
        tool.close()  # use:Old/close

def ternary_live():
    tool = Old() if PY2 else New()
    tool.close()  # open:Old/close use:New/close

def branches_live():
    if PY2:
        tool = Old()
    else:
        tool = New()
    tool.close()  # open:Old/close use:New/close

def branches_guarded_live():
    if PY2:
        tool = Old()
    else:
        tool = New()
    if not PY2:
        tool.close()  # use:New/close

def assigned():
    tool = New()
    if PY2:
        tool = Old()
    tool.close()  # open:Old/close use:New/close

def returned():
    def make():
        if PY2:
            return Old()
        return New()
    make().close()  # open:Old/close use:New/close

def assigned_return():
    def make():
        if PY2:
            return Old()
        return New()
    tool = make()
    tool.close()  # open:Old/close use:New/close

def versions():
    if sys.version_info >= (3, 11):
        tool = New()
    else:
        tool = Old()
    tool.close()  # open:Old/close use:New/close

def versions_other_spelling():
    if sys.version_info >= (3, 11):
        tool = New()
    else:
        tool = Old()
    if sys.version_info < (3, 11):
        tool.close()  # open:Old/close open:New/close

def narrowed_stays_exact(tool: Old | New):
    if isinstance(tool, New):
        tool.close()  # use:New/close

def try_in_dead_branch():
    if PY2:
        try:
            tool = Old()
        except Exception:
            tool = New()
    else:
        tool = New()
    tool.close()  # open:Old/close use:New/close
",
    )]);
}

/// The same at the top of a module, and when the value comes from another module.
#[test]
fn a_value_from_a_branch_at_the_module_and_across_files() {
    check(&[
        (
            "models.py",
            r"class New:
    def close(self): ...  # is:New/close

class Old:
    def close(self): ...  # is:Old/close
",
        ),
        (
            "compat.py",
            r"import sys
from models import New, Old

PY2 = sys.version_info[0] == 2

if sys.version_info >= (3, 11):
    tool = New()
else:
    tool = Old()
tool.close()  # open:Old/close use:New/close

other = Old() if PY2 else New()
if PY2:
    other.close()  # use:Old/close

def make():
    if PY2:
        return Old()
    return New()
",
        ),
        (
            "app.py",
            r"from compat import tool, make

tool.close()  # open:Old/close use:New/close
make().close()  # open:Old/close use:New/close
",
        ),
    ]);
}

/// Both branches of a conditional import bind the same alias. Neither the imports nor uses in reachable or unreachable
/// branches should create false places for the wrong target.
#[test]
fn the_same_alias_in_both_branches() {
    check(&[
        (
            "old.py",
            r"class X:  # is:X
    def close(self): ...  # is:X/close

def old_fn(): ...  # is:old_fn
",
        ),
        (
            "new.py",
            r"class Y:  # is:Y
    def close(self): ...  # is:Y/close

def new_fn(): ...  # is:new_fn
",
        ),
        (
            "app.py",
            r"import sys

PY2 = sys.version_info[0] == 2

if PY2:
    from old import X as T, old_fn as fn  # use:X use:old_fn
else:
    from new import Y as T, new_fn as fn  # use:Y use:new_fn

def live():
    a = T()  # open:X use:Y
    T().close()  # open:X use:Y open:X/close use:Y/close
    fn()  # open:old_fn use:new_fn

def dead():
    if PY2:
        b = T()  # use:X
        T().close()  # use:X use:X/close
        fn()  # use:old_fn

def live_only():
    if not PY2:
        c = T()  # use:Y
        T().close()  # use:Y use:Y/close
        fn()  # use:new_fn

def runtime(flag: bool):
    if flag:
        from old import X as R  # use:X
    else:
        from new import Y as R  # use:Y
    R()  # use:X use:Y
    R().close()  # use:X use:Y use:X/close use:Y/close
",
        ),
        (
            "reexport.py",
            r"from app import T  # open:X use:Y

def use_reexported():
    T()  # open:X use:Y
    T().close()  # open:X use:Y open:X/close use:Y/close
",
        ),
        (
            "type_checking.py",
            r"from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from old import X as C  # use:X
else:
    from new import Y as C  # use:Y

def live():
    C()  # use:X open:Y
    C().close()  # use:X open:Y use:X/close open:Y/close

def runtime_only():
    if not TYPE_CHECKING:
        C()  # use:Y
        C().close()  # use:Y use:Y/close
",
        ),
        (
            "mixed_name.py",
            r"import sys

PY2 = sys.version_info[0] == 2

if PY2:
    from old import X  # use:X
else:
    from new import Y as X  # use:Y

def dead():
    if PY2:
        X()  # use:X
        X().close()  # use:X use:X/close

def live_only():
    if not PY2:
        X()  # use:Y
        X().close()  # use:Y use:Y/close
",
        ),
    ]);
}

/// Renaming the import also changes its fallback. A definition request at
/// the assignment alone sees only a branch that the type checker skips.
#[test]
fn a_runtime_fallback_for_a_type_checking_import() {
    for assignment in [
        "Cart = Any",
        "Cart = Box = Any",
        "Cart: type = Any",
        "Cart, Box = Any, Any",
        "type Cart = int",
        "print(Cart := Any)",
    ] {
        for (start, indent) in [("", ""), ("def run():\n", "    ")] {
            let app = format!(
                "from typing import TYPE_CHECKING, Any\n\
                 {start}{indent}if TYPE_CHECKING:\n\
                 {indent}    from shop import Cart  # use:Cart\n\
                 {indent}else:\n\
                 {indent}    {assignment}  # use:Cart\n"
            );
            check(&[
                ("shop.py", "class Cart: ...  # is:Cart\n"),
                ("app.py", &app),
            ]);
        }
    }
}

/// Whatever else gives the name a value in the scope of the import belongs to it, also in a branch that `ty` skips. A
/// class, a function and another import are something of their own.
#[test]
fn what_binds_the_name_of_an_import_as_well() {
    let use_ = "  # use:Cart";
    let bindings = [
        ("Cart = Any", use_),
        ("Cart: Any = None", use_),
        ("for Cart in [1]: pass", use_),
        ("with open('x') as Cart: pass", use_),
        ("print(Cart := Any)", use_),
        ("type Cart = int", use_),
        ("class Cart: ...", ""),
        ("def Cart(): ...", ""),
        ("from other import Cart", ""),
        ("import other as Cart", ""),
    ];
    let places = [
        "if TYPE_CHECKING:\n    IMPORT\nelse:\n    BINDING\n",
        "try:\n    IMPORT\nexcept ImportError:\n    BINDING\n",
        "BINDING\nif TYPE_CHECKING:\n    IMPORT\n",
        "IMPORT\nBINDING\n",
    ];
    let head = "from typing import TYPE_CHECKING, Any\n";
    for (binding, mark) in bindings {
        for place in places {
            let place = place.replace("IMPORT", "from shop import Cart  # use:Cart");
            let place = place.replace("BINDING", &format!("{binding}{mark}"));
            let inside = String::from_iter(place.lines().map(|line| format!("    {line}\n")));
            for text in [place, format!("def run():\n{inside}")] {
                check(&[
                    ("shop.py", "class Cart: ...  # is:Cart\n"),
                    ("other.py", "class Cart: ...\n"),
                    ("app.py", &format!("{head}{text}")),
                ]);
            }
        }
    }
}

/// A fallback variable assigned in `except ImportError:` alongside an import of a class or module under the same name
/// (as in `try: from importlib.metadata import SelectableGroups as _SelectableGroups / except ImportError:
/// _SelectableGroups = None`, or `try: import winreg / except ImportError: winreg = None`). Its `typeDefinition` is
/// `NoneType`, never the variable declaration itself, so uses must not be dropped when narrowed or mixed with the
/// imported class/module.
#[test]
fn a_fallback_variable_beside_a_conditional_import() {
    check(&[
        ("old.py", "class Group: ...\n"),
        (
            "app.py",
            r#"import unittest

try:
    from old import Group as _Group
except ImportError:
    _Group = None  # is:_Group

try:
    import winreg
except ImportError:
    winreg = None  # is:winreg

@unittest.skipIf(_Group is None, "missing")  # use:_Group
def use_group():
    return _Group()  # use:_Group

@unittest.skipUnless(winreg is not None, "windows only")  # use:winreg
def use_winreg():
    if winreg is None:  # use:winreg
        return None
    return winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, "k")  # use:winreg
"#,
        ),
    ]);
}
