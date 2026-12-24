"""The guarded patch must disable OMA's adapter, never `import serena.tools`."""

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[2] / "cli/assets/serena"
spec = importlib.util.spec_from_file_location("installer", SOURCE / "install.py")
installer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(installer)

TOOLS_BASE = """
class Tool:
    pass


class ToolMarkerSymbolicRead:
    pass
"""

# Upstream renamed a private symbol the adapter imports at module load.
TOOLS_BASE_RENAMED = """
class Tool:
    pass


class ToolMarkerSymbolicReadRenamed:
    pass
"""

DART_SERVER = """
INITIAL_DART_SDK_VERSION = DEFAULT_DART_SDK_VERSION = "3.7.1"
DEFAULT_DART_SDK_SHA256_BY_PLATFORM = {}


class DartLanguageServer:
    def __init__(self, config, repository_root_path, solidlsp_settings):
        pass

    @classmethod
    def _setup_runtime_dependencies(cls, solidlsp_settings):
        return "dart"

    def _observe_server_notification(self, method, params):
        pass

    def request_text_document_diagnostics(self, relative_file_path):
        return []

    def _validate_text_document_diagnostics_request(self, *args):
        return "uri"

    def _get_cached_published_diagnostics(self, uri):
        return []

    def _filter_diagnostics(self, diagnostics, *args):
        return diagnostics

    def _get_process_launch_info(self):
        raise NotImplementedError

    def open_file(self, relative_file_path, open_in_ls=True):
        raise NotImplementedError

    def _create_initialize_params(self):
        return {}

    def is_ignored_path(self, relative_path):
        return False

    @classmethod
    def ls_resources_dir(cls, solidlsp_settings, mkdir=True):
        raise NotImplementedError

    def request_completions(self, relative_file_path, line, column):
        return []

    def request_definition(self, relative_file_path, line, column):
        return []

    def request_hover(self, relative_file_path, line, column):
        return None

    def request_implementation(self, relative_file_path, line, column):
        return []

    def request_references(self, relative_file_path, line, column):
        return []

    def request_referencing_symbols(self, relative_file_path, line, column):
        return []

    def request_rename_symbol_edit(self, relative_file_path, line, column, new_name):
        return None

    def request_signature_help(self, relative_file_path, line, column):
        return None

    def stop(self, shutdown_timeout=2.0):
        pass
"""

LS_CONFIG = """
class LanguageServerId:
    DART = "dart"
"""

# How upstream sends a request and reports that it failed.
REQUESTS = {
    "ls_exceptions.py": """
class SolidLSPException(Exception):
    pass
""",
    "ls_process.py": """
class LanguageServerInterface:
    def _cancel_pending_requests(self, exception):
        pass

    def send_request(self, method, params=None):
        return None
""",
    "lsp_protocol_handler/__init__.py": "",
    "lsp_protocol_handler/lsp_requests.py": """
class LspNotification:
    def did_change_watched_files(self, params):
        pass

    def did_close_text_document(self, params):
        pass
""",
    "lsp_protocol_handler/lsp_types.py": """
class FileChangeType:
    Changed = 2


class LSPErrorCodes:
    ContentModified = -32801
""",
    "lsp_protocol_handler/server.py": """
class LSPError(Exception):
    pass
""",
}

SOLID_LS = """
class SolidLanguageServer:
    def _load_raw_document_symbols_cache(self):
        pass

    def _load_document_symbols_cache(self):
        pass

    def _save_raw_document_symbols_cache(self):
        pass

    def _save_document_symbols_cache(self):
        pass

    def _raw_document_symbols_cache_version(self):
        return 1

    def _document_symbols_cache_version(self):
        return 1
"""

# Upstream reworked symbol-cache saving and renamed the method OMA replaces.
SOLID_LS_RENAMED = SOLID_LS.replace(
    "def _save_raw_document_symbols_cache(self):",
    "def _save_raw_document_symbols_cache_v2(self):",
)

REPORT = """
import json
import sys
from pathlib import Path

sys.path.insert(0, sys.argv[1])
import serena.tools as tools

status = json.loads(
    Path(tools.__file__).with_name("oma_adapter_status.json").read_text()
)
print(
    json.dumps(
        {
            "tool": hasattr(tools, "GetDartProjectDiagnosticsTool"),
            "parts": status.get("parts", {}),
        }
    )
)
"""


class GuardedAdapterTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        package = self.root / "serena"
        (package / "tools").mkdir(parents=True)
        (package / "__init__.py").write_text("")
        (package / "tools/__init__.py").write_text("# upstream\n")
        (self.root / "solidlsp").mkdir()
        (self.root / "solidlsp/__init__.py").write_text("")
        (self.root / "solidlsp/language_servers").mkdir()
        (self.root / "solidlsp/language_servers/__init__.py").write_text("")
        (self.root / "solidlsp/language_servers/dart_language_server.py").write_text(
            DART_SERVER
        )
        (self.root / "solidlsp/ls_config.py").write_text(LS_CONFIG)
        (self.root / "solidlsp/lsp_protocol_handler").mkdir()
        for name, source in REQUESTS.items():
            (self.root / "solidlsp" / name).write_text(source)
        (self.root / "solidlsp/ls.py").write_text(SOLID_LS)
        (package / "tools/tools_base.py").write_text(TOOLS_BASE)
        result = installer.reconcile(package, "2.1.0", SOURCE)
        self.assertEqual(result["status"], "ready")

    def import_tools(self):
        completed = subprocess.run(
            [sys.executable, "-c", REPORT, str(self.root)],
            capture_output=True,
            text=True,
        )
        self.assertEqual(
            completed.returncode,
            0,
            f"import serena.tools failed: {completed.stderr}",
        )
        return json.loads(completed.stdout)

    def test_healthy_upstream_enables_both_parts(self):
        report = self.import_tools()
        self.assertTrue(report["tool"])
        self.assertEqual(report["parts"]["dart"]["status"], "enabled")
        self.assertEqual(report["parts"]["symbol-cache"]["status"], "enabled")

    def test_renamed_tool_base_still_imports_and_reports_dart_disabled(self):
        (self.root / "serena/tools/tools_base.py").write_text(TOOLS_BASE_RENAMED)
        report = self.import_tools()
        # Serena itself must start; only OMA's adapter is disabled.
        self.assertFalse(report["tool"])
        dart = report["parts"]["dart"]
        self.assertEqual(dart["status"], "disabled")
        self.assertIn("ToolMarkerSymbolicRead", dart["reason"])
        self.assertEqual(report["parts"]["symbol-cache"]["status"], "enabled")

    def test_renamed_request_method_still_imports_and_reports_dart_disabled(self):
        path = self.root / "solidlsp/ls_process.py"
        path.write_text(path.read_text().replace("_cancel_pending", "_end_pending"))
        dart = self.import_tools()["parts"]["dart"]
        self.assertEqual(dart["status"], "disabled")
        self.assertIn("_cancel_pending_requests", dart["reason"])

    def test_renamed_cache_method_still_imports_and_reports_cache_disabled(self):
        (self.root / "solidlsp/ls.py").write_text(SOLID_LS_RENAMED)
        report = self.import_tools()
        self.assertTrue(report["tool"])
        cache = report["parts"]["symbol-cache"]
        self.assertEqual(cache["status"], "disabled")
        self.assertIn("_save_raw_document_symbols_cache", cache["reason"])
        self.assertEqual(report["parts"]["dart"]["status"], "enabled")

    def test_installer_reports_the_recorded_disable_in_one_line(self):
        (self.root / "serena/tools/tools_base.py").write_text(TOOLS_BASE_RENAMED)
        self.import_tools()
        result = installer.reconcile(self.root / "serena", "2.1.0", SOURCE, True)
        self.assertEqual(result["status"], "ready")
        # The stub package has nothing the other parts import, so they are off too.
        self.assertEqual(
            [entry["part"] for entry in result["disabled"]],
            ["dart", "lifecycle", "outside-places", "python", "worktrees"],
        )
        self.assertIn("OMA dart adapter disabled:", result["degraded"])
        self.assertIn("ToolMarkerSymbolicRead", result["degraded"])


if __name__ == "__main__":
    unittest.main()
