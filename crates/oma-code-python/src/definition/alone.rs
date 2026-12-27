//! Names that lead somewhere without `ty`, because the text alone tells it.

use oma_code_core::{ProjectPath, Refusal, Why};

use super::State;
use crate::environment::{Environments, ROUNDS};
use crate::files::Files;
use crate::origins::{Origin, Origins, Read};
use crate::scopes::Scope;
use crate::tokens::{Kind, Role, in_name};
use crate::ty::{Spot, Target};
use crate::values::{Value, Values, is_plain};

/// What the names at these places mean. An empty state asks `ty` to decide.
pub fn told(
    files: &Files,
    environments: &Environments,
    spots: &[&Spot],
) -> Result<Vec<State>, Refusal> {
    let mut told: Vec<_> = spots.iter().map(|_| State::default()).collect();
    #[cfg(test)]
    if crate::random::full_search() {
        return Ok(told);
    }
    let paths: Vec<_> = spots.iter().map(|spot| spot.path.clone()).collect();
    let (step, _) = ROUNDS[0];
    for alike in environments.alike(files, &paths, &ProjectPath::root(), step)? {
        let origins = Origins::new(files, alike.around);
        let values = Values::new(&origins);
        let mut numbers = alike.numbers;
        numbers.sort_by_key(|at| &paths[*at]);
        for here in numbers.chunk_by(|one, other| paths[*one] == paths[*other]) {
            let Some(read) = origins.read(&paths[here[0]]) else {
                continue;
            };
            for at in here {
                let offset = spots[*at].offset;
                let state = &mut told[*at];
                if let Some(targets) = targets(files, &origins, &values, &read, offset) {
                    state.targets = targets;
                } else if let Some(folder) = folder(files, &origins, &read, offset) {
                    let message = format!(
                        "{folder} is a folder without `__init__.py`, so no file stands for this name"
                    );
                    state.open = Some((Why::Missing, message));
                }
            }
        }
    }
    Ok(told)
}

/// The plain folder that a name stands for.
fn folder(files: &Files, origins: &Origins, read: &Read, offset: usize) -> Option<String> {
    let tokens = &read.tokens;
    let token = tokens.at(offset)?;
    if tokens.kind(token)? == Kind::Name {
        return origins.folder(read, token);
    }
    let origin = in_type(origins, read, token, offset)?;
    match origin {
        Origin::Module(there) if files.folders.is_plain(&there) => Some(there),
        _ => None,
    }
}

/// What a name in a type between quotes stands for.
fn in_type(origins: &Origins, read: &Read, token: usize, offset: usize) -> Option<Origin> {
    if !origins.is_type(read, token)? {
        return None;
    }
    let before = &read.tokens.source().as_str()[..offset];
    let begin = before.trim_end_matches(in_name).len();
    Some(origins.in_type(read, token, begin))
}

fn targets(
    files: &Files,
    origins: &Origins,
    values: &Values,
    read: &Read,
    offset: usize,
) -> Option<Vec<Target>> {
    let tokens = &read.tokens;
    let token = tokens.at(offset)?;
    if tokens.role_of(token) == Role::Argument {
        let taken = if tokens.in_pattern(token) {
            pattern_attribute(values, read, token)?
        } else {
            values.keyword(read, token)?
        };
        return (!is_stub(&taken.path)).then(|| vec![Target::Inside(taken)]);
    }
    let origin = match tokens.kind(token)? {
        Kind::Name => origins.at(read, token),
        Kind::Text => in_type(origins, read, token, offset)?,
        _ => return None,
    };
    let several = |there: &Read, places: &[usize]| {
        let places = places.iter().map(|at| there.tokens.range(*at).start);
        let targets = places.map(|start| Target::Inside(Spot::new(&there.path, start)));
        Some(targets.collect())
    };
    let is_called = tokens.is(token + 1, "(");
    let target = match origin {
        Origin::Made(path, name) if !is_stub(&path) => {
            let there = origins.read(&path)?;
            if let Some(place) = only(&there, &name, Scope::Module) {
                Some(place)
            } else if matches!(tokens.role_of(token), Role::Name | Role::Attribute) && is_called {
                let places = there.made(&name);
                if read.path == path && token <= *places.last()? {
                    return None;
                }
                if let [first, second] = places[..] {
                    if read.path == path {
                        return None;
                    }
                    type_and_runtime(origins, &there, first, second)?;
                } else {
                    overloads(values, &there, &places, None)?;
                }
                return several(&there, &places);
            } else {
                None
            }
        }
        Origin::Module(there) => match &files.folders.files_of(&there)[..] {
            [file] if !is_stub(file) => Some(Target::Module(file.clone())),
            _ => None,
        },
        Origin::Inner | Origin::Value | Origin::Unclear
            if tokens.role_of(token) == Role::Attribute =>
        {
            let value = values.before(read, token - 1)?;
            let name = tokens.text(token);
            if let Some(spot) = values.declaration(&value, name) {
                (!is_stub(&spot.path)).then_some(Target::Inside(spot))
            } else {
                let (there, places) = values.declarations(&value, name)?;
                if !is_called || is_stub(&there.path) {
                    return None;
                }
                let class = there.tokens.class_around(*places.first()?)?;
                overloads(values, &there, &places, Some(there.tokens.statement(class)))?;
                return several(&there, &places);
            }
        }
        Origin::Inner | Origin::Value => {
            let name = tokens.text(token);
            only(read, name, read.owners(name)?.at(token)?.by)
        }
        _ => None,
    }?;
    Some(vec![target])
}

/// `case Cart(total=1)` looks at the attribute `total` of a cart.
fn pattern_attribute(values: &Values, read: &Read, token: usize) -> Option<Spot> {
    let Value::Class(class) = values.named(read, read.tokens.called(token)?)? else {
        return None;
    };
    values.declaration(&Value::Object(class), read.tokens.text(token))
}

/// An importing file sees both versions of a function split across
/// `if TYPE_CHECKING` and its `else`. Inside the module the branch matters.
fn type_and_runtime(origins: &Origins, read: &Read, first: usize, second: usize) -> Option<()> {
    let tokens = &read.tokens;
    for place in [first, second] {
        if tokens.before(place) != "def" || !tokens.decorators(place).is_empty() {
            return None;
        }
    }
    let guard = tokens.above(first).next()?;
    let other = tokens.above(second).next()?;
    if tokens.column(guard) != 1
        || !tokens.is(guard, "if")
        || tokens.inside(guard).end != other
        || !tokens.is(other, "else")
    {
        return None;
    }
    let name = match tokens.around(guard).len() {
        3 => guard + 1,
        5 if tokens.is(guard + 2, ".") => guard + 3,
        _ => return None,
    };
    let Origin::Foreign(what) = origins.at(read, name) else {
        return None;
    };
    matches!(
        what.as_str(),
        "typing.TYPE_CHECKING" | "typing_extensions.TYPE_CHECKING"
    )
    .then_some(())
}

/// A call leads to all overloads as well as the implementation. They stand one behind the other in a module or in the body
/// of a class.
fn overloads(values: &Values, read: &Read, places: &[usize], class: Option<usize>) -> Option<()> {
    let tokens = &read.tokens;
    let (&last, variants) = places.split_last()?;
    let is_overload = |place: usize| {
        let decorators = values.decorators(read, place)?;
        let (overload, others): (Vec<_>, Vec<_>) = decorators.iter().partition(|one| {
            matches!(
                one.as_str(),
                "typing.overload" | "typing_extensions.overload"
            )
        });
        let is_known = tokens.before(place) == "def"
            && tokens.above(place).next() == class
            && others.iter().all(|one| is_plain(one));
        is_known.then_some(!overload.is_empty())
    };
    if variants.len() < 2 || is_overload(last)? {
        return None;
    }
    for (&place, &next) in variants.iter().zip(&places[1..]) {
        if !is_overload(place)? || tokens.inside(place).end != tokens.decorators(next).start {
            return None;
        }
    }
    Some(())
}

/// `ty` looks for the source of a stub.
fn is_stub(path: &ProjectPath) -> bool {
    path.name().ends_with(".pyi")
}

/// The place where a name gets its value. Nothing when there are several, because the program does not come to all of them.
fn only(read: &Read, name: &str, by: Scope) -> Option<Target> {
    let owners = read.owners(name)?;
    let mut made = owners.made_by(by);
    let place = made.next().filter(|_| made.next().is_none())?;
    let offset = read.tokens.range(place).start;
    Some(Target::Inside(Spot::new(&read.path, offset)))
}

#[cfg(test)]
mod tests {
    use oma_code_core::Reason;
    use oma_code_core::testing::Project;

    use super::super::definition;
    use crate::testing::{parts, path, shown, without_ty};

    const CART: &str = "\
from contextlib import contextmanager; from typing import Iterator, overload
class Cart:
    size = 1
def total(): ...
if total: weight = 1
else: weight = 2
@overload
def price(one: int): ...
@overload
def price(one: str): ...
def price(one): ...
def make() -> Cart: ...
class Big(Cart, Exception):
    def __enter__(self): return self
    @contextmanager
    def open(self) -> Iterator[Cart]: ...
";

    /// Where the marked name in a file leads that knows `shop/cart.py`. Nothing when only `ty` can tell it.
    fn led(text: &str) -> Option<String> {
        led_from(CART, text)
    }

    fn led_from(cart: &str, text: &str) -> Option<String> {
        let mut plain = text.to_owned();
        let mark = plain.rfind('|').expect("a mark");
        plain.remove(mark);
        let project = Project::new(&[
            ("shop/__init__.py", "from .cart import total as sum\n"),
            ("shop/cart.py", cart),
            ("shop/far.py", "total = 1\n"),
            ("shop/far.pyi", "total: int\n"),
            ("main.py", &plain),
        ]);
        let path = path("main.py");
        let at = project.context().read(&path).unwrap().position(mark);
        let place = oma_code_core::Place { path, at };
        match definition(&without_ty(&project), &[place]) {
            Ok(found) => {
                let (found, open) = parts(found);
                assert_eq!(open, [], "{text}");
                Some(shown(&found[0]))
            }
            Err(refusal) => {
                assert_eq!(refusal.reason, Reason::NotInstalled, "{text}");
                None
            }
        }
    }

    #[test]
    fn calls_lead_to_every_overload_and_the_implementation() {
        for text in [
            "from shop.cart import price as cost\n|cost(1)",
            "import shop.cart\nshop.cart.|price(1)",
        ] {
            assert_eq!(
                led(text).as_deref(),
                Some("shop/cart.py:8:5 shop/cart.py:10:5 shop/cart.py:11:5")
            );
        }
        let text = "\
import typing as t
@t.overload
def size(x: int) -> int: ...
@t.overload
def size(x: str) -> str: ...
def size(x): return x
|size(1)";
        assert_eq!(
            led(text).as_deref(),
            Some("main.py:3:5 main.py:5:5 main.py:6:5")
        );

        let text = "\
from typing import overload as variant
@variant
async def size(x: int) -> int: ...
@variant
async def size(x: str) -> str: ...
async def size(x): return x
async def run(): return await |size('a')";
        assert_eq!(
            led(text).as_deref(),
            Some("main.py:3:11 main.py:5:11 main.py:6:11")
        );
    }

    #[test]
    fn calls_of_a_method_lead_to_every_overload_and_the_implementation() {
        let class = |decorator: &str| {
            format!(
                "\
from typing import overload
class Cart:
    @overload
    {decorator}
    def price(self, one: int): ...
    @overload
    {decorator}
    def price(self, one: str): ...
    {decorator}
    def price(self, one): ...
class Big(Cart):
    def show(self): return super().price(1), self.price
"
            )
        };
        let all = Some("main.py:5:9 main.py:8:9 main.py:10:9");
        for (decorator, call) in [
            ("# by an object", "Cart().|price(1)"),
            ("# by an object", "def f(cart: Big): cart.|price(1)"),
            ("@classmethod", "Big.|price(1)"),
            ("@staticmethod", "Cart().|price(1)"),
        ] {
            let text = format!("{}{call}", class(decorator));
            assert_eq!(led(&text).as_deref(), all, "{text}");
        }
        let text = class("# by an object").replace("super().price", "super().|price");
        assert_eq!(led(&text).as_deref(), all);
        for text in [
            // Without a call it is only one of them.
            class("# by an object").replace("self.price", "self.|price"),
            format!("{}Cart().|price(1)", class("@change")),
            format!(
                "{}Cart().|price(1)",
                class("# by an object").replace(
                    "    def price(self, one)",
                    "    @change\n    def price(self, one)"
                )
            ),
            format!(
                "{}Cart().|price(1)",
                class("# by an object")
                    .replace("import overload", "import overload\noverload = change")
            ),
        ] {
            assert_eq!(led(&text), None, "{text}");
        }
    }

    #[test]
    fn an_imported_call_leads_to_both_the_type_and_runtime_definitions() {
        let cart = "\
from typing import TYPE_CHECKING as checking
if checking:
    def price(x: str) -> int: ...
else:
    def price(x): return 1
";
        let call = "from shop.cart import price as cost\n|cost('a')";
        let both = Some("shop/cart.py:3:9 shop/cart.py:5:9");
        assert_eq!(led_from(cart, call).as_deref(), both);
        let qualified = cart
            .replace(
                "from typing import TYPE_CHECKING as checking",
                "import typing",
            )
            .replace("if checking", "if typing.TYPE_CHECKING");
        assert_eq!(
            led_from(&qualified, "import shop.cart\nshop.cart.|price('a')").as_deref(),
            both
        );
        assert_eq!(led(&format!("{cart}|price('a')")), None);
        for other in [
            cart.replace("from typing", "from elsewhere"),
            cart.replace("if checking", "if checking and debug"),
            cart.replace("else:", "if other:"),
            cart.replace("else:", "elif debug:\n    pass\nelse:"),
            cart.replace("    def price(x):", "    @change\n    def price(x):"),
            cart.replace("def price(x): return 1", "price = another"),
            format!("{cart}price = another"),
        ] {
            assert_eq!(led_from(&other, call), None, "{other}");
        }
    }

    #[test]
    fn other_bindings_are_not_overloads() {
        let variants = "@overload\ndef f(x): ...\n@overload\ndef f(x): ...";
        let start = format!("from typing import overload\n{variants}\n");
        for text in [
            format!("def overload(f): return f\n{variants}\ndef f(x): ...\n|f(1)"),
            format!("{start}|f(1)"),
            format!("{start}if flag:\n    def f(x): ...\n|f(1)"),
            format!("{start}def f(x): ...\nf = another\n|f(1)"),
            format!("{start}f = another\ndef f(x): ...\n|f(1)"),
            format!("|f(1)\n{start}def f(x): ..."),
            "def f(x): ...\ndef f(x): ...\ndef f(x): ...\n|f(1)".to_owned(),
        ] {
            assert_eq!(led(&text), None, "{text}");
        }
    }

    #[test]
    fn names_that_the_text_explains() {
        let total = "shop/cart.py:4:5";
        for (text, expected) in [
            ("from shop.cart import |total", total),
            ("from shop.cart import total as |sum", total),
            ("from shop.cart import total\nprint(|total())", total),
            ("from shop import |sum", total),
            ("from shop import *\n|sum()", total),
            ("import shop\nshop.|sum()", total),
            ("import shop.cart\nshop.cart.|total()", total),
            ("import shop.cart\nshop.|cart.total()", "shop/cart.py:1:1"),
            (
                "import shop.cart\n|shop.cart.total()",
                "shop/__init__.py:1:1",
            ),
            ("import shop.|cart as c", "shop/cart.py:1:1"),
            ("import |shop.cart as c", "shop/__init__.py:1:1"),
            ("import shop.cart as |c", "shop/cart.py:1:1"),
            ("from shop.|cart import total", "shop/cart.py:1:1"),
            ("from |shop.cart import total", "shop/__init__.py:1:1"),
            (
                "from shop.cart import Cart\nx: '|Cart' = 1",
                "shop/cart.py:2:7",
            ),
            (
                "import shop.cart\nx: 'list[shop.cart.|Cart]'",
                "shop/cart.py:2:7",
            ),
            ("def f(a, *b): return |b", "main.py:1:11"),
            ("def |f(a): ...", "main.py:1:5"),
            ("def f(a):\n  b = a\n  return lambda: |b", "main.py:2:3"),
            ("def f():\n  def g(): ...\n  |g()", "main.py:2:7"),
            ("def f():\n  from shop.cart import total\n  |total()", total),
            ("[|a for a in b]", "main.py:1:8"),
            ("lambda a, b=1: |b", "main.py:1:11"),
            ("def f(a=lambda b, c: |c): ...", "main.py:1:19"),
            ("c = 1\ndef f(a=lambda b, c: c): return |c", "main.py:1:1"),
            ("a = 1\nclass B:\n  c = |a", "main.py:1:1"),
        ] {
            assert_eq!(led(text).as_deref(), Some(expected), "{text}");
        }
    }

    #[test]
    fn imports_and_modules_used_as_attributes() {
        for text in [
            "class A:\n    from shop.cart import Cart\nA.|Cart",
            "class A:\n    from shop.cart import Cart as C\n    def f(self): return self.|C()",
            "class A:\n    from shop.cart import Cart\nclass B(A): pass\nB.|Cart",
            "class A:\n    from shop.cart import Cart\nclass B(A):\n    def f(self): return super().|Cart()",
            "class A:\n    import shop.cart as backend\nA.backend.|Cart",
            "import shop.cart\nclass A:\n    backend = shop.cart\nA.backend.|Cart",
            "from shop import cart\nclass A:\n    class B:\n        mod = cart\nA.B.mod.|Cart",
            "def run(): ...\nimport shop.cart as cart\nrun.mod = cart\nrun.mod.|Cart",
            "import enum\nfrom shop import cart\nclass Kind(enum.Enum): B = cart\nKind.B.value.|Cart",
        ] {
            assert_eq!(led(text), None, "{text}");
        }
    }

    #[test]
    fn a_class_precedes_its_unknown_bases() {
        let cart = "\
class Cart(base()):
    def __init__(self):
        self.total = 1
    def price(self): return self.total
";
        for (text, expected) in [
            ("def show(self): return self.|total", Some("main.py:3:14")),
            ("def show(self): return self.|price()", Some("main.py:4:9")),
            ("def show(self): return self.|other", None),
            ("def show(self): return super().|price()", None),
            ("def show(self): return Cart.|total", None),
            ("def show(self): self.total += 1; return self.|total", None),
            ("def show(me): me.total = 1; return me.|total", None),
        ] {
            assert_eq!(
                led(&format!("{cart}    {text}")).as_deref(),
                expected,
                "{text}"
            );
        }
        for init in [
            "def setup(self): self.total = 1",
            "def __init__(self): self = other; self.total = 1",
            "@replace\n    def __init__(self): self.total = 1",
        ] {
            let text =
                format!("class Cart(base()):\n    {init}\n    def show(self): return self.|total");
            assert_eq!(led(&text), None, "{init}");
        }
    }

    /// A value stands in front of the name, and the text says what it is.
    #[test]
    fn inherited_members_follow_the_order_of_every_parent() {
        let set =
            "from shop.cart import Cart\nclass A(Cart):\n  def f(self): self.size = 1\nA().|size";
        assert_eq!(led(set).as_deref(), Some("main.py:3:21"));
        let text = "class First: pass
class Last: size = 1
class Left(First, Last): pass
class Right(First): size = 2
class Both(Left, Right): pass
Both().|size";
        assert_eq!(led(text).as_deref(), Some("main.py:4:21"));
        let conflict = "class A: size = 1
class B(A): pass
class C(A, B): pass
C().|size";
        assert_eq!(led(conflict), None);
    }

    #[test]
    fn a_keyword_leads_to_the_parameter_that_gets_it() {
        for (text, expected) in [
            ("def f(a): ...\nf(|a=1)", "main.py:1:7"),
            ("def f(a): ...\nassert is_far(f)\nf(|a=1)", "main.py:1:7"),
            ("async def f(*, a=1, **b): ...\nf(|a=1)", "main.py:1:16"),
            ("def f(b=1/2, /, a=1): ...\nf(|a=1)", "main.py:1:17"),
            // A `lambda` has parameters of its own.
            ("def f(b=lambda c, a: c, a=1): ...\nf(|a=1)", "main.py:1:25"),
            (
                "def f(b=lambda c, **a: c, a=1): ...\nf(|a=1)",
                "main.py:1:27",
            ),
            ("def f(a, b=lambda c, /: c): ...\nf(|a=1)", "main.py:1:7"),
            (
                "from functools import lru_cache as keep\n@keep\ndef f(a): ...\nf(|a=1)",
                "main.py:3:7",
            ),
            (
                "from contextlib import contextmanager\n@contextmanager\ndef f(a): ...\nwith f(|a=1): ...",
                "main.py:3:7",
            ),
            (
                "class A:\n  def f(self, a): ...\nclass B(A): ...\nB().f(|a=1)",
                "main.py:2:15",
            ),
            (
                "class A:\n  @classmethod\n  def f(cls, a): cls.f(|a=1)",
                "main.py:3:14",
            ),
            (
                "class A:\n  def __init__(self, a): ...\nA(|a=1)",
                "main.py:2:22",
            ),
            (
                "class A:\n  a: int\n  def __init__(self, a): ...\nclass B(A): ...\nB(|a=1)",
                "main.py:3:22",
            ),
            (
                "class A:\n  def __init__(self, a): ...\nclass B(A, far.C):\n  def __init__(self): super().__init__(|a=1)",
                "main.py:2:22",
            ),
            (
                "class A:\n  def __init__(self, a): ...\nclass B(A):\n  def __init__(self): A.__init__(self, |a=1)",
                "main.py:2:22",
            ),
            (
                "from dataclasses import dataclass\n@dataclass\nclass A:\n  a: int\n  def __init__(self, a): ...\nA(|a=1)",
                "main.py:5:22",
            ),
            (
                "from dataclasses import dataclass\n@dataclass\nclass A:\n  a: int\nclass B(A):\n  def __init__(self): super().__init__(|a=1)",
                "main.py:4:3",
            ),
            (
                "from pydantic import BaseModel\nclass A(BaseModel):\n  a: int\n  def __init__(self, a): ...\nA(|a=1)",
                "main.py:4:22",
            ),
        ] {
            assert_eq!(led(text).as_deref(), Some(expected), "{text}");
        }
    }

    #[test]
    fn a_keyword_can_belong_to_something_else() {
        for text in [
            "def f(a, /, **b): ...\nf(1, |a=1)",
            "def f(**a): ...\nf(|a=1)",
            "def f(b): ...\nf(|a=1)",
            "@far\ndef f(a): ...\nf(|a=1)",
            "if b:\n  def f(a): ...\nelse:\n  def f(a): ...\nf(|a=1)",
            "f = lambda a: a\nf(|a=1)",
            "def f(b=lambda c, a: c, **d): ...\nf(|a=1)",
            "class A:\n  def __call__(self, a): ...\nA()(|a=1)",
            // `__init_subclass__` gets it.
            "class A:\n  def __init__(self, a): ...\nclass B(A, |a=1): ...",
            // The constructor of a package or a metaclass can come first.
            "class A:\n  def __init__(self, a): ...\nclass B(far.C, A): ...\nB(|a=1)",
            "class A(far.B):\n  def __init__(self, a): ...\nA(|a=1)",
            "class A(metaclass=far.B):\n  def __init__(self, a): ...\nA(|a=1)",
            "class A:\n  def __new__(cls, *b): ...\n  def __init__(self, a): ...\nA(|a=1)",
        ] {
            assert_eq!(led(text), None, "{text}");
        }
        // The constructor that is generated for `Cart` does not give it to the one above.
        for call in [
            "Cart(|total=1)",
            "Big().__init__(|total=1)",
            "Big(|total=1)",
        ] {
            let text = format!(
                "from dataclasses import dataclass\n\
                 class Item:\n    def __init__(self, total): ...\n\
                 @dataclass\nclass Cart(Item):\n    size: int\n\
                 class Big(Cart): ...\n{call}"
            );
            assert_eq!(led(&text), None, "{call}");
        }
    }

    #[test]
    fn a_generated_constructor_takes_the_names_of_its_fields() {
        for text in [
            "import dataclasses as d\n@d.dataclass(frozen=True, kw_only=True)\nclass Cart:\n    total: int\nCart(|total=1)",
            "from dataclasses import dataclass as record\n@record\nclass Cart:\n    total: int | None\nCart(|total=1)",
            "from dataclasses import dataclass\n@dataclass\nclass Cart:\n    total: int | float\nCart(|total=1)",
            "from dataclasses import dataclass, field\n@dataclass\nclass Cart:\n    total: int = field(default=0)\nCart(|total=1)",
        ] {
            assert_eq!(led(text).as_deref(), Some("main.py:4:5"), "{text}");
        }
    }

    #[test]
    fn a_generated_constructor_takes_the_fields_of_the_classes_above() {
        let head = "\
from dataclasses import dataclass, field
from typing import Annotated, Any, Generic, Literal, TypeVar
from msgspec import Struct
from pydantic import BaseModel, Field
from pydantic_settings import BaseSettings
T = TypeVar('T')
Json = Any
Extra = dict[str, Json]
";
        for (line, body) in [
            (
                11,
                "@dataclass\nclass Cart(Generic[T]):\n    total: type[T] | T | None = field(default=None)",
            ),
            (
                11,
                "@dataclass\nclass Item:\n    total: int = 0\nclass Cart(Item): ...",
            ),
            (
                11,
                "@dataclass\nclass Item:\n    total: int = 0\n@dataclass\nclass Cart(Item):\n    size: int = 1",
            ),
            (10, "class Cart(BaseModel):\n    total: Extra | None = None"),
            // The default belongs to another field.
            (
                12,
                "class Item: ...\n@dataclass\nclass Cart:\n    total: Item\n    all: list[Item] = field(default_factory=list)",
            ),
            (
                11,
                "class Item(BaseModel): ...\nclass Cart(Item, frozen=True):\n    total: Literal['a', 'b'] = 'a'",
            ),
            (
                10,
                "class Item(BaseModel):\n    total: list[str] = []\nclass Cart(Item):\n    size: int = 1",
            ),
            (
                10,
                "class Cart(BaseModel):\n    total: int = Field(default=1, ge=0)",
            ),
            (10, "class Cart(BaseSettings):\n    total: bool = False"),
            (
                10,
                "class Cart(Struct, kw_only=True):\n    total: Annotated[int, 'text'] = -1",
            ),
        ] {
            let text = format!("{head}{body}\nCart(|total=1)");
            assert_eq!(led(&text), Some(format!("main.py:{line}:5")), "{body}");
        }
    }

    #[test]
    fn a_keyword_can_belong_to_a_different_constructor() {
        for body in [
            "class Cart:\n    total: int",
            "@dataclass(init=False)\nclass Cart:\n    total: int",
            "@dataclass(**options)\nclass Cart:\n    total: int",
            "@dataclass\nclass Cart:\n    total: int = field(init=False)",
            "@dataclass\nclass Cart:\n    total: int = field(**options)",
            "@dataclass\nclass Cart:\n    total: int = custom_field()",
            "@dataclass\nclass Cart:\n    total: int\n    def __new__(cls, total): ...",
            "@dataclass\nclass Cart(Base):\n    total: int",
            "@dataclass\nclass Cart:\n    total: Shared[int]",
            "@dataclass\nclass Cart:\n    total: KW_ONLY",
            "@dataclass\nclass Cart:\n    if flag:\n        total: int",
            "def dataclass(cls): ...\n@dataclass\nclass Cart:\n    total: int",
            "class Item:\n    total: int\n@dataclass\nclass Cart(Item):\n    size: int",
            "@dataclass\nclass Item:\n    total: int\nclass Cart(Item):\n    total = 2",
            "class Cart(BaseModel):\n    total = 1",
            "class Cart(BaseModel):\n    total: Final[int] = 1",
            "class Cart(BaseModel):\n    total: 'Shared[int]'",
            "Size = Shared[int]\nclass Cart(BaseModel):\n    total: Size",
            "class Cart(BaseModel):\n    total: int = given()",
            "class Cart(BaseModel):\n    total: int = Field(alias='sum')",
            "class Cart(BaseModel):\n    total: Annotated[int, Field(alias='sum')]",
            "class Item(BaseModel):\n    def __init__(self, total): ...\nclass Cart(Item):\n    size: int",
            "class Cart(BaseModel, metaclass=Meta):\n    total: int",
            "class Cart(BaseModel, Other):\n    total: int",
            "class Item:\n    total: int\nclass Cart(Item, BaseModel): ...",
            "@change\nclass Cart(BaseModel):\n    total: int",
        ] {
            let text = format!(
                "from dataclasses import dataclass, field, KW_ONLY\n\
                 from typing import Annotated, ClassVar as Shared, Final\n\
                 from pydantic import BaseModel, Field\n\
                 from somewhere import Meta, Other, change, given\n\
                 {body}\nCart(|total=1)"
            );
            assert_eq!(led(&text), None, "{body}");
        }
    }

    #[test]
    fn members_that_the_text_explains() {
        let head = "from shop.cart import Big, Cart, make\n";
        let mut unknown = Vec::new();
        for text in [
            "Cart.|size",
            "if is_big(Cart): Cart.|size",
            "Cart().|size",
            "make().|size",
            "a = Cart()\na.|size",
            "a = None\nif b: a = Cart()\na.|size",
            "a = None\nif b:\n  a = Cart()\na.|size",
            "a = b = Cart()\ndef f(b: Cart): b.|size",
            "a: Cart = far()\ndef f(): a.|size",
            "def f(a: Cart): a.|size",
            "def f(a: 'Cart | None' = None): a.|size",
            "def f(a: Cart | None): (a or Cart()).|size",
            "def f(a: Cart | None):\n  a = a or Cart()\n  a.|size",
            "def f(a: Cart): (Cart() if b else a).|size",
            "import typing as t\ndef f(a: t.Optional[Cart]): a.|size",
            "from typing import Annotated\ndef f(a: Annotated[Cart, 1]): a.|size",
            "def f(a: type[Cart]): a.|size, a",
            "def f(a: type[Cart]): a().|size",
            "def f(a: list[Cart]):\n  for b in a: b.|size",
            "def f(a: list[Cart]):\n  for b, c in enumerate(a): c.|size",
            "def f(a: list[Cart]): [b.|size for b in sorted(a) if b]",
            "def f(a: list[Cart]): next(iter(a)).|size, a[0]",
            "def f(a: list[Cart]): a[1:][0].|size",
            "def f(a: tuple[Cart, ...]): a[0].|size",
            "def f(a: dict[str, Cart]):\n  for b, c in a.items(): c.|size",
            "def f(a: dict[str, Cart]): a['b'].|size, a.get('b')",
            "def f(a: dict[str, Cart]): a.get('b').|size",
            "a = [Cart(), Cart()]\nfor b in a: b.|size",
            "from typing import cast\ncast('Cart', far()).|size",
            "from copy import copy\ncopy(Cart()).|size",
            "async def f() -> Cart: ...\nasync def g(): (await f()).|size",
            "with Big() as a: a.|size",
            "with Big().open() as a: a.|size",
            "class A(Cart):\n  def f(self): self.|size",
            "class A(Cart):\n  def f(self): super().|size",
            "class A(Cart):\n  @classmethod\n  def f(cls): cls.|size",
            "class A:\n  def __init__(self): self.b = Cart()\n  def f(self): self.b.|size",
            "class A:\n  b: Cart\n  def __init__(self): self.b = far()\n  def f(self): self.b.|size",
            "class A:\n  def __init__(self, a: Cart): self.b = a\nA(1).b.|size",
            "class A:\n  @property\n  def b(self) -> Cart: ...\nA().b.|size",
            "from typing import Self\nclass A(Cart):\n  def b(self) -> Self: ...\nA().b().|size",
            "from enum import Enum\nclass A(Cart, Enum):\n  B = 1\nA.B.|size",
            "try: ...\nexcept Big as a: a.|size",
        ] {
            if led(&format!("{head}{text}")).as_deref() != Some("shop/cart.py:3:5") {
                unknown.push(text);
            }
        }
        assert!(unknown.is_empty(), "{unknown:#?}");
    }

    #[test]
    fn a_pattern_looks_at_an_attribute_of_its_class() {
        let head = "\
import shop.cart
from shop.cart import Big, Cart
from far import Other
size = a = 1
match value:
    case ";
        for pattern in [
            "Cart(|size=1): ...",
            "Cart(|size=size) if size: ...",
            "Big(a=1, |size=1): ...",
            "shop.cart.Cart(|size=1): ...",
            "[Cart(|size=1), *_]: ...",
            "{'a': Big(a=Cart(|size=1))}: ...",
        ] {
            let led = led(&format!("{head}{pattern}"));
            assert_eq!(led.as_deref(), Some("shop/cart.py:3:5"), "{pattern}");
        }
        for pattern in [
            "far.Cart(|size=1): ...",
            "Other(|size=1): ...",
            "Cart(|a=1): ...",
            "Big(|args=1): ...",
            "str(|size=1): ...",
        ] {
            assert_eq!(led(&format!("{head}{pattern}")), None, "{pattern}");
        }
    }

    #[test]
    fn a_pattern_reads_the_object_even_when_the_constructor_takes_the_same_name() {
        let head = "\
class Cart:
    total: int
    def __init__(self, total): self.total = total
    def fill(self): self.late = 1
match value:
    case ";
        for (pattern, place) in [
            ("Cart(|total=1): ...", "main.py:2:5"),
            ("Cart(|late=1): ...", "main.py:4:26"),
            ("Cart() if Cart(|total=1): ...", "main.py:3:24"),
        ] {
            assert_eq!(
                led(&format!("{head}{pattern}")).as_deref(),
                Some(place),
                "{pattern}"
            );
        }
    }

    #[test]
    fn a_later_check_cannot_narrow_an_earlier_read() {
        let head = "from shop.cart import Cart, Big\ndef show(cart: Cart):\n";
        for body in [
            "    value = cart.|size\n    if isinstance(cart, Big): return value",
            "    for n in range(cart.|size):\n        if isinstance(cart, Big): return n",
        ] {
            assert_eq!(
                led(&format!("{head}{body}")).as_deref(),
                Some("shop/cart.py:3:5")
            );
        }
        for body in [
            "    return cart.|size if isinstance(cart, Big) else 0",
            "    while cart.|size:\n        if isinstance(cart, Big): continue",
            "    for i in items:\n        n = cart.|size\n        if isinstance(cart, Big): continue",
            "    def inner(): return cart.|size\n    if isinstance(cart, Big): return inner()",
            "    pick = lambda: cart.|size\n    if isinstance(cart, Big): return pick()",
            "    type Size = cart.|size\n    if isinstance(cart, Big): return Size",
            "    sizes = (cart.|size for _ in items)\n    if isinstance(cart, Big): return next(sizes)",
        ] {
            assert_eq!(led(&format!("{head}{body}")), None, "{body}");
        }
    }

    /// More than the text decides what stands in front of the name.
    #[test]
    fn members_that_need_ty() {
        let head = "from shop.cart import Big, Cart, make\n";
        for text in [
            "far().|size",
            "class A:\n  def f(self):\n    self.size = 2\n    self.size //= 2\n    return self.|size",
            "class A(Cart):\n  def f(self):\n    super = Big\n    return super().|size",
            "class A(Cart):\n  def __init__(me): me.size = 3\nA().|size",
            "class D:\n  size = 1\n  def __get__(self, obj, owner) -> Cart: ...\nclass A: x = D()\nA().x.|size",
            "class A:\n  @property\n  def x(self) -> Cart: ...\nA.x.|size",
            "def f(x: Cart):\n  if Big is type(x): return x.|size",
            "def f(x: Cart):\n  if x.__class__ is Big: return x.|size",
            "def f(x: Cart):\n  if Big is x.__class__: return x.|size",
            "def f(a: list[Cart]):\n  a[0] = Big()\n  return a[0].|size",
            "def f(a: list[Cart]):\n  if isinstance(a[0], Big): return a[0].|size",
            "def f(a: dict[str, Cart]):\n  if isinstance(a['a'], Big): return a['a'].|size",
            "def replace(c: type) -> type[Cart]: return Cart\n@replace\nclass A: size = 2\nA().|size",
            "def f(a: dict[str, Cart]):\n  get = a.get\n  get('x', Big()).|size",
            "def f(a: dict[str, Cart]): a.get('x', Big()).|size",
            "def f(a: dict[str, Cart]): a.pop('x', Big()).|size",
            "def f(a: list[Cart]): next(iter(a), None or Big()).|size",
            "type = far()\ndef f(a: type[Cart]): a.|size",
            "a = Cart()\nif b: a = Big()\na.|size",
            "a = b\nb = a\nb.|size",
            "a, b = Cart(), Big()\na.|size",
            "def f(a: Cart | Big): a.|size",
            "def f(*a: Cart): a.|size",
            "def f(a: Cart):\n  if isinstance(a, Big): a.|size",
            "def f(a: Cart):\n  if is_big(a): a.|size",
            "def f(a: Cart):\n  match a:\n    case Big(): a.|size",
            "def f(a: far.Cart): a.|size",
            "class A:\n  b: Cart\ndef f(a: A):\n  a.b = Big()\n  a.b.|size",
            "class A:\n  def f(self): self.b, self.c = Cart(), 1\n  def g(self): self.b.|size",
            "@far\ndef f() -> Cart: ...\nf().|size",
            "async def f() -> Cart: ...\nf().|size",
            "def f():\n  return Cart()\nf().|size",
            "class A(Cart, far.B): ...\nclass C(A):\n  size = 1\nclass D(far.C, Cart): ...\nD().|size",
            "class A(Cart):\n  def __new__(cls): ...\nA().|size",
            "class A(Cart, metaclass=far.B): ...\nA().|size",
            "Cart().|far",
            "def f(a: list[Cart]): a.|size",
            "next(iter([Cart()]), Big()).|size",
        ] {
            let text = format!("{head}{text}");
            assert_eq!(led(&text), None, "{text}");
        }
    }

    /// It is not in the project, it has several places, or only somebody who calls the function knows it.
    #[test]
    fn names_that_need_ty() {
        for text in [
            "def f(a): a.|b",
            "from shop.cart import |weight",
            "from shop.cart import |price",
            "from shop.far import |total",
            "import shop.|far",
            "from shop.|gone import total",
            "import |json",
            "|print()",
            "a = 1\na = 2\n|a",
            "'|total'",
        ] {
            assert_eq!(led(text), None, "{text}");
        }
    }
}
