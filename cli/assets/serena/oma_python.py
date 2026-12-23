"""Keep Python answers coming from ty (Serena 2.x).

Installed as serena.tools.oma_python. Serena runs a pinned ty through `uvx`,
which asks the package index at every start and fails without a network. Here a
ty from uv's cache starts without asking, and only a missing one is downloaded.
When that fails too, Pyright takes over until the next start.
"""

import logging
import subprocess
import threading

from solidlsp import SolidLanguageServer
from solidlsp.language_servers.pyright_server import PyrightServer
from solidlsp.language_servers.ty_server import TyLanguageServer
from solidlsp.util.subprocess_util import subprocess_run

log = logging.getLogger(__name__)

# Upstream members the patches replace or call.
REQUIRED_MEMBERS = (
    "_create_process_launch_info",
    "_get_published_diagnostics_wait_timeout",
    "_start_server",
)
# uv may have to download ty (10 MB) and a Python.
DOWNLOAD_SECONDS = 120

_installed = False


def offline(command):
    """The same `uvx` command without a question to the package index."""
    options = command.index("-p")
    return [*command[:options], "--offline", *command[options:]]


def runs(command, program, folder):
    """True when uv can run `program` of the package that `command` names."""
    package = command[: command.index("--from") + 2]
    try:
        # Bytes: uv's messages need not be in the code page of Windows.
        result = subprocess_run(
            [*package, program, "--version"],
            timeout=DOWNLOAD_SECONDS,
            text=False,
            cwd=folder,
        )
    except (OSError, subprocess.SubprocessError) as error:
        log.info("Could not run %s: %s", program, error)
        return False
    return result.returncode == 0


def use_pyright(server):
    """Turn a ty server that has not started into a Pyright server.

    It stays the server of `python_ty` for its manager, which creates a new one
    after an idle stop and so tries ty again.
    """
    server.__class__ = PyrightServer
    server.language_id = "python"
    server.analysis_complete = threading.Event()
    server.found_source_files = False
    server._dependency_provider = None
    launch = server._create_process_launch_info()
    cached = offline(launch.cmd)
    if runs(cached, "pyright", launch.cwd):
        launch.cmd = cached
    server._process_launch_info = server.server._process_launch_info = launch


def install_python():
    """Apply every patch or none; raise when upstream renamed a symbol."""
    global _installed
    if _installed:
        return
    missing = [name for name in REQUIRED_MEMBERS if not hasattr(TyLanguageServer, name)]
    if missing:
        raise RuntimeError(
            "upstream TyLanguageServer no longer defines: " + ", ".join(missing)
        )
    start_ty = TyLanguageServer._start_server
    wait_timeout = SolidLanguageServer._get_published_diagnostics_wait_timeout

    def _start_server(self):
        launch = self.server._process_launch_info
        command = launch.cmd
        # A command from the user's own settings is run as it is.
        if isinstance(command, list) and {"-p", "--from"} <= set(command):
            cached = offline(command)
            if runs(cached, "ty", launch.cwd):
                launch.cmd = cached
            elif not runs(command, "ty", launch.cwd):
                log.warning(
                    "ty is not cached and cannot be downloaded; Pyright answers for "
                    "Python and may miss uses across packages"
                )
                use_pyright(self)
                return self._start_server()
        return start_ty(self)

    def _wait_timeout(self, pull_diagnostics_failed):
        # An empty report from ty is its answer: the file has no problems.
        # Upstream would wait for a published one, longer than OMA's hook does.
        return wait_timeout(self, True) if pull_diagnostics_failed else 0

    TyLanguageServer._start_server = _start_server
    TyLanguageServer._get_published_diagnostics_wait_timeout = _wait_timeout
    _installed = True
