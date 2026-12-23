"""Lazy start, idle stop and self-termination, on a fake clock."""

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

import psutil

from serena.ls_manager import LanguageServerManager
from solidlsp import SolidLanguageServer
from solidlsp.ls_config import LanguageServerId
from solidlsp.ls_process import LanguageServerInterface

SOURCE = Path(__file__).resolve().parents[2] / "cli/assets/serena/oma_lifecycle.py"
spec = importlib.util.spec_from_file_location("oma_lifecycle_test", SOURCE)
adapter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(adapter)
adapter.install_lifecycle()

TYPESCRIPT = LanguageServerId.TYPESCRIPT
DART = LanguageServerId.DART


class Clock:
    now = 1000.0

    def __call__(self):
        return self.now


class FakeProcess(LanguageServerInterface):
    def __init__(self, ls_id):
        super().__init__(ls_id, lambda _line: 0)
        self.running = False
        self.sent = []

    def is_running(self):
        return self.running

    def _start(self):
        self.running = True

    def _stop(self, timeout):
        self.running = False

    def _send_payload(self, payload):
        assert self.running, "message sent to a server that is not running"
        self.sent.append(payload["method"])


class FakeServer(SolidLanguageServer):
    SUFFIX = {TYPESCRIPT: ".ts", DART: ".dart"}

    def __init__(self, ls_id):
        self.ls_id = ls_id
        self.server = FakeProcess(ls_id)
        self.repository_root_path = "/project"
        self.server_started = False
        self.starts = 0
        self.saved = 0

    def _create_base_initialize_params(self):
        return {}

    def _start_server(self):
        self.starts += 1
        self.server.start()
        self.server.notify.initialized({})

    def is_ignored_path(self, relative_path, ignore_unsupported_files=True, **_):
        return not relative_path.endswith(self.SUFFIX[self.ls_id])

    def save_cache(self):
        self.saved += 1


class ServerWithCompanion(FakeServer):
    def stop(self, shutdown_timeout=2.0):
        super().stop(shutdown_timeout)


class Factory:
    def __init__(self, server=FakeServer):
        self.server = server
        self.created = []

    def create_language_server(self, ls_id):
        self.created.append(self.server(ls_id))
        return self.created[-1]


class Executor:
    def __init__(self):
        self.running = []

    def get_current_tasks(self):
        return self.running


class Case(unittest.TestCase):
    def setUp(self):
        self.clock = Clock()
        self.stopped = []
        self.lifecycle = self.make()
        previous = adapter._installed, adapter._original_issue_task
        self.addCleanup(self.restore, *previous)
        adapter._original_issue_task = lambda _executor, task, **_: task()

    @staticmethod
    def restore(installed, issue_task):
        adapter._installed = installed
        adapter._original_issue_task = issue_task

    def make(self, daemon=None, alive=lambda _pid: True):
        lifecycle = adapter.Lifecycle(
            daemon, clock=self.clock, alive=alive, terminate=self.stopped.append
        )
        adapter._installed = lifecycle
        self.executor = Executor()
        lifecycle.task_issued(self.executor)
        return lifecycle

    def manager(self, server=FakeServer):
        self.factory = Factory(server)
        project = SimpleNamespace(gather_source_files=lambda: [], project_root="/")
        return LanguageServerManager.from_languages(
            [TYPESCRIPT, DART], self.factory, project
        )

    def running(self, manager):
        return [i for i, ls in manager._language_servers.items() if ls.is_running()]


class LazyStartTests(Case):
    def test_only_the_language_of_the_requested_file_starts(self):
        manager = self.manager()
        self.assertEqual(self.running(manager), [])
        ls = manager.get_language_server("src/main.ts")
        self.assertEqual(self.running(manager), [TYPESCRIPT])
        self.assertEqual(ls.server.sent, ["initialized"])
        self.assertIs(manager.get_language_server("src/other.ts"), ls)
        self.assertEqual(ls.starts, 1)

    def test_project_wide_search_starts_a_server_with_its_first_message(self):
        manager = self.manager()
        servers = list(manager.iter_language_servers())
        self.assertEqual(self.running(manager), [])
        # Cached files can be opened for reading without the process.
        self.assertTrue(all(ls.server_started for ls in servers))
        servers[1].server.notify.did_open_text_document({})
        self.assertEqual(self.running(manager), [DART])
        self.assertEqual(
            servers[1].server.sent, ["initialized", "textDocument/didOpen"]
        )

    def test_a_server_with_companions_starts_before_it_is_used(self):
        manager = self.manager(ServerWithCompanion)
        next(manager.iter_language_servers())
        self.assertEqual(self.running(manager), [TYPESCRIPT])

    def test_housekeeping_starts_nothing(self):
        manager = self.manager()
        manager.save_all_caches()
        manager.sync_file_system_changes()
        manager.stop_all()
        self.assertEqual([ls.starts for ls in self.factory.created], [0, 0])

    def test_a_failed_start_names_the_language_and_can_be_retried(self):
        manager = self.manager()
        broken = self.factory.created[1]
        broken._start_server = lambda: (_ for _ in ()).throw(OSError("no sdk"))
        with self.assertRaisesRegex(RuntimeError, "dart: no sdk"):
            manager.get_language_server("lib/main.dart")
        # Other languages keep working, and the next call tries again.
        manager.get_language_server("src/main.ts")
        self.assertTrue(manager.get_language_server("lib/main.dart").is_running())


class IdleStopTests(Case):
    def test_only_the_unused_server_stops_and_it_comes_back(self):
        manager = self.manager()
        dart = manager.get_language_server("lib/main.dart")
        self.clock.now += 200
        typescript = manager.get_language_server("src/main.ts")
        self.clock.now += 100
        self.lifecycle.tick()
        self.assertEqual(self.running(manager), [TYPESCRIPT])
        replacement = manager.get_language_server("lib/main.dart")
        self.assertIsNot(replacement, dart)
        self.assertTrue(replacement.is_running())
        self.assertTrue(typescript.is_running())

    def test_a_running_tool_call_keeps_its_server(self):
        manager = self.manager()
        manager.get_language_server("src/main.ts")
        self.executor.running = [SimpleNamespace(logged=True)]
        self.clock.now += 10_000
        self.lifecycle.tick()
        self.assertEqual(self.running(manager), [TYPESCRIPT])

    def test_without_a_daemon_the_process_never_ends_itself(self):
        self.clock.now += 1_000_000
        self.lifecycle.tick()
        self.assertEqual(self.stopped, [])

    def test_zero_keeps_language_servers_running(self):
        self.lifecycle = self.make({**DAEMON, "languageServerIdleSeconds": 0})
        self.lifecycle._has_client = lambda: True
        manager = self.manager()
        manager.get_language_server("src/main.ts")
        self.clock.now += 500
        self.lifecycle.tick()
        self.assertEqual(self.running(manager), [TYPESCRIPT])


DAEMON = {
    "registry": "/nonexistent/registry.json",
    "key": "/project::oma",
    "port": 12345,
    "client": 1,
    "idleSeconds": 900,
    "languageServerIdleSeconds": 300,
}


class DaemonTests(Case):
    def setUp(self):
        super().setUp()
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.registry = Path(self.temp.name, "registry.json")
        self.living = {1, 2}
        self.daemon = {**DAEMON, "registry": str(self.registry)}
        self.lifecycle = self.make(self.daemon, alive=lambda pid: pid in self.living)

    def register(self, clients, port=12345, key="/project::oma"):
        self.registry.write_text(json.dumps({key: {"port": port, "clients": clients}}))

    def after(self, seconds):
        self.clock.now += seconds
        self.lifecycle.tick()
        return self.stopped

    def test_it_ends_soon_after_its_last_client_died(self):
        manager = self.manager()
        manager.get_language_server("src/main.ts")
        self.register([1, 2])
        self.living = {2}
        self.assertEqual(self.after(60), [])
        self.living = set()
        self.assertEqual(self.after(10), [])
        self.assertEqual(self.after(30), [0])
        self.assertEqual(self.running(manager), [])

    def test_a_client_that_returns_in_time_keeps_it(self):
        self.living = set()
        self.after(20)
        self.living = {3}
        self.register([3])
        self.after(20)
        self.assertEqual(self.after(20), [])

    def test_a_bridge_killed_before_it_registered_leaves_nothing(self):
        self.living = {2}
        self.assertEqual(self.after(29), [])
        self.assertEqual(self.after(1), [0])

    def test_clients_of_another_project_or_a_replacement_do_not_count(self):
        self.living = {2}
        self.register([2], key="/other::oma")
        self.assertEqual(self.after(30), [0])
        self.stopped.clear()
        self.register([2], port=12346)
        self.assertEqual(self.after(1), [0])

    def test_an_unreadable_registry_is_not_a_reason_to_end(self):
        self.living = set()
        self.registry.write_text('{"half')
        self.assertEqual(self.after(60), [])

    def test_a_running_call_gets_time_to_finish_but_not_forever(self):
        self.living = set()
        self.executor.running = [SimpleNamespace(logged=True)]
        self.assertEqual(self.after(89), [])
        self.assertEqual(self.after(1), [0])

    def test_it_ends_when_no_tool_is_called_although_a_session_is_open(self):
        self.register([1])
        self.assertEqual(self.after(899), [])
        self.lifecycle.task_issued(self.executor)
        self.assertEqual(self.after(899), [])
        self.assertEqual(self.after(1), [0])

    def test_zero_keeps_it_while_a_session_is_open(self):
        self.daemon["idleSeconds"] = 0
        self.register([1])
        self.assertEqual(self.after(1_000_000), [])

    def project(self):
        """A worktree the daemon watches, and a session that stays open."""
        root = Path(self.temp.name, "worktree")
        git = root / ".git"
        git.mkdir(parents=True)
        self.daemon["projectPaths"] = [str(root), str(git)]
        self.register([1])
        return git

    def looks(self, count):
        for _ in range(count):
            self.after(adapter.TICK_SECONDS)
        return self.stopped

    def test_it_ends_after_its_project_was_deleted_although_a_session_is_open(self):
        git = self.project()
        manager = self.manager()
        server = manager.get_language_server("src/main.ts")
        self.assertEqual(self.looks(3), [])
        # The folder can stay: on Windows while a process works in it.
        git.rmdir()
        # One look finds it, and those of 30 more seconds confirm it.
        self.assertEqual(self.looks(6), [])
        self.assertEqual(self.looks(1), [0])
        self.assertEqual(self.running(manager), [])
        # A saved cache would create the folder again.
        self.assertEqual(server.saved, 0)

    def test_a_project_that_comes_back_keeps_it(self):
        git = self.project()
        moved = git.parent.with_name("moved")
        for _ in range(3):
            git.parent.rename(moved)
            self.assertEqual(self.looks(6), [])
            moved.rename(git.parent)
            self.assertEqual(self.looks(1), [])

    def test_a_long_sleep_does_not_confirm_that_the_project_is_gone(self):
        self.project().rmdir()
        self.daemon["idleSeconds"] = 0
        self.looks(1)
        self.assertEqual(self.after(10_000), [])

    def test_a_project_out_of_reach_is_not_a_deleted_one(self):
        self.project()
        for error in (PermissionError(13, "denied"), OSError(5, "I/O error")):
            with mock.patch.object(adapter.os, "stat", side_effect=error):
                self.assertEqual(self.looks(20), [])

    def test_a_running_call_in_a_deleted_project_gets_time_to_finish(self):
        self.project().rmdir()
        self.executor.running = [SimpleNamespace(logged=True)]
        self.assertEqual(self.looks(18), [])
        self.assertEqual(self.looks(1), [0])

    def process(self):
        """A process that ends when its input closes, as a language server does."""
        process = subprocess.Popen(
            [sys.executable, "-c", "import sys; sys.stdin.read()"],
            stdin=subprocess.PIPE,
        )

        def end():
            process.kill()
            process.stdin.close()
            process.wait()

        self.addCleanup(end)
        return process, end

    def recorded(self):
        path = self.registry.with_name(f"serena-daemon-{os.getpid()}.servers.json")
        return json.loads(path.read_text("utf-8")) if path.exists() else None

    def recorded_pids(self):
        return {server["pid"] for server in self.recorded()["servers"]}

    def test_it_records_what_identifies_the_processes_of_its_language_servers(self):
        self.register([1])
        manager = self.manager()
        self.looks(1)
        self.assertIsNone(self.recorded())

        server = manager.get_language_server("src/main.ts")
        process, end = self.process()
        server.server._process = SimpleNamespace(_popen=process)
        self.looks(1)
        record = self.recorded()
        self.assertEqual(record["port"], 12345)
        self.assertEqual(record["daemon"]["pid"], os.getpid())
        self.assertIn(process.pid, self.recorded_pids())
        started = psutil.Process(process.pid).create_time()
        for mark in record["servers"]:
            self.assertTrue(mark["name"])
            self.assertGreaterEqual(mark["started"], started)

        # Stopped, but it did not end: it stays on the list until it does.
        server.server.running = False
        self.looks(1)
        self.assertIn(process.pid, self.recorded_pids())
        end()
        self.looks(6)
        self.assertEqual(self.recorded_pids(), set())

    def test_it_reads_the_process_table_only_when_that_can_change_something(self):
        self.register([1])
        manager = self.manager()
        with mock.patch.object(
            psutil.Process,
            "children",
            autospec=True,
            side_effect=psutil.Process.children,
        ) as process_table:
            self.looks(20)
            self.assertEqual(process_table.call_count, 0)
            server = manager.get_language_server("src/main.ts")
            server.server._process = SimpleNamespace(_popen=self.process()[0])
            self.looks(6)
            self.assertEqual(process_table.call_count, 1)
            self.looks(1)
            self.assertEqual(process_table.call_count, 2)

    def test_a_record_that_cannot_be_written_is_written_later(self):
        self.register([1])
        server = self.manager().get_language_server("src/main.ts")
        server.server._process = SimpleNamespace(_popen=self.process()[0])
        with (
            mock.patch.object(adapter.Path, "replace", side_effect=PermissionError),
            self.assertRaises(PermissionError),
        ):
            self.looks(1)
        self.assertIsNone(self.recorded())
        self.looks(1)
        self.assertTrue(self.recorded_pids())


if __name__ == "__main__":
    unittest.main()
