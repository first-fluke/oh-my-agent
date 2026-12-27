//! A setting is read through a proxy, also when the module imports the setting from another file.

use super::check;

#[test]
fn a_setting() {
    check(&[
        (
            "manage.py",
            r#"import os
os.environ.setdefault("DJANGO_SETTINGS_MODULE", "shop.settings")
"#,
        ),
        ("shop/__init__.py", ""),
        ("shop/settings.py", "from .base import *\n"),
        ("shop/base.py", "TOTAL = 1  # is:TOTAL\n"),
        ("other.py", "TOTAL = 2  # is:TOTAL@other\n"),
        (
            "app.py",
            r#"
from django.conf import settings as options
from django import conf
import django.conf
from django.test import override_settings as override, modify_settings
from unittest.mock import patch
options.TOTAL  # use:TOTAL
conf.settings.TOTAL  # use:TOTAL
django.conf.settings.TOTAL  # use:TOTAL
getattr(options, "TOTAL")  # use:TOTAL
getattr(options, "OTHER", "TOTAL")
patch.object(options, "TOTAL", 3)  # use:TOTAL
patch("django.conf.settings.TOTAL")  # use:TOTAL
@override(TOTAL=2)  # use:TOTAL
def test_read(settings):
    settings.TOTAL = 3  # use:TOTAL
    with modify_settings(TOTAL={}): pass  # use:TOTAL
from django.test import TestCase
class ViewTest(TestCase):
    def test_view(self):
        with self.settings(TOTAL=6): pass  # use:TOTAL
def override_settings(**kw): pass
override_settings(TOTAL=1)
"#,
        ),
    ]);
}

#[test]
fn which_module_supplies_the_setting() {
    for how in [
        ("pytest.ini", "[pytest]\nDJANGO_SETTINGS_MODULE = shop\n"),
        (
            "pyproject.toml",
            "[tool.pytest.ini_options]\nDJANGO_SETTINGS_MODULE = 'shop'\n",
        ),
        ("tox.ini", "[pytest]\naddopts = --ds=shop\n"),
        ("setup.cfg", "[tool:pytest]\naddopts = --ds shop\n"),
        (
            "pyproject.toml",
            "[tool.pytest]\ndjango_settings_module = 'shop'\n",
        ),
        (
            "app/wsgi.py",
            "import os\nos.environ['DJANGO_SETTINGS_MODULE'] = 'shop'\nrun()\n",
        ),
    ] {
        check(&[
            how,
            ("shop.py", "TOTAL = 0  # is:TOTAL\n"),
            (
                "view.py",
                "from django.conf import settings\nsettings.TOTAL  # use:TOTAL\n",
            ),
        ]);
    }
    let view = "from django.conf import settings\nsettings.TOTAL  # open:TOTAL\n";
    check(&[("shop.py", "TOTAL = 0  # is:TOTAL\n"), ("view.py", view)]);
    check(&[
        (
            "pyproject.toml",
            "[tool.other]\nDJANGO_SETTINGS_MODULE = 'shop'\n",
        ),
        ("shop.py", "TOTAL = 0  # is:TOTAL\n"),
        ("view.py", view),
    ]);
    check(&[
        (
            "one/manage.py",
            "os.environ.setdefault('DJANGO_SETTINGS_MODULE', 'shop')\n",
        ),
        (
            "two/manage.py",
            "os.environ.setdefault('DJANGO_SETTINGS_MODULE', 'other')\n",
        ),
        ("shop.py", "TOTAL = 0  # is:TOTAL\n"),
        ("other.py", "TOTAL = 1\n"),
        ("view.py", view),
        (
            "one/view.py",
            "from django.conf import settings\nsettings.TOTAL  # use:TOTAL\n",
        ),
        (
            "two/view.py",
            "from django.conf import settings\nsettings.TOTAL\n",
        ),
    ]);
}

#[test]
fn settings_can_be_another_fixture() {
    check(&[
        ("pytest.ini", "[pytest]\nDJANGO_SETTINGS_MODULE = shop\n"),
        ("shop.py", "TOTAL = 0  # is:TOTAL\n"),
        (
            "test_one.py",
            r"
import pytest
class Options:
    TOTAL = 1
@pytest.fixture
def settings() -> Options: return Options()
def test_read(settings: Options):
    settings.TOTAL
@pytest.mark.parametrize('settings', [Options()])
def test_two(settings: Options):
    settings.TOTAL
",
        ),
    ]);
}

/// Importing the setting back through a plugin preserves the assignment.
#[test]
fn a_setting_imported_back_from_a_plugin() {
    let config = (
        "pytest.ini",
        "[pytest]\nDJANGO_SETTINGS_MODULE = shop.settings\n",
    );
    let package = ("shop/__init__.py", "");
    let module = (
        "shop/settings.py",
        "TOTAL: int = 1  # is:TOTAL\nfrom plugin import *\n",
    );
    check(&[
        config,
        package,
        module,
        (
            "plugin.py",
            "from shop.settings import TOTAL  # use:TOTAL\n",
        ),
        (
            "view.py",
            "from django.conf import settings\nsettings.TOTAL  # use:TOTAL\n",
        ),
    ]);
    check(&[
        config,
        package,
        module,
        ("plugin.py", "TOTAL = 2\n"),
        (
            "view.py",
            "from django.conf import settings\nsettings.TOTAL  # open:TOTAL\n",
        ),
    ]);
}
