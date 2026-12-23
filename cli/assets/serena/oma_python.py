"""Keep Python answers coming from ty (Serena 2.x).

Installed as serena.tools.oma_python. Serena runs a pinned ty through `uvx`,
which asks the package index at every start and fails without a network. Here a
ty from uv's cache starts without asking, and only a missing one is downloaded.
When that fails too, Pyright takes over until the next start.

It is also a newer ty than the one Serena pins, and asked in another way: the
answer about an attribute keeps the places that assign to it.
"""

import logging
import re
import subprocess
import threading
from pathlib import Path

from solidlsp import SolidLanguageServer
from solidlsp.language_servers import ty_server
from solidlsp.language_servers.pyright_server import PyrightServer
from solidlsp.language_servers.ty_server import TyLanguageServer
from solidlsp.util.subprocess_util import subprocess_run

log = logging.getLogger(__name__)

# Upstream members the patches replace or call.
REQUIRED_MEMBERS = (
    "_create_process_launch_info",
    "_get_published_diagnostics_wait_timeout",
    "_resolve_file_uri",
    "_send_references_request",
    "_start_server",
    "request_references",
    "request_referencing_symbols",
)
# Serena 2.1.0 pins 0.0.25. That one finds neither keyword arguments nor names in
# quotes, and it cannot be asked for implementations.
TY_VERSION = "1.5.0"
# uv may have to download ty (10 MB) and a Python.
DOWNLOAD_SECONDS = 120
IMPORT = re.compile(
    r"^[ \t]*(?:from[ \t]+[\w.]+[ \t]*)?import\b"
    r"(?:[ \t]*\((?:[\w\s,*]|#.*)*|(?:\\\n|[^\n;#])*)",
    re.MULTILINE,
)

_installed = False


def release(version):
    """The numbers of a version, to tell which one is newer."""
    return [int(number) for number in re.findall(r"\d+", version)]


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


def imports(text):
    """(first line, last line, column where that one ends) of each import statement."""
    for match in IMPORT.finditer(text):
        first, end = text.count("\n", 0, match.start()), match.end()
        yield first, first + match[0].count("\n"), end - text.rfind("\n", 0, end) - 1


def without_imports(root, references):
    """The references that are not part of an import statement."""
    statements = {}
    for found in references:
        path = Path(root, found.symbol["location"]["relativePath"])
        if path not in statements:
            statements[path] = list(imports(path.read_text("utf-8", "replace")))
        if not any(
            first <= found.line and (found.line, found.character) < (last, end)
            for first, last, end in statements[path]
        ):
            yield found


def install_python():
    """Apply every patch or none; raise when upstream renamed a symbol."""
    global _installed
    if _installed:
        return
    missing = [name for name in REQUIRED_MEMBERS if not hasattr(TyLanguageServer, name)]
    if not hasattr(ty_server, "TY_VERSION"):
        missing.append("TY_VERSION")
    if missing:
        raise RuntimeError(
            "upstream TyLanguageServer no longer defines: " + ", ".join(missing)
        )
    pinned = ty_server.TY_VERSION
    start_ty = TyLanguageServer._start_server
    wait_timeout = SolidLanguageServer._get_published_diagnostics_wait_timeout

    def _start_server(self):
        launch = self.server._process_launch_info
        command = launch.cmd
        # A command from the user's own settings is run as it is.
        if isinstance(command, list) and {"-p", "--from"} <= set(command):
            # Serena's own version can still be cached when ours cannot be had.
            before = [
                f"ty=={pinned}" if part == f"ty=={TY_VERSION}" else part
                for part in command
            ]
            for candidate in (offline(command), command, offline(before)):
                if runs(candidate, "ty", launch.cwd):
                    launch.cmd = candidate
                    break
            else:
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

    def _send_references_request(self, relative_file_path, line, column):
        # Without declarations a newer ty also leaves out assignments, such as the
        # first `config.debug = True` of every function.
        return self.server.send.references(
            {
                "textDocument": {"uri": self._resolve_file_uri(relative_file_path)},
                "position": {"line": line, "character": column},
                "context": {"includeDeclaration": True},
            }
        )

    def _references(self, relative_file_path, line, column):
        # What was asked about is no use of itself. Upstream sees that for a class
        # or a function, but not for an attribute.
        asked = Path(relative_file_path), {"line": line, "character": column}
        return [
            place
            for place in SolidLanguageServer.request_references(
                self, relative_file_path, line, column
            )
            if (Path(place["relativePath"] or ""), place["range"]["start"]) != asked
        ]

    def _referencing_symbols(
        self, relative_file_path, line, column, include_imports=True, **options
    ):
        # Upstream asks without imports, but takes most of them for uses. They stay in
        # `request_references`: safe delete must not remove what is still imported.
        found = SolidLanguageServer.request_referencing_symbols(
            self, relative_file_path, line, column, include_imports, **options
        )
        if include_imports:
            return found
        return list(without_imports(self.repository_root_path, found))

    # The default only: a version or a path in the user's settings counts first.
    if release(pinned) < release(TY_VERSION):
        ty_server.TY_VERSION = TY_VERSION
    TyLanguageServer._start_server = _start_server
    TyLanguageServer._get_published_diagnostics_wait_timeout = _wait_timeout
    TyLanguageServer._send_references_request = _send_references_request
    TyLanguageServer.request_references = _references
    TyLanguageServer.request_referencing_symbols = _referencing_symbols
    _installed = True
