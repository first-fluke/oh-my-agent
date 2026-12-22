import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[2] / "cli/assets/serena"
spec = importlib.util.spec_from_file_location("installer", SOURCE / "install.py")
installer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(installer)

# What installs patched before the guard appended to serena/tools/__init__.py.
LEGACY = (
    "from .oma_dart import GetDartProjectDiagnosticsTool\n"
    "from .oma_symbol_cache import install_symbol_cache as _install_symbol_cache\n"
    "_install_symbol_cache()\n"
)


class InstallerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.package = Path(self.temp.name)
        (self.package / "tools").mkdir()
        self.init = self.package / "tools/__init__.py"
        self.init.write_text("# upstream\n")

    def test_upgrade_removing_adapter_is_repaired_idempotently(self):
        first = installer.reconcile(self.package, "2.1.0", SOURCE)
        self.assertTrue(first["changed"])
        self.assertFalse(installer.reconcile(self.package, "2.1.0", SOURCE)["changed"])
        self.init.write_text("# upgraded upstream\n")
        (self.package / "tools/oma_dart.py").unlink()
        repaired = installer.reconcile(self.package, "2.1.0", SOURCE)
        self.assertTrue(repaired["changed"])
        self.assertEqual(repaired["revision"], first["revision"])
        self.assertIn("# upgraded upstream", self.init.read_text())
        self.assertEqual(self.init.read_text().count(installer.BLOCK_START), 1)

    def test_check_and_unsupported_versions_never_write(self):
        self.assertEqual(
            installer.reconcile(self.package, "2.1.0", SOURCE, True)["status"],
            "missing",
        )
        unsupported = installer.reconcile(self.package, "9.0.0", SOURCE)
        self.assertEqual(unsupported["status"], "unsupported")
        self.assertIn("9.0.0", unsupported["error"])
        self.assertIn(">=2.0.0", unsupported["error"])
        self.assertIn("<3.0.0", unsupported["error"])
        self.assertEqual(self.init.read_text(), "# upstream\n")
        self.assertFalse((self.package / "tools/oma_dart.py").exists())

    def test_supported_serena_versions_install_the_same_adapter(self):
        for version in ("2.0.0", "2.1.0", "2.5.1"):
            with self.subTest(version=version):
                result = installer.reconcile(self.package, version, SOURCE)
                self.assertEqual(result["status"], "ready")
                patched = self.init.read_text()
                self.assertIn(installer.BLOCK_START, patched)
                self.assertIn("install_dart_adapter()", patched)
                self.assertIn("_oma_install_symbol_cache()", patched)

    def test_versions_outside_the_compatibility_range_are_unsupported(self):
        for version in ("1.6.9", "1.7.0", "3.0.0"):
            with self.subTest(version=version):
                self.assertEqual(
                    installer.reconcile(self.package, version, SOURCE)["status"],
                    "unsupported",
                )

    def test_legacy_unguarded_lines_are_replaced_not_duplicated(self):
        self.init.write_text("# upstream\n" + LEGACY)
        (self.package / "tools/oma_dart.py").write_text("# stale\n")
        (self.package / "tools/oma_symbol_cache.py").write_text("# stale\n")
        result = installer.reconcile(self.package, "2.1.0", SOURCE)
        self.assertTrue(result["changed"])
        patched = self.init.read_text()
        self.assertEqual(patched.count(installer.BLOCK_START), 1)
        self.assertEqual(patched.count(installer.BLOCK_END), 1)
        # Whole lines only: the guarded block legitimately contains
        # `_oma_install_symbol_cache()`, which embeds the legacy call.
        patched_lines = {line.strip() for line in patched.splitlines()}
        for line in LEGACY.splitlines():
            self.assertNotIn(line, patched_lines)
        # A second pass must be a no-op, not a second copy of the block.
        self.assertFalse(installer.reconcile(self.package, "2.1.0", SOURCE)["changed"])

    def test_recorded_disabled_parts_are_reported_in_one_line(self):
        installer.reconcile(self.package, "2.1.0", SOURCE)
        (self.package / "tools/oma_adapter_status.json").write_text(
            json.dumps(
                {
                    "parts": {
                        "dart": {
                            "status": "disabled",
                            "reason": "ImportError: cannot import name 'Tool'",
                        },
                        "symbol-cache": {"status": "enabled"},
                    }
                }
            )
        )
        result = installer.reconcile(self.package, "2.1.0", SOURCE, True)
        self.assertEqual(result["status"], "ready")
        self.assertEqual(
            result["disabled"],
            [{"part": "dart", "reason": "ImportError: cannot import name 'Tool'"}],
        )
        self.assertEqual(
            result["degraded"],
            "OMA dart adapter disabled: ImportError: cannot import name 'Tool'",
        )

    def test_symbol_cache_patch_is_repaired_and_changes_runtime_revision(self):
        first = installer.reconcile(self.package, "2.1.0", SOURCE)
        cache = self.package / "tools/oma_symbol_cache.py"
        cache.unlink()
        self.assertEqual(
            installer.reconcile(self.package, "2.1.0", SOURCE, True)["status"],
            "missing",
        )
        self.assertTrue(installer.reconcile(self.package, "2.1.0", SOURCE)["changed"])
        self.assertIn(installer.BLOCK_START, self.init.read_text())
        source = self.package / "assets"
        source.mkdir()
        for name in ("oma_dart.py", "oma_lifecycle.py"):
            (source / name).write_text((SOURCE / name).read_text())
        (source / "oma_symbol_cache.py").write_text(
            (SOURCE / "oma_symbol_cache.py").read_text() + "\n# changed\n"
        )
        changed = installer.reconcile(self.package, "2.1.0", source)
        self.assertNotEqual(changed["revision"], first["revision"])


if __name__ == "__main__":
    unittest.main()
