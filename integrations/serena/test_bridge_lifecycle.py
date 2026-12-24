"""`oma bridge` with a real Serena: two folders, idle stop, killed sessions.

Also the language servers OMA sets up: ty for Python, Dart, nested worktrees.

Runs the CLI from source with `bun` and needs `serena` on PATH. Skipped unless
OMA_BRIDGE_TESTS=1, because it patches the Serena installation it runs against.
"""

import json
import os
import queue
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

import psutil

CLI = Path(__file__).resolve().parents[2] / "cli/cli.ts"


def default_version(name):
    """The version that the adapter takes when nobody has set one."""
    part = (CLI.parent / f"assets/serena/oma_{name}.py").read_text("utf-8")
    return re.search(r'^[A-Z]+_VERSION = "(.+)"', part, re.MULTILINE)[1]


TY = "ty==" + default_version("python")
CONFIG = """\
providers:
  code_intelligence: serena
serena:
  language_server_idle_minutes: {language_server}
  idle_minutes: {serena}
"""

# Uses that an older ty does not find, or that a newer one does not name by itself.
PYTHON = {
    "src/core/__init__.py": "from .names import spare\n",
    "src/core/names.py": """\
from dataclasses import dataclass


def greet(name):
    return name


def spare():
    return 1


@dataclass
class Account:
    owner: str
    open: bool = True


class Base:
    def run(self):
        return 1
""",
    "main.py": """\
from core.names import Account, Base, greet


def start():
    return greet("a")


def keyword():
    return Account(owner="a")


def quoted(account: "Account"):
    return account


def assigned(account: "Account"):
    account.open = False


class Child(Base):
    def run(self):
        return 2
""",
}

DART_USES = "s.lsp.find_referencing_symbols('greet', relative_path='lib/names.dart')"

# Loaded by every Python of a test that holds the asking Serena. That Serena
# says that it started and goes on when the test closes the connection.
HOLD = """\
import os, socket, sys
if "start-mcp-server" in sys.orig_argv and ".ask-" in os.getcwd():
    with socket.create_connection(("127.0.0.1", {port})) as held:
        held.recv(1)
"""


def isolated_environment(root):
    """The environment for `oma bridge` with a home and a scheduler of its own.

    The bridge registers a cleanup job with the operating system. Without this
    it would replace the developer's own job with one that runs this checkout.
    """
    home, commands = root / "home", root / "bin"
    home.mkdir()
    commands.mkdir()
    for name in ("schtasks", "launchctl", "systemctl"):
        if os.name == "nt":
            # Programs find only an .exe by its bare name; `where` changes
            # nothing and fails for the scheduler's arguments.
            where = Path(os.environ["SystemRoot"], "System32/where.exe")
            shutil.copyfile(where, commands / f"{name}.exe")
        else:
            (commands / name).write_text("#!/bin/sh\nexit 0\n")
            (commands / name).chmod(0o755)
    env = {
        **os.environ,
        "HOME": str(home),
        "USERPROFILE": str(home),
        "OMA_HOME": str(root / "oma-home"),
        "OMA_SKIP_VERSION_CHECK": "1",
        "PATH": f"{commands}{os.pathsep}{os.environ['PATH']}",
    }
    # `bun` can be a mise shim, which looks for its tools below the home.
    share, config = Path.home() / ".local/share", Path.home() / ".config"
    if os.name != "nt":
        env.setdefault("MISE_DATA_DIR", f"{env.get('XDG_DATA_HOME', share)}/mise")
    env.setdefault("MISE_CONFIG_DIR", f"{env.get('XDG_CONFIG_HOME', config)}/mise")
    for name in ("SERENA_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"):
        env.pop(name, None)
    # As after any earlier start. The stored handshake answers depend on this
    # file, so a first start that creates it stores them for no later one.
    create = "from serena.config.serena_config import SerenaConfig as C; C.from_config_file()"
    subprocess.run([sys.executable, "-c", create], env=env, check=True)
    return env


class CallFailed(Exception):
    """The host got an error instead of a result."""


class Session:
    """One MCP host connected through its own bridge process."""

    def __init__(self, folder, env):
        self.process = subprocess.Popen(
            ["bun", str(CLI), "bridge", "--context", "oma"],
            cwd=folder,
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            encoding="utf-8",
        )
        self.replies = queue.Queue()
        self.last_id = 0
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.process.stdout:
            self.replies.put(json.loads(line))

    def send(self, method, params=None, **extra):
        message = {"jsonrpc": "2.0", "method": method, "params": params or {}, **extra}
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()

    def call(self, method, params=None):
        self.last_id += 1
        self.send(method, params, id=self.last_id)
        while True:
            reply = self.replies.get(timeout=150)
            if reply.get("id") == self.last_id:
                if "error" in reply:
                    raise CallFailed(reply["error"]["message"])
                return reply["result"]

    def connect(self):
        self.call(
            "initialize",
            {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "test", "version": "1"},
            },
        )
        self.send("notifications/initialized")
        self.call("tools/list")
        return self

    def repl(self, code):
        result = self.call(
            "tools/call",
            {"name": "serena_repl", "arguments": {"session": "test", "code": code}},
        )
        return result["content"][0]["text"]

    def references(self, name, path="src/main.ts"):
        return self.repl(
            f"s.lsp.find_referencing_symbols({name!r}, relative_path={path!r})"
        )

    def kill(self):
        # The hard way out: SIGKILL, or TerminateProcess on Windows.
        self.process.kill()
        self.process.wait()


def serena_of(folder):
    """The daemon's processes; on Windows a launcher chain and the interpreter."""
    found = []
    # psutil keeps the entry of an ended process whose id Windows reuses.
    psutil.process_iter.cache_clear()
    for process in psutil.process_iter(["cmdline"]):
        arguments = process.info["cmdline"] or []
        if "start-mcp-server" in arguments and str(folder) in arguments:
            found.append(process)
    return found


def processes_below(root):
    """Every process that works in a folder below `root`."""
    found = []
    psutil.process_iter.cache_clear()
    for process in psutil.process_iter():
        try:
            if Path(process.cwd()).is_relative_to(root):
                found.append(process)
        except (psutil.Error, OSError):
            pass
    return found


def described(processes):
    """What is running, for the message of a failed assertion."""
    lines = []
    for process in processes:
        try:
            lines.append(f"{process.pid}: {' '.join(process.cmdline())}")
        except psutil.Error as error:
            lines.append(str(error))
    return "\n".join(lines)


def is_serena(process):
    return "start-mcp-server" in names([process])


def kill_all(processes):
    for process in processes:
        try:
            process.kill()
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            # Ended, or is ending, together with one killed before. The tests
            # check what is left, so one that could not be killed shows there.
            pass


def tree_of(folder):
    processes = {}
    for root in serena_of(folder):
        try:
            tree = [root, *root.children(recursive=True)]
        except psutil.NoSuchProcess:
            continue
        for process in tree:
            processes[process.pid] = process
    return list(processes.values())


def names(processes):
    commands = []
    for process in processes:
        try:
            commands += process.cmdline()
        except psutil.NoSuchProcess:
            pass
    return " ".join(commands)


@unittest.skipUnless(os.environ.get("OMA_BRIDGE_TESTS") == "1", "opt-in")
class BridgeLifecycleTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.env = isolated_environment(self.root)
        # Shared servers and cleanup watchers end minutes later by themselves.
        # Without them, what CI finds after the tests is something that stayed.
        self.addCleanup(lambda: kill_all(processes_below(self.root)))

    def folder(
        self, name, language_server=5, serena=15, servers=("typescript", "python_ty")
    ):
        folder = self.root / name
        for directory in (".git", ".agents", ".serena", "src"):
            (folder / directory).mkdir(parents=True)
        (folder / ".agents/oma-config.yaml").write_text(
            CONFIG.format(language_server=language_server, serena=serena)
        )
        (folder / ".serena/project.yml").write_text(
            "\n- ".join([f"project_name: {name}\nlanguage_servers:", *servers]) + "\n"
        )
        (folder / "tsconfig.json").write_text('{"include": ["src"]}')
        (folder / "src/main.ts").write_text(
            f"export function only_{name}() {{ return 1 }}\n"
            f"export function shared() {{ return only_{name}() }}\n"
        )
        (folder / "tool.py").write_text("def unused_language():\n    return 1\n")
        return folder

    def session(self, folder):
        session = Session(folder, self.env)
        self.addCleanup(session.kill)
        return session.connect()

    def assert_ends(self, processes, seconds):
        self.assertTrue(processes)
        _, alive = psutil.wait_procs(processes, timeout=seconds)
        self.assertEqual([process.pid for process in alive], [])

    def test_folders_stay_apart_and_a_killed_session_takes_only_its_own_serena(self):
        one, two = self.folder("one"), self.folder("two")
        first, second = self.session(one), self.session(two)
        # The second folder connects without a Serena of its own.
        self.assertEqual(serena_of(two), [])

        self.assertIn("shared", first.references("only_one"))
        self.assertIn("typescript-language-server", names(tree_of(one)))
        self.assertNotIn("ty==", names(tree_of(one)))

        self.assertIn("shared", second.references("only_two"))
        self.assertEqual(second.repl("s.lsp.find_symbol('only_one', relative_path='src')"), "[]")
        second.repl(
            "s.edit.replace_content('src/main.ts', 'return 1', 'return 2', mode='literal')"
        )
        self.assertIn("return 2", (two / "src/main.ts").read_text())
        self.assertIn("return 1", (one / "src/main.ts").read_text())

        belongings = tree_of(one)
        first.kill()
        self.assert_ends(belongings, 60)
        self.assertIn("shared", second.references("only_two"))

        # Serena itself is killed: its language servers must not outlive it,
        # and the open session gets a new one.
        belongings = tree_of(two)
        kill_all(filter(is_serena, belongings))
        self.assert_ends(belongings, 30)
        deadline = time.monotonic() + 60
        while True:
            try:
                self.assertIn("shared", second.references("only_two"))
                break
            except CallFailed:  # the call that noticed the loss gets an error
                self.assertLess(time.monotonic(), deadline)

    def test_idle_servers_stop_and_come_back_with_the_next_call(self):
        folder = self.folder("idle", language_server=0.1, serena=0.4)
        session = self.session(folder)
        self.assertIn("shared", session.references("only_idle"))
        # One look at the processes: the language server stops after 6 seconds.
        tree = tree_of(folder)
        serena = [process for process in tree if is_serena(process)]
        language_servers = [
            process
            for process in tree
            if "typescript" in names([process]) and process not in serena
        ]
        self.assert_ends(language_servers, 40)
        self.assertTrue(all(process.is_running() for process in serena))
        self.assert_ends(serena, 60)
        self.assertIsNone(session.process.poll())
        self.assertIn("shared", session.references("only_idle"))

    def write(self, folder, files):
        for path, text in files.items():
            (folder / path).parent.mkdir(parents=True, exist_ok=True)
            (folder / path).write_text(text)

    def venv_with(self, folder, package):
        """An environment as `uv sync` leaves it: the package is a path there."""
        venv = [sys.executable, "-m", "venv", "--without-pip", str(folder / ".venv")]
        subprocess.run(venv, check=True)
        packages = next((folder / ".venv").rglob("site-packages"))
        (packages / "package.pth").write_text(str(package))

    def test_python_finds_uses_across_packages_through_the_venv(self):
        folder = self.folder("python")
        self.write(
            folder,
            {
                "packages/core/src/core/__init__.py": "",
                "packages/core/src/core/names.py": "def greet():\n    return 1\n",
                "apps/api/main.py": "from core.names import greet\n\n\n"
                "def start():\n    return greet()\n",
            },
        )
        self.venv_with(folder, folder / "packages/core/src")
        session = self.session(folder)
        uses = session.references("greet", "packages/core/src/core/names.py")
        self.assertIn("start", uses)
        self.assertIn("ty==", names(tree_of(folder)))
        problems = "s.lsp.get_diagnostics_for_file('apps/api/main.py', min_severity=2)"
        self.assertEqual(json.loads(session.repl(problems)), {})

    def in_a_repository(self, folder):
        """The folder as one of several in a checkout, by its new path."""
        repository = self.root / "repository"
        repository.mkdir()
        folder = folder.rename(repository / folder.name)
        (folder / ".git").rename(repository / ".git")
        return folder

    def test_only_places_outside_the_project_are_left_out(self):
        folder = self.in_a_repository(self.folder("app"))
        with (folder / ".serena/project.yml").open("a") as settings:
            settings.write("ls_additional_workspace_folders:\n- ../../configured\n")
        use = (
            'import {{ Page }} from "{0}/src/main"\n'
            "export function from_{1}(page: Page) {{\n  return page.build()\n}}\n"
        )
        drawing = "implements Shape {\n  draw() {\n    return 1\n  }\n}\n"
        self.write(
            self.root,
            {
                "installed/index.ts": 'import { Shape } from "../repository/app/src/main"\n'
                "export interface Widget {\n  build(): number\n  mount(): number\n}\n"
                "export function show(widget: Widget) {\n"
                "  return widget.build() + widget.mount()\n}\n"
                f"export class Distant {drawing}",
                "configured/tsconfig.json": '{"include": ["src"]}',
                "configured/src/index.ts": use.format(
                    "../../repository/app", "configured"
                ),
                "repository/sibling/index.ts": use.format("../app", "sibling"),
                "repository/app/src/main.ts": 'import { show, Widget } from "../../../installed/index"\n'
                'import { from_configured } from "../../../configured/src/index"\n'
                'import { from_sibling } from "../../sibling/index"\n'
                "export const others = [from_configured, from_sibling, show]\n"
                "export interface Shape {\n  draw(): number\n}\n"
                f"export class Near {drawing}"
                "export class Page implements Widget {\n"
                "  build() {\n    return 1\n  }\n"
                "  mount() {\n    return 2\n  }\n}\n"
                "export function from_app() {\n  return new Page().build()\n}\n",
            },
        )
        session = self.session(folder)
        uses = session.references("Page/build")
        for caller in ("from_app", "from_sibling", "from_configured"):
            self.assertIn(caller, uses)
        self.assertNotIn("installed", uses)
        shapes = session.repl("s.lsp.find_implementations('Shape', 'src/main.ts')")
        self.assertIn("Near", shapes)
        self.assertNotIn("Distant", shapes)
        # Nothing is left to answer here, so the agent is told where to look.
        widget = "s.lsp.find_declaration('src/main.ts', 'implements (Widget)')"
        self.assertIn("installed", session.repl(widget))
        # In use, although no file of the project calls it.
        delete = "s.lsp.safe_delete_symbol('Page/mount', 'src/main.ts')"
        self.assertIn("installed", session.repl(delete))
        self.assertIn("mount()", (folder / "src/main.ts").read_text())

    def test_python_declarations_can_be_outside_the_project(self):
        folder = self.folder("declared")
        self.write(self.root, {"elsewhere/distant.py": "def wave():\n    return 1\n"})
        self.write(
            folder,
            {
                "either.py": "try:\n    from distant import wave\n"
                "except ImportError:\n    def wave():\n        return 2\n\n\n"
                "def hello():\n    return wave()\n",
                "only.py": "from distant import wave\n\n\n"
                "def hello():\n    return wave()\n",
            },
        )
        self.venv_with(folder, self.root / "elsewhere")
        session = self.session(folder)
        for path, expected in [("either.py", "return 2"), ("only.py", "distant.py")]:
            place = f"{path!r}, 'return (wave)', include_body=True"
            self.assertIn(expected, session.repl(f"s.lsp.find_declaration({place})"))

    @unittest.skipIf(os.name == "nt", "stands in for uvx with a shell script")
    def test_pyright_answers_when_ty_cannot_be_had(self):
        self.allow_uvx("*pyright*")
        self.assertIn("pyright", self.answers_python("fallback"))

    @unittest.skipIf(os.name == "nt", "stands in for uvx with a shell script")
    def test_ty_starts_from_the_cache_without_a_network(self):
        self.assertIn(TY, self.answers_python("first"))
        self.allow_uvx("*--offline*")
        self.assertIn(TY, self.answers_python("later"))

    def allow_uvx(self, commands):
        """Let `uvx` fail for each command that does not match this shell pattern."""
        uvx = self.root / "bin/uvx-in-part"
        uvx.write_text(
            f'#!/bin/sh\ncase "$*" in {commands}) exec uvx "$@" ;; esac\nexit 1\n'
        )
        uvx.chmod(0o755)
        self.env["UVX"] = str(uvx)

    def answers_python(self, name):
        """The commands of a new Serena that has answered a question about Python."""
        folder = self.folder(name, servers=["python_ty"])
        self.write(
            folder,
            {
                "use.py": "from tool import unused_language\n\n\n"
                "def caller():\n    return unused_language()\n"
            },
        )
        session = self.session(folder)
        self.assertIn("caller", session.references("unused_language", "tool.py"))
        return names(tree_of(folder))

    def test_python_finds_every_kind_of_use(self):
        folder = self.folder("kinds", servers=["python_ty"])
        self.write(folder, PYTHON)
        session = self.session(folder)
        path = "src/core/names.py"
        for name, expected in {
            "greet": ["start"],
            "Account": ["assigned", "keyword", "quoted"],
            "Account/owner": ["keyword"],
            "Account/open": ["assigned"],
            "spare": [],  # An import alone is no use.
        }.items():
            with self.subTest(name):
                answer = session.references(name, path)
                self.assertTrue(answer.startswith("{"), answer)
                found = {
                    symbol["name_path"]
                    for kinds in json.loads(answer).values()
                    for symbols in kinds.values()
                    for symbol in symbols
                }
                self.assertEqual(sorted(found), expected)

        def lsp(call):
            return session.repl(f"s.lsp.{call}")

        found = lsp(f"find_implementations('Base/run', relative_path={path!r})")
        self.assertIn("Child/run", found)
        problems = lsp("get_diagnostics_for_file('main.py', min_severity=2)")
        self.assertEqual(json.loads(problems), {})
        # Nothing uses it, but the package does not load without it.
        refused = lsp(f"safe_delete_symbol('spare', {path!r})")
        self.assertIn("__init__.py", refused)
        lsp(f"rename_symbol('greet', {path!r}, 'welcome')")
        renamed = {file: (folder / file).read_text().count("welcome") for file in PYTHON}
        self.assertEqual(renamed, {"src/core/__init__.py": 0, path: 1, "main.py": 2})

    def git(self, folder, *arguments):
        identity = ["-c", "user.name=test", "-c", "user.email=test@example.com"]
        command = ["git", *identity, *arguments]
        subprocess.run(command, cwd=folder, env=self.env, check=True)

    def commit_all(self, folder, branch):
        """The files of the folder as the first commit of a new branch."""
        self.git(folder, "checkout", "-q", "-b", branch)
        self.git(folder, "add", ".")
        self.git(folder, "commit", "-q", "-m", branch)

    def test_a_worktree_in_the_checkout_is_a_project_of_its_own(self):
        main = self.folder("main")
        (main / ".git").rmdir()
        self.git(main, "init", "-q", "-b", "empty")
        self.commit_all(main, "main")
        self.git(main, "worktree", "add", "-q", "--detach", "trees/early")
        session = self.session(main)
        for added in (None, "trees/later"):
            if added:
                self.git(main, "worktree", "add", "-q", "--detach", added)
            found = session.repl("s.lsp.find_symbol('only_main')")
            self.assertIn("only_main", found)
            self.assertNotIn("trees", found)

        early = main / "trees/early"
        self.assertIn("shared", self.session(early).references("only_main"))
        self.assertTrue(serena_of(early))

    def pub_get(self, folder, packages):
        """What `dart pub get` writes; there is no Dart on PATH to run it."""
        entries = [
            {"name": name, "rootUri": f"../{to}", "packageUri": "lib/"}
            for name, to in packages.items()
        ]
        config = {"configVersion": 2, "packages": entries}
        self.write(folder, {".dart_tool/package_config.json": json.dumps(config)})

    def dart_folder(self, name, sdk=None, **options):
        folder = self.folder(name, servers=["dart"], **options)
        if sdk:
            with (folder / ".serena/project.yml").open("a") as file:
                file.write("ls_specific_settings:\n  dart:\n")
                file.write(f"    dart_sdk_version: '{sdk}'\n")
        self.write(
            folder,
            {
                "pubspec.yaml": "name: app\nenvironment:\n  sdk: ^3.0.0\n",
                "lib/names.dart": "int greet() => 1;\n",
                "lib/main.dart": "import 'names.dart';\nint start() => greet();\n",
                "lib/more.dart": "import 'names.dart';\nint again() => greet();\n",
            },
        )
        return folder

    def dart_servers(self, folder):
        return [
            process
            for process in tree_of(folder)
            if "language-server" in names([process]) and not is_serena(process)
        ]

    def dart_log(self):
        """What Serena has logged about Dart."""
        return [
            line
            for log in sorted((self.root / "home").rglob("logs/*/*.txt"))
            for line in log.read_text(encoding="utf-8", errors="replace").splitlines()
            if "dart" in line.lower()
        ]

    def ask_dart(self, session, moment, code, expected):
        """Ask, and say on a failure what Dart had reported by then."""
        asked = time.monotonic()
        answer = session.repl(code)
        seconds = time.monotonic() - asked
        reported = self.dart_log()
        for text in expected:
            self.assertIn(
                text,
                answer,
                f"{moment}: {code} after {seconds:.1f} s; Serena's log about Dart:\n"
                + "\n".join(reported[-40:]),
            )
        return seconds

    def ask_dart_twice(self, session, expected):
        """At the start, when nothing changes: Dart gets each question once, at once."""
        for moment in ("first question", "second question"):
            self.ask_dart(session, moment, DART_USES, expected)
        log = "\n".join(self.dart_log())
        self.assertNotIn("Dart: asked textDocument", log)
        self.assertNotIn("Dart: a file is gone", log)

    @unittest.skipUnless(sys.platform == "linux", "downloads the Dart SDK")
    def test_dart_finds_every_use_after_a_file_is_gone(self):
        # Dart 3.14 finds them without help.
        folder = self.dart_folder("gone", sdk="3.7.1")
        # Dart has to read all of these again.
        others = {f"lib/others/other_{n}.dart": "int other = 1;\n" for n in range(400)}
        users = {
            f"lib/users/user_{n}.dart": "import '../names.dart';\n"
            f"int user_{n}() => greet();\n"
            for n in range(20)
        }
        self.write(folder, {**others, **users})
        session = self.session(folder)
        uses = ["start", "again", *(f"user_{n}()" for n in range(20))]
        self.ask_dart_twice(session, uses)
        missing = {}
        for number in range(8):
            (folder / f"lib/others/other_{number}.dart").unlink()
            # Dart notices it before or during one of these. In a pause, as for a
            # look at the log, it would have read the files again.
            for question in range(4):
                answer = session.repl(DART_USES)
                if lost := [use for use in uses if use not in answer]:
                    missing[number, question] = lost
        log = "\n".join(self.dart_log())
        self.assertEqual(missing, {}, log[-4000:])
        self.assertRegex(log, "Dart: (a file is gone|asked textDocument/references)")

    @unittest.skipUnless(sys.platform == "linux", "downloads the Dart SDK")
    def test_dart_answers_during_a_checkout_and_right_after_it(self):
        # 3.7.1 can get stuck in a checkout, and new ones build an analysis so fast
        # that a question seldom meets it.
        folder = self.dart_folder("checkout", sdk="3.7.3")
        pubspec = (folder / "pubspec.yaml").read_text()
        (folder / ".git").rmdir()
        self.git(folder, "init", "-q", "-b", "empty")
        for number, branch in enumerate(["old", "new"]):
            # Dart has to look at every one of these again to tell that it uses
            # another `greet`: enough time for a checkout in between.
            others = {
                f"lib/others/other_{n}.dart": "import '../shape.dart';\n"
                f"int other_{n}(Shape shape) => shape.greet() + {number};\n"
                for n in range(400)
            }
            changed = {
                "pubspec.yaml": f"{pubspec}# {branch}\n",
                "lib/shape.dart": f"class Shape {{\n  int greet() => {number};\n}}\n",
                "lib/branch.dart": "import 'names.dart';\n"
                f"int on_{branch}() => greet();\n",
            }
            self.write(folder, {**others, **changed})
            self.commit_all(folder, branch)

        session = self.session(folder)
        uses = ["start", "again"]
        self.ask_dart_twice(session, uses)
        times = []
        for tenths in range(12):
            branch = ["old", "new"][tenths % 2]
            checkout = threading.Timer(
                tenths / 10, self.git, [folder, "checkout", "-q", branch]
            )
            checkout.start()
            moment = f"during checkout {tenths}"
            times.append(self.ask_dart(session, moment, DART_USES, uses))
            checkout.join()
            moment = f"right after checkout {tenths}"
            now = [*uses, f"on_{branch}"]
            times.append(self.ask_dart(session, moment, DART_USES, now))
        self.assertLess(max(times), 30)

    @unittest.skipIf(sys.platform == "darwin", "downloads the Dart SDK")
    def test_dart_knows_what_was_edited_outside_serena(self):
        # On Windows this version notices an edit about 0.1 seconds later.
        folder = self.dart_folder("edited", sdk="3.7.1")
        session = self.session(folder)
        self.ask_dart(session, "first question", DART_USES, ["start", "again"])
        more = folder / "lib/more.dart"
        text = more.read_text()
        for number in range(1, 11):
            more.write_text("//\n" * number + f"{text}int use_{number}() => greet();\n")
            uses = enumerate(["again", f"use_{number}"], number + 1)
            lines = [f">{at:4}:int {name}() => greet();" for at, name in uses]
            self.ask_dart(session, f"after edit {number}", DART_USES, lines)

    @unittest.skipUnless(sys.platform == "linux", "downloads the Dart SDK")
    def test_a_dart_that_answers_nothing_is_replaced(self):
        folder = self.dart_folder("silent")
        session = self.session(folder)
        uses = ["start", "again"]
        self.ask_dart(session, "first question", DART_USES, uses)
        silent = self.dart_servers(folder)
        for process in silent:
            process.suspend()
        error = ["TimeoutError", "says nothing about the code. Ask again."]
        self.assertLess(self.ask_dart(session, "no answer", DART_USES, error), 30)
        self.assert_ends(silent, 30)
        self.ask_dart(session, "next question", DART_USES, uses)

    @unittest.skipIf(sys.platform == "darwin", "downloads two Dart SDKs")
    def test_an_older_dart_starts_until_the_default_one_is_there(self):
        home = self.root / "home/.serena/language_servers/static/DartLanguageServer"
        new = home / f"dart-sdk-{default_version('dart')}"
        uses = ["start", "again"]
        session = self.session(self.dart_folder("before", sdk="3.7.1"))
        self.ask_dart(session, "with a version of its own", DART_USES, uses)

        self.env["HTTPS_PROXY"] = "http://127.0.0.1:9"
        folder = self.dart_folder("offline")
        self.ask_dart(self.session(folder), "without a network", DART_USES, uses)
        self.assertIn(str(home / "dart-sdk/bin"), names(self.dart_servers(folder)))
        self.wait_for(lambda: "is still missing" in "\n".join(self.dart_log()))
        self.assertFalse((new / "dart-sdk").exists())
        del self.env["HTTPS_PROXY"]

        folder = self.dart_folder("online", language_server=0.1)
        session = self.session(folder)
        for sdk in (home, new):
            self.ask_dart(session, f"with {sdk.name}", DART_USES, uses)
            servers = self.dart_servers(folder)
            # On Windows Serena writes both kinds of slashes into this path.
            command = names(servers).replace("\\", "/")
            self.assertIn(f"{sdk.name}/dart-sdk/bin/dart", command)
            self.wait_for(lambda: not (new / "oma-unfinished").exists(), 120)
            self.assert_ends(servers, 40)

    @unittest.skipUnless(sys.platform == "linux", "downloads the Dart SDK")
    def test_dart_answers_completely_without_the_startup_wait(self):
        folder = self.dart_folder("dart", language_server=0.1)
        session = self.session(folder)
        declaration = "s.lsp.find_declaration('lib/main.dart', r'=> (greet)')"
        # There is no `pub get` here, and no import that needs one.
        for moment, question, expected in [
            ("first question", DART_USES, ["start", "again"]),
            ("after the idle stop", DART_USES, ["start", "again"]),
            ("after another idle stop", declaration, ["names.dart"]),
        ]:
            seconds = self.ask_dart(session, moment, question, expected)
            if moment != "first question":  # that one includes the download
                self.assertLess(seconds, 45)
            self.assert_ends(self.dart_servers(folder), 40)

    @unittest.skipUnless(sys.platform == "linux", "downloads the Dart SDK")
    def test_dart_finds_uses_in_other_packages_or_says_what_is_missing(self):
        folder = self.dart_folder("packages")
        self.write(
            folder,
            {
                "tool/pubspec.yaml": "name: tool\n"
                "dependencies:\n  app:\n    path: ..\n",
                "tool/lib/tool.dart": "import 'package:app/names.dart';\n"
                "int distant() => greet();\n",
            },
        )
        session = self.session(folder)
        self.ask_dart(session, "before pub get", DART_USES, ["pub get", "tool"])
        self.pub_get(folder, {"app": ""})
        self.pub_get(folder / "tool", {"app": "../", "tool": ""})
        every = ["start", "again", "distant"]
        self.ask_dart(session, "after pub get", DART_USES, every)

    @unittest.skipUnless(sys.platform == "linux", "downloads the Dart SDK")
    def test_dart_answers_for_a_method_that_overrides_an_installed_one(self):
        folder = self.in_a_repository(self.dart_folder("flutter"))
        self.write(
            self.root,
            {
                "cache/nested-1.0.0/lib/nested.dart": "abstract class Widget {\n"
                "  int build();\n}\n"
                "int run(Widget widget) {\n  return widget.build();\n}\n",
                "repository/shared/lib/shared.dart": "import 'package:nested/nested.dart';\n"
                "int share(Widget widget) {\n  return widget.build();\n}\n",
                "repository/flutter/lib/page.dart": "import 'package:nested/nested.dart';\n"
                "import 'package:shared/shared.dart';\n"
                "final others = [run, share];\n"
                "class Page extends Widget {\n"
                "  @override\n  int build() {\n    return 1;\n  }\n}\n"
                "int show() {\n  return Page().build();\n}\n",
            },
        )
        packages = {"nested": "../../cache/nested-1.0.0", "shared": "../shared"}
        self.pub_get(folder, {"app": "", **packages})
        session = self.session(folder)
        question = "s.lsp.find_referencing_symbols('Page/build', 'lib/page.dart')"
        self.ask_dart(session, "with an installed package", question, ["show", "share"])
        self.assertNotIn("nested", session.repl(question))

    def test_a_session_killed_while_serena_starts_leaves_nothing(self):
        folder = self.folder("brief")
        session = self.session(folder)
        # Connecting needs no shared Serena, a tool call does.
        self.assertEqual(serena_of(folder), [])
        session.send("tools/call", {"name": "initial_instructions"}, id=100)
        starting = self.wait_for(lambda: serena_of(folder))
        session.kill()
        self.assert_ends(starting, 60)
        self.assertEqual(serena_of(folder), [])

    def test_a_deleted_worktree_ends_its_serena_although_the_session_is_open(self):
        folder = self.folder("deleted")
        session = self.session(folder)
        self.assertIn("shared", session.references("only_deleted"))
        belongings = tree_of(folder)
        # Windows keeps what a process uses, but not the project's .git.
        shutil.rmtree(folder, ignore_errors=True)
        self.assertFalse((folder / ".git").exists())
        self.assert_ends(belongings, 90)
        self.assertIsNone(session.process.poll())
        # The session gets an answer that says why, and starts no other Serena.
        # A call in the moment before the bridge notices the end only fails.
        deadline = time.monotonic() + 60
        while True:
            with self.assertRaises(CallFailed) as failed:
                session.repl("1")
            if "was deleted or moved" in str(failed.exception):
                break
            self.assertLess(time.monotonic(), deadline, failed.exception)
        self.assertEqual(serena_of(folder), [])

    def test_the_cleanup_ends_a_language_server_that_hangs_after_its_serena(self):
        folder = self.folder("hung")
        session = self.session(folder)
        self.assertIn("shared", session.references("only_hung"))
        tree = tree_of(folder)
        serena = [process for process in tree if is_serena(process)]
        servers = [
            process
            for process in tree
            if "typescript" in names([process]) and process not in serena
        ]
        self.assertTrue(servers)
        wanted = {process.pid for process in servers}

        def recorded():
            for path in self.root.rglob("serena-daemon-*.servers.json"):
                try:
                    marks = json.loads(path.read_text("utf-8"))["servers"]
                except OSError:  # being replaced
                    continue
                if wanted <= {mark["pid"] for mark in marks}:
                    return True
            return False

        self.wait_for(recorded)
        # A stopped process does not notice that its input closed.
        for process in servers:
            process.suspend()
        kill_all(serena)
        self.assert_ends(serena, 30)
        subprocess.run(
            ["bun", str(CLI), "serena", "daemon", "gc"],
            cwd=self.root,
            env=self.env,
            check=True,
            timeout=60,
        )
        self.assert_ends(servers, 30)

    def wait_for(self, find, seconds=60):
        deadline = time.monotonic() + seconds
        while not (found := find()):
            self.assertLess(time.monotonic(), deadline)
        return found

    def asked_folders(self):
        """The folder of each process that asks for the handshake or waits."""
        # Such a folder and a claim both contain entries with the same name.
        return [
            path
            for path in (self.root / "oma-home").rglob("serena-handshake-*.ask-*")
            if path.parent.name != "claim" and path.parent.suffix != ".asking"
        ]

    def claims(self):
        """The owners in each claim to be the one that asks, by claim."""
        return [
            [owner.name for owner in claim.iterdir()]
            for claim in (self.root / "oma-home").rglob("serena-handshake-*.asking")
        ]

    def assert_nothing_is_asked(self):
        self.assertEqual(self.asked_folders(), [])
        # A claim without an owner would be listed here too.
        self.assertEqual(self.claims(), [])

    def assert_nothing_is_left(self, seconds):
        deadline = time.monotonic() + seconds
        while left := processes_below(self.root):
            if time.monotonic() > deadline:
                self.fail(f"still running:\n{described(left)}")
        self.assert_nothing_is_asked()

    def hold_the_asking_serena(self):
        """A listener that gets one connection from each Serena that is asked."""
        listener = socket.create_server(("127.0.0.1", 0))
        self.addCleanup(listener.close)
        listener.settimeout(60)
        hold = self.root / "hold"
        hold.mkdir()
        (hold / "sitecustomize.py").write_text(
            HOLD.format(port=listener.getsockname()[1])
        )
        self.env["PYTHONPATH"] = str(hold)
        return listener

    def held(self, listener):
        connection, _ = listener.accept()
        self.addCleanup(connection.close)
        return connection

    def test_a_session_killed_while_it_asks_for_the_handshake_leaves_nothing(self):
        # Asking may take 15 seconds; the rest is for starting the processes.
        limit = 20
        listener = self.hold_the_asking_serena()
        if os.name != "nt":
            # As on Windows here: without a scheduler a watcher process cleans
            # up. It must not start for a session that runs no shared Serena.
            for command in (self.root / "bin").iterdir():
                command.write_text("#!/bin/sh\nexit 1\n")
        for moment in ("process", "serena"):
            with self.subTest(f"the asking {moment} started"):
                shutil.rmtree(self.root / "oma-home", ignore_errors=True)
                folder = self.folder(moment)
                session = Session(folder, self.env)
                self.addCleanup(session.kill)
                if moment == "process":
                    self.wait_for(self.asked_folders)
                    session.kill()
                    connection = self.held(listener)
                else:
                    connection = self.held(listener)
                    session.kill()
                connection.close()
                self.assert_nothing_is_left(limit)
                # What it asked for is there: the next one starts no Serena.
                self.session(folder).kill()
                left = processes_below(self.root)
                self.assertEqual(left, [], f"still running:\n{described(left)}")

    def test_a_host_that_kills_the_whole_tree_leaves_nothing(self):
        listener = self.hold_the_asking_serena()
        folder = self.folder("tree")
        session = Session(folder, self.env)
        self.addCleanup(session.kill)
        connection = self.held(listener)
        tree = psutil.Process(session.process.pid).children(recursive=True)
        # It is connected, so it runs and has not answered when the kill begins.
        serena = [process for process in tree if is_serena(process)]
        self.assertTrue(serena, described(tree))
        # The bridge first: one that sees the asking process end goes on without
        # the answers and removes the folder itself.
        session.kill()
        kill_all(process for process in tree if process not in serena)
        if os.name != "nt":
            # On Windows Serena is gone here: Bun and uv put such children in
            # a job, which the system ends together with the process that owns it.
            self.assertEqual([p for p in serena if not p.is_running()], [])
        connection.close()
        # Elsewhere its input closed, so it ends without anybody telling it to.
        self.assert_ends(serena, 20)
        # Nobody was left to remove its folder and claim; the next session does.
        [asked] = self.asked_folders()
        self.assertEqual(self.claims(), [[asked.name]])
        del self.env["PYTHONPATH"]
        self.session(folder)
        self.assert_nothing_is_asked()

    def test_sessions_that_start_together_ask_one_serena(self):
        listener = self.hold_the_asking_serena()
        sessions = [Session(self.folder(f"same{i}"), self.env) for i in range(4)]
        for session in sessions:
            self.addCleanup(session.kill)
            session.send("initialize", {"protocolVersion": "2025-06-18"}, id=1)
        connection = self.held(listener)
        # Every session wants the answers before the first one has them.
        self.wait_for(lambda: len(self.asked_folders()) == len(sessions), 10)
        [[owner]] = self.claims()
        self.assertIn(owner, [folder.name for folder in self.asked_folders()])
        connection.close()
        for session in sessions:
            self.assertIn("result", session.replies.get(timeout=60))
        # A second Serena would have connected before its session got an answer.
        listener.settimeout(0)
        with self.assertRaises(BlockingIOError):
            listener.accept()
        self.assert_nothing_is_asked()


if __name__ == "__main__":
    unittest.main()
