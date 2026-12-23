"""Start language servers on first use and stop what nobody uses (Serena 2.x).

Installed as serena.tools.oma_lifecycle. Upstream starts every configured
language server with the project and keeps all of them until the process ends.
Here a server starts when a request names a file of its language. A search over
the whole project starts it only for files whose symbols are not cached. It
stops once idle.
A server stopped this way comes back like a crashed one: the manager replaces
it on the next access.

A shared daemon started by `oma bridge` (OMA_SERENA_DAEMON is set) also ends
itself: soon after its last client process or its project is gone, and when no
tool has been called for a while. The bridge starts a new one on the next call.
It also writes down the processes of its language servers, so that `oma serena
daemon gc` finds one that hangs and therefore outlives a killed daemon.

install_lifecycle() applies every patch or none.
"""

import json
import logging
import os
import threading
import time
import weakref
from contextvars import ContextVar
from pathlib import Path

import psutil

from serena.ls_manager import (
    LanguageServerFileChangeNotifier,
    LanguageServerManager,
    LanguageServerManagerInitialisationError,
)
from serena.task_executor import TaskExecutor
from solidlsp import SolidLanguageServer
from solidlsp.ls_process import LanguageServerInterface

log = logging.getLogger(__name__)

DAEMON_ENV = "OMA_SERENA_DAEMON"
TICK_SECONDS = 5
# Long enough for an agent restart to find its server again.
CLIENT_GRACE_SECONDS = 30
# Long enough for a drive to reconnect or a folder to be put back.
PROJECT_GONE_SECONDS = 30
# A tool call whose client died may still be writing files; do not wait forever.
GONE_BUSY_SECONDS = 90
LANGUAGE_SERVER_IDLE_SECONDS = 5 * 60
# Language servers start processes of their own later on. Finding them reads the
# process table once per server: about 10 ms with 800 processes.
SERVER_LIST_SECONDS = 30

# Upstream members the patches replace or call.
REQUIRED_MEMBERS = {
    LanguageServerManager: (
        "from_languages",
        "iter_language_servers",
        "restart_language_server",
        "save_all_caches",
        "stop_all",
        "_create_and_start_language_server",
        "_ensure_functional_ls",
        "_stop_language_server",
    ),
    LanguageServerFileChangeNotifier: ("poll_and_notify",),
    LanguageServerInterface: ("send_notification", "send_request"),
    SolidLanguageServer: ("is_running", "start", "stop"),
    TaskExecutor: ("get_current_tasks", "issue_task"),
}

_running_only = ContextVar("oma_running_only", default=False)
_start_lock = threading.RLock()
_installed = None


def process_alive(pid):
    try:
        # A killed client stays in the process table until its parent reaps it.
        return psutil.Process(pid).status() != psutil.STATUS_ZOMBIE
    except psutil.NoSuchProcess:
        return False
    except (psutil.Error, OSError):
        return True


def path_missing(path):
    """True only for a path that does not exist, not for one out of reach."""
    try:
        os.stat(path)
    except (FileNotFoundError, NotADirectoryError):
        return True
    except OSError:
        pass
    return False


def process_marks(processes):
    """What tells each process from a later one with the same id."""
    marks = []
    for process in processes:
        try:
            marks.append(
                {
                    "pid": process.pid,
                    "started": process.create_time(),
                    "name": process.name(),
                }
            )
        except (psutil.Error, OSError):
            pass  # ended since it was listed
    return marks


class Lifecycle:
    """Decides what is unused. tick() is one step, so tests need no real time."""

    def __init__(
        self,
        daemon=None,
        clock=time.monotonic,
        alive=process_alive,
        terminate=os._exit,
    ):
        self.daemon = daemon
        self.managers = weakref.WeakSet()
        self.executor = None
        self._clock = clock
        self._alive = alive
        self._terminate = terminate
        self._last_task = self._last_client = clock()
        self._missing_looks = 0
        self._server_roots = set()
        self._servers = {}
        self._servers_listed = clock()
        self._servers_written = None
        self._ls_idle = (daemon or {}).get(
            "languageServerIdleSeconds", LANGUAGE_SERVER_IDLE_SECONDS
        )

    def task_issued(self, executor):
        self.executor = executor
        self._last_task = self._clock()

    def message_sent(self, server):
        server._oma_last_used = self._clock()

    def _busy(self):
        # Unlogged tasks are housekeeping, such as stop_idle_servers below.
        return self.executor is not None and any(
            task.logged for task in self.executor.get_current_tasks()
        )

    def _has_client(self):
        pids = [self.daemon["client"]]
        try:
            records = json.loads(Path(self.daemon["registry"]).read_text("utf-8"))
            record = records.get(self.daemon["key"])
        except FileNotFoundError:
            record = None
        except (OSError, ValueError, AttributeError):
            return True  # being replaced; the next tick reads it again
        # Without its own record only the bridge that started this daemon counts.
        if isinstance(record, dict) and record.get("port") == self.daemon["port"]:
            pids = record.get("clients") or []
        return any(self._alive(pid) for pid in pids)

    def _project_gone(self, seconds):
        """True once every look for this long found the project missing.

        Looks are counted, not time: after sleep the clock may have moved on
        without anybody looking.
        """
        if any(map(path_missing, self.daemon.get("projectPaths", ()))):
            self._missing_looks += 1
        else:
            self._missing_looks = 0
        return self._missing_looks * TICK_SECONDS > seconds

    def _server_processes(self):
        """Process ids of the running language servers that Serena started."""
        pids = set()
        for manager in list(self.managers):
            for ls in list(manager._language_servers.values()):
                # A server reached over TCP is not ours and has no process here.
                process = getattr(ls.server, "_process", None)
                pid = getattr(getattr(process, "_popen", None), "pid", None)
                if pid is not None and ls.is_running():
                    pids.add(pid)
        return pids

    def record_servers(self):
        """Write down the language servers' processes when they may have changed."""
        now = self._clock()
        roots = self._server_processes()
        if roots == self._server_roots and (
            not self._servers or now - self._servers_listed < SERVER_LIST_SECONDS
        ):
            return
        # One that did not end when it was stopped stays on the list.
        servers = {p.pid: p for p in self._servers.values() if p.is_running()}
        for pid in roots:
            try:
                root = psutil.Process(pid)
                tree = [root, *root.children(recursive=True)]
            except (psutil.Error, OSError):
                continue
            servers.update((process.pid, process) for process in tree)
        content = json.dumps(
            {
                "daemon": process_marks([psutil.Process()])[0],
                "port": self.daemon["port"],
                "servers": process_marks(servers.values()),
            }
        )
        if content != self._servers_written:
            # Replaced as a whole: the cleanup may read it at any moment.
            path = Path(self.daemon["registry"]).with_name(
                f"serena-daemon-{os.getpid()}.servers.json"
            )
            draft = path.with_suffix(".tmp")
            draft.write_text(content, "utf-8")
            draft.replace(path)
        # Last, so that a failed write is tried again with the next tick.
        self._server_roots, self._servers = roots, servers
        self._servers_listed, self._servers_written = now, content

    def tick(self):
        now = self._clock()
        busy = self._busy()
        if busy:
            self._last_task = now
        if self.daemon:
            if self._project_gone(GONE_BUSY_SECONDS if busy else PROJECT_GONE_SECONDS):
                # Saving caches would create the deleted folder again.
                return self.shutdown("its project is gone", save_cache=False)
            if self._has_client():
                self._last_client = now
            alone = now - self._last_client
            if alone >= (GONE_BUSY_SECONDS if busy else CLIENT_GRACE_SECONDS):
                return self.shutdown("its last client is gone")
            idle = self.daemon.get("idleSeconds")
            if idle and now - self._last_task >= idle:
                return self.shutdown("no tool was called recently")
        if self._ls_idle and not busy and self._idle_servers():
            # On the executor no tool call can overlap with the stop.
            _original_issue_task(
                self.executor, self.stop_idle_servers, name="oma_idle", logged=False
            )
        if self.daemon:
            self.record_servers()

    def _idle_servers(self):
        now = self._clock()
        return [
            (manager, ls)
            for manager in list(self.managers)
            for ls in list(manager._language_servers.values())
            if self.executor is not None
            and ls.is_running()
            and now - getattr(ls.server, "_oma_last_used", now) >= self._ls_idle
        ]

    def stop_idle_servers(self):
        for manager, ls in self._idle_servers():
            log.info("Stopping idle language server %s", ls.ls_id)
            manager._stop_language_server(ls, save_cache=True)

    def shutdown(self, reason, save_cache=True):
        log.info("OMA stops this shared Serena: %s", reason)
        try:
            for manager in list(self.managers):
                manager.stop_all(save_cache=save_cache)
        except Exception as error:
            log.warning("Language servers did not stop cleanly: %s", error)
        finally:
            # uvicorn would wait for the bridges' open event streams.
            self._terminate(0)

    def watch(self):
        wait = threading.Event().wait
        while not wait(TICK_SECONDS):
            try:
                self.tick()
            except Exception as error:
                log.warning("OMA lifecycle check failed: %s", error)


def _starts_as_a_whole(ls):
    # Servers with companions (Vue, Angular, ...) replace start()/stop() and do
    # not send everything through ls.server, so no message can start them.
    return (
        type(ls).start is not SolidLanguageServer.start
        or type(ls).stop is not SolidLanguageServer.stop
    )


def _create(factory, ls_id):
    ls = factory.create_language_server(ls_id)
    ls.server._oma_deferred = ls
    if not _starts_as_a_whole(ls):
        # Files and cached symbols are readable before the process runs.
        ls.server_started = True
    return ls


def _start_deferred(server):
    with _start_lock:
        ls = getattr(server, "_oma_deferred", None)
        if ls is None:
            return
        # Cleared first: start() sends the initialize handshake through here.
        server._oma_deferred = None
        try:
            ls.start()
            if not ls.is_running():
                raise RuntimeError("the process exited")
        except Exception as error:
            raise RuntimeError(
                f"Failed to start the language server {ls.ls_id.get_key()}: {error}"
            ) from error


def _before_message(server):
    if getattr(server, "_oma_deferred", None) is not None:
        _start_deferred(server)
    _installed.message_sent(server)


def _from_languages(languages, factory, project):
    servers, errors = {}, []
    for ls_id in languages:
        try:
            servers[ls_id] = _create(factory, ls_id)
        except Exception as error:
            log.error("Cannot create language server %s", ls_id, exc_info=error)
            errors.append(f"{ls_id.get_key()}: {error}")
    if errors:
        raise LanguageServerManagerInitialisationError(
            f"Failed to create {len(errors)} language server(s):\n" + "\n".join(errors)
        )
    manager = LanguageServerManager(servers, factory, project)
    _installed.managers.add(manager)
    return manager


def _create_for_manager(self, ls_id):
    ls = self._language_servers[ls_id] = _create(self._language_server_factory, ls_id)
    return ls


def _replace_stopped(manager, ls):
    if getattr(ls.server, "_oma_deferred", None) is None and not ls.is_running():
        return manager.restart_language_server(ls.ls_id)
    return ls


def _ensure_functional(self, ls):
    # Started here, not with the first message: language servers prepare state
    # for a request (such as "indexing is pending") that start() would wait for.
    ls = _replace_stopped(self, ls)
    _start_deferred(ls.server)
    return ls


def _iterate(self):
    for ls in list(self._language_servers.values()):
        if _running_only.get():
            if ls.is_running():
                yield ls
        elif _starts_as_a_whole(ls):
            yield self._ensure_functional_ls(ls)
        else:
            yield _replace_stopped(self, ls)


def _for_running_servers(original):
    """Housekeeping is no reason to start a server; a new one reads the disk."""

    def wrapper(self, *args, **kwargs):
        token = _running_only.set(True)
        try:
            return original(self, *args, **kwargs)
        finally:
            _running_only.reset(token)

    return wrapper


_original_issue_task = TaskExecutor.issue_task


def install_lifecycle():
    """Apply every lifecycle patch or none; raise when upstream renamed a symbol."""
    global _installed
    if _installed is not None:
        return
    missing = [
        f"{owner.__name__}.{name}"
        for owner, names in REQUIRED_MEMBERS.items()
        for name in names
        if not hasattr(owner, name)
    ]
    if missing:
        raise RuntimeError("upstream no longer defines: " + ", ".join(missing))
    # Popped: a shell command run by a tool must not look like a daemon.
    daemon = json.loads(os.environ.pop(DAEMON_ENV, "null"))
    lifecycle = Lifecycle(daemon)

    original_request = LanguageServerInterface.send_request
    original_notification = LanguageServerInterface.send_notification

    def send_request(self, *args, **kwargs):
        _before_message(self)
        return original_request(self, *args, **kwargs)

    def send_notification(self, *args, **kwargs):
        _before_message(self)
        return original_notification(self, *args, **kwargs)

    def issue_task(self, *args, **kwargs):
        lifecycle.task_issued(self)
        return _original_issue_task(self, *args, **kwargs)

    manager = LanguageServerManager
    manager.from_languages = staticmethod(_from_languages)
    manager._create_and_start_language_server = _create_for_manager
    manager._ensure_functional_ls = _ensure_functional
    manager.iter_language_servers = _iterate
    manager.save_all_caches = _for_running_servers(manager.save_all_caches)
    manager.stop_all = _for_running_servers(manager.stop_all)
    notifier = LanguageServerFileChangeNotifier
    notifier.poll_and_notify = _for_running_servers(notifier.poll_and_notify)
    LanguageServerInterface.send_request = send_request
    LanguageServerInterface.send_notification = send_notification
    TaskExecutor.issue_task = issue_task
    _installed = lifecycle
    threading.Thread(target=lifecycle.watch, name="oma-lifecycle", daemon=True).start()
