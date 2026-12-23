"""Complete Dart answers and diagnostics on Serena's language server (Serena 2.x).

Installed as serena.tools.oma_dart. No second analysis server is launched.
Importing this module patches nothing: serena.tools calls install_dart_adapter(),
which applies every patch or none, so an upstream rename cannot leave a
half-patched language server behind.
"""

import hashlib
import json
import logging
import os
import re
import subprocess
import tempfile
import threading
import time
from contextvars import ContextVar
from functools import lru_cache
from pathlib import Path, PureWindowsPath
from typing import NamedTuple
from urllib.parse import unquote, urljoin, urlsplit

from ruamel.yaml import YAML
from ruamel.yaml.error import YAMLError
from serena.tools.tools_base import Tool, ToolMarkerSymbolicRead
from solidlsp.language_servers.dart_language_server import DartLanguageServer
from solidlsp.ls_config import LanguageServerId

# Upstream members the patches replace or call. A rename has to disable the
# adapter as a whole: serena.tools reports it and Serena keeps running.
REQUIRED_MEMBERS = (
    "__init__",
    "_setup_runtime_dependencies",
    "_observe_server_notification",
    "request_text_document_diagnostics",
    "_validate_text_document_diagnostics_request",
    "_filter_diagnostics",
    "_get_process_launch_info",
    "_create_initialize_params",
    "is_ignored_path",
    "open_file",
    "request_completions",
    "request_definition",
    "request_hover",
    "request_implementation",
    "request_references",
    "request_rename_symbol_edit",
    "request_signature_help",
)

log = logging.getLogger(__name__)

LOAD_TIMEOUT = 60
LABELS = "dart/textDocument/publishClosingLabels"
IMPORT = re.compile(r"""^[ \t]*(?:import|export)\s+['"][^;]*;""", re.MULTILINE)
PACKAGE_URI = re.compile(r"""['"]package:(\w+)/""")

_sdk_root = ContextVar("oma_dart_project_root", default=None)
_installed = False


def snapshot(root):
    """Detect edits during analysis, including new/deleted files and options."""
    result = {}
    for directory, dirs, files in os.walk(root, followlinks=False):
        dirs[:] = [
            d
            for d in dirs
            if d
            not in {
                ".git",
                ".dart_tool",
                "build",
                "node_modules",
                ".venv",
                "android",
                "ios",
                "macos",
                "windows",
                "linux",
            }
            and not Path(directory, d).is_symlink()
        ]
        for name in files:
            path = Path(directory, name)
            if (
                path.suffix in {".dart", ".yaml", ".yml", ".lock"}
                or name == "package_config.json"
            ):
                result[str(path.relative_to(root))] = hashlib.sha256(
                    path.read_bytes()
                ).hexdigest()
    package_config = root / ".dart_tool/package_config.json"
    if package_config.is_file():
        result[".dart_tool/package_config.json"] = hashlib.sha256(
            package_config.read_bytes()
        ).hexdigest()
    return result


def mise_which(tool, root):
    # mise writes UTF-8, which is not the default encoding on Windows.
    return subprocess.check_output(
        ["mise", "which", tool], cwd=root,
        encoding="utf-8", stderr=subprocess.PIPE, timeout=5,
    ).strip()


def mise_dart(root, which=mise_which, windows=os.name == "nt"):
    """The project's SDK binary; mirrors resolveDartExecutable in the CLI.

    Flutter's own bin/dart is a script, which Windows cannot start.
    """
    name = "dart.exe" if windows else "dart"
    try:
        sdk = Path(which("flutter", root)).parent / "cache/dart-sdk/bin" / name
        if sdk.is_file():
            return str(sdk)
    except (subprocess.SubprocessError, FileNotFoundError):
        pass
    dart = which("dart", root)
    if windows and not dart.lower().endswith(".exe"):
        raise ValueError(f"Not the Dart SDK's dart.exe: {dart}")
    return dart


def uri_to_path(uri, path_type=type(Path())):
    """The absolute path of a file URI; raises rather than guess another one."""
    parts = urlsplit(uri)
    path = unquote(parts.path)
    if issubclass(path_type, PureWindowsPath):
        # file:///C:/x has the path /C:/x; file://server/share/x is a UNC path.
        path = f"//{parts.netloc}{path}" if parts.netloc else path.removeprefix("/")
    result = path_type(path)
    if parts.scheme != "file" or not result.is_absolute():
        raise ValueError(f"Dart reported diagnostics for an unknown location: {uri}")
    return result


class Package(NamedTuple):
    """A pub package, or the place of a Dart file that belongs to none."""

    folder: Path
    name: str | None = None
    depends: frozenset = frozenset()


@lru_cache(maxsize=4096)
def _parse_pubspec(path, _modified, _size):
    try:
        content = YAML(typ="safe", pure=True).load(path.read_text(encoding="utf-8"))
        depends = set()
        for key in ("dependencies", "dev_dependencies"):
            depends.update(content.get(key) or ())
        return str(content["name"]), frozenset(depends)
    except (YAMLError, UnicodeDecodeError, AttributeError, KeyError, TypeError):
        return None, frozenset()  # such as a template for a pubspec


def read_package(folder):
    path = folder / "pubspec.yaml"
    stat = path.stat()
    return Package(folder, *_parse_pubspec(path, stat.st_mtime_ns, stat.st_size))


def own_package(root, relative_path):
    """The package of a file; without one, the file for itself."""
    path = root / relative_path
    for folder in path.parents:
        if (folder / "pubspec.yaml").is_file():
            return read_package(folder)
        if folder == root:
            break
    return Package(path)


def dart_folders(ls, start):
    """(folder, folder names, file names) for each folder Serena does not ignore."""
    root = Path(ls.repository_root_path)
    for directory, dirs, files in os.walk(start):
        folder = Path(directory)
        dirs[:] = [
            name
            for name in dirs
            # Dart itself leaves out what starts with a dot.
            if not name.startswith(".")
            and name != "node_modules"
            and not ls.is_ignored_path(str((folder / name).relative_to(root)))
        ]
        yield folder, dirs, files


@lru_cache(maxsize=1024)
def _parse_package_config(path, _modified, _size):
    base = path.as_uri()
    entries = json.loads(path.read_text(encoding="utf-8"))["packages"]
    return {entry["name"]: urljoin(base, entry["rootUri"]) for entry in entries}


def package_config(folder):
    """(version of the file, {package name: its URI}) as `pub get` left it.

    Dart takes the nearest one above. Without one no `package:` import leads
    anywhere, so nothing found through such an import is part of an answer.
    """
    for parent in (folder, *folder.parents):
        path = parent / ".dart_tool/package_config.json"
        if path.is_file():
            stat = path.stat()
            version = (path, stat.st_mtime_ns, stat.st_size)
            return version, _parse_package_config(*version)
    return None, {}


def can_use(package, used):
    """Whether `package` depends on this copy of `used`, as far as is known."""
    if used.name not in package.depends:
        return False
    uri = package_config(package.folder)[1].get(used.name)
    return uri is None or uri_to_path(uri).resolve() == used.folder.resolve()


def packages_using(ls, relative_path):
    """The package of a file and every local one that depends on it."""
    root = Path(ls.repository_root_path)
    target = own_package(root, relative_path)
    if target.name is None and not (target.folder / "pubspec.yaml").is_file():
        return [Package(root)]  # any file may import it by a relative path
    packages = [
        read_package(folder)
        for folder, _, files in dart_folders(ls, root)
        if "pubspec.yaml" in files
    ]
    result = [target]
    for used in result:  # grows: a package can pass on what it uses
        result += [p for p in packages if p not in result and can_use(p, used)]
    return result


def unresolved_imports(ls, package):
    """Names in `package:` imports that lead nowhere before `pub get`."""
    known = package_config(package.folder)[1].keys()
    if package.name in known and package.depends <= known:
        return set()
    if package.folder.is_file():
        sources = [package.folder]
    else:
        sources = []
        for folder, dirs, files in dart_folders(ls, package.folder):
            dirs[:] = [d for d in dirs if not (folder / d / "pubspec.yaml").is_file()]
            sources += [folder / name for name in files if name.endswith(".dart")]
    names = set()
    for source in sources:
        text = source.read_text(encoding="utf-8", errors="replace")
        for directive in IMPORT.findall(text):
            names.update(PACKAGE_URI.findall(directive))
    return names - known


def require_resolved(ls, packages):
    """Raise when an answer about these packages would miss something."""
    root = Path(ls.repository_root_path)
    problems = [
        f"{package.folder.relative_to(root).as_posix()} (package:{min(names)}/)"
        for package in packages
        if (names := unresolved_imports(ls, package))
    ]
    if problems:
        raise RuntimeError(
            "Dart cannot answer this completely: it does not know where imports "
            f"lead in {', '.join(problems)}. Run `dart pub get` or `flutter pub "
            "get` there and ask again, or add a folder that does not matter to "
            "ignored_paths in .serena/project.yml."
        )


def folder_entry(folder):
    return {"uri": folder.as_uri(), "name": folder.name}


class Workspace:
    """The folders Dart analyzes: only those that a question needed.

    Dart's own way to do that, onlyAnalyzeProjectsWithOpenFiles, takes the open
    files alone when it finds no package_config.json, never the packages that
    depend on theirs, and starts over whenever a file is opened or closed.

    Dart does not say when it has loaded a folder, and requests may overtake
    that. So each change also brings a new folder with a file of our own. Dart
    builds all folders in one step and publishes labels for an open file only
    when it is in one of them: labels for that file mean the change is done.
    """

    def __init__(self):
        # Ends with this object; Windows may still have it open then.
        self._temp = tempfile.TemporaryDirectory(
            prefix="oma-dart-", ignore_cleanup_errors=True
        )
        self._count = 0
        self._loaded = {}
        self._change = threading.Lock()
        self._labels = threading.Condition()
        self._labelled = set()
        self.marker = self._new_marker()

    def _new_marker(self):
        self._count += 1
        folder = Path(self._temp.name).resolve() / str(self._count)
        folder.mkdir()
        marker = folder / "loaded.dart"
        marker.write_text("const loaded = true;\n", encoding="utf-8")
        return marker

    def notify(self, uri):
        with self._labels:
            self._labelled.add(uri_to_path(uri))
            self._labels.notify_all()

    def load(self, ls, folders, timeout):
        with self._change:
            # Again after `pub get`: Dart need not have seen a file above the folder.
            wanted = {folder: package_config(folder)[0] for folder in folders}
            if wanted.items() <= self._loaded.items():
                return
            gone = [folder for folder in self._loaded if not folder.exists()]
            previous, self.marker = self.marker, self._new_marker()
            event = {
                "added": [folder_entry(f) for f in (*wanted, self.marker.parent)],
                "removed": [folder_entry(f) for f in (*gone, previous.parent)],
            }
            notify = ls.server.notify
            notify.did_change_workspace_folders({"event": event})
            started_at = time.monotonic()
            uri = self.marker.as_uri()
            text = self.marker.read_text(encoding="utf-8")
            document = {"uri": uri, "languageId": "dart", "version": 1, "text": text}
            notify.did_open_text_document({"textDocument": document})
            try:
                with self._labels:
                    if not self._labels.wait_for(
                        lambda: self.marker in self._labelled, timeout
                    ):
                        raise TimeoutError(
                            f"Dart did not load {', '.join(map(str, wanted))} within "
                            f"{timeout} seconds, so an answer could be incomplete "
                            f"({ls._oma_analysis}). Ask again."
                        )
                    self._labelled.clear()
            finally:
                notify.did_close_text_document({"textDocument": {"uri": uri}})
                log.info(
                    "Dart: asked to load %s, waited %.1f s, it %s",
                    ", ".join(map(str, wanted)),
                    time.monotonic() - started_at,
                    ls._oma_analysis,
                )
            for folder in gone:
                del self._loaded[folder]
            self._loaded.update(wanted)


def load(ls, packages, timeout=LOAD_TIMEOUT):
    # None: the project has Dart analyze everything, from the start.
    if ls._oma_workspace is not None:
        ls._oma_workspace.load(ls, [p.folder for p in packages], timeout)


def package_diagnostics(published, package, repository):
    """Diagnostics inside the package, by path relative to the repository.

    Other packages are out of scope, and Dart clears a deleted file only after
    the analysis. Any other entry that names no file is an error: dropping it
    would report a package with problems as clean.
    """
    result = {}
    for uri, entries in published.items():
        if not entries:
            continue
        path = uri_to_path(uri)
        if not path.is_relative_to(repository):
            path = path.resolve()  # the same file by another name, or outside
            if not path.is_relative_to(repository) and not path.is_file():
                raise ValueError(f"Dart reported diagnostics for no known file: {uri}")
        if path.is_relative_to(package) and path.is_file():
            result[str(path.relative_to(repository))] = entries.copy()
    return result


class AnalysisBarrier:
    """Require a new start/end pair, as the Dart 3.13 reanalyze test does."""

    def __init__(self):
        self.condition = threading.Condition()
        self.started = 0
        self.completed = 0
        self.busy = False

    def notify(self, busy):
        with self.condition:
            if busy:
                self.started += 1
            else:
                self.completed = self.started
            self.busy = busy
            self.condition.notify_all()

    def __str__(self):
        state = "is analyzing" if self.busy else "is idle"
        return f"{state}, {self.started} analyses begun, {self.completed} finished"

    def wait_idle(self, timeout):
        """A start is only reported from idle, so wait for that before a request."""
        with self.condition:
            if not self.condition.wait_for(lambda: not self.busy, timeout=timeout):
                raise TimeoutError(f"Dart did not finish its analysis ({self})")

    def wait(self, after, timeout):
        with self.condition:
            if not self.condition.wait_for(
                lambda: (
                    self.started > after
                    and self.completed == self.started
                    and not self.busy
                ),
                timeout=timeout,
            ):
                raise TimeoutError("Dart did not report a new completed analysis cycle")


def install_dart_adapter():
    """Apply every Dart patch or none; raise when upstream renamed a symbol."""
    global _installed
    if _installed:
        return
    missing = [
        name for name in REQUIRED_MEMBERS if not hasattr(DartLanguageServer, name)
    ]
    if missing:
        raise RuntimeError(
            "upstream DartLanguageServer no longer defines: " + ", ".join(missing)
        )
    original_setup = DartLanguageServer._setup_runtime_dependencies
    original_init = DartLanguageServer.__init__
    original_observe = DartLanguageServer._observe_server_notification
    original_params = DartLanguageServer._create_initialize_params
    original_definition = DartLanguageServer.request_definition

    def _init(self, *args, **kwargs):
        self._oma_analysis = AnalysisBarrier()
        self._oma_workspace = None
        root = args[1] if len(args) > 1 else kwargs["repository_root_path"]
        token = _sdk_root.set(root)
        try:
            original_init(self, *args, **kwargs)
        finally:
            _sdk_root.reset(token)
        command = self._get_process_launch_info().cmd
        self._oma_sdk_executable = command[0] if isinstance(command, list) else None
        options = self.custom_settings.get("initializationOptions") or {}
        if options.get("onlyAnalyzeProjectsWithOpenFiles") is True:
            # Nothing of the project is analyzed before the first question, and
            # that waits for what it needs. Upstream would wait up to 60 s here.
            self.analysis_complete.set()
        for method in ("$/analyzerStatus", LABELS):
            self.server.on_notification(method, lambda _: None)

    def _params(self):
        self._oma_analysis = AnalysisBarrier()  # of the process that starts now
        params = original_params(self)
        options = params["initializationOptions"]
        if options.get("onlyAnalyzeProjectsWithOpenFiles") is True:
            self._oma_workspace = Workspace()
            params["initializationOptions"] = {
                **options,
                "onlyAnalyzeProjectsWithOpenFiles": False,
                "closingLabels": True,
            }
            marker = self._oma_workspace.marker
            params["workspaceFolders"] = [folder_entry(marker.parent)]
        return params

    def _definition(self, relative_file_path, *args, **kwargs):
        package = own_package(Path(self.repository_root_path), relative_file_path)
        load(self, [package])
        found = original_definition(self, relative_file_path, *args, **kwargs)
        if not found:
            require_resolved(self, [package])
        return found

    def within_package(original):
        def request(self, relative_file_path, *args, **kwargs):
            root = Path(self.repository_root_path)
            load(self, [own_package(root, relative_file_path)])
            return original(self, relative_file_path, *args, **kwargs)

        return request

    def across_packages(original):
        def request(self, relative_file_path, *args, **kwargs):
            packages = packages_using(self, relative_file_path)
            require_resolved(self, packages)
            load(self, packages)
            return original(self, relative_file_path, *args, **kwargs)

        return request

    def _observe(self, method, params):
        original_observe(self, method, params)
        if method == "$/analyzerStatus" and isinstance(params, dict):
            busy = params.get("isAnalyzing")
            if isinstance(busy, bool):
                self._oma_analysis.notify(busy)
        elif method == LABELS and self._oma_workspace is not None:
            self._oma_workspace.notify(params["uri"])

    def _setup(cls, settings):
        executable = settings.get_ls_specific_settings(LanguageServerId.DART).get(
            "dart_executable"
        )
        if not executable:
            return original_setup(settings)
        if executable == "mise":
            executable = mise_dart(_sdk_root.get())
        path = Path(executable).expanduser().resolve(strict=True)
        if not path.is_file() or not os.access(path, os.X_OK):
            raise ValueError(f"Not an executable Dart SDK: {path}")
        # An argv list also supports SDK paths containing spaces.
        return [str(path), "language-server", "--client-id", "oma.serena"]

    DartLanguageServer._setup_runtime_dependencies = classmethod(_setup)
    DartLanguageServer.__init__ = _init
    DartLanguageServer._observe_server_notification = _observe
    DartLanguageServer._create_initialize_params = _params
    DartLanguageServer.request_text_document_diagnostics = file_diagnostics
    DartLanguageServer.request_definition = _definition
    for prepared, names in (
        (
            within_package,
            ("request_completions", "request_hover", "request_signature_help"),
        ),
        (
            across_packages,
            (
                "request_implementation",
                "request_references",
                "request_rename_symbol_edit",
            ),
        ),
    ):
        for name in names:
            original = getattr(DartLanguageServer, name)
            setattr(DartLanguageServer, name, prepared(original))
    _installed = True


def refresh(ls, timeout):
    barrier = ls._oma_analysis
    started_at = time.monotonic()
    barrier.wait_idle(timeout)
    baseline = barrier.started
    ls.server.send_request("dart/reanalyze")
    barrier.wait(baseline, max(0, timeout - (time.monotonic() - started_at)))


def file_diagnostics(
    self, relative_file_path, start_line=0, end_line=-1, min_severity=4
):
    uri = self._validate_text_document_diagnostics_request(
        relative_file_path,
        start_line,
        end_line,
        min_severity,
    )
    load(self, [own_package(Path(self.repository_root_path), relative_file_path)])
    with self.open_file(relative_file_path):
        refresh(self, 60)
        # Compared as paths: Dart leaves characters such as ( and + unescaped in
        # a URI, Python escapes them.
        path = uri_to_path(uri)
        with self._published_diagnostics_condition:
            diagnostics = [
                entry
                for published, entries in self._published_diagnostics.items()
                if uri_to_path(published) == path
                for entry in entries
            ]
    return self._filter_diagnostics(diagnostics, start_line, end_line, min_severity)


def collect(ls, package, repository, timeout):
    """A missing completion method/timeout is an error, never empty diagnostics."""
    before = snapshot(package)
    if not any(name.endswith(".dart") for name in before):
        raise ValueError("No Dart source files in the requested package")
    # Stays loaded, preserving its analysis context between hook calls. By the
    # name Serena uses for the project, which can lead through a symbolic link.
    folder = Path(ls.repository_root_path) / package.relative_to(repository)
    started_at = time.monotonic()
    load(ls, [Package(folder)], timeout)
    old_timeout = ls.server._request_timeout
    try:
        ls.server._request_timeout = timeout
        # The server watches disk asynchronously; explicitly refresh before
        # asking for its completion barrier, including package/config edits.
        # Dart 3.13.4 does not yet implement workspace/analysis/complete.
        # Do not mistake an old idle event for completion of this refresh.
        refresh(ls, max(0, timeout - (time.monotonic() - started_at)))
        with ls._published_diagnostics_condition:
            diagnostics = package_diagnostics(
                ls._published_diagnostics, package, repository
            )
    finally:
        ls.server._request_timeout = old_timeout
    if before != snapshot(package):
        raise RuntimeError(
            "Project changed during analysis; retry on a stable working tree"
        )
    return diagnostics


class GetDartProjectDiagnosticsTool(Tool, ToolMarkerSymbolicRead):
    """Wait for Dart project analysis and return all published diagnostics."""

    def apply(self, relative_path: str, timeout_seconds: int = 60) -> str:
        """Analyze a pub package using the existing Dart LSP.

        :param relative_path: package directory containing pubspec.yaml.
        :param timeout_seconds: maximum wait per analysis request (1..120).
        :return: complete diagnostics, SDK identity, and package scope.
        """
        if not 1 <= timeout_seconds <= 120:
            raise ValueError("timeout_seconds must be between 1 and 120")
        repository = Path(self.project.project_root).resolve()
        package = (repository / relative_path).resolve()
        if (
            not package.is_relative_to(repository)
            or not (package / "pubspec.yaml").is_file()
        ):
            raise ValueError("Expected a pub package inside the active project")
        self.project.ls_sync_file_system_changes()
        sources = sorted(package.glob("lib/**/*.dart")) or sorted(
            package.glob("*.dart")
        )
        if not sources:
            raise ValueError("Package has no Dart entry file")
        ls = self.create_language_server_symbol_retriever().get_language_server(
            str(sources[0].relative_to(repository))
        )
        if not isinstance(ls, DartLanguageServer):
            raise ValueError("Requested file is not managed by Dart LSP")
        executable = ls.custom_settings.get("dart_executable")
        if not executable:
            raise ValueError(
                "Set ls_specific_settings.dart.dart_executable to the project SDK, "
                "then restart Serena"
            )
        if executable == "mise":
            # Query the actual launched argv, not the possibly changed PATH.
            executable = ls._oma_sdk_executable
        version = subprocess.check_output(
            [executable, "--version"], text=True, timeout=5
        ).strip()
        diagnostics = collect(ls, package, repository, timeout_seconds)
        return json.dumps(
            {
                "complete": True,
                "project_root": str(repository),
                "scope": str(package.relative_to(repository)),
                "sdk_executable": str(Path(executable).resolve()),
                "sdk_version": version,
                "diagnostics": diagnostics,
            }
        )
