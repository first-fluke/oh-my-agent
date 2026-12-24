import contextlib
import importlib.util
import itertools
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path, PurePosixPath, PureWindowsPath
from types import SimpleNamespace
from unittest import mock

from solidlsp.language_servers import dart_language_server
from solidlsp.ls_exceptions import SolidLSPException
from solidlsp.ls_process import LanguageServerInterface
from solidlsp.ls_utils import FileUtils, PlatformId, PlatformUtils
from solidlsp.lsp_protocol_handler.server import LSPError
from solidlsp.settings import SolidLSPSettings


def load(name):
    spec = importlib.util.spec_from_file_location(
        name, Path(__file__).resolve().parents[2] / "cli/assets/serena" / (name + ".py")
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


adapter = load("oma_dart")
client = load("dart_check")


class DiagnosticsTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.source = self.root / "main.dart"
        self.source.write_text("int value = 1;\n")
        self.calls = []
        self.ls = SimpleNamespace(
            server=SimpleNamespace(_request_timeout=9, send_request=self.send),
            open_file=lambda _: contextlib.nullcontext(),
            _published_diagnostics_condition=threading.Condition(),
            _published_diagnostics={},
            _oma_analysis=adapter.AnalysisBarrier(),
            _oma_workspace=None,
            repository_root_path=str(self.root),
        )

    def send(self, method):
        self.calls.append(method)
        self.ls._oma_analysis.notify(True)
        self.ls._oma_analysis.notify(False)

    def test_empty_diagnostics_require_completion_barrier(self):
        self.assertEqual(adapter.collect(self.ls, self.root, self.root, 2), {})
        self.assertEqual(self.calls, ["dart/reanalyze"])
        self.assertEqual(self.ls.server._request_timeout, 9)

    def test_timeout_or_unsupported_method_never_passes(self):
        def fail(method):
            raise TimeoutError("analysis not complete")

        self.ls.server.send_request = fail
        with self.assertRaises(TimeoutError):
            adapter.collect(self.ls, self.root, self.root, 2)
        self.assertEqual(self.ls.server._request_timeout, 9)

    def test_changed_inputs_fail(self):
        def edit(method):
            self.source.write_text("int value = 'changed';\n")
            self.send(method)

        self.ls.server.send_request = edit
        with self.assertRaisesRegex(RuntimeError, "changed during"):
            adapter.collect(self.ls, self.root, self.root, 2)

    def test_collects_unchanged_consumers_but_not_other_packages(self):
        package, other = self.root / "app", self.root / "other/main.dart"
        for file in [package / "main.dart", package / "consumer.dart", other]:
            file.parent.mkdir(exist_ok=True)
            file.write_text("int getValue() => value;")
        consumer = package / "consumer.dart"
        error = {"message": "wrong type", "severity": 1}
        self.ls._published_diagnostics = {
            consumer.as_uri(): [error],
            other.as_uri(): [error],
        }
        self.assertEqual(
            adapter.collect(self.ls, package, self.root, 2),
            {str(Path("app/consumer.dart")): [error]},
        )

    def test_unmatched_diagnostics_fail_instead_of_vanishing(self):
        error = {"message": "wrong type", "severity": 1}
        for uri in [
            "untitled:main.dart",
            (self.root.parent / "oma-no-such-folder/main.dart").as_uri(),
        ]:
            self.ls._published_diagnostics = {uri: [error]}
            with self.assertRaisesRegex(ValueError, "no known file|unknown location"):
                adapter.collect(self.ls, self.root, self.root, 2)
            # Nothing is reported there, so there is nothing to lose.
            self.ls._published_diagnostics = {uri: []}
            self.assertEqual(adapter.collect(self.ls, self.root, self.root, 2), {})

    def test_deleted_file_does_not_fail_the_package(self):
        # Dart publishes the empty list for it only after the analysis ended.
        self.ls._published_diagnostics = {
            (self.root / "deleted.dart").as_uri(): [{"message": "stale"}]
        }
        self.assertEqual(adapter.collect(self.ls, self.root, self.root, 2), {})

    def test_file_uris_become_paths_on_every_platform(self):
        for uri, flavour, path in [
            ("file:///C:/x/main.dart", PureWindowsPath, "C:/x/main.dart"),
            ("file:///c%3A/x/main.dart", PureWindowsPath, "C:/x/main.dart"),
            (
                "file:///C:/a%20b/%ED%95%9C/(x)+y.dart",
                PureWindowsPath,
                "C:/a b/\ud55c/(x)+y.dart",
            ),
            ("file://server/share/x.dart", PureWindowsPath, "//server/share/x.dart"),
            ("file:///x/main.dart", PurePosixPath, "/x/main.dart"),
            ("file:///a%20b/%ED%95%9C.dart", PurePosixPath, "/a b/\ud55c.dart"),
        ]:
            with self.subTest(uri=uri):
                self.assertEqual(adapter.uri_to_path(uri, flavour), flavour(path))
        for uri, flavour in [
            ("file:///x/main.dart", PureWindowsPath),
            ("untitled:main.dart", PurePosixPath),
            ("https://example.com/main.dart", PurePosixPath),
        ]:
            with self.subTest(uri=uri), self.assertRaises(ValueError):
                adapter.uri_to_path(uri, flavour)

    def test_file_diagnostics_ignore_how_the_uri_is_escaped(self):
        folder = self.root / "odd (x)+y@z"
        folder.mkdir()
        file = folder / "main.dart"
        file.write_text("")
        error = {"message": "wrong type", "severity": 1}
        # Python escapes these characters in a URI and Dart does not.
        self.assertIn("%28x%29", file.as_uri())
        self.ls._published_diagnostics = {
            self.root.as_uri() + "/odd%20(x)+y@z/main.dart": [error],
            self.source.as_uri(): [{"message": "another file"}],
        }
        self.ls._validate_text_document_diagnostics_request = lambda *_: file.as_uri()
        self.ls._filter_diagnostics = lambda diagnostics, *_: diagnostics
        self.assertEqual(adapter.file_diagnostics(self.ls, "main.dart"), [error])

    def test_mise_dart_is_the_sdk_binary_and_not_the_flutter_script(self):
        flutter = self.root / "flutter/bin/flutter"
        sdk = flutter.parent / "cache/dart-sdk/bin"
        sdk.mkdir(parents=True)
        script = flutter.parent / "dart"
        script.write_text("#!/bin/sh")
        found = {"flutter": str(flutter), "dart": str(script)}

        def which(tool, root):
            self.assertEqual(root, self.root)
            if tool not in found:
                raise subprocess.CalledProcessError(1, "mise")
            return found[tool]

        # No SDK downloaded yet: the script works as Dart, except on Windows.
        self.assertEqual(adapter.mise_dart(self.root, which, False), str(script))
        with self.assertRaisesRegex(ValueError, "dart.exe"):
            adapter.mise_dart(self.root, which, True)

        for windows, name in [(True, "dart.exe"), (False, "dart")]:
            (sdk / name).write_text("SDK")
            self.assertEqual(
                Path(adapter.mise_dart(self.root, which, windows)), sdk / name
            )

        # Dart without Flutter.
        del found["flutter"]
        found["dart"] = str(sdk / "dart.exe")
        self.assertEqual(
            adapter.mise_dart(self.root, which, True), str(sdk / "dart.exe")
        )

    def test_check_output_survives_a_narrow_code_page(self):
        result = subprocess.run(
            [sys.executable, client.__file__, "--root", str(self.root)]
            + ["--url", "http://127.0.0.1:1/mcp"]
            + ["--dart-sdk", str(self.root / "caf\u00e9-\ud55c")],
            env={**os.environ, "PYTHONIOENCODING": "ascii"},
            capture_output=True,
        )
        self.assertEqual(result.returncode, 2)
        self.assertIn("caf\u00e9-\ud55c", result.stderr.decode("utf-8"))

    def test_sdk_and_completion_validation(self):
        # validate_result(result, root, package, expected_sdk) -> (diagnostics,
        # sdk_version); it also pins the repository the analysis came from.
        result = {
            "complete": True,
            "project_root": str(self.root),
            "scope": ".",
            "sdk_executable": str(self.source),
            "sdk_version": "3.13.4",
            "diagnostics": {},
        }
        sdk = self.source.resolve()
        self.assertEqual(
            client.validate_result(result, self.root, ".", sdk),
            ({}, "3.13.4"),
        )
        for invalid in [
            dict(result, complete=False),
            dict(result, scope="other"),
            dict(result, project_root="/elsewhere"),
            dict(result, sdk_executable="/wrong/dart"),
            dict(result, sdk_version=""),
            dict(result, diagnostics=None),
        ]:
            with self.assertRaises(ValueError):
                client.validate_result(invalid, self.root, ".", sdk)

    def test_partial_staging_rejected_without_modifying_files(self):
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        subprocess.run(["git", "-C", str(self.root), "add", "."], check=True)
        client.check_index(self.root, ".")
        self.source.write_text("int value = 2;\n")
        with self.assertRaisesRegex(ValueError, "differ from the index"):
            client.check_index(self.root, ".")
        self.assertEqual(self.source.read_text(), "int value = 2;\n")

    def test_old_idle_and_missing_completion_cannot_pass(self):
        barrier = adapter.AnalysisBarrier()
        barrier.notify(True)
        barrier.notify(False)
        with self.assertRaises(TimeoutError):
            barrier.wait(barrier.started, 0.001)
        previous = barrier.started
        barrier.notify(True)
        with self.assertRaises(TimeoutError):
            barrier.wait(previous, 0.001)
        barrier.notify(False)
        barrier.wait(previous, 0.001)

    def test_a_request_waits_for_the_analysis_that_is_running(self):
        # Dart reports no new start while it is busy, so none could be awaited.
        self.ls._oma_analysis.notify(True)
        with self.assertRaisesRegex(TimeoutError, "is analyzing, 1 analyses begun"):
            adapter.refresh(self.ls, 0.001)
        self.assertEqual(self.calls, [])


REFUSED = LSPError(-32007, "File is not being analyzed")
MODIFIED = LSPError(-32801, "Document was modified before operation completed")
# Dart says nothing; forgets the request, because it builds a new analysis; finds
# nothing any more and builds one after that; or finds nothing, because a source
# is gone and it has to read all files again.
SILENT, BUILDS, BUILDS_LATER, GONE = (object() for _ in range(4))
# The marker and the probe.
OPEN = ["didOpen", "didOpen"]
REOPEN = ["didClose", "didClose", *OPEN]
# Is Dart there? The question. Has Dart started over?
SEARCH = ["hover", "references", "didChange"]


class FakeDart(LanguageServerInterface):
    """Upstream's own code for requests, with Dart at the other end."""

    def __init__(self, events):
        super().__init__("dart", lambda _: 0, request_timeout=235)
        self.events = events
        self.labels = True
        self.finishes = True
        self.open = []
        # What comes for the next requests and changes; after that Dart finds nothing.
        self.replies = iter([])

    def is_running(self):
        return True

    def _start(self):
        pass

    def _stop(self, timeout):
        pass

    def publish(self, method, **params):
        self._receive_payload({"method": method, "params": params})

    def work(self, busy):
        self.publish("$/analyzerStatus", isAnalyzing=busy)
        self.events.append("busy" if busy else "idle")

    def start_over(self):
        for uri in self.open:
            self.publish(adapter.LABELS, uri=uri, labels=[])

    def _send_payload(self, payload):
        method = payload["method"].rsplit("/", 1)[-1]
        params = payload.get("params")
        if method == "didChangeWorkspaceFolders":
            changes = params["event"].items()
            self.events.append(
                {
                    kind: [adapter.uri_to_path(folder["uri"]) for folder in folders]
                    for kind, folders in changes
                }
            )
            return
        if method == "didChangeWatchedFiles":
            return  # Dart ignores it.
        self.events.append(method)
        if method == "didClose":
            self.open.remove(params["textDocument"]["uri"])
            return
        if method == "didOpen":
            self.open.append(params["textDocument"]["uri"])
            if self.labels:
                self.publish(adapter.LABELS, uri=self.open[-1], labels=[])
            return
        reply = next(self.replies, [])
        if isinstance(reply, LSPError):
            if "id" in payload:
                error = reply.to_lsp()
                self._receive_payload({"id": payload["id"], "error": error})
            return
        if "id" in payload and reply not in (SILENT, BUILDS):
            found = [] if reply in (BUILDS_LATER, GONE) else reply
            self._receive_payload({"id": payload["id"], "result": found})
        if reply in (BUILDS, BUILDS_LATER):
            self.publish(adapter.DIAGNOSTICS, uri=self.open[0], diagnostics=[])
            self.start_over()
        elif reply is GONE:
            self.work(True)
            self.start_over()
            if self.finishes:
                threading.Timer(0.02, self.work, [False]).start()
        elif "id" not in payload and reply is not SILENT:
            self.publish(adapter.LABELS, uri=params["textDocument"]["uri"], labels=[])


class FakeServer:
    """Upstream's class as far as the adapter needs it, with Dart's behaviour."""

    server_started = True

    def __init__(self, config, repository_root_path, settings):
        self.repository_root_path = repository_root_path
        self.custom_settings = {"initializationOptions": settings}
        self.analysis_complete = threading.Event()
        self.events = []
        self.opened = []
        self.open_file_buffers = {}
        self.server = FakeDart(self.events)
        self.server.on_any_notification(self._observe_server_notification)

    def _get_process_launch_info(self):
        return SimpleNamespace(cmd=["dart"])

    def _create_initialize_params(self):
        options = self.custom_settings["initializationOptions"] or {}
        return {"initializationOptions": options, "workspaceFolders": ["project"]}

    def is_ignored_path(self, relative_path):
        return Path(relative_path).name == "ignored"

    def stop(self):
        self.events.append("stop")

    @contextlib.contextmanager
    def open_file(self, relative_file_path, open_in_ls=True):
        self.opened.append((relative_file_path, open_in_ls))
        yield SimpleNamespace(contents="", split_lines=list)

    def request_containing_symbol(self, relative_file_path, *_, **__):
        with self.open_file(relative_file_path):
            return None

    def request_definition(self, *_):
        return self.server.send_request("textDocument/definition", {})

    def request_hover(self, *_):
        return self.server.send_request("textDocument/hover", {})

    def request_references(self, *_):
        return self.server.send_request("textDocument/references", {})


class PackageCase(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()

        class Server(FakeServer):
            pass

        for name in adapter.REQUIRED_MEMBERS:
            if not hasattr(Server, name):
                setattr(Server, name, classmethod(lambda *_: None))
        for name, value in [("DartLanguageServer", Server), ("_installed", False)]:
            self.addCleanup(setattr, adapter, name, getattr(adapter, name))
            setattr(adapter, name, value)
        adapter.install_dart_adapter()
        self.server_class = Server

    def server(self, options=None):
        options = options or {"onlyAnalyzeProjectsWithOpenFiles": True}
        ls = self.server_class(None, str(self.root), options)
        self.params = ls._create_initialize_params()
        return ls

    def package(self, folder, depends=(), source="", known=None):
        """`known`: what `pub get` found, by name the folder; None before it."""
        path = self.root / folder
        (path / "lib").mkdir(parents=True)
        lines = [f"name: {path.name}", "dependencies:"]
        lines += [f"  {other}: any" for other in depends]
        (path / "pubspec.yaml").write_text("\n".join(lines) + "\n")
        (path / "lib/main.dart").write_text(source)
        if known is not None:
            self.pub_get(folder, known)
        return path

    def pub_get(self, folder, known):
        tool = self.root / folder / ".dart_tool"
        tool.mkdir(exist_ok=True)
        entries = [
            {
                "name": name,
                "rootUri": Path(os.path.relpath(self.root / to, tool)).as_posix(),
            }
            for name, to in known.items()
        ]
        (tool / "package_config.json").write_text(json.dumps({"packages": entries}))


class PackageTests(PackageCase):
    def using(self, path):
        found = adapter.packages_using(self.server(), path)
        return sorted(p.folder.relative_to(self.root).as_posix() for p in found)

    def test_start_does_not_wait_for_an_analysis_that_never_begins(self):
        for options, waits in [
            ({"onlyAnalyzeProjectsWithOpenFiles": True}, False),
            ({"onlyAnalyzeProjectsWithOpenFiles": False}, True),
            (None, True),
        ]:
            with self.subTest(options=options):
                server = self.server_class(None, "/root", options)
                self.assertEqual(server.analysis_complete.is_set(), not waits)

    def test_the_server_starts_without_the_project(self):
        options = {"onlyAnalyzeProjectsWithOpenFiles": True, "closingLabels": False}
        ls = self.server(options)
        # Open files must not decide what is analyzed.
        self.assertEqual(
            self.params["initializationOptions"],
            {"onlyAnalyzeProjectsWithOpenFiles": False, "closingLabels": True},
        )
        marker = ls._oma_workspace.marker
        [folder] = self.params["workspaceFolders"]
        self.assertEqual(adapter.uri_to_path(folder["uri"]), marker.parent)
        self.assertFalse(marker.is_relative_to(self.root))

        # Who wants everything analyzed keeps what upstream does.
        ls = self.server({"onlyAnalyzeProjectsWithOpenFiles": False})
        self.assertEqual(self.params["workspaceFolders"], ["project"])
        self.package("app")
        ls.server.replies = iter([REFUSED])
        with self.assertRaisesRegex(SolidLSPException, "not being analyzed"):
            ls.request_references("app/lib/main.dart", 0, 0)
        self.assertEqual(ls.events, ["references"])

    def test_a_question_waits_until_its_packages_are_loaded(self):
        core = self.package("core", known={"core": "core"})
        app = self.package("app", ["core"], known={"app": "app", "core": "core"})
        ls = self.server()
        first = ls._oma_workspace.marker.parent
        ls.request_hover("core/lib/main.dart", 0, 0)
        second = ls._oma_workspace.marker.parent
        loaded = {"added": [core, second], "removed": [first]}
        self.assertEqual(ls.events, [loaded, *OPEN, "hover"])

        ls.events.clear()
        ls.request_definition("core/lib/main.dart", 0, 0)
        self.assertEqual(ls.events, ["definition"])

        ls.events.clear()
        ls.request_references("core/lib/main.dart", 0, 0)
        self.assertEqual(ls.events[0]["added"][:2], [core, app])
        self.assertEqual(ls.events[1:], [*REOPEN, *SEARCH])

    def test_dart_does_not_hear_of_files_that_are_only_read(self):
        self.package("app")
        start = {"line": 0, "character": 0}
        uses = [
            {"relativePath": path, "range": {"start": start}}
            for path in ("app/lib/a.dart", "app/lib/a.dart", "app/lib/b.dart")
        ]
        ls = self.server()
        ls.server.replies = iter([[], uses])
        ls.request_referencing_symbols("app/lib/main.dart", 0, 0)
        self.assertEqual(ls.opened.pop(0), ("app/lib/main.dart", True))
        self.assertEqual(
            set(ls.opened), {("app/lib/a.dart", False), ("app/lib/b.dart", False)}
        )
        # Whoever wants to change a file afterwards still has to tell Dart.
        with ls.open_file("app/lib/a.dart"):
            self.assertEqual(ls.opened[-1], ("app/lib/a.dart", True))

    def test_dart_reads_changed_files_again(self):
        changes = [
            {"uri": (self.root / path).resolve().as_uri(), "type": kind}
            for path, kind in [
                ("app/lib/main.dart", adapter.FileChangeType.Changed),
                ("app/lib/new.dart", adapter.FileChangeType.Created),
                ("app/lib/old.dart", adapter.FileChangeType.Deleted),
                ("app/tool.py", adapter.FileChangeType.Changed),
                ("../elsewhere.dart", adapter.FileChangeType.Changed),
            ]
        ]
        ls = self.server()
        notify = ls.server.notify
        notify.did_close_text_document = close = mock.Mock()
        notify.did_change_watched_files({"changes": changes})
        changed = (self.root / "app/lib/main.dart").as_uri()
        close.assert_called_once_with({"textDocument": {"uri": changed}})
        # Serena itself tells Dart about a file that it has open.
        ls.open_file_buffers[changed] = None
        notify.did_change_watched_files({"changes": changes})
        close.assert_called_once()

    def test_packages_are_loaded_again_when_their_settings_change(self):
        self.package("app")
        self.package("core", known={"core": "core"})
        ls = self.server()

        def ask_both():
            ls.events.clear()
            for package in ("app", "core"):
                ls.request_hover(f"{package}/lib/main.dart", 0, 0)
            return ls.events

        ask_both()
        for path, again in [
            ("app/pubspec.yaml", True),
            ("app/analysis_options.yaml", True),
            ("core/.dart_tool/package_config.json", True),
            ("app/pubspec.lock", False),
            ("app/lib/main.dart", False),
        ]:
            with self.subTest(path=path):
                with (self.root / path).open("a") as file:
                    file.write("\n")
                # Once for both, because Dart builds them together.
                events = ask_both()
                if again:
                    self.assertEqual(events.pop(0)["added"][0], self.root / "app")
                    self.assertEqual(events[: len(REOPEN)], REOPEN)
                    del events[: len(REOPEN)]
                self.assertEqual(events, ["hover", "hover"])

    def test_a_package_that_does_not_load_gives_an_error_and_no_answer(self):
        self.package("app")
        ls = self.server()
        ls.server.labels = False
        uri = (self.root / "app/lib/main.dart").as_uri()
        with self.assertRaisesRegex(TimeoutError, "app.*could be incomplete.*idle"):
            adapter.load(ls, [adapter.read_package(self.root / "app")], 0.001)
        # Labels for another file say nothing about the folders.
        ls._observe_server_notification(adapter.LABELS, {"uri": uri})
        with self.assertRaises(TimeoutError):
            adapter.load(ls, [adapter.read_package(self.root / "app")], 0.001)
        self.assertNotIn("references", ls.events)

    def test_packages_that_can_use_a_file(self):
        self.package("core")
        self.package("ui", ["core"])
        self.package("app", ["ui"])
        self.package("other")
        self.package("ignored", ["core"])
        self.package("pinned", ["core"], known={"pinned": "pinned", "core": "cache"})
        template = self.package("template") / "pubspec.yaml"
        template.write_text("name: {{name}}\ndependencies:\n  core: any\n")
        self.assertEqual(self.using("core/lib/main.dart"), ["app", "core", "ui"])
        self.assertEqual(self.using("app/lib/main.dart"), ["app"])
        # A script outside of every package.
        (self.root / "script.dart").write_text("")
        self.assertEqual(self.using("script.dart"), ["."])

    def test_imports_that_lead_nowhere_are_an_error_and_not_an_empty_answer(self):
        for source, known, complete in [
            ("import 'names.dart';", None, True),
            ("// import 'package:app/names.dart';", None, True),
            ("import 'package:app/names.dart';", None, False),
            ("export 'a' if\n  (dart.library.io) 'package:io/io.dart';", None, False),
            ("import 'package:app/names.dart';", {"app": "app"}, True),
            # Added to pubspec.yaml after the last `pub get`.
            ("import 'package:core/core.dart';", {"app": "app"}, False),
        ]:
            with self.subTest(source=source, known=known):
                self.package("app", ["core"], source, known)
                ls = self.server()
                place = ("app/lib/main.dart", 0, 0)
                if complete:
                    self.assertEqual(ls.request_references(*place), [])
                    self.assertEqual(ls.request_definition(*place), [])
                else:
                    with self.assertRaisesRegex(RuntimeError, "in app .*pub get"):
                        ls.request_references(*place)
                    self.assertEqual(ls.events, [])
                    with self.assertRaisesRegex(RuntimeError, "in app .*pub get"):
                        ls.request_definition(*place)
                shutil.rmtree(self.root / "app")

    def test_a_file_that_is_gone_before_it_is_read_is_no_error(self):
        self.package("app", source="import 'names.dart';")
        # Like a file that a checkout replaces: listed, and then not there.
        (self.root / "app/lib/gone.dart").symlink_to("nowhere.dart")
        place = ("app/lib/main.dart", 0, 0)
        self.assertEqual(self.server().request_references(*place), [])

    def test_a_dependent_package_without_pub_get_is_named(self):
        self.package("core", known={"core": "core"})
        self.package("app", ["core"], "import 'package:core/main.dart';")
        place = ("core/lib/main.dart", 0, 0)
        with self.assertRaisesRegex(RuntimeError, r"in app \(package:core/\)"):
            self.server().request_references(*place)
        # The definition is in the package that is set up.
        self.assertEqual(self.server().request_definition(*place), [])


class StartedOverTests(PackageCase):
    """Dart starts over while it is asked, as in a checkout."""

    PLACE = ("app/lib/main.dart", 0, 0)
    RIGHT = [{"uri": "file:///main.dart"}]

    def setUp(self):
        super().setUp()
        self.set("CHECK_SECONDS", 0.01)
        self.package("app")
        self.ls = self.server()
        self.ls.request_hover(*self.PLACE)
        self.ls.events.clear()

    def set(self, name, value):
        patch = mock.patch.object(adapter, name, value)
        patch.start()
        self.addCleanup(patch.stop)

    def start_dart(self, version):
        self.ls.server.replies = iter([{"serverInfo": {"version": version}}])
        self.ls.server.send_request("initialize", {})

    def ask(self, *replies):
        """What Dart was sent, when it answers like this and then right."""
        self.ls.events.clear()
        self.ls.server.replies = iter([*replies, None, self.RIGHT, None])
        self.assertEqual(self.ls.request_references(*self.PLACE), self.RIGHT)
        return self.ls.events

    def test_a_question_is_asked_again_until_its_analysis_lasts(self):
        for happens, replies in {
            "nothing": [],
            "refused": [None, REFUSED, BUILDS],
            "forgotten": [None, BUILDS, None],
            "cut short": [None, [], BUILDS],
            "cut short, and it has built": [None, BUILDS_LATER, None],
            "the file was modified": [None, MODIFIED, None],
            "once more meanwhile": [None, BUILDS, None, None, [], BUILDS],
        }.items():
            with self.subTest(happens):
                self.assertEqual(self.ask(*replies), SEARCH * (1 + len(replies) // 3))

    def test_no_question_goes_out_while_dart_builds(self):
        self.ls.server.replies = iter([REFUSED, BUILDS, self.RIGHT, None])
        self.assertEqual(self.ls.request_references(*self.PLACE), self.RIGHT)
        self.assertEqual(self.ls.events, ["hover", "didChange", *SEARCH[1:]])

    def test_a_search_waits_until_dart_has_read_all_files_again(self):
        for version in (None, "3.13.4 (stable)"):
            self.start_dart(version)
            for happens, replies in {
                "before the question": [GONE, self.RIGHT, None],
                "during the search": [None, GONE, None],
            }.items():
                with self.subTest(happens, version=version):
                    events = self.ask(*replies)
                    self.assertIn("references", events[events.index("idle") :])

    def test_a_search_that_finds_everything_does_not_wait_for_the_analysis(self):
        self.set("ANSWER_TIMEOUT", 5)
        self.ls.server.finishes = False
        # A new analysis looks for all files before its first search.
        self.ls.server.work(True)
        self.assertEqual(self.ask(None, BUILDS, None), SEARCH * 2)
        # Since 3.14 every search does when Dart has forgotten them.
        for version in ("3.14.0 (stable)", "4.0.0"):
            with self.subTest(version=version):
                self.start_dart(version)
                events = self.ask(None, GONE, None)
                events.remove("busy")
                self.assertEqual(events, SEARCH * 2)

    def test_an_answer_about_one_file_needs_no_second_request(self):
        self.assertEqual(self.ls.request_definition(*self.PLACE), [])
        self.assertEqual(self.ls.events, ["definition"])

        self.ls.events.clear()
        self.ls.server.replies = iter([REFUSED, BUILDS, self.RIGHT])
        self.assertEqual(self.ls.request_definition(*self.PLACE), self.RIGHT)
        self.assertEqual(self.ls.events, ["definition", "didChange", "definition"])

    def test_a_question_can_come_before_any_folder_is_loaded(self):
        ls = self.server()
        ls.server.replies = iter([REFUSED, None, self.RIGHT])
        method = "textDocument/documentSymbol"
        self.assertEqual(ls.server.send_request(method, {}), self.RIGHT)
        asked = "documentSymbol"
        self.assertEqual(ls.events, [asked, *OPEN, "didChange", asked])

    def test_an_error_that_has_to_do_with_the_question_is_handed_on(self):
        self.ls.server.replies = iter([None, LSPError(-32602, "no such line")])
        with self.assertRaisesRegex(SolidLSPException, "no such line"):
            self.ls.request_references(*self.PLACE)
        self.assertEqual(self.ls.events, SEARCH)

    def test_no_answer_in_time_is_an_error(self):
        self.set("ANSWER_TIMEOUT", 0.05)
        for replies, loads in [
            ([None, SILENT], []),
            # Then Dart has no analysis, perhaps because it failed to build one.
            (itertools.repeat(REFUSED), REOPEN),
        ]:
            with self.subTest(loads=loads):
                self.ls.server.replies = iter(replies)
                with self.assertRaisesRegex(
                    TimeoutError, "/references .*is idle.* says nothing .*Ask again"
                ):
                    self.ls.request_references(*self.PLACE)
                self.assertEqual(self.ls.server._request_timeout, 235)
                sent = [event for event in self.ask() if isinstance(event, str)]
                self.assertEqual(sent, [*loads, *SEARCH])

    def test_a_stuck_server_is_stopped_but_not_one_at_work(self):
        self.set("CONTROL_TIMEOUT", 0.01)
        # Dart 3.7.1 waits for the search that it forgot, and so does all the rest.
        lost = [None, BUILDS, SILENT, SILENT]
        self.ls.server.replies = iter([*lost, SILENT])
        with self.assertRaisesRegex(TimeoutError, "Ask again"):
            self.ls.request_references(*self.PLACE)
        self.assertEqual(self.ls.events, [*SEARCH, "hover", "hover", "stop"])

        self.ls._oma_analysis.notify(True)
        waits = [*SEARCH, "hover", "didChange"]
        self.assertEqual(self.ask(*lost, None), [*waits, *SEARCH])


class SdkTests(unittest.TestCase):
    """Which SDK starts. Of Serena's own code only the download is replaced."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.downloads = []
        self.online = True
        self.replace(FileUtils, "download_and_extract_archive_verified", self.fetch)
        self.install()

    def replace(self, owner, name, value):
        patch = mock.patch.object(owner, name, value)
        patch.start()
        self.addCleanup(patch.stop)

    def install(self, pinned="3.7.1", macos=""):
        """The adapter on a class of its own; the real one stays as it is."""
        upstream = dart_language_server.DartLanguageServer
        self.server = type("DartLanguageServer", (upstream,), {})
        self.replace(adapter, "DartLanguageServer", self.server)
        self.replace(adapter, "_installed", False)
        self.replace(adapter.platform, "mac_ver", lambda: (macos, ("", "", ""), ""))
        hashes = dart_language_server.INITIAL_DART_SDK_SHA256_BY_PLATFORM
        for name, value in [("VERSION", pinned), ("SHA256_BY_PLATFORM", hashes)]:
            self.replace(dart_language_server, f"DEFAULT_DART_SDK_{name}", value)
        adapter.install_dart_adapter()

    def settings(self, home="home", **dart):
        return SolidLSPSettings(str(self.root / home), "", {"dart": dart})

    def home(self):
        return Path(self.server.ls_resources_dir(self.settings()))

    @property
    def default(self):
        return self.home() / f"dart-sdk-{adapter.DART_VERSION}"

    def fetch(self, url, target, kind, expected_sha256, allowed_hosts):
        self.downloads.append((url.split("/release/")[1], expected_sha256))
        if not self.online:
            raise SolidLSPException("Error extracting archive.")
        self.unpack(Path(target), url.split("/release/")[1].split("/")[0])

    def unpack(self, folder, version):
        (folder / "dart-sdk/bin").mkdir(parents=True)
        for name in ("dart", "dart.exe"):
            (folder / "dart-sdk/bin" / name).touch()
        (folder / "dart-sdk/version").write_text(f"{version}\n")

    def start(self, **dart):
        """The version that starts, once every download has ended."""
        command = self.server._setup_runtime_dependencies(self.settings(**dart))
        self.with_option = adapter.DART_OPTION in command
        for thread in threading.enumerate():
            if thread.name == "oma-dart-sdk":
                thread.join(30)
        program = Path(command[0] if isinstance(command, list) else command.split()[0])
        return (program.parents[1] / "version").read_text().strip()

    def test_the_default_has_a_hash_for_every_platform_of_serena(self):
        archives = {
            "linux-x64": "linux-x64",
            "win-x64": "windows-x64",
            "win-arm64": "windows-arm64",
            "osx-x64": "macos-x64",
            "osx-arm64": "macos-arm64",
        }
        serena = dart_language_server.INITIAL_DART_SDK_SHA256_BY_PLATFORM
        self.assertEqual(serena.keys(), archives.keys())
        for name, archive in archives.items():
            with self.subTest(platform=name):
                here = mock.Mock(return_value=PlatformId(name))
                self.replace(PlatformUtils, "get_platform_id", here)
                self.server._setup_runtime_dependencies(self.settings(name))
                url, sha256 = self.downloads.pop()
                version = adapter.DART_VERSION
                self.assertEqual(url, f"{version}/sdk/dartsdk-{archive}-release.zip")
                self.assertEqual(sha256, adapter.DART_SHA256[name])
                self.assertRegex(sha256, "^[0-9a-f]{64}$")

    def test_a_newer_pin_of_serena_and_an_old_macos_keep_their_version(self):
        for pinned, macos, version in [
            ("3.7.1", "14.0", adapter.DART_VERSION),
            ("3.7.1", "13.7.8", "3.7.1"),
            ("99.0.0", "27.3", "99.0.0"),
        ]:
            with self.subTest(pinned=pinned, macos=macos):
                self.install(pinned, macos)
                shutil.rmtree(self.home())
                self.assertEqual(self.start(), version)

    def test_what_the_user_has_set_comes_first(self):
        self.unpack(self.home(), "3.7.1")
        self.unpack(self.root, "3.9.0")
        name = "dart.exe" if os.name == "nt" else "dart"
        program = self.root / "dart-sdk/bin" / name
        program.chmod(0o755)
        self.assertEqual(self.start(dart_executable=str(program)), "3.9.0")
        self.assertEqual(self.downloads, [])
        self.assertEqual(self.start(dart_sdk_version="3.7.1"), "3.7.1")
        self.assertEqual(self.downloads, [])
        self.assertEqual(self.start(dart_sdk_version="3.13.4"), "3.13.4")
        self.assertEqual(len(self.downloads), 1)
        self.online = False
        # No other version takes the place of this one.
        with self.assertRaisesRegex(SolidLSPException, "Error extracting"):
            self.start(dart_sdk_version="3.12.0")

    def test_an_sdk_that_is_there_starts_until_the_default_is_downloaded(self):
        self.unpack(self.home(), "3.7.1")
        self.unpack(self.home() / "dart-sdk-3.10.0", "3.10.0")
        self.online = False
        for attempt in (1, 2):
            with self.assertLogs(adapter.log, "WARNING") as logged:
                self.assertEqual(self.start(), "3.10.0")
            self.assertIn("is still missing", logged.output[0])
            self.assertEqual(len(self.downloads), attempt)
            self.assertFalse((self.default / "dart-sdk").exists())
        self.online = True
        self.assertEqual(self.start(), "3.10.0")
        self.assertEqual(self.start(), adapter.DART_VERSION)
        self.assertEqual(len(self.downloads), 3)
        self.online = False
        self.assertEqual(self.start(), adapter.DART_VERSION)
        self.assertEqual(len(self.downloads), 3)

    def test_our_version_in_another_folder_is_enough_without_a_network(self):
        self.unpack(self.home() / "dart-sdk-latest", adapter.DART_VERSION)
        self.online = False
        with self.assertLogs(adapter.log, "WARNING"):
            self.assertEqual(self.start(), adapter.DART_VERSION)

    def test_only_our_version_gets_the_option(self):
        self.unpack(self.home(), "3.7.1")
        for version, with_option, dart in [
            ("3.7.1", False, {}),  # until our version is there
            (adapter.DART_VERSION, True, {}),
            ("3.13.4", False, {"dart_sdk_version": "3.13.4"}),
            (adapter.DART_VERSION, True, {"dart_sdk_version": adapter.DART_VERSION}),
        ]:
            with self.subTest(version=version, dart=dart):
                self.assertEqual(self.start(**dart), version)
                self.assertEqual(self.with_option, with_option)

    def test_the_first_start_ever_needs_the_download(self):
        unpack = self.unpack

        def fill_the_disk(*args):
            unpack(*args)
            raise SolidLSPException("Error extracting archive.")

        self.unpack = fill_the_disk
        for self.online in (False, True):
            with self.assertRaisesRegex(SolidLSPException, "Error extracting"):
                self.start()
            self.assertFalse((self.default / "dart-sdk").exists())
        self.unpack = unpack
        self.assertEqual(self.start(), adapter.DART_VERSION)

    def test_an_sdk_that_was_cut_off_is_downloaded_again(self):
        half = self.default / "dart-sdk/bin/half"
        for settings in ({}, {"dart_sdk_version": adapter.DART_VERSION}):
            with self.subTest(settings=settings):
                shutil.rmtree(self.default, ignore_errors=True)
                self.unpack(self.default, adapter.DART_VERSION)
                (self.default / adapter.UNFINISHED).touch()
                half.touch()
                self.downloads.clear()
                self.assertEqual(self.start(**settings), adapter.DART_VERSION)
                self.assertEqual(len(self.downloads), 1)
                self.assertFalse(half.exists())

    def test_one_download_is_enough_for_all_that_start_at_once(self):
        unpack, started = self.unpack, threading.Barrier(4)

        def slowly(*args):
            threading.Event().wait(0.2)
            unpack(*args)

        self.unpack = slowly
        found = []

        def start():
            started.wait()
            found.append(self.start())

        starts = [threading.Thread(target=start) for _ in range(4)]
        for thread in starts:
            thread.start()
        for thread in starts:
            thread.join(30)
        self.assertEqual(found, [adapter.DART_VERSION] * 4)
        self.assertEqual(len(self.downloads), 1)


if __name__ == "__main__":
    unittest.main()
