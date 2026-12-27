//! Questions about whole files. In the texts `$` stands in front of each use, and `?` in front of each open place. Nothing in
//! Python is written with these two.

use std::collections::BTreeSet;

use oma_code_core::testing::Project;
use oma_code_core::{Open, Place, Position, Use, UseKind};

use crate::references::uses_of_files;
use crate::testing::{environment, parts, path};

/// Two packages with the same files.
const SHOPS: [(&str, &str); 4] = [
    ("shop/__init__.py", ""),
    ("shop/cart.py", "total = 1\nclass Cart: ...\n"),
    ("kiosk/__init__.py", ""),
    ("kiosk/cart.py", "total = 1\nclass Cart: ...\n"),
];

/// Takes the marks out of a text, and says where they were: the uses and the open places.
fn plain(file: &str, text: &str) -> (String, [BTreeSet<Place>; 2]) {
    let (mut code, mut marks) = (String::new(), [BTreeSet::new(), BTreeSet::new()]);
    for (line, number) in text.split_inclusive('\n').zip(1..) {
        let begin = code.len();
        for letter in line.chars() {
            let kind = match letter {
                '$' => 0,
                '?' => 1,
                _ => {
                    code.push(letter);
                    continue;
                }
            };
            let column = u32::try_from(code.len() - begin).unwrap() + 1;
            let at = Position::new(number, column).unwrap();
            marks[kind].insert(Place {
                path: path(file),
                at,
            });
        }
    }
    (code, marks)
}

fn ask(project: &Project, asked: &[&str]) -> (Vec<Use>, Vec<Open>) {
    let asked: Vec<_> = asked.iter().map(|file| path(file)).collect();
    parts(uses_of_files(&project.context(), &asked).unwrap())
}

fn check(asked: &[&str], files: &[(&str, &str)]) {
    check_with(&[], asked, files);
}

/// The same with these files in an environment of the project.
fn check_with(installed: &[(&str, &str)], asked: &[&str], files: &[(&str, &str)]) {
    let texts = files.iter().map(|(file, text)| (*file, plain(file, text)));
    let texts: Vec<_> = texts.collect();
    let project = texts.iter().map(|(file, (code, _))| (*file, &**code));
    let project = Project::new(&project.collect::<Vec<_>>());
    for (file, text) in installed {
        environment(&project, ".venv", file, text);
        // Whoever makes one writes this as well.
        project.write(".venv/.gitignore", "*\n");
    }
    let (uses, open) = ask(&project, asked);
    let places = |of: usize| {
        let marks = texts.iter().flat_map(|(_, (_, marks))| &marks[of]);
        marks.map(Place::to_string).collect::<BTreeSet<_>>()
    };
    let show = || {
        files
            .iter()
            .map(|(file, text)| format!("== {file}\n{text}"))
    };
    let count = uses.len() + open.len();
    let uses: BTreeSet<_> = uses.iter().map(|one| one.place.to_string()).collect();
    assert_eq!(uses, places(0), "uses\n{}", show().collect::<String>());
    let open = open.iter().map(|one| match one.at {
        Some(at) => format!("{}:{at}", one.path),
        None => one.path.to_string(),
    });
    let open: BTreeSet<_> = open.collect();
    assert_eq!(open, places(1), "open\n{}", show().collect::<String>());
    // None of them twice.
    assert_eq!(uses.union(&open).count(), count, "{uses:?} {open:?}");
}

/// Each form once for the asked file, and once for the one with the same name in the other package.
#[test]
fn every_form_of_an_import() {
    let forms = [
        "import shop.$cart\nshop.$cart.total\n",
        "import shop.$cart as $kart\n$kart.total\n",
        "import shop\nshop.$cart.total\n",
        "import shop as s\ns.$cart.total\n",
        "from shop import $cart\n$cart.total\nprint($cart)\n",
        "from shop import $cart\nclient.get('/schema/cart.json')\ndef f(x: '$cart.Cart'): ...\n",
        "from shop import $cart as $kart, __doc__\n$kart.total\n",
        "from shop.$cart import total\ntotal\n",
        "from shop.$cart import total as amount, Cart\namount\n",
        "from shop.$cart import *\ntotal\n",
        "def f():\n    from shop import $cart\n    return $cart.total\ncart = 1\ncart\n",
        "if True:\n    import shop.$cart\nelse:\n    from shop import $cart\n",
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    from shop import $cart\ndef f(one: '$cart.Cart'): ...\n",
        "from shop import $cart\nimport kiosk.cart\n$cart.total, kiosk.cart.total\n",
    ];
    for form in forms {
        check(
            &["shop/cart.py"],
            &[&SHOPS[..], &[("main.py", form)]].concat(),
        );
        let other = form.replace("shop", "stall").replace("kiosk", "shop");
        let other = other.replace("stall", "kiosk").replace('$', "");
        if !other.contains("shop") {
            check(
                &["shop/cart.py"],
                &[&SHOPS[..], &[("main.py", &other)]].concat(),
            );
        }
    }
}

/// What lies in a package can name the files beside it with dots.
#[test]
fn imports_with_dots() {
    let forms = [
        "from . import $cart\n$cart.total\n",
        "from .$cart import total\ntotal\n",
        "from .$cart import *\n",
        "from ..shop import $cart as $kart\n$kart.total\n",
        "from ..shop.$cart import total\n",
        "from .inner import cart\n",
    ];
    let inner = [
        ("market/__init__.py", ""),
        ("market/shop/__init__.py", ""),
        ("market/shop/cart.py", "total = 1\n"),
        ("market/shop/inner/__init__.py", ""),
        ("market/shop/inner/cart.py", ""),
        ("market/kiosk/__init__.py", ""),
        ("market/kiosk/cart.py", "total = 1\n"),
        ("market/kiosk/inner/__init__.py", ""),
        ("market/kiosk/inner/cart.py", ""),
    ];
    for form in forms {
        let asked = ["market/shop/cart.py"];
        check(
            &asked,
            &[&inner[..], &[("market/shop/api.py", form)]].concat(),
        );
        let other = form.replace("shop", "kiosk").replace('$', "");
        check(
            &asked,
            &[&inner[..], &[("market/kiosk/api.py", &other)]].concat(),
        );
    }
}

/// `cart` in `api` is the file as well, also under another name.
#[test]
fn a_name_that_is_handed_on() {
    let files = [
        (
            "shop/__init__.py",
            "from . import $cart\n__all__ = ['$cart']\n",
        ),
        SHOPS[1],
        (
            "api.py",
            "from shop import $cart as $basket\nfrom kiosk import cart\n",
        ),
        SHOPS[2],
        SHOPS[3],
        (
            "main.py",
            "from api import $basket, cart\nimport api\n$basket.total, cart.total, api.$basket.total, api.cart\n",
        ),
        ("star.py", "from api import *\n$basket.total\ncart.total\n"),
    ];
    check(&["shop/cart.py"], &files);
}

/// The parameter has no type, but the modules that pytest gives it are known.
#[test]
fn a_module_given_to_a_test() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/app.py", "size = 1\n"),
        ("api.py", "from shop import $app\n"),
        ("web.py", "app = 1\n"),
        ("mobile.py", "app = 2\n"),
        (
            "test_routes.py",
            "\
import pytest
import api, mobile, shop, web

@pytest.mark.parametrize('route', [web, mobile])
def test_other(route): return route.app

@pytest.mark.parametrize('route', [api, shop,])
def test_ours(route): return route.$app

@pytest.mark.parametrize('route', [web, shop])
def test_either(route): return route.?app

@pytest.mark.parametrize('route', [mobile], indirect=True)
def test_fixture(route): return route.?app

@pytest.mark.parametrize('route', [web, make()])
def test_call(route): return route.?app

def show(route): return route.?app

def each():
    for route in [api, shop]: print(route.$app)

def others():
    for route in [web, mobile]: print(route.app)

@pytest.mark.parametrize('route', [web])
def test_changed(route):
    route = make()
    return route.?app
",
        ),
    ];
    check(&["shop/app.py"], &files);
}

/// The package has the name of its module, although no import gives it one.
#[test]
fn a_module_that_its_package_has_loaded() {
    let files = [
        (
            "shop/__init__.py",
            "from .$cart import total\n$cart.total\nbasket = 1\n",
        ),
        SHOPS[1],
        ("shop/basket.py", ""),
        ("main.py", "import shop\nshop.$cart.total, shop.basket\n"),
    ];
    check(&["shop/cart.py"], &files);
}

/// Where a name stands for something else, it is no use of the file, although it is written in the same way.
#[test]
fn a_name_for_something_else() {
    let files = [
        SHOPS[0],
        SHOPS[1],
        (
            "main.py",
            "\
from shop.$cart import Cart
cart = Cart()
cart.total
def f(cart: Cart, total=cart): return cart.total
for cart in []: cart
class Order:
    cart: Cart
    def show(self): return self.cart.total
Order().cart, f(cart=1), {'cart': 1}['cart']
",
        ),
        (
            "other.py",
            "from shop import $cart\ndef f(cart): return cart.total\ndef g(): return $cart.total\n",
        ),
    ];
    check(&["shop/cart.py"], &files);
}

#[test]
fn a_package_as_a_whole() {
    let files = [
        ("shop/__init__.py", "from .cart import total\n"),
        ("shop/cart.py", "from $. import api\ntotal = 1\n"),
        ("shop/api.py", "from .cart import total\n"),
        ("shop/inner/__init__.py", ""),
        (
            "shop/inner/far.py",
            "from $.. import total\nfrom . import near\n",
        ),
        ("kiosk/__init__.py", ""),
        ("kiosk/shop.py", ""),
        (
            "main.py",
            "import $shop.cart\nfrom $shop import total\nfrom $shop.cart import total\nfrom kiosk import shop as other\n$shop.cart.total, other\n",
        ),
    ];
    check(&["shop/__init__.py"], &files);
}

/// A stub and its source are the same module.
#[test]
fn both_halves_of_a_module() {
    let files = [
        SHOPS[0],
        SHOPS[1],
        ("shop/cart.pyi", "total: int\n"),
        ("main.py", "from shop import $cart\n$cart.total\n"),
    ];
    for asked in ["shop/cart.py", "shop/cart.pyi"] {
        check(&[asked], &files);
    }
}

/// Whoever wants to move the file has to know about these.
#[test]
fn texts_that_name_a_module() {
    let files = [
        &SHOPS[..],
        &[
            ("load.py", "\
from importlib import import_module as load
import importlib
SHOP = 'shop'
load('shop.$cart'), importlib.import_module('.$cart', 'shop'), __import__('shop.$cart')
load(f'{SHOP}.$cart'), load('kiosk.cart'), load(name='shop.$cart')
def f(package): return load('.?cart', package), load(f'{package}.?cart'), load(package + '.?cart'), load(package)
"),
            ("given.py", "\
from importlib import import_module
CART = 'shop.$cart'
SHOP = 'shop'
WHOLE = SHOP + '.$cart'
OTHER = 'kiosk' + '.cart'
import_module($CART), import_module($WHOLE), import_module(OTHER)
print('shop.?cart.total', '.cart', 'cart')
"),
            ("tests/test_cart.py", "\
from unittest import mock
import shop
pytest_plugins = ['shop.$cart', 'kiosk.cart']
@mock.patch('shop.$cart.total')
@mock.patch('kiosk.cart.total')
def test(one, two):
    with mock.patch('shop.$cart'), mock.patch.object(shop.$cart, 'total'), mock.patch.object(shop, '$cart'): ...
"),
            ("settings.py", "\
FACTORY = 'shop.?cart.Cart'
OTHER = {'factory': 'shop.?cart:total', 'far': 'kiosk.cart:total', 'gone': 'shop.?cart.gone'}
print('cart', 'a cart', 'cart.json')
"),
        ],
    ]
    .concat();
    check(&["shop/cart.py"], &files);
}

/// A test starts a program, a command has the module or its path, and a message tells about it.
#[test]
fn texts_with_other_words() {
    let texts = r"
COMMANDS = ['python -m shop.?cart', 'python -mshop.?cart', 'uvicorn shop.?cart:app --reload', 'python shop/?cart.py', 'shop.cartoon -v']
MESSAGES = ['see shop.?cart.', '`shop.?cart.total`', 'WARNING:shop.?cart:gone', 'the cart of kiosk.cart', 'shop.?cart.gone now']
SIGNS = ['api:shop.?cart', 'api:shop.?cart.total', 'api:shop.?cart.gone', 'api:cart', 'shop.api:shop.?cart', 'a.b:kiosk.cart']
LINES = ['x = 1\nshop.?cart.total', 'in C:\\shop.?cart', '\nkiosk.cart']
PATHS = ['?cart.py', 'src/shop/?cart.py', '../?cart.py::test', '%s/?cart.py', 'C:\\shop\\?cart.py', '*/?cart.pyi']
OTHERS = ['kiosk/cart.py', 'my-cart.py', 'cart.pyc', 'cart.json', '/shop/cart', 'shop/cart/', '.cart.total ', 'a.cart b']
PROGRAM = 'import os\nfrom shop import ?cart, api as a\nfrom shop.?cart import total\nimport shop.?cart as c; c.total\n'
MANY = '''
    from shop import (
        api,
        ?cart,
    )
    try: import shop.?cart
    except ImportError: from .?cart import total
    from .cart import gone
    import cart
'''
NONE = ['import cart from the shop', 'from shop import cart and pay', 'from kiosk import cart', 'import kiosk.cart']
def f(shop, here, there):
    '''See shop.cart and shop/cart.py.

    >>> from shop import ?cart
    >>> shop.?cart.total, 'cart'
    ... shop.?cart.total
    from shop import cart
    '''
    # shop.cart, shop/cart.py
    return f'{shop}.?cart.total {there}.cart.gone', f'{here}/?cart.py {shop}cart', f'{shop}.?cart', f'shop.?cart.{here} {shop!r:>5}'
";
    let files = [&SHOPS[..], &[("main.py", texts)]].concat();
    check(&["shop/cart.py"], &files);
    // A module that lies in no package has only its own name.
    let texts = r"
import subprocess
subprocess.run(['python', '-m', '?cart']), subprocess.run('python -m ?cart'), subprocess.run(['-x', 'cart'])
print('uvicorn ?cart:total', 'uvicorn cart:gone', 'the ?cart.total of', 'the cart', 'in tools.?cart', 'in other.cart')
print('in cart.json', 'in ?cart.__file__', '?cart.total', '?cart.__file__', 'cart.json', 'tools.?cart.json')
exec('from ?cart import total\nimport ?cart\nfrom ?cart import gone\nfrom .cart import gone\nfrom .?cart import total')
";
    let files = [("tools/cart.py", "total = 1\n"), ("main.py", texts)];
    check(&["tools/cart.py"], &files);
    // Nobody knows what these have.
    let texts = "print('in ?cart.json', 'the ?cart.gone of')\n";
    for more in ["from other import *\n", "def __getattr__(name): ...\n"] {
        check(
            &["tools/cart.py"],
            &[("tools/cart.py", more), ("main.py", texts)],
        );
    }
    // A package has the name of its folder, and its file is `__init__.py`.
    let texts = r"
print('python -m ?shop.cart', 'pip install shop', 'in shop.gone', '?shop/__init__.py', 'shop/cart.py', '__init__.py')
exec('from ?shop import cart\nimport ?shop')
";
    let files = [&SHOPS[..], &[("main.py", texts)]].concat();
    check(&["shop/__init__.py"], &files);
}

/// The names with a dot in front are those of a package: that of the file itself, or the one that the call gets.
#[test]
fn texts_with_a_dot_in_front() {
    let load = "from importlib import import_module as load\n";
    let inside = "\
load('.$cart', __package__), load('.$cart', package='shop'), load('.cart', 'kiosk')
load(f'{__package__}.$cart'), __import__('$cart', globals(), locals(), ['total'], 1)
";
    let package =
        "load('.$cart', __name__), load(__name__ + '.$cart'), load('..kiosk', __name__)\n";
    // `shop.api` is no package, so nobody can tell what the first one is.
    let module = "load('.?cart', __name__), load('..$cart', __name__)\n";
    let [package, module] = [package, module].map(|more| format!("{load}{inside}{more}"));
    let other = module.replace("'shop'", "'far'").replace('$', "");
    let files = [
        ("shop/__init__.py", &*package),
        ("shop/api.py", &module),
        ("kiosk/api.py", &other),
        SHOPS[1],
        SHOPS[2],
        SHOPS[3],
    ];
    check(&["shop/cart.py"], &files);
    // The package is named where the call gets it.
    let main = "from importlib import import_module as load\nSHOP = '$shop'\nload($'.cart', SHOP), load($'.', '$shop')\n";
    check(
        &["shop/__init__.py"],
        &[&SHOPS[..], &[("main.py", main)]].concat(),
    );
}

/// A module of the project can have the name of an installed package, and a text means that one.
#[test]
fn a_name_that_a_package_has_as_well() {
    let project = [
        ("shop/__init__.py", ""),
        ("shop/redis.py", "from redis import Redis\n"),
        (
            "main.py",
            "\
from unittest import mock
from importlib import import_module
import pytest
pytest.importorskip('redis'), pytest.importorskip('redis.client'), import_module('shop.$redis')
@mock.patch('redis.Redis')
@mock.patch('redis.client.Redis')
@mock.patch('shop.$redis.Redis')
def test(monkeypatch, settings, one, two, three):
    monkeypatch.setattr(settings, 'BACKEND', 'redis')
    setattr(settings, '?redis', 1), setattr(settings, 'BACKEND', 'redis')
",
        ),
    ];
    let installed = [
        ("redis/__init__.py", "class Redis: ...\n"),
        ("redis/client.py", "class Redis: ...\n"),
    ];
    check_with(&installed, &["shop/redis.py"], &project);
}

/// What starts a program names its file, too.
#[test]
fn entries_of_a_package() {
    let settings = "\
[project.scripts]
shop = \"shop.$cart:total\"
kiosk = \"kiosk.cart:total\"
[tool.shop]
factory = \"shop.?cart.Cart\"
other = \"kiosk.cart.Cart\"
gone = [\"shop.?cart.gone\", \"cart\"]
";
    let files = [&SHOPS[..], &[("pyproject.toml", settings)]].concat();
    check(&["shop/cart.py"], &files);
    let settings = settings.replace(['$', '?'], "");
    let settings = settings.replace("\"shop.cart:", "\"$shop.cart:");
    let settings = settings.replace("\"shop.cart.", "\"?shop.cart.");
    let files = [&SHOPS[..], &[("pyproject.toml", &settings)]].concat();
    check(&["shop/__init__.py"], &files);
}

/// Somebody reads the words of a command, but nobody here knows who.
#[test]
fn commands_in_settings() {
    for (file, text) in [
        (
            "pytest.ini",
            "[pytest]\naddopts = -q -p shop.?cart -p kiosk.cart\n# -p shop.cart\n",
        ),
        (
            "tox.ini",
            "[testenv]\ncommands =\n    python -m shop.?cart\n    pytest --cov=shop.?cart\n",
        ),
        ("setup.cfg", "[tool:pytest]\naddopts = -p shop.?cart\n"),
        ("pytest.toml", "[pytest]\naddopts = ['-p', 'shop.?cart']\n"),
        (
            "pyproject.toml",
            "\
[tool.pytest.ini_options]
addopts = '-p shop.?cart -p kiosk.cart'
[tool.tasks]
serve = 'uvicorn shop.?cart:total --reload'
look = 'a cart, the shop.?cart.gone and cart.toml'
",
        ),
    ] {
        check(&["shop/cart.py"], &[&SHOPS[..], &[(file, text)]].concat());
    }
}

/// Settings name files by their paths as well.
#[test]
fn paths_in_settings() {
    let settings = "\
[tool.ruff.lint.per-file-ignores]
\"shop/?cart.py\" = [\"E501\"] # shop/cart.py
\"kiosk/cart.py\" = [\"E501\"]
\"shop/*.py\" = [\"E501\"]
# shop/cart.py
[tool.coverage.run]
omit = ['shop/?cart.py', '*/?cart.py', 'cart']
[tool.mypy.overrides]
module = 'shop.?cart.*'
";
    let flake = "[flake8]\nper-file-ignores =\n    shop/?cart.py: E501\n    ; shop/cart.py: E501\n";
    let files = [("pyproject.toml", settings), ("setup.cfg", flake)];
    check(&["shop/cart.py"], &[&SHOPS[..], &files].concat());
}

/// What starts a program there is no text that nobody reads.
#[test]
fn texts_of_a_program_that_installs() {
    let setup = "\
from setuptools import setup
setup(
    entry_points={
        'console_scripts': ['shop = shop.$cart:total', 'kiosk=kiosk.cart:total'],
        'shop.plugins': 'one = shop.?cart',
    },
    cmdclass={'x': 'shop.?cart:total'}, scripts=['shop/?cart.py', 'kiosk/cart.py'],
)
";
    check(
        &["shop/cart.py"],
        &[&SHOPS[..], &[("setup.py", setup)]].concat(),
    );
}

/// Whoever has moved a file away wants to know who still names it.
#[test]
fn a_file_that_is_gone() {
    let files = [
        ("shop/__init__.py", "from .$cart import total\n"),
        ("shop/api.py", "from . import $cart\n$cart.total\n"),
        SHOPS[2],
        SHOPS[3],
        (
            "main.py",
            "import shop.$cart\nfrom shop import $cart\nimport kiosk.cart\nshop.$cart.total, $cart.total, kiosk.cart.total\n",
        ),
        ("settings.py", "FACTORY = 'shop.?cart.total'\n"),
        (
            "tests/test_cart.py",
            "from unittest import mock\n@mock.patch('shop.$cart.total')\ndef test(one): ...\n",
        ),
    ];
    check(&["shop/cart.py"], &files);
    // The whole folder is gone, and a file beside the others.
    let main = "import stall.$cart\nfrom stall import $cart as c\n";
    check(
        &["stall/cart.py"],
        &[("main.py", &main.replace(" c\n", " $c\n$c\n"))],
    );
    // The package can have had a `cart` of its own.
    check(
        &["stall/__init__.py", "stall/cart.py"],
        &[(
            "main.py",
            "import $stall.$cart\nfrom $stall import ?cart, total\nfrom $stall.$cart import total\n",
        )],
    );
    let other = ("other.py", "from $cart import total\n");
    check(
        &["cart.py"],
        &[("main.py", "import $cart\n$cart.total\n"), other],
    );
}

/// Then every file that imports one of them is there, and nothing twice.
#[test]
fn several_files_at_once() {
    let files = [
        &SHOPS[..],
        &[
            ("a.py", "from shop import $cart\n"),
            ("b.py", "import kiosk.$cart, shop.$cart\n"),
            ("c.py", "import shop, kiosk\n"),
        ],
    ]
    .concat();
    check(&["shop/cart.py", "kiosk/cart.py"], &files);
    let (_, open) = ask(&Project::new(&SHOPS), &["shop/cart.py"]);
    assert_eq!(open, []);
}

/// What happens to the file in each place.
#[test]
fn the_kinds_of_uses() {
    let code = "\
from shop import cart
from shop.cart import total
cart.total
print(cart)
def f(one: cart.Cart): ...
import_module('shop.cart')
";
    let project = Project::new(&[&SHOPS[..2], &[("main.py", code)]].concat());
    let (uses, _) = ask(&project, &["shop/cart.py"]);
    let kinds = uses.iter().map(|one| (one.place.at.line(), one.kind));
    let expected = [
        (1, UseKind::Import),
        (2, UseKind::Import),
        (3, UseKind::Read),
        (4, UseKind::Read),
        (5, UseKind::Type),
        (6, UseKind::Text),
    ];
    assert_eq!(kinds.collect::<Vec<_>>(), expected);
}

/// `try` with another module, or with nothing, behind it.
#[test]
fn a_file_that_can_be_missing() {
    let files = [
        &SHOPS[..],
        &[
            ("a.py", "try:\n    from shop import $cart\nexcept ImportError:\n    $cart = None\n$cart.total\n"),
            ("b.py", "try:\n    from kiosk import cart\nexcept ImportError:\n    from shop import $cart\n$cart.total\n"),
        ],
    ]
    .concat();
    check(&["shop/cart.py"], &files);
}
