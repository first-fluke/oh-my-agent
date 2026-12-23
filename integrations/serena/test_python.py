"""Which server answers for Python, with uv's answers faked."""

import importlib.util
import os
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from solidlsp import SolidLanguageServer
from solidlsp.language_servers.pyright_server import PyrightServer
from solidlsp.language_servers.ty_server import TyLanguageServer
from solidlsp.settings import SolidLSPSettings

SOURCE = Path(__file__).resolve().parents[2] / "cli/assets/serena/oma_python.py"
spec = importlib.util.spec_from_file_location("oma_python_test", SOURCE)
adapter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(adapter)
runs = adapter.runs

WAIT = "_get_published_diagnostics_wait_timeout"


class PythonServerTests(unittest.TestCase):
    def setUp(self):
        self.started = []
        # What uv can run: (program, without a network).
        self.available = set()
        environment = mock.patch.dict(os.environ, {"UVX": "uvx"})
        environment.start()
        self.addCleanup(environment.stop)
        for owner, name, value in [
            (TyLanguageServer, "_start_server", lambda _: self.started.append("ty")),
            (PyrightServer, "_start_server", lambda _: self.started.append("pyright")),
            (TyLanguageServer, WAIT, getattr(SolidLanguageServer, WAIT)),
            (adapter, "_installed", False),
            (
                adapter,
                "runs",
                lambda command, program, _folder: (program, "--offline" in command)
                in self.available,
            ),
        ]:
            patch = mock.patch.object(owner, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        adapter.install_python()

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
        self.assertEqual(command[-2:], ["ty", "server"])

    def test_a_missing_ty_is_downloaded(self):
        self.available = {("ty", False)}
        _, command = self.start()
        self.assertEqual(self.started, ["ty"])
        self.assertNotIn("--offline", command)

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


if __name__ == "__main__":
    unittest.main()
