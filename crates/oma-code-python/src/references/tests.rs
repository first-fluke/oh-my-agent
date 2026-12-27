//! Each project says itself what the answers have to be: `# is:Cart/total` marks a declaration, `# use:Cart/total` a
//! use of it, and `# open:Cart/total` a place that nobody can decide. Every other line must neither be found nor
//! named. Behind an `@` stands which one is meant when a name is declared several times.

mod alone;
mod bodies;
mod django;
mod entries;
mod kin;
mod natures;
mod traps;
mod unreachable;
mod whole;

use std::array;
use std::collections::BTreeSet;
use std::fmt::Write;
use std::process::{Stdio, exit};

use oma_code_core::testing::{Project, helper, work};
use oma_code_core::{
    Answer, Context, Flag, Language, Limits, Open, Place, Symbol, SymbolKind, Use, Why, Word,
    own_memory_mb, with_room,
};
use oma_code_syntax::Outline;

use super::references;
use crate::testing::{environment, parts, path};

fn check(files: &[(&str, &str)]) {
    check_in(&Project::new(files), files);
}

fn check_in(project: &Project, files: &[(&str, &str)]) {
    check_by(|| project.context(), files);
}

/// Asks for everything that these files mark as declared.
fn check_by(context: impl Fn() -> Context, files: &[(&str, &str)]) {
    let mut marks = BTreeSet::new();
    for (file, text) in files {
        for (line, number) in text.lines().zip(1..) {
            let (_, all) = line.split_once("  # ").unwrap_or_default();
            let all = all.split(' ').filter_map(|mark| mark.split_once(':'));
            marks.extend(all.map(|(kind, name)| (name, kind, *file, number)));
        }
    }
    let mut wrong = String::new();
    for (name, _, file, line) in marks.iter().filter(|(_, kind, ..)| *kind == "is") {
        let own = name.split('@').next().unwrap();
        let (uses, open) = parts(answer(&context(), file, own, Some(*line)).unwrap());
        let uses = uses
            .iter()
            .map(|one| (&one.place.path, "use", one.place.at.line()));
        let open = open
            .iter()
            .map(|one| (&one.path, "open", one.at.map_or(0, |at| at.line())));
        let found = uses.chain(open);
        let found: BTreeSet<_> = found
            .map(|(path, kind, line)| (kind, path.as_str(), line))
            .collect();
        let marked = marks
            .iter()
            .filter(|(other, kind, ..)| other == name && *kind != "is");
        let marked: BTreeSet<_> = marked
            .map(|(_, kind, file, line)| (*kind, *file, *line))
            .collect();
        for (what, some) in [("lacks", &marked - &found), ("has", &found - &marked)] {
            for (kind, file, line) in some {
                let text = files.iter().find(|(path, _)| *path == file);
                let text = text.and_then(|(_, text)| text.lines().nth(line as usize - 1));
                let text = text.unwrap_or_default();
                writeln!(wrong, "{name} {what} {kind} {file}:{line} {text}").unwrap();
            }
        }
    }
    assert!(wrong.is_empty(), "\n{wrong}");
}

/// The uses of a name that this file declares, and what is open.
fn ask(project: &Project, file: &str, name: &str, line: Option<u32>) -> (Vec<Use>, Vec<Open>) {
    parts(answer(&project.context(), file, name, line).unwrap())
}

/// What stands in no outline, like a parameter, is asked by its place.
fn answer(context: &Context, file: &str, name: &str, line: Option<u32>) -> Answer<Vec<Use>> {
    let path = path(file);
    let outline = Outline::of(context, &path).unwrap();
    let is_there = |symbol: &&Symbol| line.is_none_or(|line| symbol.place.at.line() == line);
    let symbol = outline.one(name, line).ok().filter(is_there).cloned();
    let symbol = symbol.unwrap_or_else(|| {
        let text = context.read(&path).unwrap();
        let line = line.unwrap();
        let range = text.line_range(line).unwrap();
        let word = Word::new(name, Language::Python);
        let first = word.places(&text.as_str()[range.clone()]).next();
        let at = text.position(range.start + first.unwrap());
        Symbol {
            name: name.to_owned(),
            own_name: name.to_owned(),
            kind: SymbolKind::Variable,
            start_line: line,
            end_line: line,
            place: Place { path, at },
            flags: [Flag::Local].into(),
        }
    });
    references(context, &symbol)
}

/// An assignment on a later base cannot settle a lookup past an unknown base.
#[test]
fn an_unknown_base_before_an_inherited_assignment() {
    check(&[(
        "forms.py",
        r"
import absent

class Order:
    def __init__(self):
        self.total = 0  # is:Order/total

class Prices(absent.Base):
    def __init__(self, value):
        self.total = value

class Cart(absent.Form, Prices):
    def show(self):
        return self.total  # open:Order/total

class Bill(Prices, absent.Form):
    def show(self):
        return self.total
",
    )]);
}

/// What `ty` lists for a name does not hold the names that imports give it.
#[test]
fn a_renamed_import() {
    check(&[
        ("shop/engine.py", "def ignite(): ...  # is:ignite\n"),
        (
            "shop/__init__.py",
            "from .engine import ignite as start  # use:ignite\n",
        ),
        (
            "app.py",
            "from shop import start as go  # use:ignite\n\ngo()  # use:ignite\n",
        ),
        ("late.py", "import shop\n\nshop.start()  # use:ignite\n"),
        ("other.py", "from far import start as go\n\ngo()\n"),
    ]);
}

/// Only the function knows them, whatever the file imports under the same name.
#[test]
fn names_of_a_function() {
    let shop = r#"
from item import Item, result  # use:result@item
total = 1  # is:total@shop

def one(total):  # is:total@one
    result = Item()  # is:result@one
    total = total + 1  # use:total@one
    result = result.next  # use:result@one
    def inner():
        return result  # use:result@one
    return [
        each  # use:each
        for each in inner(total)  # is:each use:total@one
    ]

def two(result):  # is:result@two
    global total  # use:total@shop
    total = 2  # use:total@shop
    result = result.next  # use:result@two
    count = result  # is:count use:result@two
    def add():
        nonlocal count  # use:count
        count += 1  # use:count
    with open("a") as file:  # is:file
        file.read()  # use:file
    try:
        for line in file:  # is:line use:file
            print(line, count)  # use:line use:count
    except ValueError as error:  # is:error
        raise error  # use:error
    if found := add():  # is:found
        print(found)  # use:found
    match found:  # use:found
        case [first, *_]:  # is:first
            return first  # use:first
        case {"a": 1, **others}:  # is:others
            return others  # use:others
        case Item(size=big):  # is:big
            return big  # use:big
        case whole:  # is:whole
            return whole  # use:whole

def three[T](left: T):  # is:T use:T
    type Pair = tuple[T, T]  # is:Pair use:T
    pair: Pair = (left, left)  # is:pair use:Pair
    same = (  # is:same
        lambda right:  # is:right
            right.next  # use:right
    )
    class Inside:  # is:Inside
        def half(self) -> "T": ...  # is:half use:T
    def make(some: "list[Inside | Pair]"):  # is:make use:Inside use:Pair
        return Inside().half()  # use:Inside use:half
    return make, same, pair, "Inside"  # use:make use:same use:pair
"#;
    check(&[
        (
            "item.py",
            "class Item: ...\ndef result(): ...  # is:result@item\n",
        ),
        ("shop.py", shop),
    ]);
}

/// `total` in `case Cart(total=1)` is the one of the cart, whatever else has this name there.
#[test]
fn attributes_in_a_pattern() {
    check(&[(
        "shop.py",
        r"
class Cart:
    total = 1  # is:Cart/total
    size = 2  # is:Cart/size

def pay(cart):
    match cart:
        case Cart(
            total=  # use:Cart/total
            total,  # is:total
            size=3,  # use:Cart/size
        ):
            return total  # use:total

size = 1  # is:size
match size:  # use:size
    case Cart(size=1): ...  # use:Cart/size
",
    )]);
}

/// The module has the name, but from an import that nobody can follow.
#[test]
fn a_star_that_leads_nowhere() {
    check(&[
        ("cart.py", "def make(): ...  # is:make\n"),
        ("shop.py", "from .gone import make  # open:make\n"),
        ("app.py", "from shop import *\n\nmake()  # open:make\n"),
        (
            "other.py",
            "from shop import make  # open:make\n\nmake()  # open:make\n",
        ),
    ]);
}

/// `ty` passes over it, and takes what the file has under this name.
#[test]
fn a_star_import_from_a_missing_package() {
    check(&[(
        "a.py",
        "def make(): ...  # is:make\nfrom gone import *\nmake()  # open:make\n\
         def own(): ...  # is:own\nown()  # use:own\n",
    )]);
}

/// Who asks for the source has to hear of a use that leads to a stub with the same name.
#[test]
fn a_stub_somewhere_else() {
    check(&[
        ("ty.toml", "[environment]\nextra-paths = ['typings']\n"),
        ("typings/cart.pyi", "def make(): ...\n"),
        ("cart.py", "def make(): ...  # is:make\n"),
        (
            "app.py",
            "from cart import make  # open:make\n\nmake()  # open:make\n",
        ),
    ]);
}

#[test]
fn a_namespace_package() {
    check(&[
        ("shop/parts/wheel.py", "class Wheel: ...  # is:Wheel\n"),
        (
            "other/tool.py",
            r"
import shop.parts.wheel
from shop.parts import wheel as w
from shop.parts.wheel import Wheel  # use:Wheel

shop.parts.wheel.Wheel()  # use:Wheel
w.Wheel()  # use:Wheel
",
        ),
    ]);
}

/// What needs an installed package is open at first, and asked again with it.
#[test]
fn a_hidden_package() {
    let metrics = r"
from typing import Callable, TypeVar

T = TypeVar('T')

class Session:
    total = 1
    def get(self, kind: type[T]) -> T: ...

def traced(function: T) -> T: ...
";
    let files = [
        (
            "shop.py",
            r"
from metrics import traced

class Cart:
    def __init__(self):
        self.total = 1  # is:Cart/total

    @property
    def size(self) -> int: ...  # is:Cart/size

@traced
def make() -> Cart: ...
",
        ),
        (
            "app.py",
            r"
from metrics import Session, traced
from shop import Cart, make

cart = Session().get(object)
make().total  # use:Cart/total
make().size  # use:Cart/size
Session().total  #open:Cart/total

Near = traced(Cart)
class Order(Near):
    def close(self):
        self.total = 0  # use:Cart/total

Far = traced(Session)
class Next(Far):
    def close(self):
        self.total = 0  #open:Cart/total
",
        ),
    ];
    let project = Project::new(&files);
    environment(&project, ".venv", "metrics/__init__.py", metrics);
    check_in(&project, &files);

    // Without the package nobody knows.
    let without = files.map(|(file, text)| {
        let text = text.replace("  # use:", "  # open:");
        (file, text.replace("  #open:", "  # open:"))
    });
    let without: Vec<_> = without
        .iter()
        .map(|(file, text)| (*file, &**text))
        .collect();
    check(&without);
}

/// Two apps of one repository, each with packages of its own.
#[test]
fn several_environments() {
    let app = "from metrics import made\n\nmade().total  # use:Cart/total\n";
    let files = [
        ("shop.py", "class Cart:\n    total = 1  # is:Cart/total\n"),
        ("one/app.py", app),
        ("two/app.py", "from metrics import made\n\nmade().total\n"),
    ];
    let project = Project::new(&files);
    environment(
        &project,
        "one/.venv",
        "metrics.py",
        "from shop import Cart\ndef made() -> Cart: ...\n",
    );
    environment(
        &project,
        "two/.venv",
        "metrics.py",
        "class Far:\n    total = 1\ndef made() -> Far: ...\n",
    );
    check_in(&project, &files);
}

/// A variable of one app holds the function, and the other app calls it.
#[test]
fn a_held_function_in_several_environments() {
    let files = [
        ("shop.py", "def total(): ...  # is:total\n"),
        (
            "one/held.py",
            "import shop\n\ntotal = shop.total  # use:total\n",
        ),
        ("two/app.py", "from one.held import total\n\ntotal()\n"),
    ];
    let project = Project::new(&files);
    for app in ["one/.venv", "two/.venv"] {
        environment(&project, app, "metrics.py", "");
    }
    check_in(&project, &files);
}

/// Each package of a repository has a folder with tests, and these have the same names.
#[test]
fn equal_modules() {
    let root = r"
def make(): ...  # is:make@root
";
    let own = r"
def make(): ...  # is:make@own
";
    let other = r"
def make(): ...  # is:make@other
";
    let from_root = r"
from tests.utils import make  # use:make@root
from .utils import make as made  # use:make@root

make()  # use:make@root
made()  # use:make@root
";
    let from_own = r"
from tests.utils import make  # use:make@own
from .utils import make as made  # use:make@own

make()  # use:make@own
made()  # use:make@own
";
    let from_other = r"
from .utils import make  # use:make@other

make()  # use:make@other
";
    // The packages lie in a folder `src`, or beside their tests.
    for (lib, more) in [("src/my_lib", "src/other"), ("my_lib", "other")] {
        let lib = format!("packages/my-lib/{lib}/__init__.py");
        let more = format!("packages/other/{more}/__init__.py");
        check(&[
            ("pyproject.toml", "[project]\nname = 'one'\n"),
            ("tests/__init__.py", ""),
            ("tests/utils.py", root),
            ("tests/test_a.py", from_root),
            (
                "packages/my-lib/pyproject.toml",
                "[project]\nname = 'my-lib'\n",
            ),
            (&lib, ""),
            ("packages/my-lib/tests/__init__.py", ""),
            ("packages/my-lib/tests/utils.py", own),
            ("packages/my-lib/tests/test_a.py", from_own),
            (
                "packages/other/pyproject.toml",
                "[project]\nname = 'other'\n",
            ),
            (&more, ""),
            ("packages/other/tests/__init__.py", ""),
            ("packages/other/tests/utils.py", other),
            ("packages/other/tests/test_a.py", from_other),
        ]);
    }
}

/// A test takes something from a module near it, which takes it from one that has the same name elsewhere.
#[test]
fn equal_modules_behind_another() {
    let utils = |whose| {
        format!(
            r"
def make(): ...  # is:make@{whose}

class Base:
    def run(self): ...  # is:Base/run@{whose}
"
        )
    };
    check(&[
        ("pyproject.toml", "[project]\nname = 'all'\n"),
        ("tests/__init__.py", ""),
        ("tests/utils.py", &utils("all")),
        (
            "tests/test_a.py",
            "from .utils import make  # use:make@all\n\nmake()  # use:make@all\n",
        ),
        ("packages/one/pyproject.toml", "[project]\nname = 'one'\n"),
        ("packages/one/tests/__init__.py", ""),
        ("packages/one/tests/utils.py", &utils("one")),
        (
            "packages/one/tests/helpers.py",
            r"
from tests.utils import Base
from tests.utils import make  # use:make@one

class Near(Base): ...
",
        ),
        (
            "packages/one/tests/more.py",
            "from tests import helpers\nfrom .helpers import Near\n",
        ),
        (
            "packages/one/tests/test_a.py",
            "from .helpers import make  # use:make@one\n\nmake()  # use:make@one\n",
        ),
        (
            "packages/one/tests/test_b.py",
            "from tests.helpers import *\n\nmake()  # use:make@one\nNear().run()  # use:Base/run@one\n",
        ),
        (
            "packages/one/tests/test_c.py",
            "from . import helpers\n\nhelpers.make()  # use:make@one\nhelpers.Near().run()  # use:Base/run@one\n",
        ),
        (
            "packages/one/tests/test_d.py",
            "import tests.more\n\ntests.more.helpers.make()  # use:make@one\ntests.more.Near().run()  # use:Base/run@one\n",
        ),
    ]);
}

/// A test names no module for its fixtures: pytest reads each `conftest.py` above it.
#[test]
fn equal_fixtures() {
    let fixtures =
        |whose| format!("import pytest\n\n@pytest.fixture\ndef cart(): ...  # is:cart@{whose}\n");
    let test = |whose| {
        format!("def test_total(cart):  # use:cart@{whose}\n    cart.total  # use:cart@{whose}\n")
    };
    let from = |whose| format!("from tests.fixtures import cart  # use:cart@{whose}\n");
    check(&[
        ("pyproject.toml", "[project]\nname = 'all'\n"),
        ("tests/__init__.py", ""),
        ("tests/fixtures.py", &fixtures("all")),
        ("tests/conftest.py", &from("all")),
        ("tests/test_cart.py", &test("all")),
        ("packages/one/pyproject.toml", "[project]\nname = 'one'\n"),
        ("packages/one/tests/__init__.py", ""),
        ("packages/one/tests/fixtures.py", &fixtures("one")),
        ("packages/one/tests/conftest.py", &from("one")),
        ("packages/one/tests/test_cart.py", &test("one")),
        ("packages/two/pyproject.toml", "[project]\nname = 'two'\n"),
        ("packages/two/tests/__init__.py", ""),
        ("packages/two/tests/fixtures.py", &fixtures("two")),
        (
            "packages/two/tests/conftest.py",
            "pytest_plugins = ['tests.fixtures']\n",
        ),
        ("packages/two/tests/deep/test_cart.py", &test("two")),
    ]);
}

/// The star can give another `cart`, so everything that `ty` lists is asked about once more.
#[test]
fn a_fixture_beside_a_star_import() {
    check(&[
        ("tests/__init__.py", ""),
        (
            "tests/more.py",
            "import pytest\n\n@pytest.fixture\ndef shop(): ...  # is:shop\n",
        ),
        (
            "tests/conftest.py",
            r"
import pytest
from tests.more import *

@pytest.fixture
def cart(shop):  # is:cart use:shop
    return shop  # use:shop

@pytest.fixture
def full(cart):  # use:cart
    return cart  # use:cart
",
        ),
        (
            "tests/test_cart.py",
            r"
import pytest

def test_total(
    cart: object,  # use:cart
    shop,  # use:shop
):
    cart = cart or shop  # use:cart use:cart use:shop
    print(cart, lambda: cart)  # use:cart use:cart

    def inner(cart):
        return cart

    return inner(cart)  # use:cart

def helper(cart):
    return cart

@pytest.mark.parametrize('cart', [1])
def test_given(cart):
    return cart
",
        ),
    ]);
}

/// The same in folders without an `__init__.py`, and below a folder whose name can be in no import.
#[test]
fn equal_modules_without_packages() {
    check(&[
        ("tests/helpers.py", "def make(): ...  # is:make@root\n"),
        (
            "tests/test_a.py",
            "from helpers import make  # use:make@root\nfrom tests.helpers import make as other  # use:make@root\n",
        ),
        ("apps/my-app/pyproject.toml", "[project]\nname = 'my-app'\n"),
        (
            "apps/my-app/tests/helpers.py",
            "def make(): ...  # is:make@app\n",
        ),
        (
            "apps/my-app/tests/test_a.py",
            "from helpers import make  # use:make@app\n",
        ),
        (
            "apps/my-app/tests/test_b.py",
            "from .helpers import make  # use:make@app\n",
        ),
        (
            "apps/my-app/tests/test_c.py",
            "from tests import helpers\n\nhelpers.make()  # use:make@app\n",
        ),
    ]);
}

/// Each of two services has its modules in a folder of its own from which they are imported, and some of them have the
/// same names.
#[test]
fn equal_modules_of_two_services() {
    let config = |whose| {
        format!(
            r"
class Config:
    total = 1  # is:Config/total@{whose}

def load() -> Config: ...  # is:load@{whose}
"
        )
    };
    let main = |whose| {
        format!(
            r"
from config import load  # use:load@{whose}

config = load()  # use:load@{whose}
config.total  # use:Config/total@{whose}
"
        )
    };
    let test = |whose| {
        format!(
            r"
import main

main.load()  # use:load@{whose}
main.config.total  # use:Config/total@{whose}
"
        )
    };
    check(&[
        ("services/a/pyproject.toml", "[project]\nname = 'a'\n"),
        ("services/a/src/config.py", &config("a")),
        ("services/a/src/main.py", &main("a")),
        ("services/a/tests/test_main.py", &test("a")),
        ("services/b/pyproject.toml", "[project]\nname = 'b'\n"),
        ("services/b/src/config.py", &config("b")),
        ("services/b/src/main.py", &main("b")),
        ("services/b/tests/test_main.py", &test("b")),
        // Nobody can tell in which of them it is started. `ty` takes the first one.
        (
            "start.py",
            r"
from config import load as start  # open:load@a open:load@b

config = start()  # open:load@a open:load@b
config.total  # open:Config/total@a open:Config/total@b
",
        ),
    ]);
}

/// Nobody can tell which `plugins` is meant. A function that says what it returns keeps that for itself.
#[test]
fn equal_modules_in_a_function() {
    let shop = r"
class Shop:
    def total(self): ...  # is:Shop/total
def load() -> Shop:
    import plugins
    found = plugins.find()
    found.total()  # open:Shop/total
    return found
def show():
    load().total()  # use:Shop/total
";
    let app = r"
from shop import load
load().total()  # use:Shop/total
[load()][0].total()  # use:Shop/total
";
    let open = |text: &str| text.replace(" -> Shop", "").replace("use:", "open:");
    for (shop, app) in [(shop, app), (&*open(shop), &*open(app))] {
        check(&[
            ("one/pyproject.toml", "[project]\n"),
            ("one/src/plugins/__init__.py", "def find(): ...\n"),
            ("two/pyproject.toml", "[project]\n"),
            ("two/src/plugins/__init__.py", "def find(): ...\n"),
            ("shop.py", shop),
            ("app.py", app),
        ]);
    }
}

#[test]
fn an_import_can_name_a_project_file_or_a_standard_module() {
    check(&[
        ("app/pyproject.toml", "[project]\n"),
        ("app/src/json.py", "class Cart: ...  # is:Cart\n"),
        ("tool/pyproject.toml", "[project]\n"),
        (
            "tool/use.py",
            r#"from json import Cart  # open:Cart
Cart()  # open:Cart
def make() -> "Cart": ...  # open:Cart
"#,
        ),
        (
            "tool/alias.py",
            "from json import Cart as Box  # open:Cart\nBox()  # open:Cart\n",
        ),
    ]);
}

#[test]
fn attributes_of_a_standard_module_that_hides_a_project_file() {
    check(&[
        ("app/pyproject.toml", "[project]\n"),
        (
            "app/src/json.py",
            "class Cart: ...  # is:Cart\ndef make(): ...  # is:make\ndef loads(): ...  # is:loads\n",
        ),
        ("tool/pyproject.toml", "[project]\n"),
        (
            "tool/whole.py",
            "import json\njson.Cart().total  # open:Cart\njson.make()  # open:make\njson.loads('0')\n",
        ),
        (
            "tool/alias.py",
            "import json as j\nj.Cart  # open:Cart\nj.make()  # open:make\nj.loads('0')\n",
        ),
        (
            "tool/local.py",
            "def f():\n    import json\n    return json.Cart()  # open:Cart\n",
        ),
        (
            "tool/dynamic.py",
            "import importlib\nj = importlib.import_module('json')\nj.make()  # open:make\nj.loads('0')\n",
        ),
        ("tool/pkg/__init__.py", "import json\n"),
        (
            "tool/package.py",
            "from pkg import json\njson.Cart()  # open:Cart\n",
        ),
        ("app/src/sys.py", "def run(): ...  # is:run\n"),
        ("tool/builtin.py", "import sys\nsys.run()\n"),
    ]);
    check(&[
        ("app/pyproject.toml", "[project]\n"),
        ("app/src/json/__init__.py", "class Cart: ...  # is:Cart\n"),
        ("tool/pyproject.toml", "[project]\n"),
        ("tool/client.py", "import json\njson.Cart()  # open:Cart\n"),
    ]);
}

/// `ty` lists the types between quotes only for the module that it takes itself. Another text is none.
#[test]
fn types_between_quotes() {
    let config = |whose| {
        format!("class Cart:  # is:Cart@{whose}\n    class Item: ...  # is:Cart/Item@{whose}\n")
    };
    let types = |import: &str, cart, item| {
        format!(
            r#"
{import}
def one(cart: "Cart"): ...  # {cart}
def two(carts: "list[Cart]") -> "Cart.Item": ...  # {cart} {item}
print("Cart", {{"Cart": 1}}, vars()["Cart"], [{{}}][0]["Cart"])
"#
        )
    };
    let (cart, item) = (
        "open:Cart@near open:Cart@far",
        "open:Cart/Item@near open:Cart/Item@far",
    );
    let import = format!("from config import Cart  # {cart}");
    check(&[
        ("pyproject.toml", "[project]\n"),
        ("config.py", &config("near")),
        ("src/config.py", &config("far")),
        ("tests/test_a.py", &types(&import, cart, item)),
    ]);
    let (cart, item) = ("use:Cart@one", "use:Cart/Item@one");
    let import = format!("from tests.config import Cart  # {cart}");
    check(&[
        ("tests/__init__.py", ""),
        ("tests/config.py", &config("all")),
        ("one/pyproject.toml", "[project]\n"),
        ("one/tests/__init__.py", ""),
        ("one/tests/config.py", &config("one")),
        ("one/tests/test_a.py", &types(&import, cart, item)),
    ]);
    // `ty` takes the module of Python, which has no such class.
    let (cart, item) = ("open:Cart@own", "open:Cart/Item@own");
    let import = format!("from json import Cart  # {cart}");
    check(&[
        ("app/pyproject.toml", "[project]\n"),
        ("app/src/json.py", &config("own")),
        ("tool/pyproject.toml", "[project]\n"),
        ("tool/a.py", &types(&import, cart, item)),
        ("tool/b.py", &types("from json import *", cart, item)),
    ]);
    // In the one that `ty` takes it is a `str`, as every text is.
    check(&[
        ("pyproject.toml", "[project]\n"),
        ("config.py", "class Cart: ...  # is:Cart\n"),
        ("src/config.py", "Cart = str\n"),
        (
            "tests/test_a.py",
            "from config import Cart  # open:Cart\ndef one(cart: \"Cart\"): ...  # open:Cart\n",
        ),
    ]);
}

/// Each module only turns out to be the wrong one when the one before it is right. That goes on for some time, but what is
/// left then is not forgotten.
#[test]
fn a_chain_of_equal_modules() {
    let other = "class Cart:\n    total = 1\n";
    check(&[
        ("src/prices.py", other),
        ("src/shop.py", other),
        ("src/basket.py", other),
        ("src/orders.py", other),
        ("tests/conftest.py", ""),
        (
            "tests/prices.py",
            "class Cart:\n    total = 1  # is:Cart/total\n",
        ),
        ("tests/unit/conftest.py", ""),
        (
            "tests/unit/shop.py",
            "from prices import Cart\n\ndef build(): return Cart()\n",
        ),
        (
            "tests/unit/deep/basket.py",
            "from shop import build\n\ndef make(): return build()\n",
        ),
        ("tests/unit/deep/conftest.py", ""),
        (
            "tests/unit/deep/more/orders.py",
            "from basket import make\n\ndef order(): return make()\n",
        ),
        (
            "tests/unit/deep/more/helpers.py",
            "from orders import order\n\ncart = order()\n",
        ),
        (
            "tests/unit/deep/more/test_a.py",
            "from helpers import cart\n\ncart.total  # open:Cart/total\n",
        ),
    ]);
}

/// Without the installed packages `ty` takes the package near the file for the one that it wants to import.
#[test]
fn a_package_with_the_name_of_an_installed_one() {
    let files = [
        ("lib/pyproject.toml", "[project]\nname = 'lib'\n"),
        (
            "lib/src/far/grpc/__init__.py",
            "def connect(): ...  # is:connect\n",
        ),
        (
            "lib/src/far/grpc/a.py",
            "from grpc import connect\n\nconnect()\n",
        ),
        (
            "lib/src/far/grpc/b.py",
            "from far.grpc import connect  # use:connect\n\nconnect()  # use:connect\n",
        ),
        (
            "lib/tests/test_a.py",
            "from far.grpc.a import connect\n\nconnect()\n",
        ),
    ];
    let project = Project::new(&files);
    environment(
        &project,
        ".venv",
        "grpc/__init__.py",
        "def connect(): ...\n",
    );
    check_in(&project, &files);
}

/// The hook of setuptools names every folder without an `__init__.py` as well, here the one with the pictures. The package
/// around it is no place where modules are searched, and its `io` hides nothing.
#[test]
fn a_linked_package_with_a_plain_folder() {
    let files = [
        ("pyproject.toml", "[project]\nname = 'shop'\n"),
        ("shop/__init__.py", ""),
        (
            "shop/cart.py",
            "import io\n\ndef total(): return io.StringIO()  # is:total\n",
        ),
        ("shop/io.py", "def save(): ...\n"),
        ("shop/pictures/logo.txt", ""),
        (
            "main.py",
            "from shop.cart import total  # use:total\n\ntotal()  # use:total\n",
        ),
    ];
    let project = Project::new(&files);
    let folder = |path: &str| project.root().path().join(path).display().to_string();
    let hook = format!(
        "MAPPING: dict[str, str] = {{'shop': {:?}}}\n\
         NAMESPACES: dict[str, list[str]] = {{'shop.pictures': [{:?}]}}\n",
        folder("shop"),
        folder("shop/pictures"),
    );
    environment(&project, ".venv", "__editable___shop_1_0_finder.py", &hook);
    check_in(&project, &files);
}

/// Another import has loaded the module, and so the package has it.
#[test]
fn modules_by_their_whole_names() {
    check(&[
        ("src/shop/__init__.py", ""),
        (
            "src/shop/cart.py",
            "class Cart:  # is:Cart\n    total = 1  # is:Cart/total\n",
        ),
        ("src/shop/order.py", "def size(): ...  # is:size\n"),
        ("src/shop/deep/__init__.py", "from .near import close\n"),
        ("src/shop/deep/near.py", "def close(): ...\n"),
        ("src/shop/deep/far.py", "def close(): ...  # is:close\n"),
        ("plain/near.py", ""),
        ("plain/far.py", "def close(): ...  # is:close@plain\n"),
        (
            "main.py",
            r"
import plain.near
import shop.order
import shop.deep as other
from shop import cart, deep as third
from shop.order import size  # use:size

shop.cart.Cart().total  # use:Cart use:Cart/total
shop.deep.far.close()  # use:close
other.far.close()  # use:close
third.far.close()  # use:close
plain.far.close()  # use:close@plain

def check():
    one = shop.cart.Cart()  # use:Cart
    return one.total  # use:Cart/total

class Held:
    cart = shop.cart.Cart()  # use:Cart
    Cart = shop.cart.Cart  # use:Cart
    total = Cart.total  # use:Cart/total
    size = size  # use:size
    more = cart.size

def given(shop):
    shop.cart.Cart()  # open:Cart

def local():
    shop = load()
    shop.cart.Cart()  # open:Cart
",
        ),
    ]);
}

/// `ty` gets a file in other words where a module holds the function itself, and where the program never comes to a place. What
/// it has got for the modules of the file stays there.
#[test]
fn modules_by_their_whole_names_in_other_words() {
    check(&[
        ("shop/__init__.py", ""),
        ("shop/cart.py", "def total(): ...  # is:total\n"),
        (
            "shop/held.py",
            "from shop.cart import total as own  # use:total\n\ntotal = own  # use:total\n",
        ),
        (
            "main.py",
            "import shop\n\nshop.held.total()\nshop.cart.total()  # use:total\n",
        ),
        (
            "late.py",
            "import shop\n\ndef check():\n    raise ValueError\n    shop.cart.total()  # use:total\n",
        ),
    ]);
}

/// The module `cart` is no use of the function, also where `ty` ends at the import that has loaded the module.
#[test]
fn a_module_that_its_package_loads() {
    check(&[
        ("shop/__init__.py", "from .cart import Cart  # use:Cart\n"),
        ("shop/cart.py", "class Cart: ...  # is:Cart\n"),
        ("shop/price.py", "def cart(): ...  # is:cart\n"),
        (
            "main.py",
            "from shop import cart\nimport shop\n\ncart.Cart()  # use:Cart\nshop.cart.Cart()  # use:Cart\n",
        ),
    ]);
}

/// Only `ty` knows from which folder the name of a package counts that an import names by dots. And the last line can go on
/// where the file ends.
#[test]
fn modules_of_packages_behind_dots() {
    for folder in ["", "src/", "libs/one/", "my-app/", "lambda/", "my-app/src/"] {
        let path = |name: &str| format!("{folder}shop/{name}");
        check(&[
            (&path("__init__.py"), ""),
            (&path("goods/__init__.py"), ""),
            (&path("goods/apple.py"), "class Apple: ...  # is:Apple\n"),
            (
                &path("main.py"),
                "from . import goods\nfrom .goods.apple import Apple as other  # use:Apple\n\n\
                 goods.apple.Apple()  # use:Apple\nlast = 1 \\",
            ),
            (&path("deep/__init__.py"), ""),
            (
                &path("deep/main.py"),
                "from .. import goods as other\n\nother.apple.Apple()  # use:Apple\n",
            ),
        ]);
    }
}

/// Nobody knows which one of two services is meant, whoever imports the module.
#[test]
fn equal_modules_by_their_whole_names() {
    for import in
        ["near", "far"].map(|name| format!("import plain.{name}\n\nplain.far.close()  # "))
    {
        check(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/src/plain/near.py", ""),
            ("a/src/plain/far.py", "def close(): ...  # is:close@a\n"),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/src/plain/far.py", "def close(): ...  # is:close@b\n"),
            ("a/src/main.py", &format!("{import}use:close@a\n")),
            ("b/src/main.py", &format!("{import}use:close@b\n")),
            ("main.py", &format!("{import}open:close@a open:close@b\n")),
        ]);
    }
}

/// The package makes something else of the name, or can do so. In the last ones the name stays that of the module.
#[test]
fn a_module_whose_name_is_taken() {
    for (package, mark) in [
        ("cart = load()", "open"),
        ("from .prices import cart", "open"),
        ("from .prices import *", "open"),
        ("from . import prices as cart", "open"),
        ("import prices as cart", "open"),
        ("import cart", "open"),
        ("import cart.prices", "open"),
        ("def __getattr__(name): return load(name)", "open"),
        ("from .prices import __getattr__", "open"),
        ("from . import cart", "use"),
        ("from . import cart as cart", "use"),
        ("from shop import cart", "use"),
        ("import shop.cart as cart", "use"),
        ("from .cart import size as other", "use"),
        ("from .prices import cart as other", "use"),
    ] {
        let main = format!("import shop\n\nshop.cart.Cart()  # {mark}:Cart\n");
        // This one takes from the package what that makes of the name.
        let other = format!("from shop import cart\n\ncart.goods.Apple()  # {mark}:Apple\n");
        check(&[
            ("shop/__init__.py", package),
            ("shop/prices.py", "cart = load()\n"),
            (
                "shop/cart/__init__.py",
                "size = 1\nclass Cart: ...  # is:Cart\n",
            ),
            ("shop/cart/goods.py", "class Apple: ...  # is:Apple\n"),
            ("main.py", &main),
            ("other.py", &other),
        ]);
    }
}

/// `ty` gives a module no declaration, only a type.
#[test]
fn a_module_with_the_name_of_an_attribute() {
    check(&[
        ("shop/__init__.py", ""),
        ("shop/cart.py", "class Cart: ...\n"),
        (
            "main.py",
            "import shop.cart\n\nclass Shop:\n    cart = 1  # is:Shop/cart\n\nshop.cart.Cart()\n",
        ),
    ]);
}

/// For `ty` the name `routes` is nothing in this circle, but it knows which module it means.
#[test]
fn modules_that_import_everything_from_each_other() {
    check(&[
        ("tests/__init__.py", ""),
        ("tests/utils/__init__.py", "from .login import *\n"),
        (
            "tests/utils/login.py",
            "from tests.utils import routes\n\ndef login():\n    return routes.users  # use:users\n",
        ),
        (
            "tests/utils/routes/__init__.py",
            "users = 1  # is:users\ndef one(name): ...  # is:one\n",
        ),
        (
            "tests/test_a.py",
            r"
from tests.utils import routes

def test_a():
    routes.users  # use:users
    routes.one('a')  # use:one
    routes.one('b')  # use:one
",
        ),
        ("tests/other.py", "def open(): ...  # is:open\n"),
        (
            "tests/test_b.py",
            "from tests.utils import routes\n\nroutes.open()  # open:open\n",
        ),
    ]);
}

/// `ty` takes an attribute for either value when a class and one above it both set it.
#[test]
fn attributes_that_two_classes_set() {
    check(&[
        (
            "shop.py",
            r"
class Cart:
    total = 1  # is:Cart/total use:Order/total use:Small/total

class Order(Cart):
    total = 2  # is:Order/total use:Cart/total

class Small(Cart):
    total = 4  # is:Small/total use:Cart/total

class Other:
    total = 3  # is:Other/total

class Base:
    def __init__(self):
        self.kind = Cart
        self.cart = self.kind()
        self.plain = Cart()
        self.same = Cart()

    def first(self):
        return self.cart.total + self.plain.total  # use:Cart/total use:Order/total use:Small/total

class Between(Base):
    def between(self):
        return self.cart.total  # use:Cart/total use:Order/total use:Small/total

class More(Base):
    def __init__(self):
        self.plain = Other()
",
        ),
        (
            "main.py",
            r"
import shop
from shop import Between, More

class Sub(Between, More):
    def __init__(self):
        self.kind = shop.Order
        self.cart = self.kind()

    def run(self):
        cart = self.kind()
        self.cart.total + cart.total  # use:Order/total use:Cart/total
        self.same.total  # use:Cart/total use:Order/total use:Small/total
        self.plain.total  # use:Other/total

class Last(Sub):
    def run(self):
        def inner():
            return self.cart.total  # use:Order/total use:Cart/total
        return inner

class Late(Between):
    def change(self):
        self.cart = shop.Other()

    def run(self):
        self.cart.total  # use:Cart/total use:Order/total use:Small/total use:Other/total

class Maybe(Between):
    def __init__(self, flag: bool):
        super().__init__()
        if flag:
            self.cart = shop.Other()

    def run(self):
        self.cart.total  # use:Cart/total use:Order/total use:Small/total use:Other/total

class Deferred(Between):
    def __init__(self):
        super().__init__()
        def reset():
            self.cart = shop.Other()

    def run(self):
        self.cart.total  # use:Cart/total use:Order/total use:Small/total

class Nested(Between):
    class Inner:
        def __init__(self):
            self.cart = shop.Other()

    def run(self):
        self.cart.total  # use:Cart/total use:Order/total use:Small/total

class Alone:
    def run(self, cart: shop.Cart):
        return cart.total  # use:Cart/total use:Order/total use:Small/total
",
        ),
    ]);
}

/// These functions do not say what they give, and behind their decorators `ty` does not know it.
#[test]
fn values_behind_decorators_of_python() {
    check(&[
        (
            "shop.py",
            r#"
import contextlib
import functools
from contextlib import asynccontextmanager
from functools import cached_property, lru_cache

class Cart:
    total = 1  # is:Cart/total

    def refill(self, size): ...  # is:size

class Other:
    total = 2  # is:Other/total

class Shop:
    @cached_property
    def cart(self):
        return Cart()

    @contextlib.contextmanager
    def held(self, size=1):  # is:size@held
        try:
            yield Cart()
        finally:
            self.cart.total  # use:Cart/total

    @functools.cache
    def kept(self):
        return Cart()

    @cached_property
    def told(self) -> "Other":
        return Other()

    @property
    def near(self) -> "Cart": ...

    @near.setter
    def near(self, cart) -> "Shop": ...

@lru_cache(
    maxsize=Cart().total,  # use:Cart/total
)
def made():
    return Cart()

@asynccontextmanager
async def ahead():
    yield Cart()
"#,
        ),
        (
            "main.py",
            r"
from shop import Shop, ahead, made

class Till:
    def __init__(self):
        self.shop = Shop()

    def run(self, last=1):
        cart = self.shop.cart
        cart.total + self.shop.told.total  # use:Cart/total use:Other/total
        self.shop.near.total  # use:Cart/total
        with self.shop.held(
            size=1,  # use:size@held
        ) as other: other.total  # use:Cart/total
        with self.shop.held(cart.total) as (one): one.refill(size=2)  # use:Cart/total use:size
        return self.shop.kept().total + made().total  # use:Cart/total

async def run():
    async with ahead() as cart:
        with Shop().held() as other:
            cart.total + other.total  # use:Cart/total
",
        ),
    ]);
}

/// Decorators that only have such a name can make anything of a function.
#[test]
fn values_behind_other_decorators() {
    check(&[
        (
            "shop.py",
            r#"
import functools
from contextlib import contextmanager

class Cart:
    total = 1  # is:Cart/total

def cache(function):
    return functools.partial(function)

@cache
def made():
    return Cart()

class Held:
    total = 2

    def __enter__(self) -> "Held": ...
    def __exit__(self, *all): ...

def held():
    return Held()

@functools.wraps(held)
@contextmanager
def other():
    yield Cart()
"#,
        ),
        (
            "main.py",
            r"
from shop import held, made, other

made().total  # open:Cart/total
with held() as cart:
    cart.total
with other() as cart, held() as more:
    cart.total  # open:Cart/total
",
        ),
    ]);
}

/// Without a call `ty` knows nothing of what stands behind `super()`.
#[test]
fn members_of_the_classes_above() {
    check(&[
        (
            "base.py",
            r"
from functools import cached_property

class Base:
    size = 1  # is:Base/size use:Cart/size

    @property
    def total(self): ...  # is:Base/total

    @cached_property
    def kept(self): ...  # is:Base/kept
",
        ),
        (
            "main.py",
            r"
import base
from base import Base

class Mixed:
    size = 2  # use:Cart/size

class Cart(Base, Mixed):
    size = 3  # is:Cart/size use:Base/size

    @property
    def total(self):  # use:Base/total
        return super().total + super(Cart, self).total  # use:Base/total

    def more(self, obj):
        return super().size, super().kept, obj.super().size  # use:Base/size use:Base/kept open:Base/size open:Cart/size

class Other(Mixed, base.Base):
    def more(self):
        return super().size

class Last(Cart):
    def more(self):
        first = super().size  # use:Cart/size use:Base/size
        return super(Cart, self).size  # open:Base/size open:Cart/size

def made():
    class Base:
        size = 4

    class Near(Base):
        def more(self):
            return super().size  # open:Base/size open:Cart/size
",
        ),
    ]);
}

/// The tests of a package have its name, and import it.
#[test]
fn tests_with_the_name_of_their_package() {
    check(&[
        ("pyproject.toml", "[project]\nname = 'shop'\n"),
        (
            "src/shop/__init__.py",
            "from .cart import Cart  # use:Cart\n",
        ),
        (
            "src/shop/cart.py",
            "class Cart:  # is:Cart\n    total = 1  # is:Cart/total\n",
        ),
        ("tests/shop/__init__.py", ""),
        (
            "tests/shop/test_cart.py",
            r"
import shop
from shop.cart import Cart as C  # use:Cart

C().total  # use:Cart use:Cart/total
shop.Cart().total  # use:Cart use:Cart/total
",
        ),
    ]);
}

#[test]
fn a_module_with_a_stub() {
    for stub in ["cart.pyi", "cart-stubs/__init__.pyi"] {
        check(&[
            (
                "cart.py",
                "class Cart:  # is:Cart@code\n    total = 0  # is:Cart/total@code\n    def close(self): ...  # is:Cart/close@code\n",
            ),
            (
                stub,
                "class Cart:\n    total: int  # use:Cart/total@code\n    def close(self) -> Cart: ...  # use:Cart@code use:Cart/close@code\n",
            ),
            (
                "app.py",
                "from cart import Cart  # use:Cart@code\n\nCart(total=1).close()  # use:Cart@code use:Cart/total@code use:Cart/close@code\n",
            ),
        ]);
    }
}

/// `ty` takes the first parameter of every method for the object.
#[test]
fn a_static_method_declares_nothing() {
    check(&[(
        "a.py",
        r"
class Config:
    total = 0  # is:Config/total

class Base:
    def __init__(self):
        self.total = 1  # is:Base/total

class App(Base):
    @staticmethod
    def patch(config: Config):
        config.total = 2  # use:Config/total

def f(app: App):
    app.total  # use:Base/total
",
    )]);
}

#[test]
fn an_attribute_that_a_subclass_sets() {
    check(&[
        (
            "a.py",
            r"
class Base:
    def __init__(self):
        self.total = 1  # is:Base/total use:Own/total

class Sub(Base):
    def reset(self):
        self.total = 0  # use:Base/total use:Own/total

class Own(Base):
    total = 5  # is:Own/total use:Base/total
    def reset(self):
        self.total = 0  # use:Own/total use:Base/total

class Under(Own):
    def reset(self):
        self.total = 0  # use:Own/total use:Base/total

class Far:
    def reset(self):
        self.total = 0
",
        ),
        (
            "b.py",
            r"
from a import Base, Far, Own, Sub

class Third(Sub):
    def show(self):
        for self.total in range(3): ...  # use:Base/total use:Own/total

def f(sub: Sub, third: Third, own: Own, far: Far, both: Base | Far):
    sub.total  # use:Base/total use:Own/total
    third.total  # use:Base/total use:Own/total
    own.total  # use:Own/total use:Base/total
    far.total
    both.total  # use:Base/total use:Own/total
",
        ),
    ]);
}

/// `ty` does not say what such a class is made from, or names one of several.
#[test]
fn a_class_with_unclear_bases() {
    check(&[
        (
            "a.py",
            r"
class Base:
    def __init__(self):
        self.total = 1  # is:Base/total

class Own(Base):
    total = 5  # use:Base/total

class Far:
    total = 2
",
        ),
        (
            "b.py",
            r"
from a import Base, Far, Own
from strange import Strange
try:
    from strange import Other
except ImportError:
    Other = object
try:
    from strange import Same
except ImportError:
    from a import Base as Same

def new() -> bool: ...

if Base:
    class Checked(Base):
        def reset(self):
            self.total = 0  # use:Base/total
else:
    class Checked(Far):
        def reset(self):
            self.total = 0

Both = Own if new() else Base
class One(Both, metaclass=new(Base)):
    def reset(self):
        self.total = 0  # use:Base/total

class Two(Same):
    def reset(self):
        self.total = 0  # use:Base/total

def make(base: type):
    class Made(base):
        def reset(self):
            self.total = 0  # open:Base/total
    return Made

BASES = {'one': Base}
class Listed(BASES['one']):
    def reset(self):
        self.total = 0  # use:Base/total

class Three(make(Base)):
    @checks('total')  # open:Base/total
    def reset(self):
        self.total = 0  # open:Base/total

class Under(Three):
    def reset(self):
        self.total = 0  # open:Base/total

class Hidden(make(Base)):
    total = 3
    def reset(self):
        self.total = 0

class Outside(Strange, Other, object):
    @checks('total')
    def reset(self):
        self.total = 0

def f(one: One, two: Two, three: Three, under: Under, hidden: Hidden, outside: Outside):
    one.total  # use:Base/total
    two.total  # use:Base/total
    three.total  # open:Base/total
    under.total  # open:Base/total
    hidden.total
    outside.total
",
        ),
    ]);
}

/// A class with a constructor of its own gives what `partial` keeps for it to that, and not to its attributes.
#[test]
fn arguments_that_are_kept_for_a_class() {
    check(&[(
        "shop.py",
        r"
from functools import partial

class Cart:
    def __init__(self, total, **more):  # is:total
        self.total = total  # is:Cart/total use:total
        self.size = more  # is:Cart/size

class Order(Cart):
    def refill(self, total):
        return partial(self.refill, total=1)

    @classmethod
    def later(cls, loose):
        partial(loose.refill, total=1)  # open:total open:Cart/total
        return partial(cls, total=1)  # open:total

partial(Cart, total=1, size=2)  # open:total open:Cart/size
partial(Order, total=1)  # open:total

def variadic(*total, **size): ...

partial(variadic, total=1, size=2)  # open:total open:Cart/total open:Cart/size
",
    )]);
}

/// The type of the value tells whose member a text means.
#[test]
fn members_in_texts() {
    check(&[(
        "shop.py",
        r"
from dataclasses import dataclass, replace
from enum import Enum
from functools import partial
from operator import attrgetter
from typing import TypedDict
from unittest.mock import patch

@dataclass
class Cart:
    total: int = 0  # is:Cart/total

    @checks('total')  # open:Cart/total
    def set(self):
        super().__setattr__('total', 1)  # open:Cart/total
        self.__dict__['total']  # open:Cart/total
        self.__dict__.pop('total')  # open:Cart/total
        assert False
        object.__setattr__(self, 'total', 1)  # use:Cart/total

class Big(Cart):
    @checks('total')  # open:Cart/total
    @classmethod
    def set(cls):
        getattr(cls, 'total')  # use:Cart/total

class Own(Cart):
    total: int = 1  # use:Cart/total

    @checks('total')  # open:Cart/total
    @patch.object(Cart, 'total')  # use:Cart/total
    def set(self):
        getattr(self, 'total')  # use:Cart/total
        assert False
        getattr(self, 'total')  # use:Cart/total

@checks('total')
def set(): ...

class Far:
    total = 1

class Mixin:
    def set(self):
        getattr(self, 'total')  # open:Cart/total

class Row(TypedDict):
    total: int  # is:Row/total

class Colour(Enum):
    RED = 1  # is:Colour/RED

def f(cart: Cart, big: Big, own: Own, far: Far, row: Row, loose):
    replace(cart, total=1)  # use:Cart/total
    replace(far, total=1)
    replace(loose, total=1)  # open:Cart/total open:Row/total
    partial(Cart, total=1)  # use:Cart/total
    getattr(cart, 'total')  # use:Cart/total
    getattr(big, 'total')  # use:Cart/total
    getattr(own, 'total')  # use:Cart/total
    getattr(far, 'total')
    getattr(loose, 'total', None)  # open:Cart/total
    attrgetter('total')  # open:Cart/total
    attrgetter('cart.total')  # open:Cart/total
    patch.object(cart, 'total')  # use:Cart/total
    patch('shop.Cart.total')  # use:Cart/total
    patch('shop.Far.total')
    row['total']  # use:Row/total
    row.get('total')  # use:Row/total
    loose['total']  # open:Row/total
    loose()['total']  # open:Row/total
    {'total': 1}  # open:Row/total
    Colour['RED']  # use:Colour/RED
    'total', cart['total']
",
    )]);
}

/// What does an argument mean whose name no parameter has? For a class it is the member with this name, unless
/// somebody has written what the class does with it. For everything else nobody knows.
#[test]
fn arguments_that_no_parameter_has() {
    let orm = r"
class Model:
    def __init__(self, **values): ...

class Query:
    def filter(self, **values): ...
    def limit(self, total): ...

def get(kind, **values): ...
";
    let files = [
        (
            "shop.py",
            r"
from orm import Model

class Cart(Model):
    total: int = 0  # is:Cart/total use:Own/total

    @classmethod
    def new(cls):
        return cls(total=1)  # use:Cart/total use:Own/total

class Big(Cart): ...

class Own(Cart):
    total: int = 1  # is:Own/total use:Cart/total

class Both(Big, Own): ...

class Written(Cart):
    def __init__(self, **values): ...

class Far(Model):
    total: int = 0

class Loose(Model): ...

def make(**values): ...

def given(total): ...
",
        ),
        (
            "app.py",
            r"
import shop
from orm import Model, Query, get
from shop import Big, Both, Cart, Far, Loose, Own, Written, given, make

Cart(total=1)  # use:Cart/total
Big(total=1)  # use:Cart/total
shop.Big(total=1)  # use:Cart/total
Own(total=1)  # use:Own/total use:Cart/total
Both(total=1)  # use:Own/total use:Cart/total
Far(total=1)
Written(total=1)  # open:Cart/total open:Own/total
Loose(total=1)  # open:Cart/total open:Own/total
Model(total=1)  # open:Cart/total open:Own/total
get(Cart, total=1)  # open:Cart/total open:Own/total
make(total=1)  # open:Cart/total open:Own/total
given(total=1)

def f(query: Query, loose):
    query.filter(total=1)  # open:Cart/total open:Own/total
    query.limit(total=1)
    loose.filter(total=1)  # open:Cart/total open:Own/total
    match loose:
        case Cart(total=1): ...  # use:Cart/total use:Own/total
        case [Big(total=1), *_]: ...  # use:Cart/total use:Own/total
        case Written(total=1): ...  # use:Cart/total use:Own/total
        case Far(total=1) | Model(total=1): ...
        case _ if make(total=1): ...  # open:Cart/total open:Own/total
",
        ),
    ];
    let project = Project::new(&files);
    environment(&project, ".venv", "orm.py", orm);
    check_in(&project, &files);
}

/// A parameter, and other things that have its name.
#[test]
fn a_parameter() {
    check(&[
        (
            "a.py",
            r"
import asyncio
from functools import partial
from typing import overload

total = 0  # is:total@module

def make(total):  # is:total@make
    print(total)  # use:total@make

def other(total): ...

class Cart:
    total = 1

@get('/carts/{size}')  # open:size
def read(size): ...  # is:size

make(total=1)  # use:total@make
make(total)  # use:total@module
other(total=1)
partial(make, total=1)  # use:total@make
asyncio.to_thread(make, total=1)  # open:total@make open:total@add open:total@half

def f(cart):
    cart.total  # open:total@module
    match cart:
        case Cart(total=1): ...

@overload
def add(total: int) -> int: ...
@overload
def add(total: str, more: int) -> str: ...
def add(total, more=1):  # is:total@add
    return total  # use:total@add
",
        ),
        (
            "b.py",
            "from a import add, total  # use:total@module\n\nadd(total=total)  # use:total@add use:total@module\n",
        ),
        ("c.py", "def half(total): ...  # is:total@half\n"),
        ("c.pyi", "def half(total: int) -> int: ...\n"),
        (
            "d.py",
            "from c import half\n\nhalf(total=1)  # use:total@half\n",
        ),
    ]);
}

/// In brackets a name can be another one than around them, and in a loop it is the same.
#[test]
fn the_variable_of_a_loop() {
    check(&[
        (
            "a.py",
            r"
total = 0  # is:total@module use:total@loop
for total in range(3):  # is:total@loop use:total@module
    print(total)  # use:total@module use:total@loop

made = [
    total  # use:total@made
    for total in range(3)  # is:total@made
]
",
        ),
        (
            "b.py",
            "from a import total  # use:total@module use:total@loop\n",
        ),
    ]);
}

#[test]
fn modules_in_texts() {
    check(&[
        (
            "shop/engine.py",
            "def ignite(): ...  # is:ignite\nclass Motor:\n    ignite = 1\n",
        ),
        (
            "shop/__init__.py",
            "from .engine import *\n\n__all__ = ['ignite']  # use:ignite\n",
        ),
        (
            "far.py",
            "from far_away import ignite\n\n__all__ = ['ignite']\n",
        ),
        (
            "lost.py",
            "from .gone import *\n\n__all__ = ['ignite']  # open:ignite\n",
        ),
        (
            "late.py",
            "__all__ = ['ignite']  # open:ignite\n\ndef __getattr__(name): ...\n",
        ),
        ("own.py", "__all__ = ['ignite']\n\ndef ignite(): ...\n"),
        (
            "test_a.py",
            r"
from shop import engine

def test(monkeypatch, motor: engine.Motor):
    monkeypatch.setattr('shop.engine.ignite', None)  # use:ignite
    monkeypatch.setattr('shop.ignite', None)  # use:ignite
    monkeypatch.setattr('other.ignite', None)
    monkeypatch.setattr(engine, 'ignite', None)  # use:ignite
    monkeypatch.setattr(motor, 'ignite', None)
    'ignite'
",
        ),
        (
            "lazy.py",
            r"
class Lazy:
    def __init__(self, module: str): ...
    def __getattr__(self, name: str) -> int: ...

Lazy('shop.engine').ignite  # open:ignite
",
        ),
    ]);
}

/// Once they are installed, the modules have more in front than here, and `ty` cannot follow that.
#[test]
fn modules_with_another_path_than_their_import() {
    let cart =
        "def make(): ...  # is:make\n\nclass Cart:  # is:Cart\n    total = 1  # is:Cart/total\n";
    let app = r"
from all.our.plugins.cart import Cart, make as made  # open:Cart open:make
from all.our.plugins import cart
from all.other import Cart as Other

made()  # open:make
cart.make()  # open:make
Cart().total  # open:Cart open:Cart/total
cart.Cart.total  # open:Cart open:Cart/total
Other.total
";
    check(&[("plugins/cart.py", cart), ("plugins/app.py", app)]);
}

/// Here nothing else than a text says that these files have something to do with the question.
#[test]
fn files_with_the_name_in_a_text_only() {
    check(&[
        (
            "shop/order.py",
            r"
from enum import Enum

class Order:  # is:Order
    class Status(Enum):  # is:Order/Status
        OPEN = 1  # is:Order/Status/OPEN

    status: 'Status'  # use:Order/Status
    def close(self): ...  # is:Order/close
",
        ),
        ("shop/__init__.py", ""),
        (
            "a.py",
            "import shop.order as o\n\none: 'o.Order'  # use:Order\n",
        ),
        (
            "b.py",
            "import shop.order as o\n\none: 'o.Order.Status'  # use:Order use:Order/Status\n",
        ),
        (
            "c.py",
            r"
from typing import Literal
import shop.order as o

one: 'Literal[o.Order.Status.OPEN]'  # use:Order use:Order/Status use:Order/Status/OPEN
",
        ),
        (
            "d.py",
            r"
from gone import Mapped
import shop.order as o

one: Mapped['o.Order']  # open:Order
two: Mapped['list[o.Order.Status]']  # open:Order open:Order/Status
",
        ),
        (
            "e.py",
            r"
from unittest.mock import patch

@patch('shop.order.Order')  # use:Order
def test_a(): ...

@patch('shop.order.Order.close')  # use:Order use:Order/close
def test_b(): ...
",
        ),
        ("f.py", "print('o.Order', 'Order', 'an Order')\n"),
    ]);
}

/// With its packages hidden or missing `ty` does not know that these texts are types.
#[test]
fn types_in_texts() {
    check(&[
        ("cart.py", "class Cart: ...  # is:Cart\n"),
        (
            "a.py",
            r"
from __future__ import annotations
from typing import TYPE_CHECKING, Optional
from gone import Mapped

if TYPE_CHECKING:
    from cart import Cart  # use:Cart

one: Optional['Cart']  # use:Cart
two: 'dict[str, Cart]'  # use:Cart
three = Mapped['Cart']  # open:Cart
carts = {}
carts['Cart'], carts['/Cart'], carts['a Cart here']
",
        ),
    ]);
}

/// An object can be of another class than the one that it is declared with: of any below that.
#[test]
fn values_of_a_class_above() {
    check(&[(
        "a.py",
        r"
from collections.abc import Mapping
from typing import Any, Protocol, TypedDict

class Base:
    size = 1

class Cart(Base):
    total = 1  # is:Cart/total

class Other(Base):
    total = 1

class Sized(Protocol):
    size: int

class Proxy:
    def __getattr__(self, name: str) -> int: ...

class Row(TypedDict):
    price: int  # is:Row/price

def f(base: Base, kind: type[Base], sized: Sized, error: Exception, other: Other, proxy: Proxy):
    base.total  # open:Cart/total
    getattr(base, 'total')  # open:Cart/total
    getattr(kind, 'total')  # open:Cart/total
    getattr(sized, 'total')  # open:Cart/total
    getattr(error, 'total')  # open:Cart/total
    getattr(other, 'total')
    proxy.total  # open:Cart/total
    getattr(proxy, 'total')  # open:Cart/total

def g(row: dict[str, Any], view: Mapping[str, Any], proxy: Proxy):
    row['price'], row.get('price'), proxy['price']
    view['price']  # open:Row/price
    view.get('price')  # open:Row/price
",
    )]);
}

#[test]
fn values_without_a_type() {
    check(&[(
        "a.py",
        r"
from typing import Any, Generic, TypeVar, final

T = TypeVar('T')

class Cart:
    total = 1  # is:Cart/total

@final
class Box(Generic[T]):
    size: int  # is:Box/size

class Shop:
    def __init__(self, cart):
        self.cart: Cart = cart

    def show(self, box: Box[int], any: Any, loose):
        self.cart.total  # use:Cart/total
        box.size  # use:Box/size
        any.total  # open:Cart/total
        loose.total  # open:Cart/total

def late(cart: Cart):
    assert cart is None
    cart.total  # use:Cart/total

class Far(Unknown): ...  # noqa

def far(far: Far):
    far.total  # open:Cart/total
    f(total=1)  # open:Cart/total
",
    )]);
}

/// `ty` thinks that the program never comes to these places. It does not see that something ends the loop.
#[test]
fn code_behind_an_endless_loop() {
    check(&[
        ("shop.py", "def refill(): ...  # is:refill\n"),
        (
            "main.py",
            r"
from contextlib import contextmanager
import shop

@contextmanager
def ignoring(error):
    try:
        yield
    except error:
        pass

def sell(stock):
    with ignoring(IndexError):
        while True:
            stock.pop()
    shop.refill()  # use:refill

def wait(stock):
    while 1:
        stock.pop()
    shop.refill()  # use:refill
",
        ),
    ]);
}

/// Whoever gives the function another name does not change that of a variable which holds it. From a call `ty` leads to both.
#[test]
fn calls_of_a_variable_with_the_same_name() {
    check(&[
        (
            "shop.py",
            "def total(*more): ...  # is:total\n\nclass Cart:\n    def total(self): ...  # is:Cart/total\n",
        ),
        (
            "main.py",
            r"
import shop

def check():
    total = shop.total  # use:total
    def counted():
        return total()
    return total(total(1)), counted

def given(total=shop.total):  # use:total
    return total(), [
        total()
        for total in (shop.total,)  # use:total
    ]

class Other:
    def __init__(self, cart: shop.Cart):
        self.total = cart.total  # use:Cart/total
        self.close = shop.total  # use:total

    def all(self):
        return self.total(), self.close()

class Next:
    def __init__(self, cart: shop.Cart):
        self.cart = cart

    @property
    def total(self):
        return self.cart.total  # use:Cart/total

def close(one: Next):
    one.total()

shop.Cart().total()  # use:Cart/total
shop.total()  # use:total
",
        ),
        (
            "held.py",
            "import shop\n\ntotal = shop.total  # use:total\ntotal()\n",
        ),
        ("app.py", "from held import total\n\ntotal()\n"),
        ("star.py", "from held import *\n\ntotal()\n"),
        ("module.py", "import held\n\nheld.total()\n"),
        (
            "renamed.py",
            r"
from shop import total as amount  # use:total

amount()  # use:total

def given(amount=amount):  # use:total
    amount()
",
        ),
        // It can be the function itself as well, and then a new name for it changes all of these.
        (
            "late.py",
            r"
try:
    from shop import total  # use:total
except ImportError:
    total = None  # use:total

total()  # use:total
",
        ),
    ]);
}

/// pytest is not installed here.
#[test]
fn fixtures() {
    check(&[
        (
            "tests/conftest.py",
            r"
import pytest
import pytest_asyncio

@pytest.fixture
def cart(): ...  # is:cart@all

@pytest.fixture(name='shop')
def _shop(cart): ...  # is:_shop use:cart@all

@pytest_asyncio.fixture()
async def late(cart, shop):  # is:late use:cart@all use:_shop
    return cart  # use:cart@all
",
        ),
        (
            "tests/test_a.py",
            r"
import pytest

def test_a(cart: object, shop, late):  # use:cart@all use:_shop use:late
    print(cart)  # use:cart@all

def helper(cart, shop): ...

@pytest.mark.usefixtures('cart')  # use:cart@all
def test_b(request):
    request.getfixturevalue('shop')  # use:_shop

@pytest.mark.parametrize('cart', [1])
def test_c(
    cart,
    shop,  # use:_shop
):
    print(cart)

@pytest.mark.parametrize('size, cart', [(1, 2)], indirect=['cart'])  # open:cart@all
def test_d(size, cart): ...  # use:cart@all

@pytest.mark.parametrize('size', ['cart'])  # open:cart@all
def test_e(size, cart): ...  # use:cart@all

def test_f(cart):  # use:cart@all
    return cart()  # use:cart@all

@pytest.fixture(params=['shop', pytest.param('cart', id='late')])  # open:_shop open:cart@all
def any(request): ...

@pytest.fixture(params=[lf('shop')], scope='cart')  # use:_shop
def lazy(request): ...
",
        ),
        (
            "tests/own/test_b.py",
            r"
import pytest

@pytest.fixture
def cart(cart): ...  # is:cart@own use:cart@all

def test_a(cart): ...  # use:cart@own

class TestAll:
    @pytest.fixture
    def near(self): ...  # is:TestAll/near

    def test_c(self, near):  # use:TestAll/near
        self.near  # use:TestAll/near

    @pytest.mark.usefixtures('near', 'cart')  # use:TestAll/near use:cart@own
    def test_d(self): ...

@pytest.mark.usefixtures('near')  # open:TestAll/near
def test_e(near): ...

@pytest.mark.parametrize('size', ['cart'])  # open:cart@own
def test_f(size): ...
",
        ),
        (
            // Nothing says that this file has tests, but it can.
            "tests/checks.py",
            r"
import pytest

def test_a(cart):  # open:cart@all
    print(cart)  # open:cart@all

@pytest.mark.parametrize('cart', [1])
def test_b(cart): ...

@pytest.mark.parametrize('size', ['cart'])  # open:cart@all
def test_c(size, cart): ...  # open:cart@all

def helper(cart): ...
",
        ),
        (
            "elsewhere/checks.py",
            "def test_a(cart): ...\n@parametrize('size', ['cart'])\ndef test_b(size): ...\n",
        ),
    ]);
}

#[test]
fn a_fixture_whose_name_nobody_can_read() {
    let project = Project::new(&[(
        "conftest.py",
        "import pytest\nNAME = 'cart'\n@pytest.fixture(name=NAME)\ndef make(): ...\n",
    )]);
    let (uses, open) = ask(&project, "conftest.py", "make", None);
    assert_eq!(uses, []);
    let [open] = &open[..] else {
        panic!("{open:?}");
    };
    assert_eq!((open.why, open.at.unwrap().line()), (Why::Text, 3));
}

#[test]
fn a_file_with_an_open_bracket() {
    let project = Project::new(&[
        ("a.py", "def total(): ...\n"),
        ("b.py", "from a import total\nprint(total()\nx = 1\n"),
    ]);
    let (uses, open) = ask(&project, "a.py", "total", None);
    assert_eq!(uses.len(), 2);
    assert_eq!(open.len(), 1);
    assert_eq!(
        (open[0].path.as_str(), open[0].at, open[0].why),
        ("b.py", None, Why::Syntax)
    );
}

#[test]
fn places_and_kinds() {
    let project = Project::new(&[
        (
            "a.py",
            "def größe(total, *, größe=1): ...\n__all__ = ['größe']\n",
        ),
        (
            "b.py",
            "from a import größe as g, größe\n'🚀é'; größe(total=1, größe=g)\n",
        ),
    ]);
    let show = |name, line| {
        let (uses, open) = ask(&project, "a.py", name, line);
        assert_eq!(open, []);
        let uses = uses
            .iter()
            .map(|one| format!("{} {:?}", one.place, one.kind));
        uses.collect::<Vec<_>>()
    };
    assert_eq!(
        show("größe", None),
        [
            "a.py:2:13 Import",
            "b.py:1:15 Import",
            "b.py:1:24 Import",
            "b.py:1:27 Import",
            "b.py:2:7 Call",
            "b.py:2:28 Read",
        ]
    );
}

/// A table is one statement. A question that goes through it once more for each use never ends in time.
#[test]
fn a_table_with_many_uses() {
    let rows = "    Item('7', 7),\n    [Item, 7],\n".repeat(2000);
    let project = Project::new(&[
        ("item.py", "class Item: ...\n"),
        (
            "table.py",
            &format!("from item import Item\nALL = [\n{rows}]\n"),
        ),
        (
            "app.py",
            "from item import Item\nfrom typing import cast\nfirst = cast('Item', ALL[0])\n",
        ),
    ]);
    let (uses, open) = ask(&project, "item.py", "Item", None);
    // The rows, both imports, and the name between quotes.
    assert_eq!((uses.len(), open.len()), (4003, 0));
}

/// The same between quotes. What such a text is has to be read once and not for each name in it.
#[test]
fn a_text_with_many_uses() {
    let rows = "{'name': 'Item'},\n".repeat(16_000);
    let item = format!(
        "class Item: ...\ndef build():\n    Item = 1\n    return Item, \"\"\"{rows}\"\"\"\n"
    );
    let project = Project::new(&[("item.py", &item)]);
    for (line, uses) in [(1, 0), (3, 1)] {
        let (found, open) = ask(&project, "item.py", "Item", Some(line));
        assert_eq!((found.len(), open.len()), (uses, 0));
    }
}

/// The process of a question about many files. In each, one place has a type that `ty` alone knows, and before it stand
/// other lines, for which it needs memory.
#[test]
fn a_question_about_long_types() {
    let Some(work) = work() else {
        return;
    };
    // The limit in MB, how many files there are, how many lines in each, and what stands in these.
    let mut words = work.splitn(4, ' ');
    let [limit, files, lines] = array::from_fn(|_| words.next().unwrap().parse::<u32>().unwrap());
    let line = words.next().unwrap();
    let lines = (0..lines).map(|n| format!("    {}\n", line.replace('N', &n.to_string())));
    let lines = String::from_iter(lines);
    let text = |n| {
        let long = format!("from shop import make\ndef pay():\n    long = '{n:04}' * 1000\n");
        (
            format!("a{n}.py"),
            long + &lines + "    [make()][0].total()\n",
        )
    };
    let texts = Vec::from_iter((0..files).map(text));
    let shop = "class Cart:\n    def total(self): ...\ndef make():\n    return Cart()\n";
    let files = texts
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()));
    let project = Project::new(&Vec::from_iter(files.chain([("shop.py", shop)])));
    let context = project.context_with(Limits {
        memory_mb: limit,
        ..Limits::default()
    });
    context.guard(|refusal| {
        println!("\n{:?}", refusal.reason);
        exit(0);
    });
    let (uses, open) = with_room(|| {
        let answer = answer(&context, "shop.py", "Cart/total", None);
        parts(answer.unwrap())
    });
    let is_much = own_memory_mb() > 200;
    println!("\n{} uses and {} open", uses.len(), open.len());
    println!("more than 200 MB: {is_much}");
}

/// Where a question has less room than all of its places need together, the answer is the same.
#[test]
fn a_question_with_too_little_room() {
    let (many, few) = ("\n240 uses and 0 open\n", "\n4 uses and 0 open\n");
    for (work, answer, needs) in [
        // Every sum has a type with a text of 4 KB in it: 240 MB for all of them.
        ("1000 240 250 long + 'N'", many, "more than 200 MB: true"),
        ("200 240 250 long + 'N'", many, ""),
        // One of these files needs 170 MB, and all of them at the same time more than 500 MB.
        ("400 4 45000 len('N')", few, ""),
    ] {
        let mut question = helper("references::tests::a_question_about_long_types", work);
        let output = question.stderr(Stdio::null()).output().unwrap();
        let all = String::from_utf8(output.stdout).unwrap();
        for said in [answer, needs] {
            assert!(all.contains(said), "{work}: {all}");
        }
    }
}
