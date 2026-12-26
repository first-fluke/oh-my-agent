//! What the settings of packages name by its whole path.

use oma_code_core::testing::Project;

use super::check_by;
use crate::testing::without_ty;

fn check(files: &[(&str, &str)]) {
    let project = Project::new(files);
    check_by(|| without_ty(&project), files);
}

const CART: &str = r"
version = '1.0'  # is:version
def total(): ...  # is:total
class Cart:  # is:Cart
    def run(self): ...  # is:Cart/run
cart = Cart()  # is:cart use:Cart
";
const OTHER: &str = "version = '2.0'\ndef total(): ...\nclass Cart:\n    def run(self): ...\n";

#[test]
fn entry_points_of_a_project() {
    check(&[
        (
            "pyproject.toml",
            r#"
[project]
name = "shop"
description = "It needs shop.cart:total"

[project.scripts]
shop = "shop.cart:total"  # use:total
cart = "shop.cart:Cart.run"  # use:Cart use:Cart/run
object = "shop.cart:cart.run"  # use:cart use:Cart/run
amount = "shop:amount"  # use:total
other = "shop.other:total"
class = "shop.other:Cart.run"
far = "far.cart:total"
module = "shop.cart"

[project.gui-scripts]
shop = "shop.cart:total [gui]"  # use:total

[project.entry-points."shop.plugins"]
cart = 'shop.cart : Cart'  # use:Cart
total = "shop.other:total"
"#,
        ),
        (
            "shop/__init__.py",
            "from .cart import total as amount  # use:total\n",
        ),
        ("shop/cart.py", CART),
        ("shop/other.py", OTHER),
    ]);
}

#[test]
fn entry_points_with_poetry() {
    check(&[
        (
            "pyproject.toml",
            r#"
[tool.poetry]
name = "shop"

[tool.poetry.scripts]
shop = "shop.cart:total"  # use:total
cart = { reference = "shop.cart:Cart.run", type = "console" }  # use:Cart use:Cart/run
old = { callable = "shop.cart:total", extras = ["shop.cart.Cart"] }  # use:total open:Cart
file = { reference = "shop.cart.total", type = "file" }
other = "shop.other:total"

[tool.poetry.plugins."shop.plugins"]
cart = "shop.cart:Cart"  # use:Cart
total = "shop.other:total"

[tool.poetry.plugins.shop.plugins]
total = "shop.cart: total"  # use:total
"#,
        ),
        ("shop/__init__.py", ""),
        ("shop/cart.py", CART),
        ("shop/other.py", OTHER),
    ]);
}

/// Each tool reads its own table. Nobody knows what it does with a path.
#[test]
fn other_texts_in_the_settings_of_a_project() {
    check(&[
        (
            "pyproject.toml",
            r#"
[tool.pdm.scripts]
shop = { call = "shop.cart:total" }  # open:total
other = { call = "shop.other:total" }

[tool.setuptools.dynamic]
version = { attr = "shop.cart.version" }  # open:version

[tool.lint]
names = ["shop.cart.Cart", "shop.other.Cart", "Cart"]  # open:Cart
members = ["shop.cart.Cart.run", "shop.other.Cart.run", "cart.run"]  # open:Cart open:Cart/run
ends = ["cart.total", "other.total", "far.total"]  # open:total
text = "Use shop.cart.total"

[tool.lint."shop.cart.total"]  # open:total
run = 1
"#,
        ),
        ("shop/__init__.py", ""),
        ("shop/cart.py", CART),
        ("shop/other.py", OTHER),
    ]);
}

#[test]
fn entry_points_in_setup_cfg() {
    check(&[
        (
            "setup.cfg",
            r"
[metadata]
name = shop
version = attr: shop.cart.version  # open:version

[options.entry_points]
# shop = shop.cart:total
console_scripts =
    shop = shop.cart:total  # use:total
    cart=shop.cart:Cart.run [extra]  # use:Cart use:Cart/run
    space = shop.cart: total  # use:total
    spaces = shop.cart : Cart.run  # use:Cart use:Cart/run
    other = shop.other:total
gui_scripts = shop = shop.cart:total  # use:total

[mypy]
plugins = shop.other:total, shop.cart:total  # open:total
[lint]
names: shop.cart.Cart  # open:Cart
[entry_points]
shop.plugins =
    cart = shop.cart:cart  # use:cart
",
        ),
        ("shop/__init__.py", ""),
        ("shop/cart.py", CART),
        ("shop/other.py", OTHER),
    ]);
}

#[test]
fn entry_points_in_setup_py() {
    check(&[
        (
            "setup.py",
            r#"
from setuptools import setup

setup(
    name='shop',
    entry_points={
        'console_scripts': [
            'shop=shop.cart:total',  # use:total
            "cart = shop.cart:Cart.run [extra]",  # use:Cart use:Cart/run
            'other = shop.other:total',
        ],
        'gui_scripts': 'shop = shop.cart:total',  # use:total
    },
)
setup(entry_points='''
[console_scripts]
shop = shop.cart:total  # use:total
other = shop.other:total
''')
setup(entry_points='[console_scripts]\nshop=shop.cart:total\n')  # use:total
TARGET = 'shop.cart:total'  # open:total
"#,
        ),
        ("shop/__init__.py", ""),
        ("shop/cart.py", CART),
        ("shop/other.py", OTHER),
    ]);
}

/// Several packages of a repository can have equal modules.
#[test]
fn a_package_starts_with_its_own_modules() {
    let settings = |mark: &str| {
        format!(
            "[project]\nname = 'shop'\n[project.scripts]\nshop = 'shop.cart:total'  # use:{mark}\n"
        )
    };
    let module = |mark: &str| format!("def total(): ...  # is:{mark}\n");
    let marks = ["total@one", "total@two", "total@three"];
    let settings = marks.map(settings);
    let modules = marks.map(module);
    check(&[
        ("one/pyproject.toml", &settings[0]),
        ("one/src/shop/cart.py", &modules[0]),
        ("two/pyproject.toml", &settings[1]),
        ("two/shop/__init__.py", ""),
        ("two/shop/cart.py", &modules[1]),
        ("three/pyproject.toml", &settings[2]),
        ("three/lib/shop/cart.py", &modules[2]),
        ("three/setup.cfg", "[options]\npackage_dir =\n    = lib\n"),
    ]);
}

/// The module has another name than its folder, or a value comes from elsewhere.
#[test]
fn an_entry_point_that_nobody_can_follow() {
    check(&[
        (
            "pyproject.toml",
            r#"
[project]
name = "shop"
[project.scripts]
shop = "shop.cart:total"  # open:total
cart = "source.cart:made.run"  # open:Cart/run
[tool.setuptools.package-dir]
shop = "source"
"#,
        ),
        ("source/__init__.py", ""),
        (
            "source/cart.py",
            r"
from far import make
class Cart:
    def run(self): ...  # is:Cart/run
def total(): ...  # is:total
made = make()
",
        ),
    ]);
}
