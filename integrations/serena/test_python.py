"""Which server answers for Python, with uv's and ty's answers faked."""

import importlib.util
import os
import re
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from solidlsp import SolidLanguageServer
from solidlsp.language_servers import ty_server
from solidlsp.language_servers.pyright_server import PyrightServer
from solidlsp.language_servers.ty_server import TyLanguageServer
from solidlsp.ls_config import LanguageServerConfig, LanguageServerId
from solidlsp.settings import SolidLSPSettings

SOURCE = Path(__file__).resolve().parents[2] / "cli/assets/serena/oma_python.py"
spec = importlib.util.spec_from_file_location("oma_python_test", SOURCE)
adapter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(adapter)
runs = adapter.runs

WAIT = "_get_published_diagnostics_wait_timeout"
OURS, PINNED = f"ty=={adapter.TY_VERSION}", "ty==0.0.25"


class PythonCase(unittest.TestCase):
    def setUp(self):
        environment = mock.patch.dict(os.environ, {"UVX": "uvx"})
        environment.start()
        self.addCleanup(environment.stop)

    def install(self, *patches):
        """Install the adapter until the end of the test."""
        members = [
            (TyLanguageServer, name, getattr(TyLanguageServer, name))
            for name in adapter.REQUIRED_MEMBERS
        ]
        for owner, name, value in [
            *members,
            (ty_server, "TY_VERSION", "0.0.25"),
            (adapter, "_installed", False),
            *patches,
        ]:
            patch = mock.patch.object(owner, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        adapter.install_python()


class PythonServerTests(PythonCase):
    def setUp(self):
        super().setUp()
        self.started = []
        # What uv can run: (program, without a network), of ty only OURS.
        self.available = set()
        self.installed = OURS
        self.install(
            (TyLanguageServer, "_start_server", lambda _: self.started.append("ty")),
            (PyrightServer, "_start_server", lambda _: self.started.append("pyright")),
            (adapter, "runs", self.runs),
        )

    def runs(self, command, program, _folder):
        available = (program, "--offline" in command) in self.available
        return available and (program != "ty" or self.installed in command)

    def start(self, settings=None):
        ls = TyLanguageServer.__new__(TyLanguageServer)
        ls._custom_settings = SolidLSPSettings.CustomLSSettings(settings)
        ls._ls_resources_dir = ""
        ls._dependency_provider = None
        ls.repository_root_path = "/project"
        ls.server = SimpleNamespace(
            _process_launch_info=ls._create_process_launch_info()
        )
        ls._start_server()
        return ls, ls.server._process_launch_info.cmd

    def test_a_cached_ty_starts_without_a_network(self):
        self.available = {("ty", True), ("ty", False)}
        _, command = self.start()
        self.assertEqual(self.started, ["ty"])
        self.assertEqual(command[:3], ["uvx", "--offline", "-p"])
        self.assertEqual(command[-3:], [OURS, "ty", "server"])

    def test_a_missing_ty_is_downloaded(self):
        self.available = {("ty", False)}
        _, command = self.start()
        self.assertEqual(self.started, ["ty"])
        self.assertNotIn("--offline", command)

    def test_the_ty_that_serena_pins_is_used_when_only_that_is_cached(self):
        self.available = {("ty", True)}
        self.installed = PINNED
        _, command = self.start()
        self.assertEqual(self.started, ["ty"])
        self.assertIn("--offline", command)
        self.assertIn(PINNED, command)

    def test_a_version_from_the_settings_stays(self):
        self.available = {("ty", True)}
        self.installed = "ty==0.0.40"
        _, command = self.start({"ty_version": "0.0.40"})
        self.assertIn("ty==0.0.40", command)

    def test_a_newer_version_in_serena_stays(self):
        self.install((ty_server, "TY_VERSION", "10.0.0"))
        self.assertEqual(ty_server.TY_VERSION, "10.0.0")

    def test_pyright_answers_when_there_is_no_ty(self):
        for cached in (True, False):
            with self.subTest(cached=cached):
                self.started.clear()
                self.available = {("pyright", cached)}
                ls, command = self.start()
                self.assertEqual(self.started, ["pyright"])
                self.assertIsInstance(ls, PyrightServer)
                self.assertEqual(ls.language_id, "python")
                self.assertIn("pyright-langserver", command)
                self.assertEqual("--offline" in command, cached)

    def test_a_server_from_the_settings_is_run_as_it_is(self):
        _, command = self.start({"ls_path": "/opt/ty"})
        self.assertEqual(self.started, ["ty"])
        self.assertEqual(command, ["/opt/ty", "server"])

    def test_an_empty_report_is_not_waited_for(self):
        self.available = {("ty", True)}
        ls, _ = self.start()
        self.assertEqual(getattr(ls, WAIT)(False), 0)
        self.assertGreater(getattr(ls, WAIT)(True), 0)

    def test_a_program_that_cannot_start_is_no_error(self):
        command = ["/nonexistent/uvx", "-p", "3.13", "--from", "ty==1", "ty", "server"]
        self.assertFalse(runs(command, "ty", None))


class FakeTy(TyLanguageServer):
    """Serena's class for ty, with a server that knows every place of a name."""

    def __init__(self, root):
        settings = SolidLSPSettings(solidlsp_dir=str(root), project_data_path=str(root))
        config = LanguageServerConfig(LanguageServerId.PYTHON_TY)
        super().__init__(config, str(root), settings)
        self.server_started = True
        self._has_waited_for_cross_file_references = True

    def _create_language_server_interface(self, _logging):
        server = mock.MagicMock()
        server.send.document_symbol.return_value = []
        server.send.references.side_effect = self.places
        return server

    def places(self, params):
        """As ty 1.5.0: assignments count as declarations, like imports."""
        assert params["context"]["includeDeclaration"]
        return [
            {
                "uri": path.as_uri(),
                "range": {
                    "start": {"line": number, "character": match.start()},
                    "end": {"line": number, "character": match.end()},
                },
            }
            for path in sorted(Path(self.repository_root_path).glob("*.py"))
            for number, line in enumerate(path.read_text().splitlines())
            for match in re.finditer(r"\bopen\b", line)
        ]


class PythonUsesTests(PythonCase):
    NAMES = "class Account:\n    open: bool = True\n"
    USES = """\
import open
from open import open, other  # open

def use(account: "open"):
    account.open = False
    from .pack.open import open; open()
    if account.open:
        from other import (  # (one)
            other as open,
            open,
        )
    from other import \\
        open
    reopen = open(import_open)
"""
    IN_IMPORTS = [(0, 7), (1, 5), (1, 17), (5, 15), (5, 27), (8, 21), (9, 12), (12, 8)]
    OTHERS = [(1, 32), (3, 18), (4, 12), (5, 33), (6, 15), (13, 13)]

    def setUp(self):
        super().setUp()
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        (self.root / "names.py").write_text(self.NAMES)
        (self.root / "use.py").write_text(self.USES)
        self.install()
        self.ls = FakeTy(self.root)

    def test_every_place_counts_but_the_one_that_was_asked_about(self):
        found = self.ls.request_references("names.py", 1, 4)
        places = [tuple(place["range"]["start"].values()) for place in found]
        self.assertEqual(places, sorted(self.IN_IMPORTS + self.OTHERS))

    def test_imports_are_left_out_where_serena_does_not_want_them(self):
        for include, expected in [
            (False, self.OTHERS),
            (True, sorted(self.IN_IMPORTS + self.OTHERS)),
        ]:
            found = self.ls.request_referencing_symbols(
                relative_file_path="names.py",
                line=1,
                column=4,
                include_imports=include,
                include_file_symbols=True,
            )
            places = [(each.line, each.character) for each in found]
            self.assertEqual(places, expected)


if __name__ == "__main__":
    unittest.main()
