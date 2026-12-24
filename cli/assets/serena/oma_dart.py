"""Complete Dart answers and diagnostics on Serena's language server (Serena 2.x).

Installed as serena.tools.oma_dart. No second analysis server is launched.
Importing this module patches nothing: serena.tools calls install_dart_adapter(),
which applies every patch or none, so an upstream rename cannot leave a
half-patched language server behind.
"""

import hashlib
import itertools
import json
import logging
import os
import platform
import re
import shutil
import subprocess
import tempfile
import threading
import time
from contextvars import ContextVar, copy_context
from functools import lru_cache, partial
from pathlib import Path, PureWindowsPath
from typing import NamedTuple
from urllib.parse import unquote, urljoin, urlsplit

from filelock import FileLock
from ruamel.yaml import YAML
from ruamel.yaml.error import YAMLError
from serena.tools.tools_base import Tool, ToolMarkerSymbolicRead
from solidlsp.language_servers import dart_language_server
from solidlsp.language_servers.dart_language_server import DartLanguageServer
from solidlsp.ls import SolidLanguageServer
from solidlsp.ls_config import LanguageServerId
from solidlsp.ls_exceptions import SolidLSPException
from solidlsp.ls_process import LanguageServerInterface
from solidlsp.lsp_protocol_handler.lsp_requests import LspNotification
from solidlsp.lsp_protocol_handler.lsp_types import FileChangeType, LSPErrorCodes
from solidlsp.lsp_protocol_handler.server import LSPError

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
    "ls_resources_dir",
    "open_file",
    "request_completions",
    "request_definition",
    "request_hover",
    "request_implementation",
    "request_references",
    "request_referencing_symbols",
    "request_rename_symbol_edit",
    "request_signature_help",
    "stop",
)
REQUIRED_NOTIFICATIONS = ("did_change_watched_files", "did_close_text_document")
REQUIRED_REQUEST_MEMBERS = ("_cancel_pending_requests", "send_request")
REQUIRED_DEFAULTS = (
    "DEFAULT_DART_SDK_SHA256_BY_PLATFORM",
    "DEFAULT_DART_SDK_VERSION",
    "INITIAL_DART_SDK_VERSION",
)

# Serena 2.1.0 pins Dart 3.7.1. That one can stop answering for good, and before
# 3.13 the first answer can lack uses. 3.14 needs much more memory, see the README
# in integrations/serena. The hashes are published by Dart.
DART_VERSION = "3.13.7"
DART_SHA256 = {
    "linux-x64": "eb99aed266efbcb615c6ae21c12f52cfe935b9f208bccc5fea7f64c21e867229",
    "win-x64": "3b31d9f90b27861f29842d378f39f98ce9e60910042334f950ef5702f174fb81",
    "win-arm64": "02d1dcf26438dfd65be6cc3075c3b7f23fdef84d2601b488e59aa8aa8cd742b5",
    "osx-x64": "44caf063178ac7680060fe14c2247532c652874d38f1016bf45cf475c86e44b5",
    "osx-arm64": "9f972ee1e1139cb4f845f35c7c77bef269dd2ec727b239fb17a2ebcb66d0fb2f",
}
# Since 3.11 Dart notes what each file needs of the others, to analyze less after
# an edit. For our questions that takes more time and memory than it saves. Only
# this version gets the option, because Dart does not list it in its help.
DART_OPTION = "--no-with-fine-dependencies"
# The oldest macOS for it. 3.7.1 runs on macOS 11 too.
DART_MACOS = (14,)
# The program in the folder of an SDK that Serena downloads.
DART_PROGRAM = "dart-sdk/bin/dart.exe" if os.name == "nt" else "dart-sdk/bin/dart"
# Marks the folder of an SDK that is not complete.
UNFINISHED = "oma-unfinished"

log = logging.getLogger(__name__)

LOAD_TIMEOUT = 60
# For one question, however often Dart has to be asked.
ANSWER_TIMEOUT = 60
# For a request about our own file, which is no work when Dart is idle.
CONTROL_TIMEOUT = 5
# How long to wait for Dart before asking whether it is still there.
CHECK_SECONDS = 1
# From this version on a search reads all files that Dart has forgotten.
SEARCHES_ALL_FILES = (3, 14)
DIAGNOSTICS = "textDocument/publishDiagnostics"
LABELS = "dart/textDocument/publishClosingLabels"
# Dart answers these from many files, one after the other.
SEARCHES = {
    "textDocument/implementation",
    "textDocument/references",
    "textDocument/rename",
}
IMPORT = re.compile(r"""^[ \t]*(?:import|export)\s+['"][^;]*;""", re.MULTILINE)
PACKAGE_URI = re.compile(r"""['"]package:(\w+)/""")

_sdk_root = ContextVar("oma_dart_project_root", default=None)
# Whether Serena opens files only to read them.
_only_reads = ContextVar("oma_dart_only_reads", default=False)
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


def release(version):
    """The numbers of a version, to tell which one is newer."""
    return tuple(map(int, re.findall(r"\d+", version)))


def downloaded_sdks(home):
    """{folder: version} of the SDKs that Serena has downloaded completely."""
    return {
        folder: (folder / "dart-sdk/version").read_text().strip()
        for folder in (home, *home.glob("dart-sdk-*"))
        if (folder / DART_PROGRAM).is_file()
        and (folder / "dart-sdk/version").is_file()
        and not (folder / UNFINISHED).exists()
    }


def download_sdk(folder, setup):
    """Serena's download, unless the SDK is there, by one process at a time.

    It unpacks the archive in the folder where the next start looks for the SDK.
    That folder is marked until it is complete, or a part would pass for an SDK.
    """
    sdk, unfinished = folder / "dart-sdk", folder / UNFINISHED
    with FileLock(f"{folder}.lock"):
        if not folder.exists():
            folder.mkdir()
            unfinished.touch()
        elif unfinished.exists() and sdk.exists():
            shutil.rmtree(sdk)
        try:
            command = setup()
            unfinished.unlink(missing_ok=True)
        finally:
            if unfinished.exists():
                shutil.rmtree(sdk, ignore_errors=True)
    return command


def sdk_command(home, wanted, setup):
    """The command for an SDK that Serena downloads, `wanted` or the default one.

    Until the default is there, the newest SDK that is there starts instead. So
    nobody who has one waits for a new default or needs a network for it.
    """
    version = wanted or dart_language_server.DEFAULT_DART_SDK_VERSION
    if version == dart_language_server.INITIAL_DART_SDK_VERSION:
        return setup()  # It has no folder of its own.
    there = downloaded_sdks(home)
    folder = home / f"dart-sdk-{version}"
    if wanted or not there or folder in there:
        command = download_sdk(folder, setup)
        if version == DART_VERSION:
            command = launch(folder / DART_PROGRAM, DART_OPTION)
        return command

    def download():
        try:
            download_sdk(folder, setup)
        except Exception as error:
            log.warning("Dart %s is still missing: %s", version, error)

    newest = max(there, key=lambda sdk: release(there[sdk]))
    log.info("Dart %s starts while %s is downloaded", there[newest], version)
    threading.Thread(target=download, name="oma-dart-sdk", daemon=True).start()
    return launch(newest / DART_PROGRAM)


def launch(program, *options):
    # An argv list also supports SDK paths containing spaces.
    return [str(program), "language-server", "--client-id", "oma.serena", *options]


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


def version_of(path):
    try:
        stat = path.stat()
    except OSError:
        return None
    return path, stat.st_mtime_ns, stat.st_size


def package_config_version(folder):
    """Dart takes the nearest file above a folder that `pub get` left."""
    for parent in (folder, *folder.parents):
        if version := version_of(parent / ".dart_tool/package_config.json"):
            return version
    return None


def package_uris(folder):
    """The URI of each package by its name.

    Without `pub get` no `package:` import leads anywhere, so nothing found
    through such an import is part of an answer.
    """
    version = package_config_version(folder)
    return _parse_package_config(*version) if version else {}


def settings_of(folder):
    """Versions of the files from which Dart builds its analysis of a folder.

    It builds everything anew when one of them changes, but not for a pubspec.lock.
    """
    return (
        package_config_version(folder),
        version_of(folder / "pubspec.yaml"),
        version_of(folder / "analysis_options.yaml"),
    )


def can_use(package, used):
    """Whether `package` depends on this copy of `used`, as far as is known."""
    if used.name not in package.depends:
        return False
    uri = package_uris(package.folder).get(used.name)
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
    known = package_uris(package.folder).keys()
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
        try:
            text = source.read_text(encoding="utf-8", errors="replace")
        except FileNotFoundError:
            continue  # gone since it was listed, as in a checkout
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
    that. So each change also brings a new folder with files of our own. Dart
    builds all folders in one step and publishes labels for an open file only
    when it is in one of them: labels for the marker mean the change is done.

    The marker stays open, and no request is about it. So when labels for it come
    again, Dart has started over by itself, for one of two reasons:
    - It built a new analysis, because a file with settings changed, and once
      more for each source that changed meanwhile, as in a checkout. It refuses
      requests then, and of the searches it was at it forgets some and cuts
      others short. The marker has a mistake in it, because Dart takes back its
      diagnostics when it throws the old analysis away.
    - Without that, a source is gone. Dart then forgets all files and reads them
      again one by one. Before 3.14 a search finds only what it has read by then,
      maybe nothing.

    A change in the probe shows that no labels for the marker are on their way:
    Dart analyzes the open files after all requests, the first opened one first.
    """

    def __init__(self):
        # Ends with this object; Windows may still have it open then.
        self._temp = tempfile.TemporaryDirectory(
            prefix="oma-dart-", ignore_cleanup_errors=True
        )
        self._numbers = itertools.count(1)
        self._loaded = {}
        self._change = threading.Lock()
        self._sending = threading.Lock()
        self._news = threading.Condition()
        self._open = ()
        self.starts = 0
        self._turns = 0
        self._searches_all_files = False
        self._forgot_in = 0
        self._new_files()

    def _new_files(self):
        folder = Path(self._temp.name).resolve() / str(next(self._numbers))
        folder.mkdir()
        self.marker, self.probe, self.asked = (
            folder / name for name in ("marker.dart", "probe.dart", "asked.dart")
        )
        self.marker.write_text("int mistake = '';\n", encoding="utf-8")
        self.probe.write_text("", encoding="utf-8")
        self.asked.write_text("", encoding="utf-8")
        self._is_new = True

    def _open_files(self, notify):
        for file in self._open:
            document = {"uri": file.as_uri()}
            notify.did_close_text_document({"textDocument": document})
        self._open = (self.marker, self.probe)
        for file in self._open:
            document = {"uri": file.as_uri(), "text": file.read_text(encoding="utf-8")}
            document |= {"languageId": "dart", "version": 0}
            notify.did_open_text_document({"textDocument": document})

    def set_version(self, server_info):
        version = release(server_info.get("version") or "")
        self._searches_all_files = version[:2] >= SEARCHES_ALL_FILES

    def observe(self, method, params, analysis, server):
        """What Dart publishes about a file."""
        if method == DIAGNOSTICS and params["diagnostics"]:
            return
        path = uri_to_path(params["uri"])
        with self._news:
            if path == self.probe and method == LABELS:
                self._turns += 1
            elif path == self.marker and method == DIAGNOSTICS:
                self._is_new = True
            elif path == self.marker:
                self.starts += 1
                # A new analysis looks for all files before its first search.
                complete = self._is_new or self._searches_all_files
                self._forgot_in = 0 if complete else analysis.started
                self._is_new = False
                # It may have forgotten what still waits. `load` sends no new request
                # before this is done.
                server._cancel_pending_requests(
                    LSPError(LSPErrorCodes.ContentModified, "Dart has started over")
                )
            self._news.notify_all()

    def forget(self):
        """Have the next question load everything again."""
        with self._change:
            self._loaded = dict.fromkeys(self._loaded)

    def wait_for_start(self, after, timeout):
        with self._news:
            return self._news.wait_for(lambda: self.starts > after, timeout)

    def touch_probe(self, notify, timeout):
        """Whether Dart comes to it in time."""
        with self._sending:
            if not self._open:
                self._open_files(notify)
            turns, number = self._turns, next(self._numbers)
            document = {"uri": self.probe.as_uri(), "version": number}
            change = {"text": f"// {number}\n"}
            notify.did_change_text_document(
                {"textDocument": document, "contentChanges": [change]}
            )
        with self._news:
            return self._news.wait_for(lambda: self._turns > turns, timeout)

    def wait_for_files(self, analysis, deadline):
        """Until a search finds everything: how often Dart had started over then."""
        while True:
            with self._news:
                starts, forgot_in = self.starts, self._forgot_in
            if analysis.completed < forgot_in:
                log.info("Dart: a file is gone, so it reads all of them again")
                analysis.wait_completed(forgot_in, deadline - time.monotonic())
            if starts == self.starts:
                return starts

    def load(self, ls, folders, timeout):
        with self._change:
            # A change in one folder counts for all, because Dart builds them
            # together. It may see it later, or never if the file is further up.
            wanted = {f: settings_of(f) for f in (*self._loaded, *folders)}
            if wanted == self._loaded:
                return
            gone = [folder for folder in self._loaded if not folder.exists()]
            started_at = time.monotonic()
            with self._sending:
                previous = self.marker.parent
                with self._news:
                    self._new_files()
                    starts = self.starts
                event = {
                    "added": [folder_entry(f) for f in (*folders, self.marker.parent)],
                    "removed": [folder_entry(f) for f in (*gone, previous)],
                }
                ls.server.notify.did_change_workspace_folders({"event": event})
                self._open_files(ls.server.notify)
            names = ", ".join(map(str, folders))
            loaded = self.wait_for_start(starts, timeout)
            log.info(
                "Dart: asked to load %s, waited %.1f s, it %s",
                names,
                time.monotonic() - started_at,
                ls._oma_analysis,
            )
            if not loaded:
                raise TimeoutError(
                    f"Dart did not load {names} within {timeout} seconds, so an "
                    f"answer could be incomplete ({ls._oma_analysis}). Ask again."
                )
            self._loaded = {f: wanted[f] for f in wanted if f not in gone}


def ask_once(server, send_request, deadline, method, params):
    """(answer, None) or (None, the error that came instead)."""
    left = deadline - time.monotonic()
    if left <= 0:
        raise TimeoutError
    limit = getattr(server, "_request_timeout", None)
    server._request_timeout = left if limit is None else min(limit, left)
    try:
        return send_request(method, params), None
    except SolidLSPException as error:
        if isinstance(error.cause, LSPError):
            return None, error
        raise
    finally:
        server._request_timeout = limit


def ask(ls, send_request, method, params=None):
    """Dart's answer to a request, asked again if Dart started over meanwhile.

    It may have refused the request then, forgotten it, or answered with no more
    than it had found so far.
    """
    workspace = ls._oma_workspace
    if workspace is None or method in ("initialize", "shutdown"):
        answer = send_request(method, params)
        if workspace and method == "initialize":
            workspace.set_version((answer or {}).get("serverInfo") or {})
        return answer
    started_at = time.monotonic()
    deadline = started_at + ANSWER_TIMEOUT
    once = partial(ask_once, ls.server, send_request)

    def refusal():
        """What keeps Dart from answering even a request about our own file.

        It needs its analysis for that, too, and refuses while it builds one.
        """
        document = {"uri": workspace.asked.as_uri()}
        place = {"textDocument": document, "position": {"line": 0, "character": 0}}
        limit = time.monotonic() + CONTROL_TIMEOUT
        try:
            return once(limit, "textDocument/hover", place)[1]
        except TimeoutError as timeout:
            if ls._oma_analysis.busy:
                return timeout
            raise

    def settle():
        """Until it is known whether Dart has started over by now."""
        while not workspace.touch_probe(ls.server.notify, CHECK_SECONDS):
            refusal()
            if time.monotonic() > deadline:
                raise TimeoutError

    try:
        for tries in itertools.count(1):
            starts = workspace.starts
            if method in SEARCHES:
                if refusal():
                    settle()
                starts = workspace.wait_for_files(ls._oma_analysis, deadline)
            answer, error = once(deadline, method, params)
            if error is None and method not in SEARCHES:
                break
            settle()
            modified = error and error.cause.code == LSPErrorCodes.ContentModified
            if not modified and workspace.starts == starts:
                break
    except TimeoutError as timeout:
        seconds = time.monotonic() - started_at
        # The next question must not end like this one.
        try:
            if refusal():
                workspace.forget()  # in case that Dart failed to build its analysis
        except TimeoutError:
            # Dart 3.7.0 to 3.7.2 handle one request after the other and never get
            # past one that they forgot. Serena starts a new server when needed.
            log.warning("Dart is stuck and gets stopped (%s)", ls._oma_analysis)
            ls.stop()
        raise TimeoutError(
            f"Dart did not answer {method} within {seconds:.0f} seconds "
            f"({ls._oma_analysis}). That says nothing about the code. Ask again."
        ) from timeout
    if tries > 1:
        seconds = time.monotonic() - started_at
        log.info("Dart: asked %s %d times in %.1f s", method, tries, seconds)
    if error:
        raise error
    return answer


def load(ls, packages, timeout=LOAD_TIMEOUT):
    # None: the project has Dart analyze everything, from the start.
    if ls._oma_workspace is not None:
        ls._oma_workspace.load(ls, [p.folder for p in packages], timeout)


def tell_changes(ls, report, params):
    """Serena compares all files before each question, but Dart ignores its report.

    Dart watches the files itself and may notice a change too late for the answer.
    But it reads a file from the disk again when it is closed, even if it was never
    open. New files Serena opens and closes itself.
    """
    report(params)
    root = Path(ls.repository_root_path)
    real = root.resolve()  # as in the report
    for change in params["changes"]:
        path = uri_to_path(change["uri"])
        if (
            change["type"] == FileChangeType.Changed
            and path.suffix == ".dart"
            and path.is_relative_to(real)
        ):
            uri = (root / path.relative_to(real)).as_uri()
            if uri not in ls.open_file_buffers:
                document = {"textDocument": {"uri": uri}}
                ls.server.notify.did_close_text_document(document)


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

    def wait_completed(self, number, timeout):
        """Until Dart has finished the analysis that was running with this number."""
        with self.condition:
            if not self.condition.wait_for(lambda: self.completed >= number, timeout):
                raise TimeoutError(f"Dart did not finish its analysis ({self})")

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
        f"{owner.__name__}.{name}"
        for owner, names in (
            (DartLanguageServer, REQUIRED_MEMBERS),
            (LspNotification, REQUIRED_NOTIFICATIONS),
            (LanguageServerInterface, REQUIRED_REQUEST_MEMBERS),
            (dart_language_server, REQUIRED_DEFAULTS),
        )
        for name in names
        if not hasattr(owner, name)
    ]
    if missing:
        raise RuntimeError("upstream no longer defines: " + ", ".join(missing))
    pinned = dart_language_server.DEFAULT_DART_SDK_VERSION
    platforms = dart_language_server.DEFAULT_DART_SDK_SHA256_BY_PLATFORM.keys()
    old_macos = () < release(platform.mac_ver()[0]) < DART_MACOS
    if (
        release(pinned) < release(DART_VERSION)
        and platforms <= DART_SHA256.keys()
        and not old_macos
    ):
        dart_language_server.DEFAULT_DART_SDK_VERSION = DART_VERSION
        dart_language_server.DEFAULT_DART_SDK_SHA256_BY_PLATFORM = DART_SHA256
    original_setup = DartLanguageServer._setup_runtime_dependencies
    original_init = DartLanguageServer.__init__
    original_observe = DartLanguageServer._observe_server_notification
    original_params = DartLanguageServer._create_initialize_params
    original_definition = DartLanguageServer.request_definition
    original_open = DartLanguageServer.open_file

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
        self.server.send_request = partial(ask, self, self.server.send_request)
        notify = self.server.notify
        report = notify.did_change_watched_files
        notify.did_change_watched_files = partial(tell_changes, self, report)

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
            with original_open(self, relative_file_path):  # Dart gets its text
                return original(self, relative_file_path, *args, **kwargs)

        return request

    def _open(self, relative_file_path, open_in_ls=True):
        tell = open_in_ls and not _only_reads.get()
        return original_open(self, relative_file_path, tell)

    def _referencing(self, *args, **kwargs):
        """Serena opens the file of every use to read it. Dart need not know that.

        It would analyze the file, and when it is closed drop what it knows about all
        files that depend on it. Since 3.12 it also keeps each text it gets for good.
        What has changed it knows from `tell_changes`.
        """
        context = copy_context()
        context.run(_only_reads.set, True)
        # Taken from there only now, because oma_outside changes it later.
        request = SolidLanguageServer.request_referencing_symbols
        return context.run(request, self, *args, **kwargs)

    def _observe(self, method, params):
        original_observe(self, method, params)
        if method == "$/analyzerStatus" and isinstance(params, dict):
            busy = params.get("isAnalyzing")
            if isinstance(busy, bool):
                self._oma_analysis.notify(busy)
        elif method in (DIAGNOSTICS, LABELS) and self._oma_workspace is not None:
            self._oma_workspace.observe(method, params, self._oma_analysis, self.server)

    def _setup(cls, settings):
        options = settings.get_ls_specific_settings(LanguageServerId.DART)
        executable = options.get("dart_executable")
        if not executable:
            return sdk_command(
                Path(cls.ls_resources_dir(settings)),
                options.get("dart_sdk_version"),
                partial(original_setup, settings),
            )
        if executable == "mise":
            executable = mise_dart(_sdk_root.get())
        path = Path(executable).expanduser().resolve(strict=True)
        if not path.is_file() or not os.access(path, os.X_OK):
            raise ValueError(f"Not an executable Dart SDK: {path}")
        return launch(path)

    DartLanguageServer._setup_runtime_dependencies = classmethod(_setup)
    DartLanguageServer.__init__ = _init
    DartLanguageServer._observe_server_notification = _observe
    DartLanguageServer._create_initialize_params = _params
    DartLanguageServer.request_text_document_diagnostics = file_diagnostics
    DartLanguageServer.request_definition = _definition
    DartLanguageServer.open_file = _open
    DartLanguageServer.request_referencing_symbols = _referencing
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
