"""Test-smell audit for Vitest (TS/JS), pytest and Dart tests.

With the program `oma-code` it is a script:

    python3 <skill dir>/resources/test-smell-audit.py --base origin/main   # test files changed against a ref
    python3 <skill dir>/resources/test-smell-audit.py                      # every test file

With Serena it runs inside the REPL. Load it from `serena_repl` (no import
machinery, so no bytecode is written next to the skill) and pass the REPL's `s`
object at call time:

    tsa = {"__name__": "oma_test_smell_audit"}
    exec(compile(open("<skill dir>/resources/test-smell-audit.py", encoding="utf-8").read(), "test-smell-audit.py", "exec"), tsa)
    tsa["audit_json"](s, base="origin/main")
    tsa["audit_json"](s)

Standard library only; nothing under test is imported or executed, and no file
is written.

Smells: general-fixture, eager-test, lazy-test, dependent-test, verbose-test,
overcommented-test, complex-snapshot. Structure (tests, hooks, fixtures,
comments, snapshots) is read from the source; which callee is production code,
and whether two sites name the same declaration, is answered by `oma-code` or by
Serena's language server. Dart files (`*_test.dart`, package:test and flutter_test) get the same
seven and, because no Dart lint reports them, `DART_SMELLS` as well. `DEFAULT_OPTIONS` lists every threshold. A finding is a candidate that
a reader judges; there is no option that hides or downgrades one.
"""

from __future__ import annotations

import argparse
import ast
import bisect
import io
import json
import os
import posixpath
import re
import shutil
import subprocess
import sys
import tokenize

VERSION = 2
# Reported for Dart only: lint rules report these for JS/TS and Python, and the Dart
# linter does not. What a Dart lint already reports is left to it (`print` to
# avoid_print, `try { ...; fail(); } catch` to use_test_throws_matchers).
DART_SMELLS = (
    "missing-assertion",
    "conditional-assertion",
    "exception-handling",
    "sleepy-test",
    "skipped-without-reason",
    "duplicate-test-name",
    "empty-test",
    "print-in-test",
    "redundant-assertion",
)
SMELLS = (
    "general-fixture",
    "eager-test",
    "lazy-test",
    "dependent-test",
    "verbose-test",
    "overcommented-test",
    "complex-snapshot",
) + DART_SMELLS

DEFAULT_OPTIONS = {
    # verbose-test: code lines (no blank, comment-only or docstring lines) in one test body.
    "verbose_max_lines": 60,
    # overcommented-test: comment-only lines / (comment-only + code lines), and the
    # fewest comment-only lines a test must have before density is considered.
    "overcommented_max_density": 0.3,
    "overcommented_min_comment_lines": 3,
    # complex-snapshot: non-blank lines and {}/[] nesting of one inline or stored snapshot.
    "snapshot_max_lines": 50,
    "snapshot_max_depth": 5,
    # eager-test: distinct production callables one test may check with assertions.
    "eager_max_checked_calls": 3,
    # eager-test: count every production call in the test, asserted or not (tsDetect's reading).
    "eager_count_unasserted_calls": False,
    # lazy-test: tests that check the same call on the same fixture before they are one test.
    "lazy_min_tests": 2,
    # general-fixture: a setup field is general when at least this many in-scope tests,
    # and at least this share of them (1.0 = no test uses it), do not use it.
    "general_fixture_min_unused_tests": 1,
    "general_fixture_min_unused_share": 0.5,
    # Declarations under these paths (regexes on "/"-separated paths) are test support,
    # not production code. Test files themselves never count as production.
    "test_support_patterns": [
        r"(?:^|/)(?:__tests__|__mocks__|__fixtures__|tests?|testing|fixtures|e2e|integration_test|test_driver)/",
        r"(?:^|/)conftest\.py$",
        r"(?:^|/)test[-_]?(?:utils?|helpers?|support)(?:/|\.)",
    ],
    # Language-server requests one audit may make. Candidates left over are listed
    # under "unresolved", never dropped.
    "max_lsp_calls": 400,
}

JS_TEST_FILE = re.compile(r"(?:\.(?:test|spec)\.[cm]?[jt]sx?|(?:^|/)__tests__/[^/]+\.[cm]?[jt]sx?)$")
PY_TEST_FILE = re.compile(r"(?:^|/)(?:test_[^/]*|[^/]*_test)\.py$")
DART_TEST_FILE = re.compile(r"(?:^|/)[^/]*_test\.dart$")
SKIPPED_DIR = re.compile(r"(?:^|/)(?:node_modules|\.git|\.venv|venv|site-packages|\.dart_tool|\.pub-cache)/")
_SAFE_REF = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._/@^~-]*$")


class AuditError(ValueError):
    """The audit could not start: bad option, bad ref, or no way to list files."""


class _Unresolved(Exception):
    """The language server was needed and gave no usable answer."""


class _Open(_Unresolved):
    """A place that `oma-code` cannot decide, with its reason."""

    def __init__(self, left_open):
        self.place = tuple(left_open.get(key) for key in ("path", "line", "column"))
        self.why = left_open["why"]
        super().__init__("%s (%s)" % (left_open["message"], ":".join(str(part) for part in self.place[:2] if part)))


class _ParseError(Exception):
    pass


def language_of(path):
    """'js', 'python', 'dart' or None for a "/"-separated path."""
    normalized = path.replace("\\", "/")
    if SKIPPED_DIR.search(normalized) or normalized.endswith(".d.ts"):
        return None
    if JS_TEST_FILE.search(normalized):
        return "js"
    if PY_TEST_FILE.search(normalized):
        return "python"
    if DART_TEST_FILE.search(normalized):
        return "dart"
    return None


def _options(overrides):
    options = dict(DEFAULT_OPTIONS)
    for key, value in (overrides or {}).items():
        if key not in DEFAULT_OPTIONS:
            raise AuditError("unknown option %r; known: %s" % (key, ", ".join(sorted(DEFAULT_OPTIONS))))
        default = DEFAULT_OPTIONS[key]
        if isinstance(default, bool):
            valid = isinstance(value, bool)
        elif isinstance(default, int):
            valid = isinstance(value, int) and not isinstance(value, bool) and value >= 0
        elif isinstance(default, float):
            valid = isinstance(value, (int, float)) and not isinstance(value, bool) and 0 <= value <= 1
        else:
            valid = isinstance(value, (list, tuple)) and all(isinstance(item, str) for item in value)
        if not valid:
            raise AuditError("option %r has an invalid value: %r" % (key, value))
        options[key] = list(value) if isinstance(value, tuple) else value
    for key in ("lazy_min_tests", "general_fixture_min_unused_tests"):
        if options[key] < 1:
            raise AuditError("option %r must be at least 1" % key)
    if options["lazy_min_tests"] < 2:
        raise AuditError("option 'lazy_min_tests' must be at least 2")
    return options


class _Serena:
    """The code of a project through the object `s` of Serena's REPL.

    Only documented facades are used: `s.fs.read_file`, `s.fs.find_file`,
    `s.shell.execute_shell_command` (git, changed-files mode only),
    `s.lsp.find_declaration`, `s.lsp.find_referencing_symbols` and
    `s.lsp.find_symbol`.
    """

    def __init__(self, s):
        self.s = s

    def ask_missed(self):
        """Nothing is ever missed: every answer comes at once."""
        return False

    def read(self, path):
        return self.s.fs.read_file(path).text

    def find(self, masks, root):
        return [path for mask in masks for path in self.s.fs.find_file(mask, root, skip_ignored_files=True)]

    def run(self, command, root):
        if not hasattr(self.s, "shell"):
            raise AuditError("the shell facade is unavailable; pass files=[...] instead of base")
        output = self.s.shell.execute_shell_command(command, cwd=None if root == "." else root, capture_stderr=True)
        return output.return_code, output.stdout, output.stderr

    def _find_declaration(self, path, line, col, name):
        regex = r"\A(?:[^\n]*\n){%d}[^\n]{%d}(%s)" % (line, col, re.escape(name))
        return self.s.lsp.find_declaration(path, regex)

    def declaration(self, path, line, col, name):
        found = self._find_declaration(path, line, col, name)
        symbol = getattr(found, "symbol", found)
        if symbol is None or not getattr(symbol, "relative_path", None):
            return None
        return {
            "path": symbol.relative_path.replace("\\", "/"),
            "name_path": symbol.get_name_path(),
            "kind": symbol.symbol_kind_name,
            "line": symbol.line,
        }

    def reference_lines(self, declaration):
        path = declaration["path"]
        lines = set()
        for reference in self.s.lsp.find_referencing_symbols(declaration["name_path"], path).references:
            where = getattr(reference.symbol, "relative_path", None)
            if where is None or where.replace("\\", "/") == path:
                lines.add(reference.line)
        return sorted(lines)

    def resolves_imports(self, path, line, col, name):
        try:
            self._find_declaration(path, line, col, name)
        except ValueError as error:
            # Serena refuses a declaration outside the workspace and says so; an import
            # the server could not resolve leaves no declaration to refuse.
            return "outside" in str(error)
        return True

    def has_symbol(self, name_path, path):
        return len(self.s.lsp.find_symbol("/" + name_path.lstrip("/"), relative_path=path)) > 0


# How the rules below name the kinds of `oma-code` that have another name there. Every type
# counts as a class: whoever calls one builds an object.
_CODE_KINDS = {"mixin": "Class", "extensionType": "Class", "type": "Class", "extension": "Namespace"}


class OmaCode:
    """The code of a project through the program `oma-code`.

    Every question starts the program and a compiler, so nothing is asked one by one. What is
    not known yet counts as "no declaration" and is noted, `ask_missed` asks for all of it in
    one go, and the audit runs again. The last run misses nothing: its result is the same as if
    every answer had come at once.
    """

    MOST_PLACES = 1000  # in one question
    SECONDS = 300  # for one question

    def __init__(self, project, program):
        self.project = project
        self.program = program
        self._texts = {}
        self._missed = {}  # places in the order in which the audit asked for them
        self._places = {}  # (path, line, column) -> where that name is declared, or why nobody knows
        self._outlines = {}  # path -> what the file declares and what is open in it, or the error

    def read(self, path):
        inside = os.path.normpath(path)
        if os.path.isabs(inside) or inside.split(os.sep)[0] == os.pardir:
            raise ValueError("%s is outside of the project" % path)
        with open(os.path.join(self.project, inside), encoding="utf-8-sig", errors="replace") as file:
            return file.read()

    def _lines(self, path):
        if path not in self._texts:
            self._texts[path] = self.read(path).split("\n")
        return self._texts[path]

    def find(self, masks, root):
        try:
            reply = self._ask({"operation": "files", "globs": list(masks), "paths": [] if root == "." else [root]})
        except RuntimeError as error:
            raise AuditError("cannot list the test files: %s" % error) from None
        if reply["status"] != "complete":
            raise AuditError("cannot list all test files: %s" % "; ".join(place["message"] for place in reply["open"][:3]))
        return reply["result"]

    def run(self, command, root):
        try:
            done = subprocess.run(command.split(), cwd=os.path.join(self.project, root), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        except OSError as error:
            raise AuditError("cannot run git: %s" % error) from None
        return done.returncode, done.stdout.decode("utf-8", "replace"), done.stderr.decode("utf-8", "replace")

    def _reply(self, question):
        command = [self.program, "ask", "--project", self.project, "--timeout", str(self.SECONDS)]
        try:
            done = subprocess.run(command, input=json.dumps(question).encode("utf-8"), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            if done.returncode == 0:
                return json.loads(done.stdout.decode("utf-8"))
        except (OSError, ValueError) as error:
            raise RuntimeError("oma-code gave no reply: %s" % error) from None
        said = done.stderr.decode("utf-8", "replace").strip()
        raise RuntimeError("oma-code gave no reply: %s" % (said or "exit code %d" % done.returncode))

    def _ask(self, question):
        reply = self._reply(question)
        if reply["status"] == "refused":
            raise RuntimeError(reply["message"])
        return reply

    def _ask_items(self, question):
        """What the reply has and what it leaves open, or the error."""
        try:
            reply = self._ask(question)
        except RuntimeError as error:
            return error
        if reply["status"] == "complete":
            return reply["result"], []
        # Where no name stands nothing is declared, and that is an answer.
        return reply["partial"], [_Open(place) for place in reply["open"] if place["why"] != "noName"]

    def ask_missed(self):
        """Ask for everything the last run of the audit missed; False when it missed nothing."""
        missed, self._missed = list(self._missed), {}
        languages = {}  # a language without its compiler must not spoil the answers for the others
        for place in missed:
            languages.setdefault(re.search(r"(?:\.(?:py|dart))?$", place[0]).group(), []).append(place)
        for places in languages.values():
            for start in range(0, len(places), self.MOST_PLACES):
                self._ask_places(places[start : start + self.MOST_PLACES])
        return bool(missed)

    def _ask_places(self, places):
        asked = [{"path": path, "line": line, "column": column} for path, line, column in places]
        answer = self._ask_items({"operation": "definitions", "places": asked})
        if isinstance(answer, RuntimeError):
            self._places.update(dict.fromkeys(places, answer))
            return
        reasons = {left_open.place: left_open for left_open in answer[1]}
        for place, found in zip(places, answer[0]):
            # Without a line the whole file is open.
            self._places[place] = found or reasons.get(place) or reasons.get((place[0], None, None)) or []
            for path in sorted(set(item["path"] for item in found)):
                if path not in self._outlines and not os.path.isabs(path) and not SKIPPED_DIR.search(path):
                    self._outlines[path] = self._ask_items({"operation": "symbols", "path": path})

    def _declared(self, path, line, col, name):
        """Where the identifier at 0-based (line, col) is declared; None while that is not known yet."""
        text = self._lines(path)[line]
        if not text.startswith(name, col):
            col = len(text.encode("utf-8")[:col].decode("utf-8", "ignore"))  # `ast` counts bytes
            if not text.startswith(name, col):
                raise LookupError("no %s at %s:%d:%d" % (name, path, line + 1, col + 1))
        place = (path, line + 1, col + 1)
        if place not in self._places:
            self._missed[place] = True
            return None
        return self._known(self._places[place])

    @staticmethod
    def _known(answer):
        if isinstance(answer, Exception):
            raise answer
        return answer

    def _symbol(self, item, name):
        path, line, column = item["path"], item["line"], item["column"]
        outline, left_open = self._known(self._outlines.get(path, ([], [])))
        found = {"path": path, "line": line - 1, "column": column - 1}
        for symbol in outline:
            if (symbol["line"], symbol["column"]) == (line, column):
                kind = symbol["kind"]
                return dict(found, name_path=symbol["name"], kind=_CODE_KINDS.get(kind, kind[:1].upper() + kind[1:]))
        if left_open:
            raise left_open[0]
        # What a function declares inside is in no outline.
        around = [symbol["name"] for symbol in outline if symbol["startLine"] <= line <= symbol["endLine"]]
        return dict(found, name_path="/".join(around[-1:] + [name]), kind="Variable")

    def declaration(self, path, line, col, name):
        found = self._declared(path, line, col, name) or []
        symbols = [self._symbol(item, name) for item in found if not os.path.isabs(item["path"])]
        # Of several take a source before a package, and what has this name before what has not:
        # the class before the constructor that a call of it runs.
        return min(
            symbols,
            key=lambda symbol: (bool(SKIPPED_DIR.search(symbol["path"])), symbol["name_path"].rsplit("/", 1)[-1] != name),
            default=None,
        )

    def reference_lines(self, declaration):
        """In the file that declares it, a variable is used where its name stands and means it."""
        path, name = declaration["path"], declaration["name_path"].rsplit("/", 1)[-1]
        own = (path, declaration["line"] + 1, declaration["column"] + 1)
        # After a dot stands a member, and after three dots a variable that is spread.
        word = re.compile(r"(?:(?<![\w.])|(?<=\.\.\.))%s(?!\w)" % re.escape(name))
        lines = set()
        for line, text in enumerate(self._lines(path)):
            for match in word.finditer(text):
                found = self._declared(path, line, match.start(), name) or []
                if any((item["path"], item["line"], item["column"]) == own for item in found):
                    lines.add(line)
        return sorted(lines)

    def resolves_imports(self, path, line, col, name):
        try:
            return self._declared(path, line, col, name) != []
        except _Open as left_open:
            if left_open.why == "missing":  # the package is not installed
                return False
            raise

    def has_symbol(self, name_path, path):
        outline, left_open = self._known(self._outlines.get(path, ([], [])))
        found = any(symbol["name"] == name_path for symbol in outline)
        if left_open and not found:
            raise left_open[0]
        return found


class _Lsp:
    """Budgeted, cached access to what `code` knows about symbols."""

    def __init__(self, code, limit):
        self.code = code
        self.limit = limit
        self.calls = 0
        self.failures = []
        self._cache = {}

    def _request(self, key, run):
        if key not in self._cache:
            if self.calls >= self.limit:
                raise _Unresolved("language-server budget (max_lsp_calls=%d) is used up" % self.limit)
            self.calls += 1
            try:
                self._cache[key] = run()
            except (ValueError, KeyError, LookupError):
                # Serena raises ValueError when the server has no declaration in the workspace.
                self._cache[key] = None
            except _Open as left_open:
                self._cache[key] = left_open
            except Exception as error:  # server down, timeout: the answer is unknown, not "no"
                message = "%s: %s" % (type(error).__name__, str(error)[:200])
                if message not in self.failures:
                    self.failures.append(message)
                raise _Unresolved("language server failed: " + message)
        value = self._cache[key]
        if isinstance(value, _Open):
            raise value
        return value

    def declaration(self, path, line, col, name):
        """Declaration of the identifier at 0-based (line, col), or None."""
        return self._request(("decl", path, line, col, name), lambda: self.code.declaration(path, line, col, name))

    def reference_lines(self, declaration):
        """0-based lines that reference a symbol, in the file that declares it, or None."""
        key = ("refs", declaration["path"], declaration["name_path"], declaration["line"])
        return self._request(key, lambda: self.code.reference_lines(declaration))

    def resolves_imports(self, path, line, col, name):
        """False when there is no declaration at all for `name`, which an imported package declares."""
        return self._request(("imports", path), lambda: self.code.resolves_imports(path, line, col, name)) is not False

    def has_symbol(self, name_path, path):
        return bool(self._request(("sym", path, name_path), lambda: self.code.has_symbol(name_path, path)))


class _Context:
    def __init__(self, code, options):
        self.code = code
        self.options = options
        self.lsp = _Lsp(code, options["max_lsp_calls"])
        self.support = [re.compile(pattern) for pattern in options["test_support_patterns"]]
        self.findings = []
        self.unresolved = []
        self._texts = {}
        self._parsed = {}

    def read(self, path):
        """File text, or None when it does not exist."""
        if path not in self._texts:
            try:
                self._texts[path] = self.code.read(path)
            except (OSError, ValueError):
                self._texts[path] = None
        return self._texts[path]

    def parsed(self, path, text):
        """The parsed Dart file, shared by the audit of a test and of the tests that use its helpers."""
        if path not in self._parsed:
            self._parsed[path] = _Dart(path, text)
        return self._parsed[path]

    def role(self, path):
        """'production', 'test' or 'external' for a declaration's file."""
        if not path:
            return "external"
        normalized = path.replace("\\", "/")
        if SKIPPED_DIR.search(normalized) or normalized.endswith(".d.ts"):
            return "external"
        if JS_TEST_FILE.search(normalized) or PY_TEST_FILE.search(normalized) or DART_TEST_FILE.search(normalized):
            return "test"
        if any(pattern.search(normalized) for pattern in self.support):
            return "test"
        return "production"

    def production(self, declaration):
        if declaration and self.role(declaration["path"]) == "production":
            return "%s::%s" % (declaration["path"], declaration["name_path"])
        return None

    def add(self, smell, framework, path, test, message, evidence):
        self.findings.append(
            {
                "file": path,
                "line": test["line"],
                "end_line": test["end_line"],
                "symbol": test["symbol"],
                "smell": smell,
                "framework": framework,
                "message": message,
                "evidence": evidence,
            }
        )

    def unresolve(self, smell, path, symbol, reason):
        entry = {"file": path, "symbol": symbol, "smell": smell, "reason": reason}
        if entry not in self.unresolved:
            self.unresolved.append(entry)


# --------------------------------------------------------------------------
# Checks shared by all languages. A test is a dict with: symbol, line,
# end_line (1-based), code_lines, comment_lines.
# --------------------------------------------------------------------------


def _size_checks(ctx, framework, path, tests):
    options = ctx.options
    for test in tests:
        code, comments = test["code_lines"], test["comment_lines"]
        if code > options["verbose_max_lines"]:
            ctx.add(
                "verbose-test",
                framework,
                path,
                test,
                "test body has %d code lines (limit %d)" % (code, options["verbose_max_lines"]),
                {"code_lines": code, "limit": options["verbose_max_lines"]},
            )
        total = code + comments
        density = comments / total if total else 0.0
        if comments >= options["overcommented_min_comment_lines"] and density > options["overcommented_max_density"]:
            ctx.add(
                "overcommented-test",
                framework,
                path,
                test,
                "%d of %d body lines are comments (density %.2f, limit %.2f)"
                % (comments, total, density, options["overcommented_max_density"]),
                {
                    "comment_lines": comments,
                    "code_lines": code,
                    "density": round(density, 3),
                    "limit": options["overcommented_max_density"],
                    "min_comment_lines": options["overcommented_min_comment_lines"],
                },
            )


def _measure_snapshot(text):
    """(non-blank lines, deepest {}/[] nesting) of serialized snapshot text."""
    lines = sum(1 for line in text.splitlines() if line.strip())
    depth = deepest = 0
    quote = None
    index = 0
    while index < len(text):
        char = text[index]
        if quote:
            if char == "\\":
                index += 1
            elif char == quote:
                quote = None
        elif char in "\"'":
            quote = char
        elif char in "{[":
            depth += 1
            deepest = max(deepest, depth)
        elif char in "}]":
            depth = max(0, depth - 1)
        index += 1
    return lines, deepest


def _snapshot_check(ctx, framework, path, test, kind, lines, depth, extra):
    options = ctx.options
    over = []
    if lines > options["snapshot_max_lines"]:
        over.append("%d lines (limit %d)" % (lines, options["snapshot_max_lines"]))
    if depth > options["snapshot_max_depth"]:
        over.append("nesting %d (limit %d)" % (depth, options["snapshot_max_depth"]))
    if not over:
        return
    evidence = {
        "snapshot": kind,
        "lines": lines,
        "depth": depth,
        "max_lines": options["snapshot_max_lines"],
        "max_depth": options["snapshot_max_depth"],
    }
    evidence.update(extra)
    ctx.add("complex-snapshot", framework, path, test, "%s snapshot has %s" % (kind, " and ".join(over)), evidence)


def _open_ones(callables):
    return [name for name in callables if isinstance(name, _Open)]


def _without(resolve, left_open):
    """The same answers, as if this callable were not production code."""

    def answer(*call):
        found = resolve(*call)
        return None if found is left_open else found

    return answer


def _call_checks(ctx, framework, path, tests, resolve, facts_of):
    """eager-test and lazy-test from per-test call facts.

    `facts_of(test, resolve)` returns {"checked": {callable: [lines]}, "all": {...},
    "fingerprint": hashable, "scope": hashable} and may raise _Unresolved. A callable
    that `oma-code` leaves open is there as its _Open.
    """
    options = ctx.options
    kind = "all" if options["eager_count_unasserted_calls"] else "checked"
    limit = options["eager_max_checked_calls"]

    def may_be_eager(test):
        """An open callable counts, or what stands behind it counts instead. Of several
        nobody tries every combination."""
        answers = resolve
        while True:
            counted = facts_of(test, answers)[kind]
            left_open = _open_ones(counted)
            if len(counted) > limit or len(left_open) > 1:
                return True
            if not left_open:
                return False
            answers = _without(answers, left_open[0])

    groups = {}
    for test in tests:
        try:
            facts = facts_of(test, resolve)
        except _Unresolved as error:
            ctx.unresolve("eager-test", path, test["symbol"], str(error))
            ctx.unresolve("lazy-test", path, test["symbol"], str(error))
            continue
        left_open = _open_ones(facts[kind])
        counted = dict((name, lines) for name, lines in facts[kind].items() if name not in left_open)
        if len(counted) > limit:
            ctx.add(
                "eager-test",
                framework,
                path,
                test,
                "test %s %d distinct production callables (limit %d)"
                % (
                    "calls" if options["eager_count_unasserted_calls"] else "checks",
                    len(counted),
                    limit,
                ),
                {
                    "callables": [{"callable": name, "lines": sorted(set(lines))} for name, lines in sorted(counted.items())],
                    "limit": limit,
                    "counted": "all production calls" if options["eager_count_unasserted_calls"] else "asserted production calls",
                },
            )
        elif left_open and may_be_eager(test):
            ctx.unresolve("eager-test", path, test["symbol"], str(left_open[0]))
        checked = tuple(facts["checked"])
        if checked and len(checked) - len(_open_ones(checked)) <= 1:
            groups.setdefault((facts["scope"], checked, facts["fingerprint"]), []).append(test)
    for (_scope, checked, _fingerprint), members in groups.items():
        if len(members) < options["lazy_min_tests"]:
            continue
        left_open = _open_ones(checked)
        if left_open:
            for member in members:
                ctx.unresolve("lazy-test", path, member["symbol"], str(left_open[0]))
            continue
        callable_name = checked[0]
        ctx.add(
            "lazy-test",
            framework,
            path,
            members[0],
            "%d tests check the same call to %s on the same fixture; they differ only in what they assert"
            % (len(members), callable_name),
            {
                "callable": callable_name,
                "tests": [{"symbol": member["symbol"], "line": member["line"]} for member in members],
                "min_tests": options["lazy_min_tests"],
            },
        )


def _general_fields(ctx, fields, tests_total):
    """Keep the fields that enough tests leave unused. Each field: {"unused_by": [...]}."""
    options = ctx.options
    kept = []
    for field in fields:
        unused = len(field["unused_by"])
        if tests_total == 0 or unused < options["general_fixture_min_unused_tests"]:
            continue
        if unused / tests_total < options["general_fixture_min_unused_share"]:
            continue
        kept.append(field)
    return kept


def _general_evidence(field, tests_total):
    return {
        "name": field["name"],
        "line": field["line"],
        "tests_in_scope": tests_total,
        "used_by": tests_total - len(field["unused_by"]),
        "unused_by": field["unused_by"][:20],
        "unused_by_count": len(field["unused_by"]),
        "resolution": field.get("resolution", "source"),
    }


# --------------------------------------------------------------------------
# JS/TS front end: a lexer with bracket matching. Enough to find runner
# calls, their bodies, declarations, references and call sites.
# --------------------------------------------------------------------------

_JS_HARD_KEYWORDS = frozenset(
    "break case catch class const continue debugger default delete do else export extends "
    "finally for function if import in instanceof let new return switch throw try typeof var "
    "void while with yield await async of as satisfies keyof static".split()
)
_JS_NONREF = _JS_HARD_KEYWORDS | frozenset("true false null undefined this super".split())
_JS_PUNCT = (
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "&&=", "||=", "??=",
    "=>", "==", "!=", "<=", ">=", "&&", "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=",
    "%=", "&=", "|=", "^=", "**", "<<", ">>",
)  # fmt: skip
_JS_ID = re.compile(r"[^\W\d][\w$]*|\$[\w$]*")
_JS_NUM = re.compile(r"0[xXoObB][\w]+|(?:\d[\d_]*\.?[\d_]*|\.\d[\d_]*)(?:[eE][+-]?\d+)?n?")
_JS_REGEX_AFTER = frozenset("return typeof case in of delete void throw new instanceof yield await do else".split())
_JS_COMPOUND_ASSIGN = frozenset(("+=", "-=", "*=", "/=", "%=", "**=", "<<=", ">>=", ">>>=", "&=", "|=", "^=", "&&=", "||=", "??=", "++", "--"))
_JS_MUTATORS = frozenset(
    "push pop shift unshift splice sort reverse fill copyWithin set add delete clear append".split()
)
_JS_TESTS = frozenset(("it", "test"))
_JS_SUITES = frozenset(("describe",))
_JS_SETUP = frozenset(("beforeEach", "beforeAll"))
_JS_HOOKS = frozenset(("beforeEach", "beforeAll", "afterEach", "afterAll"))
_JS_RUNNER = _JS_TESTS | _JS_SUITES | _JS_HOOKS
_JS_EXTERNAL_MODULE = re.compile(r"^(?:vitest|jest|bun:|node:|@vitest/|@jest/|chai$|sinon$|assert$)")
_JS_ASSERT = re.compile(r"^(?:assert|expect|verify)(?:[A-Z_]\w*)?$|^should$")
_JS_INLINE_SNAPSHOT = frozenset(("toMatchInlineSnapshot", "toThrowErrorMatchingInlineSnapshot"))
_JS_STORED_SNAPSHOT = frozenset(("toMatchSnapshot", "toThrowErrorMatchingSnapshot"))


class _Tok(object):
    __slots__ = ("kind", "text", "start", "end", "line", "eline", "col")

    def __init__(self, kind, text, start, end, line, eline, col):
        self.kind = kind
        self.text = text
        self.start = start
        self.end = end
        self.line = line
        self.eline = eline
        self.col = col


def _js_skip_string(text, index):
    quote = text[index]
    cursor = index + 1
    while cursor < len(text) and text[cursor] != quote and text[cursor] != "\n":
        cursor += 2 if text[cursor] == "\\" else 1
    return min(cursor + 1, len(text))


def _js_skip_template(text, index):
    cursor = index + 1
    while cursor < len(text):
        char = text[cursor]
        if char == "\\":
            cursor += 2
        elif char == "`":
            return cursor + 1
        elif char == "$" and text[cursor + 1 : cursor + 2] == "{":
            cursor = _js_skip_substitution(text, cursor + 2)
        else:
            cursor += 1
    return len(text)


def _js_skip_substitution(text, cursor):
    depth = 1
    while cursor < len(text):
        char = text[cursor]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return cursor + 1
        elif char == "`":
            cursor = _js_skip_template(text, cursor)
            continue
        elif char in "\"'":
            cursor = _js_skip_string(text, cursor)
            continue
        cursor += 1
    return len(text)


def _js_skip_regex(text, index):
    """End of a regex literal starting at `index`, or 0 when it is not one."""
    cursor = index + 1
    in_class = False
    while cursor < len(text) and text[cursor] != "\n":
        char = text[cursor]
        if char == "\\":
            cursor += 2
            continue
        if char == "[":
            in_class = True
        elif char == "]":
            in_class = False
        elif char == "/" and not in_class:
            cursor += 1
            while cursor < len(text) and text[cursor].isalpha():
                cursor += 1
            return cursor
        cursor += 1
    return 0


def _js_lex(text):
    tokens = []
    comments = []  # (first line, last line, start offset, end offset), 0-based lines
    index = 0
    size = len(text)
    line = 0
    line_start = 0
    while index < size:
        char = text[index]
        if char == "\n":
            line += 1
            index += 1
            line_start = index
            continue
        if char.isspace() or char == "\ufeff":
            index += 1
            continue
        two = text[index : index + 2]
        if two == "//":
            end = text.find("\n", index)
            end = size if end < 0 else end
            comments.append((line, line, index, end))
            index = end
            continue
        if two == "/*":
            end = text.find("*/", index + 2)
            end = size if end < 0 else end + 2
            newlines = text.count("\n", index, end)
            comments.append((line, line + newlines, index, end))
            if newlines:
                line += newlines
                line_start = text.rfind("\n", index, end) + 1
            index = end
            continue
        kind = "punct"
        end = index + 1
        if char in "\"'":
            kind, end = "str", _js_skip_string(text, index)
        elif char == "`":
            kind, end = "tpl", _js_skip_template(text, index)
        elif char == "/" and _js_regex_allowed(tokens) and _js_skip_regex(text, index):
            kind, end = "re", _js_skip_regex(text, index)
        elif char.isdigit() or (char == "." and text[index + 1 : index + 2].isdigit()):
            kind, end = "num", _JS_NUM.match(text, index).end()
        else:
            found = _JS_ID.match(text, index)
            if found:
                kind, end = "id", found.end()
            else:
                for punct in _JS_PUNCT:
                    if text.startswith(punct, index):
                        end = index + len(punct)
                        break
        newlines = text.count("\n", index, end) if kind == "tpl" else 0
        tokens.append(_Tok(kind, text[index:end], index, end, line, line + newlines, index - line_start))
        if newlines:
            line += newlines
            line_start = text.rfind("\n", index, end) + 1
        index = end
    return tokens, comments


def _js_regex_allowed(tokens):
    if not tokens:
        return True
    previous = tokens[-1]
    if previous.kind == "punct":
        return previous.text not in (")", "]", "}", "++", "--")
    return previous.kind == "id" and previous.text in _JS_REGEX_AFTER


class _Suite(object):
    def __init__(self, parent, title, body):
        self.parent = parent
        self.title = title
        self.body = body
        self.children = []
        self.tests = []
        self.hooks = []
        self.decls = {}  # name -> {"kind", "tok", "inits": [range|None]}
        self.call = None
        self.line = self.end_line = 0
        self.unread = []

    def chain(self):
        node, out = self, []
        while node is not None:
            out.append(node)
            node = node.parent
        return out

    def titles(self):
        return [suite.title for suite in reversed(self.chain()) if suite.parent is not None]

    def all_tests(self):
        out = list(self.tests)
        for child in self.children:
            out.extend(child.all_tests())
        return out


class _Js(object):
    """One parsed JS/TS test file."""

    # What the Dart front end (a subclass) replaces.
    framework = "vitest"
    HARD = _JS_HARD_KEYWORDS
    NONREF = _JS_NONREF
    SUITES = _JS_SUITES
    HOOKS = _JS_HOOKS
    SETUP = _JS_SETUP
    PER_TEST = ("beforeEach", "afterEach")  # hooks that run around every test
    AFTER_EACH = "afterEach"
    ASSERT = _JS_ASSERT
    MEMBER = (".", "?.")
    POSTFIX = ()
    MUTATORS = _JS_MUTATORS
    DECL_WORDS = ("let", "const", "var")
    ASSIGNABLE = ("let", "var")
    STATE_KINDS = ("let", "var", "const")
    NON_STATE_KINDS = ("Function", "Method", "Class", "Interface", "Module", "Namespace")
    NON_CALLABLE_KINDS = ()

    def __init__(self, path, text):
        self.path = path
        self.text = text
        self.toks, self.comments = self._lex(text)
        self.n = len(self.toks)
        self.match = self._match_brackets()
        self.root = _Suite(None, "", (0, self.n))
        self.tests = []
        self.helpers = {}  # name -> token range of the function (declaration body or expression)
        self.helper_bodies = {}  # name -> (start, end, is_block) of the function body
        self.imports = {}  # name -> module specifier
        self._locals = {}
        self._ref_names = {}
        self._scan(0, self.n, self.root)
        self._link_setup(self.root)
        self.sites = self._all_sites()
        self._site_index = [site["i"] for site in self.sites]
        self._site_by_i = dict((site["i"], site) for site in self.sites)
        self._facts = {}

    # ---- tokens

    def _lex(self, text):
        return _js_lex(text)

    def tx(self, index):
        return self.toks[index].text if 0 <= index < self.n else ""

    def kind(self, index):
        return self.toks[index].kind if 0 <= index < self.n else ""

    def slice_text(self, a, b):
        return " ".join(tok.text for tok in self.toks[a:b])

    def _match_brackets(self):
        pairs = {")": "(", "]": "[", "}": "{"}
        match, stack = {}, []
        for index, tok in enumerate(self.toks):
            if tok.kind != "punct":
                continue
            if tok.text in ("(", "[", "{"):
                stack.append(index)
            elif tok.text in pairs:
                if not stack or self.toks[stack[-1]].text != pairs[tok.text]:
                    raise _ParseError("unbalanced %r on line %d" % (tok.text, tok.line + 1))
                opened = stack.pop()
                match[opened] = index
                match[index] = opened
        if stack:
            raise _ParseError("unclosed %r on line %d" % (self.toks[stack[-1]].text, self.toks[stack[-1]].line + 1))
        return match

    def _line_break_ends_statement(self, tok, following):
        if tok.kind == "punct" and tok.text not in (")", "]", "}", "++", "--"):
            return False
        if tok.kind == "id" and tok.text in _JS_HARD_KEYWORDS:
            return False
        if following.kind == "punct" and following.text not in ("{", "++", "--", "!", "~", "@"):
            return False
        if following.kind == "tpl":
            return False
        return not (following.kind == "id" and following.text in ("instanceof", "in", "as", "satisfies", "of", "else", "catch", "finally"))

    def stmt_end(self, start, limit):
        """Exclusive end of the statement that contains token `start`."""
        index = start
        while index < limit:
            tok = self.toks[index]
            if tok.kind == "punct":
                if tok.text in ("(", "[", "{"):
                    index = self.match[index]
                    tok = self.toks[index]
                elif tok.text in (")", "]", "}", ";"):
                    return index
            if index + 1 >= limit:
                return limit
            following = self.toks[index + 1]
            if following.line > tok.eline and self._line_break_ends_statement(tok, following):
                return index + 1
            index += 1
        return limit

    def stmt_start(self, index, floor):
        """First token of the statement that contains token `index`."""
        cursor = index - 1
        while cursor >= floor:
            tok = self.toks[cursor]
            following = self.toks[cursor + 1]
            if following.line > tok.eline and self._line_break_ends_statement(tok, following):
                return cursor + 1
            if tok.kind == "punct":
                if tok.text in (";", "(", "[", "{"):
                    return cursor + 1
                if tok.text in (")", "]", "}"):
                    cursor = self.match[cursor] - 1
                    continue
            cursor -= 1
        return floor

    def split_args(self, opened, closed):
        args, start, index = [], opened + 1, opened + 1
        while index < closed:
            tok = self.toks[index]
            if tok.kind == "punct" and tok.text in ("(", "[", "{"):
                index = self.match[index] + 1
                continue
            if tok.kind == "punct" and tok.text == ",":
                args.append((start, index))
                start = index + 1
            index += 1
        if start < closed:
            args.append((start, closed))
        return args

    def fn_body(self, rng):
        """(start, end, is_block) of the function expression in a token range, or None."""
        index, end = rng
        while index < end:
            tok = self.toks[index]
            if tok.kind == "punct" and tok.text in ("(", "[", "{"):
                index = self.match[index] + 1
                continue
            if tok.kind == "punct" and tok.text == "=>":
                if self.tx(index + 1) == "{":
                    return (index + 2, self.match[index + 1], True)
                return (index + 1, end, False)
            if tok.kind == "id" and tok.text == "function":
                cursor = index + 1
                while cursor < end and self.tx(cursor) != "(":
                    cursor += 1
                if cursor >= end:
                    return None
                cursor = self.match[cursor] + 1
                while cursor < end and self.tx(cursor) != "{":
                    cursor += 1
                if cursor >= end:
                    return None
                return (cursor + 1, self.match[cursor], True)
            index += 1
        return None

    # ---- structure

    def _scan(self, start, end, suite):
        index, depth = start, 0
        while index < end:
            tok = self.toks[index]
            if tok.kind == "punct":
                if tok.text in ("(", "[", "{"):
                    depth += 1
                elif tok.text in (")", "]", "}"):
                    depth -= 1
                index += 1
                continue
            if tok.kind != "id":
                index += 1
                continue
            previous = self.tx(index - 1)
            if tok.text in _JS_RUNNER and previous not in (".", "?.", "function"):
                call = self._runner_call(index)
                if call:
                    self._register(call, suite)
                    index = call["close"] + 1
                    continue
            if depth == 0 and previous not in (".", "?."):
                if tok.text == "import" and suite is self.root and self.tx(index + 1) != "(":
                    index = self._import(index)
                    continue
                if tok.text in ("let", "const", "var"):
                    for name_tok, init in self.parse_decl(index, end):
                        name = self.toks[name_tok].text
                        suite.decls[name] = {"kind": tok.text, "tok": name_tok, "inits": [init]}
                        if init and self.fn_body(init) and self._starts_function(init):
                            self.helpers[name] = init
                            self.helper_bodies[name] = self.fn_body(init)
                elif tok.text == "function" and self.kind(index + 1) == "id":
                    body = self.fn_body((index, end))
                    if body:
                        self.helpers[self.tx(index + 1)] = (body[0], body[1])
                        self.helper_bodies[self.tx(index + 1)] = body
                        suite.decls[self.tx(index + 1)] = {"kind": "function", "tok": index + 1, "inits": []}
            index += 1

    def _starts_function(self, rng):
        index = rng[0] + (1 if self.tx(rng[0]) == "async" else 0)
        if self.tx(index) == "function":
            return True
        if self.tx(index) == "(":
            return self.tx(self.match[index] + 1) in ("=>", ":")
        return self.kind(index) == "id" and self.tx(index + 1) == "=>"

    def _link_setup(self, suite):
        """Record what beforeEach/beforeAll assign to variables declared in an enclosing scope."""
        for hook in suite.hooks:
            if hook["name"] not in self.SETUP:
                continue
            a, b = hook["body"]
            local = self.local_vars(a, b)
            for index in self.refs(a, b):
                name = self.tx(index)
                if name in local or self.tx(index + 1) != "=":
                    continue
                for scope in suite.chain():
                    if name in scope.decls:
                        scope.decls[name]["inits"].append((index + 2, self.stmt_end(index + 2, b)))
                        break
        for child in suite.children:
            self._link_setup(child)

    def _import(self, index):
        cursor = index + 1
        names = []
        while cursor < self.n and self.kind(cursor) != "str" and self.tx(cursor) != ";":
            tok = self.toks[cursor]
            if tok.kind == "id" and tok.text not in ("from", "as", "type", "typeof", "default"):
                following = self.tx(cursor + 1)
                type_only = self.tx(cursor - 1) == "type"
                if following != "as" and not type_only:
                    names.append(tok.text)
            cursor += 1
        if self.tx(index + 1) != "type" and self.kind(cursor) == "str":
            for name in names:
                self.imports[name] = self.toks[cursor].text[1:-1]
        return cursor + 1

    def parse_decl(self, index, limit):
        """Declarators of the let/const/var at `index`: [(name token, init range|None)]."""
        out = []
        cursor = index + 1
        while cursor < limit:
            names = []
            if self.kind(cursor) == "id" and self.tx(cursor) not in _JS_HARD_KEYWORDS:
                names = [cursor]
                cursor += 1
            elif self.tx(cursor) in ("{", "["):
                closed = self.match[cursor]
                names = self.pattern_names(cursor, closed)
                cursor = closed + 1
            else:
                break
            end = self.stmt_end(cursor, limit)
            equals = None
            scan = cursor
            in_type = False
            angle = 0
            while scan < end:
                text = self.tx(scan)
                if self.kind(scan) == "punct" and text in ("(", "[", "{"):
                    scan = self.match[scan] + 1
                    continue
                if text == ":":
                    in_type = True
                elif in_type and text == "<":
                    angle += 1
                elif angle > 0 and text in (">", ">>", ">>>"):
                    angle -= len(text)
                elif angle > 0 and text in (">=", ">>="):
                    equals = scan  # the generic's closing bracket lexed together with "="
                    break
                elif angle <= 0 and text in ("=", ","):
                    equals = scan if text == "=" else None
                    break
                scan += 1
            init = (equals + 1, end) if equals is not None else None
            for name in names:
                out.append((name, init))
            if equals is None and self.tx(scan) == ",":
                cursor = scan + 1
                continue
            break
        return out

    def pattern_names(self, opened, closed):
        names = []
        for index in range(opened + 1, closed):
            tok = self.toks[index]
            if tok.kind != "id" or tok.text in _JS_NONREF:
                continue
            if self.tx(index + 1) in (":", "(", ".") or self.tx(index - 1) in ("=", "."):
                continue
            names.append(index)
        return names

    def _runner_call(self, index):
        cursor = index + 1
        modifiers = []
        while self.tx(cursor) in (".", "?.") and self.kind(cursor + 1) == "id":
            modifiers.append(self.tx(cursor + 1))
            cursor += 2
        while True:
            if self.kind(cursor) == "tpl":
                cursor += 1
                continue
            if self.tx(cursor) == "(" and self.tx(self.match[cursor] + 1) == "(":
                cursor = self.match[cursor] + 1
                continue
            break
        if self.tx(cursor) != "(":
            return None
        closed = self.match[cursor]
        args = self.split_args(cursor, closed)
        name = self.tx(index)
        body = None
        for arg in reversed(args):
            body = self.fn_body(arg)
            if body:
                break
        title = ""
        if args and name not in _JS_HOOKS:
            first, last = args[0]
            if last - first == 1 and self.kind(first) in ("str", "tpl"):
                title = self.tx(first)[1:-1]
            else:
                title = self.text[self.toks[first].start : self.toks[last - 1].end]
        return {"name": name, "modifiers": modifiers, "i": index, "open": cursor, "close": closed, "title": title, "body": body}

    def _register(self, call, suite):
        body = call["body"]
        if body is None or "todo" in call["modifiers"]:
            return
        line = self.toks[call["i"]].line + 1
        end_line = self.toks[call["close"]].eline + 1
        if call["name"] in self.SUITES:
            child = _Suite(suite, call["title"], (body[0], body[1]))
            child.call, child.line, child.end_line = call, line, end_line
            suite.children.append(child)
            self._scan(body[0], body[1], child)
        elif call["name"] in self.HOOKS:
            suite.hooks.append({"name": call["name"], "body": (body[0], body[1]), "line": line, "end_line": end_line, "suite": suite})
        else:
            code, comments = self._line_counts(body, call)
            test = {
                "symbol": " > ".join(suite.titles() + [call["title"]]),
                "title": call["title"],
                "line": line,
                "end_line": end_line,
                "body": (body[0], body[1]),
                "suite": suite,
                "code_lines": code,
                "comment_lines": comments,
                "call": call,
            }
            suite.tests.append(test)
            self.tests.append(test)

    def _line_counts(self, body, call):
        code = set()
        for tok in self.toks[body[0] : body[1]]:
            # A multi-line template literal (an inline snapshot, a fixture text) is
            # data: it counts as the lines it starts and ends on, not as code.
            code.update((tok.line, tok.eline))
        if not body[2]:
            return len(code), 0
        low = self.toks[body[0] - 1].end
        high = self.toks[body[1]].start if body[1] < self.n else len(self.text)
        commented = set()
        for first, last, start, _end in self.comments:
            if low <= start < high:
                commented.update(range(first, last + 1))
        return len(code), len(commented - code)

    # ---- references and call sites

    def refs(self, a, b):
        """Indexes of identifier tokens in [a, b) that read or write a binding."""
        out = []
        for index in range(a, b):
            tok = self.toks[index]
            if tok.kind != "id" or tok.text in _JS_NONREF:
                continue
            previous = self.tx(index - 1)
            if previous in (".", "?."):
                continue
            if self.tx(index + 1) == ":" and previous in ("{", ",", "("):
                continue
            out.append(index)
        return out

    def local_vars(self, a, b):
        """name -> init ranges for let/const/var declared in [a, b), plus their reassignments."""
        if (a, b) in self._locals:
            return self._locals[(a, b)]
        out = {}
        for index in range(a, b):
            if self.kind(index) == "id" and self.tx(index) in ("let", "const", "var") and self.tx(index - 1) != ".":
                for name_tok, init in self.parse_decl(index, b):
                    out.setdefault(self.tx(name_tok), []).append(init)
        for index in range(a, b):
            if self.kind(index) == "id" and self.tx(index) in out and self.tx(index + 1) == "=" and self.tx(index - 1) in (";", "{", "}", ""):
                out[self.tx(index)].append((index + 2, self.stmt_end(index + 2, b)))
        self._locals[(a, b)] = out
        return out

    def names(self, a, b):
        """Names the code in [a, b) refers to."""
        return set(self.tx(index) for index in self.refs(a, b))

    def ref_names(self, rng):
        if rng not in self._ref_names:
            self._ref_names[rng] = self.names(rng[0], rng[1])
        return self._ref_names[rng]

    def declares(self, index):
        """True when identifier token `index` is the name in a declaration."""
        return self.tx(index - 1) in self.DECL_WORDS

    def named(self, declaration, name):
        """True when a language-server declaration is the symbol of `name` itself."""
        return True

    def call_open(self, index):
        """Token of the "(" that opens the arguments of a call to identifier `index`, or None."""
        return index + 1 if self.tx(index + 1) == "(" else None

    def is_signature(self, index, closed):
        """True when `name(...)` at `index` declares a callable instead of calling one."""
        previous = self.tx(index - 1)
        return previous == "function" or (self.tx(closed + 1) == "{" and previous not in (".", "?.", "new"))

    def chain_previous(self, cursor):
        """Identifier token before `cursor` in a member chain (`a.b`), or None."""
        if self.tx(cursor - 1) in (".", "?.") and self.kind(cursor - 2) == "id" and self.tx(cursor - 2) not in self.HARD:
            return cursor - 2
        return None

    def interaction(self, site):
        """True for a call that only records or verifies a test double, never production code."""
        return False

    def checked_regions(self, regions):
        """The parts of the assertion statements whose calls count as checked."""
        return regions

    def resets_itself(self, name, test):
        """True when the test registers its own cleanup for the shared state `name`."""
        return False

    def shared_imports(self):
        """Imported names that may be shared production state."""
        return [name for name, module in self.imports.items() if not _JS_EXTERNAL_MODULE.search(module)]

    def _all_sites(self):
        sites = []
        starts = {}
        callee = {}  # "(" token -> identifier token the call is made on
        for index in range(self.n):
            tok = self.toks[index]
            if tok.kind != "id" or tok.text in self.HARD or tok.text in ("super",):
                continue
            opened = self.call_open(index)
            if opened is None:
                continue
            closed = self.match[opened]
            if self.is_signature(index, closed):
                continue
            callee[opened] = index
            chain = [index]
            cursor = index
            while self.chain_previous(cursor) is not None:
                cursor = self.chain_previous(cursor)
                chain.insert(0, cursor)
            root, base = cursor, None
            if self.tx(cursor - 1) in self.MEMBER:
                root = None
                receiver = cursor - 2
                if self.tx(receiver) == "!":
                    receiver -= 1
                if self.tx(receiver) == ")":
                    base = callee.get(self.match[receiver])
                    if base is None and self.kind(self.match[receiver] - 1) == "id":
                        base = self.match[receiver] - 1
            start = cursor if root is not None else starts.get(base, index)
            starts[index] = start
            sites.append(
                {
                    "i": index,
                    "chain": [self.tx(item) for item in chain],
                    "root": root,
                    "base": base,
                    "open": opened,
                    "close": closed,
                    "start": start,
                }
            )
        return sites

    def sites_in(self, a, b):
        low = bisect.bisect_left(self._site_index, a)
        high = bisect.bisect_left(self._site_index, b)
        return self.sites[low:high]

    def env(self, suite, local):
        """Name lookup for code in `suite` with `local` declarations."""

        def lookup(name):
            if name in local:
                for init in local[name]:
                    if init and self.tx(init[0]) in ("await", "import"):
                        start = init[0] + (1 if self.tx(init[0]) == "await" else 0)
                        if self.tx(start) == "import" and self.kind(start + 2) == "str":
                            return ("import", self.tx(start + 2)[1:-1])
                return ("var", local[name])
            for scope in suite.chain():
                if name in scope.decls:
                    if name in self.helpers:
                        return ("helper", self.helpers[name])
                    return ("var", scope.decls[name]["inits"])
            if name in self.imports:
                return ("import", self.imports[name])
            if name in self.helpers:
                return ("helper", self.helpers[name])
            return None

        return lookup

    def origin(self, site, env, depth=0):
        """('cand', key) | ('helper', range) | ('ext',) | None for a call site."""
        if depth > 6:
            return None
        if site["root"] is None:
            base = self._site_by_i.get(site["base"]) if site["base"] is not None else None
            found = self.origin(base, env, depth + 1) if base else None
            if found and found[0] == "cand":
                return ("cand", found[1] + "()." + ".".join(site["chain"]))
            return found if found and found[0] == "ext" else None
        name, rest = site["chain"][0], site["chain"][1:]
        declared = env(name)
        if declared is None:
            return None
        if declared[0] == "import":
            if _JS_EXTERNAL_MODULE.search(declared[1]):
                return ("ext",)
            return ("cand", ".".join(site["chain"]))
        if declared[0] == "helper":
            return ("helper", declared[1]) if not rest else None
        inits = [init for init in declared[1] if init]
        if not rest:
            for init in inits:
                if self.fn_body(init) and self._starts_function(init):
                    return ("helper", init)
            return None
        for init in inits:
            producers = self.sites_in(init[0], init[1])
            if producers:
                found = self.origin(producers[0], env, depth + 1)
                if found and found[0] == "cand":
                    return ("cand", found[1] + "#" + ".".join(rest))
        return None

    def regions(self, a, b):
        out = []
        index = a
        while index < b:
            tok = self.toks[index]
            if tok.kind == "id" and self.ASSERT.match(tok.text) and self.tx(index - 1) not in self.MEMBER and self.tx(index + 1) in ("(", "."):
                start, end = self.stmt_start(index, a), self.stmt_end(index, b)
                out.append((start, end))
                index = max(end, index + 1)
                continue
            index += 1
        return out

    def _callback_between(self, opened, index):
        return any(self.tx(cursor) in ("=>", "function") for cursor in range(opened + 1, index))

    def facts(self, rng, suite, resolve, stack=()):
        """Production-call facts for the code in token range `rng`."""
        key = (rng[0], rng[1], resolve)
        if key in self._facts:
            return self._facts[key]
        a, b = rng
        local = self.local_vars(a, b)
        env = self.env(suite, local)
        regions = self.regions(a, b)
        checked_regions = self.checked_regions(regions)

        def in_region(index):
            return any(start <= index < end for start, end in checked_regions)

        wrappers = []  # (site, callable or None, helper facts or None)
        for site in self.sites_in(a, b):
            if self.interaction(site):
                continue
            found = self.origin(site, env)
            if not found or found[0] == "ext":
                continue
            if found[0] == "helper":
                if found[1] in stack or (found[1][0] <= site["i"] < found[1][1]):
                    continue
                wrappers.append((site, None, self.facts(found[1], self.root, resolve, stack + (found[1],))))
            else:
                callable_name = resolve(found[1], site)
                if callable_name:
                    wrappers.append((site, callable_name, None))
        nested = set()
        inputs = set()  # tokens that are a wrapper's receiver or argument
        for site, _name, _sub in wrappers:
            for other, _other_name, _other_sub in wrappers:
                if other is not site and site["open"] < other["i"] < site["close"] and not self._callback_between(site["open"], other["i"]):
                    nested.add(other["i"])
            if site["base"] is not None:
                nested.add(site["base"])
            inputs.update(range(site["start"], site["close"] + 1))
        all_calls, checked = {}, {}

        def count(target, site, name, sub, as_checked):
            line = self.toks[site["i"]].line + 1
            if name:
                target.setdefault(name, []).append(line)
            elif sub:
                source = sub["outer"] if as_checked else sub["all"]
                for callable_name in source:
                    target.setdefault(callable_name, []).append(line)

        outer = {}
        for site, name, sub in wrappers:
            count(all_calls, site, name, sub, False)
            if sub:
                for callable_name, lines in sub["checked"].items():
                    checked.setdefault(callable_name, []).extend(lines)
            if site["i"] not in nested:
                count(outer, site, name, sub, True)
                if in_region(site["i"]):
                    count(checked, site, name, sub, True)
        asserted = [self.tx(index) for start, end in checked_regions for index in self.refs(start, end) if index not in inputs]
        seen = set()
        while asserted:
            name = asserted.pop()
            if name in seen or name not in local:
                continue
            seen.add(name)
            for init in local[name]:
                if not init:
                    continue
                producers = [entry for entry in wrappers if init[0] <= entry[0]["i"] < init[1] and entry[0]["i"] not in nested]
                for site, callable_name, sub in producers:
                    count(checked, site, callable_name, sub, True)
                if not producers:
                    asserted.extend(self.tx(index) for index in self.refs(init[0], init[1]))
        act = []
        cursor = a
        for start, end in regions:
            act.append(self.slice_text(cursor, start))
            cursor = max(cursor, end)
        act.append(self.slice_text(cursor, b))
        checked_text = sorted(
            set(
                self.slice_text(site["start"], site["close"] + 1)
                for site, _name, _sub in wrappers
                if in_region(site["i"]) and site["i"] not in nested
            )
        )
        result = {
            "all": all_calls,
            "checked": checked,
            "outer": outer,
            "fingerprint": (" ".join(part for part in act if part), tuple(checked_text)),
            "scope": id(suite),
        }
        self._facts[key] = result
        return result

    def events(self, name, a, b):
        """[(token, 'w'|'m'|'r')] for references to `name` in [a, b): assign, mutate, read."""
        out = []
        for index in self.refs(a, b):
            if self.tx(index) != name:
                continue
            previous = self.tx(index - 1)
            if self.declares(index):
                continue
            cursor = index + 1
            path = []
            while True:
                if self.tx(cursor) in self.POSTFIX:
                    cursor += 1
                elif self.tx(cursor) in self.MEMBER and self.kind(cursor + 1) == "id":
                    path.append(self.tx(cursor + 1))
                    cursor += 2
                elif self.tx(cursor) == "[":
                    path.append("[]")
                    cursor = self.match[cursor] + 1
                else:
                    break
            following = self.tx(cursor)
            if previous in ("++", "--", "delete") or following in _JS_COMPOUND_ASSIGN:
                out.append((index, "m"))
            elif following == "=":
                out.append((index, "m" if path else "w"))
            elif following == "(" and path and path[-1] in self.MUTATORS:
                out.append((index, "m"))
            else:
                out.append((index, "r"))
        return out


def _js_resolver(ctx, js):
    cache, left_open = {}, {}

    def resolve(key, site):
        if key not in cache:
            tok = js.toks[site["i"]]
            try:
                declaration = ctx.lsp.declaration(js.path, tok.line, tok.col, tok.text)
            except _Open as error:
                return left_open.setdefault(key, error)  # another call of it may be decided
            if declaration and declaration["kind"] in js.NON_CALLABLE_KINDS:
                declaration = None
            cache[key] = ctx.production(declaration)
        return cache[key]

    return resolve


def _js_helper_refs(js, body):
    """Names referenced by a test body, following helpers declared in the file."""
    names = set()
    pending = [body]
    seen = set()
    while pending:
        rng = pending.pop()
        if rng in seen:
            continue
        seen.add(rng)
        shadow = set(js.local_vars(rng[0], rng[1])) if rng != body else set()
        for name in js.names(rng[0], rng[1]):
            if name in shadow:
                continue
            names.add(name)
            if name in js.helpers and js.helpers[name] != rng:
                pending.append(js.helpers[name])
    return names


def _js_general_fixture(ctx, js):
    for suite in _js_suites(js.root):
        tests = suite.all_tests()
        if not tests:
            continue
        if any(other.get("opaque") for scope in suite.chain() for other in scope.hooks):
            continue  # a setup passed by reference from another file: what it touches is not visible
        for hook in suite.hooks:
            if hook["name"] not in js.SETUP:
                continue
            a, b = hook["body"]
            local = js.local_vars(a, b)
            visible = {}
            for scope in suite.chain():
                for name, declared in scope.decls.items():
                    if declared["kind"] in js.ASSIGNABLE:
                        visible.setdefault(name, declared)
            fields = {}
            for index in js.refs(a, b):
                name = js.tx(index)
                if name in local or name not in visible or name in fields:
                    continue
                if js.tx(index + 1) == "=" and not js.declares(index):
                    fields[name] = {"tok": index, "rhs": (index + 2, js.stmt_end(index + 2, b))}
            if not fields:
                continue
            depends = dict((name, js.names(*field["rhs"]) & set(fields)) for name, field in fields.items())
            used_by_test = []
            for test in tests:
                local_test = set(js.local_vars(*test["body"]))
                names = _js_helper_refs(js, test["body"]) - local_test
                for scope in test["suite"].chain():
                    for other in scope.hooks:
                        if other.get("opaque"):
                            names |= set(fields)
                        elif other is not hook and other["name"] in js.SETUP:
                            names |= js.names(*other["body"])
                closed = set(names)
                grew = True
                while grew:
                    grew = False
                    for name in list(closed):
                        extra = depends.get(name, set()) - closed
                        if extra:
                            closed |= extra
                            grew = True
                used_by_test.append(closed)
            candidates = []
            for name, field in fields.items():
                unused = [test for test, used in zip(tests, used_by_test) if name not in used]
                candidates.append({"name": name, "tok": field["tok"], "line": js.toks[field["tok"]].line + 1, "unused_tests": unused})
            symbol = " > ".join(suite.titles() + [hook["name"]])
            anchor = {"symbol": symbol, "line": hook["line"], "end_line": hook["end_line"]}
            kept = []
            for field in candidates:
                field["unused_by"] = [test["symbol"] for test in field["unused_tests"]]
                if not _general_fields(ctx, [field], len(tests)):
                    continue
                try:
                    _js_confirm_unused(ctx, js, field, tests)
                except _Unresolved as error:
                    ctx.unresolve("general-fixture", js.path, symbol + " :: " + field["name"], str(error))
                    continue
                kept.extend(_general_fields(ctx, [field], len(tests)))
            if kept:
                ctx.add(
                    "general-fixture",
                    js.framework,
                    js.path,
                    anchor,
                    "%s sets up %s that some tests in its scope never use" % (hook["name"], ", ".join(field["name"] for field in kept)),
                    {"setup": hook["name"], "fields": [_general_evidence(field, len(tests)) for field in kept]},
                )


def _js_confirm_unused(ctx, js, field, tests):
    """Drop tests the language server shows do reference the field (directly, by line)."""
    tok = js.toks[field["tok"]]
    declaration = ctx.lsp.declaration(js.path, tok.line, tok.col, tok.text)
    lines = None
    if declaration and declaration["path"] == js.path and js.named(declaration, tok.text):
        lines = ctx.lsp.reference_lines(declaration)
    if lines is None:
        field["resolution"] = "source"
        return
    field["resolution"] = "lsp"
    still_unused = []
    for test in field["unused_tests"]:
        if not any(test["line"] - 1 <= line <= test["end_line"] - 1 for line in lines):
            still_unused.append(test)
    field["unused_tests"] = still_unused
    field["unused_by"] = [test["symbol"] for test in still_unused]


def _js_suites(suite):
    out = [suite]
    for child in suite.children:
        out.extend(_js_suites(child))
    return out


def _js_factory_fixture(ctx, js):
    """A factory declared in the test file whose returned object parts some callers never use."""
    for name, body in sorted(js.helper_bodies.items()):
        keys = _js_returned_keys(js, body)
        if len(keys) < 2:
            continue
        usage = []
        for test in js.tests:
            a, b = test["body"]
            used = None
            for site in js.sites_in(a, b):
                if site["chain"] != [name] or site["root"] is None:
                    continue
                start = js.stmt_start(site["i"], a)
                current = set()
                if js.tx(start) in ("const", "let", "var") and js.tx(start + 1) == "{":
                    closed = js.match[start + 1]
                    inner = js.slice_text(start + 2, closed)
                    current = set(keys) if "..." in inner else set(k for k in keys if re.search(r"(?:^|[ ,])%s(?:[ ,:=]|$)" % re.escape(k), inner))
                elif js.tx(start) in ("const", "let", "var") and js.kind(start + 1) == "id":
                    bound = js.tx(start + 1)
                    for index in js.refs(a, b):
                        if js.tx(index) != bound or index == start + 1:
                            continue
                        if js.tx(index + 1) in (".", "?.") and js.kind(index + 2) == "id":
                            current.add(js.tx(index + 2))
                        else:
                            current = set(keys)
                            break
                elif js.tx(site["close"] + 1) in (".", "?.") and js.kind(site["close"] + 2) == "id":
                    current = set([js.tx(site["close"] + 2)])
                else:
                    current = set(keys)
                used = current if used is None else used | current
            if used is not None:
                usage.append((test, used))
        if len(usage) < 1:
            continue
        fields = []
        for key, line in keys.items():
            unused = [test["symbol"] for test, used in usage if key not in used]
            fields.append({"name": key, "line": line, "unused_by": unused})
        kept = _general_fields(ctx, fields, len(usage))
        if kept:
            first = js.toks[body[0]].line + 1
            ctx.add(
                "general-fixture",
                "vitest",
                js.path,
                {"symbol": name, "line": first, "end_line": js.toks[min(body[1], js.n - 1)].eline + 1},
                "factory %s builds %s that some calling tests never use" % (name, ", ".join(field["name"] for field in kept)),
                {"setup": "factory", "fields": [_general_evidence(field, len(usage)) for field in kept]},
            )


def _js_returned_keys(js, body):
    """{key: line} of the object literal a function returns, {} when it is not one."""
    a, b, is_block = body
    opened = None
    if not is_block:
        if js.tx(a) == "(" and js.tx(a + 1) == "{":
            opened = a + 1  # arrow expression body: => ({ ... })
    else:
        index, returns = a, []
        while index < b:
            if js.kind(index) == "punct" and js.tx(index) in ("(", "[", "{"):
                index = js.match[index] + 1
                continue
            if js.tx(index) == "return":
                returns.append(index)
            index += 1
        if len(returns) == 1 and js.tx(returns[0] + 1) == "{":
            opened = returns[0] + 1
    if opened is None:
        return {}
    keys = {}
    for start, end in js.split_args(opened, js.match[opened]):
        if js.tx(start) == "..." or js.kind(start) != "id":
            return {}
        if end - start == 1 or js.tx(start + 1) in (":", "("):
            keys[js.tx(start)] = js.toks[start].line + 1
    return keys


def _js_dependent(ctx, js):
    candidates = []  # (name, declaring suite or None for imports, declaration token or None)
    for suite in _js_suites(js.root):
        for name, declared in suite.decls.items():
            if declared["kind"] in js.STATE_KINDS and name not in js.helpers:
                candidates.append((name, suite, declared["tok"]))
    for name in js.shared_imports():
        candidates.append((name, None, None))
    for name, owner, declared_tok in candidates:
        scope_tests = owner.all_tests() if owner is not None else js.tests
        writers, readers = [], []
        for test in scope_tests:
            a, b = test["body"]
            if name not in js.ref_names(test["body"]) or name in js.local_vars(a, b):
                continue
            events = js.events(name, a, b)
            if not events:
                continue
            reset_before = False
            reset_after = js.resets_itself(name, test)
            for scope in test["suite"].chain():
                for hook in scope.hooks:
                    if hook.get("opaque") or (name in js.ref_names(hook["body"]) and any(kind != "r" for _i, kind in js.events(name, *hook["body"]))):
                        reset_before = reset_before or hook["name"] in js.PER_TEST
                        reset_after = reset_after or hook["name"] == js.AFTER_EACH
            first_write = next((index for index, kind in events if kind != "r"), None)
            if first_write is not None and not reset_after:
                writers.append((test, first_write))
            if events[0][1] != "w" and not reset_before:
                readers.append((test, events[0][0]))
        pairs = [(reader, site) for reader, site in readers if any(writer is not reader for writer, _site in writers)]
        if not pairs or not writers:
            continue
        reader, read_site = pairs[0]
        writer, write_site = next((w, site) for w, site in writers if w is not reader)
        resolution = "source"
        try:
            first = js.toks[write_site]
            second = js.toks[read_site]
            one = ctx.lsp.declaration(js.path, first.line, first.col, first.text)
            two = ctx.lsp.declaration(js.path, second.line, second.col, second.text)
        except _Unresolved as error:
            ctx.unresolve("dependent-test", js.path, reader["symbol"] + " :: " + name, str(error))
            continue
        one = one if one and js.named(one, name) else None
        two = two if two and js.named(two, name) else None
        if one and two:
            if (one["path"], one["name_path"], one["line"]) != (two["path"], two["name_path"], two["line"]):
                continue
            if one["kind"] in js.NON_STATE_KINDS:
                continue
            resolution = "lsp"
            declared = {"file": one["path"], "line": one["line"] + 1}
        elif owner is None:
            continue  # an imported name the language server cannot place in the workspace
        else:
            declared = {"file": js.path, "line": js.toks[declared_tok].line + 1}
        ctx.add(
            "dependent-test",
            js.framework,
            js.path,
            reader,
            "test reads shared state %s that another test writes, with no per-test reset" % name,
            {
                "state": name,
                "declared": declared,
                "writers": [{"symbol": test["symbol"], "line": js.toks[site].line + 1} for test, site in writers],
                "readers": [{"symbol": test["symbol"], "line": js.toks[site].line + 1} for test, site in pairs],
                "resolution": resolution,
            },
        )


def _js_snapshots(ctx, js):
    stored = {}
    wants_stored = False
    for test in js.tests:
        a, b = test["body"]
        for index in range(a, b):
            name = js.tx(index)
            if js.kind(index) != "id" or js.tx(index - 1) not in (".", "?.") or js.tx(index + 1) != "(":
                continue
            if name in _JS_INLINE_SNAPSHOT:
                for start, end in js.split_args(index + 1, js.match[index + 1]):
                    if end - start == 1 and js.kind(start) in ("tpl", "str"):
                        lines, depth = _measure_snapshot(js.tx(start)[1:-1])
                        _snapshot_check(ctx, "vitest", js.path, test, "inline", lines, depth, {"matcher": name, "matcher_line": js.toks[index].line + 1})
            elif name in _JS_STORED_SNAPSHOT:
                wants_stored = True
            elif name == "toMatchFileSnapshot":
                args = js.split_args(index + 1, js.match[index + 1])
                if args and args[0][1] - args[0][0] == 1 and js.kind(args[0][0]) == "str":
                    target = _join(_dirname(js.path), js.tx(args[0][0])[1:-1])
                    text = ctx.read(target)
                    if text is not None:
                        lines, depth = _measure_snapshot(text)
                        _snapshot_check(ctx, "vitest", js.path, test, "file", lines, depth, {"snapshot_file": target, "matcher_line": js.toks[index].line + 1})
    if not wants_stored:
        return
    snap_path = _join(_dirname(js.path), "__snapshots__/" + js.path.rsplit("/", 1)[-1] + ".snap")
    text = ctx.read(snap_path)
    if text is None:
        return
    try:
        tokens, _comments = _js_lex(text)
    except Exception:
        return
    for index in range(len(tokens) - 4):
        if tokens[index].text == "exports" and tokens[index + 1].text == "[" and tokens[index + 2].kind == "tpl" and tokens[index + 4].text == "=":
            stored[tokens[index + 2].text[1:-1]] = tokens[index + 5].text[1:-1] if index + 5 < len(tokens) else ""
    by_name = dict((test["symbol"], test) for test in js.tests)
    for key in sorted(stored):
        lines, depth = _measure_snapshot(stored[key])
        title = re.sub(r" \d+$", "", key)
        test = by_name.get(title)
        anchor = test or {"symbol": key, "line": 1, "end_line": 1}
        _snapshot_check(ctx, "vitest", js.path, anchor, "stored", lines, depth, {"snapshot_file": snap_path, "snapshot_key": key, "matched_test": test is not None})


def _dirname(path):
    return path.rsplit("/", 1)[0] if "/" in path else ""


def _join(directory, relative):
    parts = [part for part in directory.split("/") if part]
    for part in relative.split("/"):
        if part == "..":
            if parts:
                parts.pop()
        elif part not in ("", "."):
            parts.append(part)
    return "/".join(parts)


def _audit_js(ctx, path, text):
    js = _Js(path, text)
    _size_checks(ctx, "vitest", path, js.tests)
    _js_snapshots(ctx, js)
    resolve = _js_resolver(ctx, js)
    _call_checks(ctx, "vitest", path, js.tests, resolve, lambda test, resolve: js.facts(test["body"], test["suite"], resolve))
    _js_general_fixture(ctx, js)
    _js_factory_fixture(ctx, js)
    _js_dependent(ctx, js)


# --------------------------------------------------------------------------
# Python front end (ast).
# --------------------------------------------------------------------------

_PY_TEST_LIBS = frozenset(("pytest", "unittest", "_pytest", "mock", "pytest_asyncio", "pytest_mock", "hypothesis", "syrupy", "inline_snapshot"))
_PY_STDLIB = frozenset(getattr(sys, "stdlib_module_names", ())) | frozenset(
    ("os", "sys", "json", "re", "pathlib", "typing", "collections", "itertools", "functools", "datetime", "subprocess", "shutil", "tempfile", "io", "time", "math", "random", "logging", "asyncio", "dataclasses", "contextlib", "textwrap", "copy", "uuid", "decimal", "enum", "abc")
)
_PY_MUTATORS = frozenset("append extend insert remove pop clear update add discard setdefault popitem sort reverse appendleft popleft".split())
_PY_SETUP = frozenset(("setUp", "setup_method", "asyncSetUp", "setUpClass", "setup_class"))
_PY_RESET = frozenset(("setUp", "setup_method", "asyncSetUp", "tearDown", "teardown_method", "asyncTearDown", "setup_function", "teardown_function"))
_PY_ASSERT_NAME = re.compile(r"^_*(?:assert|expect|verify|check)")
_PY_RAISES = frozenset(("raises", "warns", "deprecated_call", "assertRaises", "assertRaisesRegex", "assertWarns", "assertWarnsRegex"))
_PY_FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)


def _py_chain(node):
    """(names, root) for a Name/Attribute chain; root is the innermost non-attribute node."""
    names = []
    while isinstance(node, ast.Attribute):
        names.insert(0, node.attr)
        node = node.value
    if isinstance(node, ast.Name):
        names.insert(0, node.id)
        return names, node
    return names, node


def _py_walk(node, into_functions=True):
    """ast.walk that can stop at nested function and lambda bodies."""
    pending = [node]
    while pending:
        current = pending.pop()
        yield current
        for child in ast.iter_child_nodes(current):
            if not into_functions and isinstance(child, _PY_FUNCTIONS + (ast.Lambda, ast.ClassDef)):
                continue
            pending.append(child)


def _py_decorator_name(node):
    target = node.func if isinstance(node, ast.Call) else node
    names, _root = _py_chain(target)
    return names


class _PyFixture(object):
    def __init__(self, name, node, path):
        self.name = name
        self.node = node
        self.path = path
        self.autouse = False
        self.values = []
        for decorator in node.decorator_list:
            if isinstance(decorator, ast.Call):
                for keyword in decorator.keywords:
                    if keyword.arg == "autouse" and isinstance(keyword.value, ast.Constant):
                        self.autouse = bool(keyword.value.value)
        for inner in _py_walk(node, into_functions=False):
            if isinstance(inner, (ast.Return, ast.Yield)) and inner.value is not None:
                if not (isinstance(inner.value, ast.Constant) and inner.value.value is None):
                    self.values.append(inner.value)


def _py_fixtures(tree, path):
    out = {}
    for node in ast.walk(tree):
        if not isinstance(node, _PY_FUNCTIONS):
            continue
        for decorator in node.decorator_list:
            names = _py_decorator_name(decorator)
            if names and names[-1] == "fixture":
                name = node.name
                if isinstance(decorator, ast.Call):
                    for keyword in decorator.keywords:
                        if keyword.arg == "name" and isinstance(keyword.value, ast.Constant):
                            name = keyword.value.value
                out[name] = _PyFixture(name, node, path)
    return out


class _Py(object):
    """One parsed pytest file."""

    def __init__(self, ctx, path, text):
        self.path = path
        self.text = text
        self.tree = ast.parse(text)
        self.parents = {}
        for parent in ast.walk(self.tree):
            for child in ast.iter_child_nodes(parent):
                self.parents[child] = parent
        self.comment_only = set()
        try:
            previous_line = -1
            for token in tokenize.generate_tokens(io.StringIO(text).readline):
                if token.type == tokenize.COMMENT and token.start[0] != previous_line:
                    self.comment_only.add(token.start[0])
                if token.type not in (tokenize.NL, tokenize.NEWLINE, tokenize.INDENT, tokenize.DEDENT, tokenize.COMMENT):
                    previous_line = token.end[0]
        except (tokenize.TokenError, IndentationError):
            pass
        self.lines = text.splitlines()
        self.imports = {}  # bound name -> dotted module
        self.defs = {}  # module-level helper functions
        self.module_vars = {}  # name -> line
        self.classes = {}
        self.fixtures = {}
        directory = _dirname(path)
        chain = []
        while True:
            chain.append(_join(directory, "conftest.py"))
            if not directory:
                break
            directory = _dirname(directory)
        for conftest in reversed(chain):
            source = ctx.read(conftest)
            if source is None:
                continue
            try:
                self.fixtures.update(_py_fixtures(ast.parse(source), conftest))
            except SyntaxError:
                continue
        self.fixtures.update(_py_fixtures(self.tree, path))
        fixture_nodes = set(fixture.node for fixture in self.fixtures.values())
        self.tests = []
        for node in self.tree.body:
            if isinstance(node, ast.Import):
                for alias in node.names:
                    self.imports[alias.asname or alias.name.split(".")[0]] = alias.name
            elif isinstance(node, ast.ImportFrom):
                for alias in node.names:
                    self.imports[alias.asname or alias.name] = ("." * node.level) + (node.module or "")
            elif isinstance(node, _PY_FUNCTIONS):
                if node.name.startswith("test"):
                    self.tests.append(self._test(node, None))
                elif node not in fixture_nodes:
                    self.defs[node.name] = node
            elif isinstance(node, ast.ClassDef):
                self.classes[node.name] = node
                if node.name.startswith("Test") or any("TestCase" in ".".join(_py_chain(base)[0]) for base in node.bases):
                    for member in node.body:
                        if isinstance(member, _PY_FUNCTIONS) and member.name.startswith("test"):
                            self.tests.append(self._test(member, node))
            elif isinstance(node, (ast.Assign, ast.AnnAssign)):
                targets = node.targets if isinstance(node, ast.Assign) else [node.target]
                for target in targets:
                    if isinstance(target, ast.Name):
                        self.module_vars[target.id] = node.lineno

    def _test(self, node, cls):
        body = list(node.body)
        if body and isinstance(body[0], ast.Expr) and isinstance(body[0].value, ast.Constant) and isinstance(body[0].value.value, str):
            body = body[1:]
        first = body[0].lineno if body else node.end_lineno + 1
        while first - 1 > node.lineno and (first - 1 in self.comment_only or not self.lines[first - 2].strip()):
            first -= 1
        code = comments = 0
        data = set()  # inner lines of multi-line string and inline-snapshot literals: data, not code
        for inner in ast.walk(node):
            literal = None
            if isinstance(inner, ast.Constant) and isinstance(inner.value, (str, bytes)):
                literal = inner
            elif isinstance(inner, ast.Call) and isinstance(inner.func, ast.Name) and inner.func.id == "snapshot" and inner.args:
                literal = inner.args[0]
            if literal is not None and literal.end_lineno > literal.lineno:
                data.update(range(literal.lineno + 1, literal.end_lineno))
        for number in range(first, node.end_lineno + 1):
            stripped = self.lines[number - 1].strip() if number <= len(self.lines) else ""
            if not stripped or number in data:
                continue
            if number in self.comment_only:
                comments += 1
            else:
                code += 1
        params = [arg.arg for arg in node.args.posonlyargs + node.args.args + node.args.kwonlyargs if arg.arg not in ("self", "cls")]
        parametrized = set()
        for decorator in node.decorator_list:
            names = _py_decorator_name(decorator)
            if names and names[-1] == "parametrize" and isinstance(decorator, ast.Call) and decorator.args:
                first_arg = decorator.args[0]
                if isinstance(first_arg, ast.Constant) and isinstance(first_arg.value, str):
                    parametrized.update(part.strip() for part in first_arg.value.split(","))
                elif isinstance(first_arg, (ast.List, ast.Tuple)):
                    parametrized.update(item.value for item in first_arg.elts if isinstance(item, ast.Constant))
        return {
            "symbol": "%s/%s" % (cls.name, node.name) if cls else node.name,
            "line": node.lineno,
            "end_line": node.end_lineno,
            "node": node,
            "cls": cls,
            "body": body,
            "code_lines": code,
            "comment_lines": comments,
            "fixtures": [name for name in params if name not in parametrized],
            "names": set(inner.id for inner in ast.walk(node) if isinstance(inner, ast.Name)),
        }

    def class_methods(self, cls):
        return dict((member.name, member) for member in cls.body if isinstance(member, _PY_FUNCTIONS)) if cls else {}

    def setup_fields(self, cls):
        """{field: (line, value node, setup name)} assigned on self/cls in xunit setup methods."""
        fields = {}
        for name, method in self.class_methods(cls).items():
            if name not in _PY_SETUP:
                continue
            for node in _py_walk(method, into_functions=False):
                targets = []
                if isinstance(node, ast.Assign):
                    targets = [(target, node.value) for target in node.targets]
                elif isinstance(node, ast.AnnAssign) and node.value is not None:
                    targets = [(node.target, node.value)]
                for target, value in targets:
                    if isinstance(target, ast.Attribute) and isinstance(target.value, ast.Name) and target.value.id in ("self", "cls"):
                        fields.setdefault(target.attr, (node.lineno, value, name))
        return fields

    def local_values(self, function):
        """name -> value nodes bound in a function body."""
        out = {}
        for node in _py_walk(function, into_functions=False):
            pairs = []
            if isinstance(node, ast.Assign):
                pairs = [(target, node.value) for target in node.targets]
            elif isinstance(node, ast.AnnAssign) and node.value is not None:
                pairs = [(node.target, node.value)]
            elif isinstance(node, ast.NamedExpr):
                pairs = [(node.target, node.value)]
            elif isinstance(node, (ast.With, ast.AsyncWith)):
                pairs = [(item.optional_vars, item.context_expr) for item in node.items if item.optional_vars is not None]
            for target, value in pairs:
                if isinstance(target, ast.Name):
                    out.setdefault(target.id, []).append(value)
                elif isinstance(target, (ast.Tuple, ast.List)):
                    for element in target.elts:
                        if isinstance(element, ast.Name):
                            out.setdefault(element.id, []).append(value)
        return out

    def origin(self, call, function, cls, local, depth=0):
        """('cand', key, fallback) | ('helper', node, cls) | None for a call."""
        if depth > 6:
            return None
        names, root = _py_chain(call.func)
        if not isinstance(root, ast.Name):
            if isinstance(root, ast.Call) and names:
                found = self.origin(root, function, cls, local, depth + 1)
                if found and found[0] == "cand":
                    return ("cand", found[1] + "()." + ".".join(names), root if len(names) == 1 else None)
            return None
        name, rest = names[0], names[1:]
        params = set(arg.arg for arg in function.args.posonlyargs + function.args.args + function.args.kwonlyargs)
        if name in local:
            if not rest:
                return None
            for value in local[name]:
                producer = self._producer(value, function, cls, local, depth)
                if producer:
                    return ("cand", producer[0] + "#" + ".".join(rest), producer[1] if len(rest) == 1 else None)
            return None
        if name in ("self", "cls") and cls is not None and name in params:
            methods = self.class_methods(cls)
            if len(rest) == 1 and rest[0] in methods and not rest[0].startswith("test"):
                return ("helper", methods[rest[0]], cls)
            fields = self.setup_fields(cls)
            if len(rest) >= 2 and rest[0] in fields:
                producer = self._producer(fields[rest[0]][1], methods[fields[rest[0]][2]], cls, {}, depth)
                if producer:
                    return ("cand", "self.%s:%s#%s" % (rest[0], producer[0], ".".join(rest[1:])), producer[1] if len(rest) == 2 else None)
            return None
        if name in params:
            fixture = self.fixtures.get(name)
            if not rest or fixture is None or fixture.path != self.path:
                return None
            for value in fixture.values:
                producer = self._producer(value, fixture.node, None, self.local_values(fixture.node), depth)
                if producer:
                    return ("cand", "fixture %s:%s#%s" % (name, producer[0], ".".join(rest)), producer[1] if len(rest) == 1 else None)
            return None
        if name in self.defs:
            return ("helper", self.defs[name], None) if not rest else None
        if name in self.imports:
            module = self.imports[name].lstrip(".")
            top = module.split(".")[0]
            if not self.imports[name].startswith(".") and (top in _PY_TEST_LIBS or top in _PY_STDLIB):
                return None
            return ("cand", ".".join(names), None)
        return None

    def _producer(self, value, function, cls, local, depth):
        """(key, call node) when a value is produced by a candidate call."""
        if isinstance(value, ast.Await):
            value = value.value
        if not isinstance(value, ast.Call):
            return None
        found = self.origin(value, function, cls, local, depth + 1)
        if found and found[0] == "cand":
            return (found[1], value)
        return None


def _py_position(call):
    """0-based (line, col, name) of the callee identifier of a call."""
    func = call.func
    if isinstance(func, ast.Attribute):
        return func.end_lineno - 1, func.end_col_offset - len(func.attr), func.attr
    return func.lineno - 1, func.col_offset, func.id


def _py_resolver(ctx, py):
    cache, left_open = {}, {}

    def production(call, fallback):
        reason = None
        try:
            declaration = ctx.lsp.declaration(py.path, *_py_position(call))
        except _Open as error:
            declaration, reason = None, error
        if declaration is None and fallback is not None and isinstance(call.func, ast.Attribute):
            # An untyped fixture or attribute hides the receiver's type from the server;
            # the constructor that produced it is still resolvable.
            owner = ctx.lsp.declaration(py.path, *_py_position(fallback))
            if owner and owner["kind"] == "Class":
                if ctx.role(owner["path"]) != "production":
                    return None
                member = owner["name_path"] + "/" + call.func.attr
                if ctx.lsp.has_symbol(member, owner["path"]):
                    return "%s::%s" % (owner["path"], member)
        if reason:
            raise reason
        return ctx.production(declaration)

    def resolve(key, call, fallback):
        if key not in cache:
            try:
                cache[key] = production(call, fallback)
            except _Open as error:
                return left_open.setdefault(key, error)  # another call of it may be decided
        return cache[key]

    return resolve


def _py_region_nodes(function):
    """Statements whose content is checked: assert, assert helpers, pytest.raises bodies."""
    out = []
    for node in _py_walk(function, into_functions=False):
        if isinstance(node, ast.Assert):
            out.append(node)
        elif isinstance(node, ast.Expr) and isinstance(node.value, ast.Call):
            names, _root = _py_chain(node.value.func)
            if names and _PY_ASSERT_NAME.match(names[-1]):
                out.append(node)
        elif isinstance(node, (ast.With, ast.AsyncWith)):
            for item in node.items:
                if isinstance(item.context_expr, ast.Call):
                    names, _root = _py_chain(item.context_expr.func)
                    if names and names[-1] in _PY_RAISES:
                        out.extend(node.body)
    return out


def _py_facts(py, function, cls, resolve, memo, stack=()):
    if function in memo:
        return memo[function]
    local = py.local_values(function)
    region_nodes = _py_region_nodes(function)
    in_region = set()
    for region in region_nodes:
        for node in ast.walk(region):
            in_region.add(node)
    wrappers = []  # (call, callable or None, helper facts or None)
    for node in _py_walk(function, into_functions=False):
        if not isinstance(node, ast.Call):
            continue
        found = py.origin(node, function, cls, local)
        if not found:
            continue
        if found[0] == "helper":
            if found[1] in stack or found[1] is function:
                continue
            wrappers.append((node, None, _py_facts(py, found[1], found[2], resolve, memo, stack + (function,))))
        else:
            callable_name = resolve(found[1], node, found[2])
            if callable_name:
                wrappers.append((node, callable_name, None))
    wrapper_calls = set(entry[0] for entry in wrappers)
    nested, inputs = set(), set()
    for call, _name, _sub in wrappers:
        for argument in list(call.args) + [keyword.value for keyword in call.keywords]:
            for node in _py_walk(argument, into_functions=False):
                inputs.add(node)
                if node in wrapper_calls:
                    nested.add(node)
        for node in ast.walk(call.func):
            inputs.add(node)
            if node in wrapper_calls:
                nested.add(node)
    all_calls, checked, outer = {}, {}, {}

    def count(target, call, name, sub, as_checked):
        if name:
            target.setdefault(name, []).append(call.lineno)
        elif sub:
            for callable_name in sub["outer"] if as_checked else sub["all"]:
                target.setdefault(callable_name, []).append(call.lineno)

    for call, name, sub in wrappers:
        count(all_calls, call, name, sub, False)
        if sub:
            for callable_name, lines in sub["checked"].items():
                checked.setdefault(callable_name, []).extend(lines)
        if call not in nested:
            count(outer, call, name, sub, True)
            if call in in_region:
                count(checked, call, name, sub, True)
    asserted = [node.id for node in in_region if isinstance(node, ast.Name) and node not in inputs]
    seen = set()
    while asserted:
        name = asserted.pop()
        if name in seen or name not in local:
            continue
        seen.add(name)
        for value in local[name]:
            inside = set(_py_walk(value, into_functions=False))
            producers = [entry for entry in wrappers if entry[0] in inside and entry[0] not in nested]
            for call, callable_name, sub in producers:
                count(checked, call, callable_name, sub, True)
            if not producers:
                asserted.extend(node.id for node in inside if isinstance(node, ast.Name))
    region_set = set(region_nodes)
    body = [node for node in function.body if node not in region_set]
    if body and isinstance(body[0], ast.Expr) and isinstance(body[0].value, ast.Constant) and isinstance(body[0].value.value, str):
        body = body[1:]
    act = tuple(ast.dump(node) for node in body)
    checked_text = tuple(sorted(set(ast.dump(call) for call, _name, _sub in wrappers if call in in_region and call not in nested)))
    result = {"all": all_calls, "checked": checked, "outer": outer, "fingerprint": (act, checked_text), "scope": None}
    memo[function] = result
    return result


def _py_general_fixture(ctx, py):
    # xunit setup: fields on self/cls that a test in the class never reaches.
    by_class = {}
    for test in py.tests:
        if test["cls"] is not None:
            by_class.setdefault(test["cls"], []).append(test)
    for cls, tests in by_class.items():
        fields = py.setup_fields(cls)
        if not fields:
            continue
        methods = py.class_methods(cls)

        def attributes(function, seen):
            names = set()
            for node in ast.walk(function):
                if isinstance(node, ast.Attribute) and isinstance(node.value, ast.Name) and node.value.id in ("self", "cls"):
                    names.add(node.attr)
                    helper = methods.get(node.attr)
                    if helper is not None and helper not in seen and node.attr not in _PY_SETUP and not node.attr.startswith("test"):
                        seen.add(helper)
                        names |= attributes(helper, seen)
            return names

        depends = {}
        for name, (_line, value, _setup) in fields.items():
            depends[name] = set(
                node.attr for node in ast.walk(value) if isinstance(node, ast.Attribute) and isinstance(node.value, ast.Name) and node.value.id in ("self", "cls")
            ) & set(fields)
        usage = []
        for test in tests:
            used = attributes(test["node"], set())
            grew = True
            while grew:
                grew = False
                for name in list(used):
                    extra = depends.get(name, set()) - used
                    if extra:
                        used |= extra
                        grew = True
            usage.append(used)
        by_setup = {}
        for name, (line, _value, setup) in fields.items():
            unused = [test["symbol"] for test, used in zip(tests, usage) if name not in used]
            by_setup.setdefault(setup, []).append({"name": name, "line": line, "unused_by": unused})
        for setup, candidates in sorted(by_setup.items()):
            kept = _general_fields(ctx, candidates, len(tests))
            if kept:
                node = methods[setup]
                ctx.add(
                    "general-fixture",
                    "pytest",
                    py.path,
                    {"symbol": "%s/%s" % (cls.name, setup), "line": node.lineno, "end_line": node.end_lineno},
                    "%s sets up %s that some tests in the class never use" % (setup, ", ".join(field["name"] for field in kept)),
                    {"setup": setup, "fields": [_general_evidence(field, len(tests)) for field in kept]},
                )
    # pytest fixtures: a requested value the test never touches, and composite
    # values (dict/tuple literals) whose parts a requesting test never reads.
    parts_usage = {}
    for test in py.tests:
        loads = {}
        for node in ast.walk(test["node"]):
            if isinstance(node, ast.Name) and not isinstance(node.ctx, ast.Store):
                loads.setdefault(node.id, []).append(node)
        for name in test["fixtures"]:
            fixture = py.fixtures.get(name)
            if fixture is None or not fixture.values:
                continue
            if name not in loads:
                ctx.add(
                    "general-fixture",
                    "pytest",
                    py.path,
                    test,
                    "test requests fixture %s, which builds a value, and never uses it" % name,
                    {
                        "setup": "fixture",
                        "fixture": name,
                        "declared": {"file": fixture.path, "line": fixture.node.lineno},
                        "fix": "use the value, drop the parameter, or request a side-effect-only fixture with @pytest.mark.usefixtures",
                    },
                )
                continue
            parts = _py_fixture_parts(fixture)
            if len(parts) < 2:
                continue
            used = set()
            for node in loads[name]:
                parent = py.parents.get(node)
                key = None
                if isinstance(parent, ast.Subscript) and parent.value is node:
                    index = parent.slice
                    if isinstance(index, ast.Constant):
                        key = index.value
                if key is None and isinstance(parent, ast.Assign) and parent.value is node and len(parent.targets) == 1 and isinstance(parent.targets[0], (ast.Tuple, ast.List)):
                    for position, element in enumerate(parent.targets[0].elts):
                        if isinstance(element, ast.Name) and not element.id.startswith("_") and element.id in loads:
                            used.add(position)
                    continue
                if key is None:
                    used = set(parts)
                    break
                used.add(key)
            parts_usage.setdefault(name, []).append((test, used))
    for name, usage in sorted(parts_usage.items()):
        fixture = py.fixtures[name]
        parts = _py_fixture_parts(fixture)
        fields = [{"name": repr(key), "line": line, "unused_by": [test["symbol"] for test, used in usage if key not in used]} for key, line in parts.items()]
        kept = _general_fields(ctx, fields, len(usage))
        if kept:
            ctx.add(
                "general-fixture",
                "pytest",
                fixture.path,
                {"symbol": name, "line": fixture.node.lineno, "end_line": fixture.node.end_lineno},
                "fixture %s builds parts %s that some requesting tests never read" % (name, ", ".join(field["name"] for field in kept)),
                {"setup": "fixture", "requested_from": py.path, "fields": [_general_evidence(field, len(usage)) for field in kept]},
            )


def _py_fixture_parts(fixture):
    """{key or position: line} when the fixture's single value is a dict or tuple literal."""
    if len(fixture.values) != 1:
        return {}
    value = fixture.values[0]
    if isinstance(value, ast.Dict):
        if not all(isinstance(key, ast.Constant) for key in value.keys):
            return {}
        return dict((key.value, key.lineno) for key in value.keys)
    if isinstance(value, ast.Tuple):
        return dict((position, element.lineno) for position, element in enumerate(value.elts))
    return {}


def _py_events(py, name, function):
    """Sorted [(line, col, kind)] for a module-level name in a function; None when shadowed."""
    declared_global = set()
    for node in ast.walk(function):
        if isinstance(node, (ast.Global, ast.Nonlocal)):
            declared_global.update(node.names)
    events = []
    for node in ast.walk(function):
        if not isinstance(node, ast.Name) or node.id != name:
            continue
        parent = py.parents.get(node)
        if isinstance(node.ctx, (ast.Store, ast.Del)):
            if name not in declared_global:
                return None
            kind = "m" if isinstance(parent, ast.AugAssign) or isinstance(node.ctx, ast.Del) else "w"
        else:
            top, above = node, parent
            while isinstance(above, (ast.Attribute, ast.Subscript)) and above.value is top:
                top, above = above, py.parents.get(above)
            kind = "r"
            if top is not node:
                if isinstance(top.ctx, (ast.Store, ast.Del)):
                    kind = "m"
                elif isinstance(above, ast.Call) and above.func is top and isinstance(top, ast.Attribute) and top.attr in _PY_MUTATORS:
                    kind = "m"
        events.append((node.lineno, node.col_offset, kind))
    return sorted(events)


def _py_dependent(ctx, py):
    test_names = dict((test["node"].name, test) for test in py.tests)
    for test in py.tests:
        for decorator in test["node"].decorator_list:
            names = _py_decorator_name(decorator)
            ordered = len(names) >= 2 and names[-2] == "mark" and names[-1] in ("order", "run", "dependency")
            if ordered and isinstance(decorator, ast.Call) and (decorator.args or decorator.keywords):
                if names[-1] == "dependency" and not any(keyword.arg == "depends" for keyword in decorator.keywords):
                    continue
                ctx.add(
                    "dependent-test",
                    "pytest",
                    py.path,
                    test,
                    "test declares that it depends on execution order (%s)" % ".".join(names),
                    {"marker": ".".join(names), "marker_line": decorator.lineno},
                )
        for node in ast.walk(test["node"]):
            if not isinstance(node, ast.Call):
                continue
            names, root = _py_chain(node.func)
            target = None
            if isinstance(root, ast.Name) and len(names) == 1 and names[0] in test_names:
                target = test_names[names[0]]
            elif isinstance(root, ast.Name) and len(names) == 2 and names[0] == "self" and names[1] in test_names:
                target = test_names[names[1]]
            if target is not None and target is not test and (target["cls"] is test["cls"] or target["cls"] is None):
                ctx.add(
                    "dependent-test",
                    "pytest",
                    py.path,
                    test,
                    "test calls another test, %s" % target["symbol"],
                    {"calls_test": target["symbol"], "call_line": node.lineno},
                )
    resetters = [fixture.node for fixture in py.fixtures.values() if fixture.autouse and fixture.path == py.path]
    resetters += [node for name, node in py.defs.items() if name in _PY_RESET]
    candidates = [(name, line) for name, line in py.module_vars.items()]
    candidates += [(name, None) for name, module in py.imports.items() if module.startswith(".") or module.split(".")[0] not in (_PY_TEST_LIBS | _PY_STDLIB)]
    for name, declared_line in sorted(candidates, key=lambda item: item[0]):
        if name in py.defs or name in py.classes or name in py.fixtures:
            continue
        if any(_py_events(py, name, node) for node in resetters):
            continue
        writers, readers = [], []
        for test in py.tests:
            events = _py_events(py, name, test["node"]) if name in test["names"] else None
            if not events:
                continue
            reset = False
            for method_name, method in py.class_methods(test["cls"]).items():
                if method_name in _PY_RESET and _py_events(py, name, method):
                    reset = True
            for fixture_name in test["fixtures"]:
                fixture = py.fixtures.get(fixture_name)
                if fixture is not None and fixture.path == py.path and _py_events(py, name, fixture.node):
                    reset = True
            if reset:
                continue
            first_write = next((event for event in events if event[2] != "r"), None)
            if first_write is not None:
                writers.append((test, first_write))
            if events[0][2] != "w":
                readers.append((test, events[0]))
        pairs = [(reader, event) for reader, event in readers if any(writer is not reader for writer, _event in writers)]
        if not pairs:
            continue
        reader, read_event = pairs[0]
        _writer, write_event = next((w, event) for w, event in writers if w is not reader)
        resolution = "source"
        try:
            one = ctx.lsp.declaration(py.path, write_event[0] - 1, write_event[1], name)
            two = ctx.lsp.declaration(py.path, read_event[0] - 1, read_event[1], name)
        except _Unresolved as error:
            ctx.unresolve("dependent-test", py.path, reader["symbol"] + " :: " + name, str(error))
            continue
        if one and two:
            if (one["path"], one["name_path"], one["line"]) != (two["path"], two["name_path"], two["line"]):
                continue
            if one["kind"] in ("Function", "Method", "Class", "Module", "Namespace", "Package"):
                continue
            resolution = "lsp"
            declared = {"file": one["path"], "line": one["line"] + 1}
        elif declared_line is None:
            continue  # an imported name the language server cannot place in the workspace
        else:
            declared = {"file": py.path, "line": declared_line}
        ctx.add(
            "dependent-test",
            "pytest",
            py.path,
            reader,
            "test reads shared state %s that another test writes, with no per-test reset" % name,
            {
                "state": name,
                "declared": declared,
                "writers": [{"symbol": test["symbol"], "line": event[0]} for test, event in writers],
                "readers": [{"symbol": test["symbol"], "line": event[0]} for test, event in pairs],
                "resolution": resolution,
            },
        )


def _py_depth(node, depth=0):
    nested = isinstance(node, (ast.Dict, ast.List, ast.Tuple, ast.Set, ast.Call))
    here = depth + (1 if nested else 0)
    deepest = here
    for child in ast.iter_child_nodes(node):
        deepest = max(deepest, _py_depth(child, here))
    return deepest


def _py_snapshots(ctx, py):
    inline = py.imports.get("snapshot", "").split(".")[0] == "inline_snapshot"
    wants_stored = False
    for test in py.tests:
        if "snapshot" in test["fixtures"]:
            wants_stored = True
        if not inline:
            continue
        for node in ast.walk(test["node"]):
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id == "snapshot" and node.args:
                value = node.args[0]
                lines = value.end_lineno - value.lineno + 1
                _snapshot_check(ctx, "pytest", py.path, test, "inline", lines, _py_depth(value), {"matcher": "inline_snapshot.snapshot", "matcher_line": node.lineno})
    if not wants_stored:
        return
    stem = py.path.rsplit("/", 1)[-1][:-3]
    snap_path = _join(_dirname(py.path), "__snapshots__/%s.ambr" % stem)
    text = ctx.read(snap_path)
    if text is None:
        return
    by_name = dict((test["symbol"].replace("/", "."), test) for test in py.tests)
    key, buffer = None, []
    for line in text.splitlines() + ["# ---"]:
        if line.startswith("# name: "):
            key, buffer = line[len("# name: ") :].strip(), []
        elif line.startswith("# ---"):
            if key is not None:
                lines, depth = _measure_snapshot("\n".join(buffer))
                title = re.sub(r"\.\d+$", "", re.sub(r"\[.*\]", "", key))
                test = by_name.get(title)
                anchor = test or {"symbol": key, "line": 1, "end_line": 1}
                _snapshot_check(ctx, "pytest", py.path, anchor, "stored", lines, depth, {"snapshot_file": snap_path, "snapshot_key": key, "matched_test": test is not None})
            key = None
        elif key is not None:
            buffer.append(line)


def _audit_python(ctx, path, text):
    py = _Py(ctx, path, text)
    _size_checks(ctx, "pytest", path, py.tests)
    _py_snapshots(ctx, py)
    resolve = _py_resolver(ctx, py)
    memo = {}

    def facts_of(test, resolve):
        facts = dict(_py_facts(py, test["node"], test["cls"], resolve, memo.setdefault(resolve, {})))
        decorators = tuple(ast.dump(decorator) for decorator in test["node"].decorator_list)
        facts["scope"] = (test["cls"].name if test["cls"] else "", tuple(sorted(test["fixtures"])), decorators)
        return facts

    _call_checks(ctx, "pytest", path, py.tests, resolve, facts_of)
    _py_general_fixture(ctx, py)
    _py_dependent(ctx, py)


# --------------------------------------------------------------------------
# Dart front end (package:test, flutter_test): the JS lexer-and-brackets
# design with Dart's tokens, statements, declarations and test runner.
# --------------------------------------------------------------------------

_DART_HARD_KEYWORDS = frozenset(
    "abstract as assert async await break case catch class const continue covariant default do else enum "
    "export extends extension external factory final finally for if implements import in is late library "
    "mixin new part required rethrow return sealed static switch sync throw try typedef var void while with yield".split()
)
_DART_NONREF = _DART_HARD_KEYWORDS | frozenset("true false null this super".split())
_DART_PUNCT = (
    "?..", "...?", "...", "??=", "~/=", "<<=", "&&=", "||=",
    "=>", "==", "!=", "<=", "&&", "||", "??", "?.", "..", "++", "--", "+=", "-=", "*=", "/=",
    "%=", "&=", "|=", "^=", "~/", "<<",
)  # fmt: skip  (">" is always one token, so nested type arguments close one at a time)
_DART_TESTS = frozenset(("test", "testWidgets"))
_DART_SUITES = frozenset(("group",))
_DART_SETUP = frozenset(("setUp", "setUpAll"))
_DART_HOOKS = frozenset(("setUp", "setUpAll", "tearDown", "tearDownAll"))
_DART_RUNNER = _DART_TESTS | _DART_SUITES | _DART_HOOKS
_DART_MODIFIERS = frozenset(("late", "final", "var", "const", "static", "covariant", "required", "external"))
_DART_CLASS_WORDS = frozenset(("class", "abstract", "sealed", "base", "interface", "mixin", "extension", "enum", "typedef"))
_DART_MUTATORS = frozenset(
    "add addAll addEntries insert insertAll remove removeAt removeLast removeWhere removeRange retainWhere "
    "clear sort shuffle fillRange setAll setRange replaceRange update updateAll putIfAbsent".split()
)
_DART_ASSERT = re.compile(r"^(?:assert|expect|verify)(?:[A-Z_]\w*)?$|^check$")
# A call with one of these names is an assertion: package:test, mocktail/mockito, package:checks,
# the `expect*`/`verify*`/`assert*` helper convention, and golden_toolkit's golden assertions.
_DART_ASSERTION = re.compile(r"^(?:expect|verify|assert)(?:[A-Z_]\w*)?$|^(?:check|fail|screenMatchesGolden|multiScreenGolden)$")
_DART_INTERACTIONS = frozenset(
    "when verify verifyNever verifyInOrder verifyNoMoreInteractions verifyZeroInteractions untilCalled clearInteractions reset".split()
)
_DART_EXTERNAL_URI = re.compile(
    r"^(?:dart:|package:(?:test|test_api|test_core|flutter_test|flutter|matcher|mocktail|mockito|checks|fake_async|"
    r"integration_test|bloc_test|golden_toolkit|alchemist|patrol|patrol_finders|meta|collection|async|clock|path)/)"
)
# Names that package:test, flutter_test, mocktail/mockito and the Dart core libraries
# declare. A call rooted in one of them is never production code, so the language
# server is not asked about it.
_DART_EXTERNAL_NAMES = frozenset(
    "expect expectLater expectAsync0 expectAsync1 expectAsync2 expectAsyncUntil0 fail addTearDown printOnFailure "
    "markTestSkipped pumpEventQueue check equals isA isNull isNotNull isTrue isFalse isEmpty isNotEmpty isNaN isNotNaN "
    "isZero isNonZero isPositive isNegative isNonPositive isNonNegative isList isMap contains containsAll containsAllInOrder "
    "containsPair containsValue containsOnce hasLength same anything anyOf allOf isNot isIn everyElement anyElement "
    "orderedEquals unorderedEquals unorderedMatches pairwiseCompare predicate closeTo inInclusiveRange inExclusiveRange "
    "inOpenClosedRange inClosedOpenRange greaterThan greaterThanOrEqualTo lessThan lessThanOrEqualTo startsWith endsWith "
    "matches equalsIgnoringCase equalsIgnoringWhitespace stringContainsInOrder collapseWhitespace throwsA throwsException "
    "throwsStateError throwsArgumentError throwsFormatException throwsUnsupportedError throwsUnimplementedError "
    "throwsRangeError throwsNoSuchMethodError throwsConcurrentModificationError throwsCyclicInitializationError "
    "throwsAssertionError throwsFlutterError returnsNormally completes completion doesNotComplete emits emitsInOrder "
    "emitsAnyOf emitsDone emitsError emitsThrough emitsInAnyOrder mayEmit mayEmitMultiple neverEmits prints wrapMatcher "
    "TypeMatcher find findsOneWidget findsNothing findsWidgets findsNWidgets findsAtLeastNWidgets findsAny findsOne "
    "findsExactly findsAtLeast matchesGoldenFile isSameColorAs moreOrLessEquals within rectMoreOrLessEquals "
    "offsetMoreOrLessEquals isInCard hasOneLineDescription isSemantics matchesSemantics meetsGuideline "
    "when verify verifyNever verifyInOrder verifyNoMoreInteractions verifyZeroInteractions untilCalled clearInteractions "
    "reset resetMocktailState any captureAny anyNamed captureAnyNamed argThat captureThat registerFallbackValue "
    "throwOnMissingStub provideDummy fakeAsync "
    "Future Stream Duration DateTime Timer List Map Set String int double num bool Object Exception Error StateError "
    "ArgumentError FormatException UnsupportedError UnimplementedError RangeError TypeError Uri RegExp Iterable Completer "
    "StreamController Zone Symbol Type Record BigInt StringBuffer Stopwatch File Directory Platform Random print identical "
    "debugPrint debugPrintStack jsonEncode jsonDecode utf8 base64 json min max sleep unawaited scheduleMicrotask runZoned "
    "runZonedGuarded".split()
)
_DART_INTERPOLATED = re.compile(r"(?<![\w$.])[^\W\d][\w$]*")


def _dart_skip_string(text, index, raw):
    """(end offset, interpolated identifiers) of the string literal that opens at `index`."""
    quote = text[index]
    triple = text.startswith(quote * 3, index)
    closing = quote * 3 if triple else quote
    cursor = index + len(closing)
    size = len(text)
    names = []
    while cursor < size:
        char = text[cursor]
        if text.startswith(closing, cursor):
            return cursor + len(closing), names
        if char == "\n" and not triple:
            return cursor, names
        if raw:
            cursor += 1
        elif char == "\\":
            cursor += 2
        elif char == "$" and text[cursor + 1 : cursor + 2] == "{":
            depth = 1
            inner = cursor + 2
            start = inner
            while inner < size and depth:
                if text[inner] in "\"'":
                    inner, nested = _dart_skip_string(text, inner, False)
                    names.extend(nested)
                    continue
                depth += {"{": 1, "}": -1}.get(text[inner], 0)
                inner += 1
            names.extend(_DART_INTERPOLATED.findall(re.sub(r"'[^']*'|\"[^\"]*\"", "", text[start : inner - 1])))
            cursor = inner
        elif char == "$":
            found = _JS_ID.match(text, cursor + 1)
            if found:
                names.append(found.group(0))
                cursor = found.end()
            else:
                cursor += 1
        else:
            cursor += 1
    return size, names


def _dart_lex(text):
    """(tokens, comments, {token index: identifiers its string interpolates})."""
    tokens = []
    comments = []
    interpolated = {}
    index = 0
    size = len(text)
    line = 0
    line_start = 0
    while index < size:
        char = text[index]
        if char == "\n":
            line += 1
            index += 1
            line_start = index
            continue
        if char.isspace() or char == "\ufeff":
            index += 1
            continue
        two = text[index : index + 2]
        if two == "//":
            end = text.find("\n", index)
            end = size if end < 0 else end
            comments.append((line, line, index, end))
            index = end
            continue
        if two == "/*":
            depth = 1
            end = index + 2
            while end < size and depth:
                if text.startswith("/*", end):
                    depth += 1
                    end += 2
                elif text.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
            newlines = text.count("\n", index, end)
            comments.append((line, line + newlines, index, end))
            if newlines:
                line += newlines
                line_start = text.rfind("\n", index, end) + 1
            index = end
            continue
        kind = "punct"
        end = index + 1
        raw = char == "r" and text[index + 1 : index + 2] in ("'", '"')
        if char in "\"'" or raw:
            kind = "str"
            end, names = _dart_skip_string(text, index + (1 if raw else 0), raw)
            if names:
                interpolated[len(tokens)] = names
        elif char.isdigit() or (char == "." and text[index + 1 : index + 2].isdigit()):
            kind, end = "num", _JS_NUM.match(text, index).end()
        else:
            found = _JS_ID.match(text, index)
            if found:
                kind, end = "id", found.end()
            else:
                for punct in _DART_PUNCT:
                    if text.startswith(punct, index):
                        end = index + len(punct)
                        break
        newlines = text.count("\n", index, end) if kind == "str" else 0
        tokens.append(_Tok(kind, text[index:end], index, end, line, line + newlines, index - line_start))
        if newlines:
            line += newlines
            line_start = text.rfind("\n", index, end) + 1
        index = end
    return tokens, comments, interpolated


def _dart_string_value(literal):
    """Content of a Dart string literal token, without prefix and quotes."""
    body = literal[1:] if literal[:1] == "r" else literal
    width = 3 if body[:3] in ("'''", '"""') else 1
    return body[width:-width] if len(body) >= 2 * width else ""


class _Dart(_Js):
    """One parsed Dart test file."""

    HARD = _DART_HARD_KEYWORDS
    NONREF = _DART_NONREF
    SUITES = _DART_SUITES
    HOOKS = _DART_HOOKS
    SETUP = _DART_SETUP
    PER_TEST = ("setUp", "tearDown")
    AFTER_EACH = "tearDown"
    ASSERT = _DART_ASSERT
    MEMBER = (".", "?.", "..", "?..")
    POSTFIX = ("!",)
    MUTATORS = _DART_MUTATORS
    DECL_WORDS = ("var", "final", "const", "late")
    ASSIGNABLE = ("var",)
    STATE_KINDS = ("var", "final", "const")
    NON_STATE_KINDS = ("Function", "Method", "Class", "Constructor", "Enum", "EnumMember", "Interface", "Module", "Namespace", "Package")
    # Building an object is arrangement: a constructor (the server reports the class for an
    # implicit one) is not a callable a test checks.
    NON_CALLABLE_KINDS = ("Class", "Constructor", "Enum")

    def __init__(self, path, text):
        self.classes = set()  # classes, mixins, enums and extensions the file declares (test doubles, robots)
        self.methods = {}  # method name -> body ranges, over every class in the file
        self.prefixes = {}  # import prefix -> library URI
        self.shown = {}  # name from `show` -> library URI
        self.uris = []
        self.annotations = []  # file-level annotations: (name, argument range or None, line)
        self.decl_toks = set()
        self.decl_kinds = {}
        self.unresolved_imports = None  # why the server cannot answer for this file, when it cannot
        self._local_tags = {}
        self._asserts = {}
        self._tester_names = set()
        super().__init__(path, text)
        self.framework = "flutter_test" if any(uri.startswith("package:flutter_test/") for uri in self.uris) else "package:test"
        self.project_imports = any(not _DART_EXTERNAL_URI.search(uri) for uri in self.uris)
        self.live_binding = any(tok.kind == "id" and tok.text in ("IntegrationTestWidgetsFlutterBinding", "LiveTestWidgetsFlutterBinding") for tok in self.toks)
        self._interactions = [
            (site["open"], site["close"]) for site in self.sites if site["root"] is not None and len(site["chain"]) == 1 and site["chain"][0] in _DART_INTERACTIONS
        ]

    # ---- tokens and statements

    def _lex(self, text):
        tokens, comments, self.interpolated = _dart_lex(text)
        self.parent = self._parents(tokens)
        return tokens, comments

    @staticmethod
    def _parents(tokens):
        """For every token, the bracket token that encloses it (None at the top level)."""
        out, stack = [], []
        for index, tok in enumerate(tokens):
            if tok.kind == "punct" and tok.text in (")", "]", "}") and stack:
                stack.pop()
            out.append(stack[-1] if stack else None)
            if tok.kind == "punct" and tok.text in ("(", "[", "{"):
                stack.append(index)
        return out

    def _line_break_ends_statement(self, tok, following):
        return False  # Dart statements end with ";" or a block

    def block_ends_statement(self, closed):
        """True when the "}" at `closed` ends a statement or a declaration."""
        following = self.tx(closed + 1)
        if following == "(":
            # `}` then `(...) name`: the next declaration starts with a record type.
            return self.kind(self.match[closed + 1] + 1) == "id"
        if self.kind(closed + 1) == "punct":
            return following in ("}", "@")
        return following not in ("else", "catch", "on", "finally", "as", "is")

    def stmt_start(self, index, floor):
        cursor = index - 1
        while cursor >= floor:
            tok = self.toks[cursor]
            if tok.kind == "punct":
                if tok.text in (";", "(", "[", "{"):
                    return cursor + 1
                if tok.text == "}" and self.block_ends_statement(cursor):
                    return cursor + 1
                if tok.text in (")", "]", "}"):
                    cursor = self.match[cursor] - 1
                    continue
            cursor -= 1
        return floor

    def statement_stop(self, index, end):
        """Exclusive end of the statement or declaration that starts at token `index`."""
        cursor = index
        while cursor < end:
            tok = self.toks[cursor]
            if tok.kind == "punct":
                if tok.text == ";":
                    return cursor + 1
                if tok.text in (")", "]", "}"):
                    return max(cursor, index + 1)
                if tok.text in ("(", "["):
                    cursor = self.match[cursor] + 1
                    continue
                if tok.text == "{":
                    cursor = self.match[cursor]
                    if self.block_ends_statement(cursor):
                        return cursor + 1
            cursor += 1
        return end

    def type_args(self, index):
        """Token after the type-argument list that opens with "<" at `index`, or None when it is not one."""
        if self.tx(index) != "<":
            return None
        depth = brackets = 0
        cursor = index
        while cursor < self.n and cursor - index < 200:
            tok = self.toks[cursor]
            if tok.text == "<":
                depth += 1
            elif tok.text == ">":
                depth -= 1
                if depth == 0:
                    return cursor + 1 if brackets == 0 else None
            elif tok.text in ("(", "[", "{"):
                brackets += 1  # record and function types
            elif tok.text in (")", "]", "}"):
                brackets -= 1
                if brackets < 0:
                    return None
            elif tok.kind != "id" and tok.text not in (",", ".", "?"):
                return None
            cursor += 1
        return None

    def top(self, start, end, stops):
        """First token in [start, end) outside brackets and type arguments whose text is in `stops`, else `end`."""
        cursor = start
        while cursor < end:
            tok = self.toks[cursor]
            if tok.kind == "punct":
                if tok.text in stops:
                    return cursor
                if tok.text in ("(", "[", "{"):
                    cursor = self.match[cursor] + 1
                    continue
                if tok.text == "<" and self.type_args(cursor):
                    cursor = self.type_args(cursor)
                    continue
            cursor += 1
        return end

    def split_args(self, opened, closed):
        args, start = [], opened + 1
        while start < closed:
            stop = self.top(start, closed, (",",))
            if stop > start:
                args.append((start, stop))
            start = stop + 1
        return args

    def arguments(self, opened):
        """(positional ranges, {name: range}) of the argument list that opens at `opened`."""
        positional, named = [], {}
        for start, end in self.split_args(opened, self.match[opened]):
            if self.kind(start) == "id" and self.tx(start + 1) == ":":
                named[self.tx(start)] = (start + 2, end)
            else:
                positional.append((start, end))
        return positional, named

    def fn_body(self, rng):
        """(start, end, is_block) of the function literal that starts a token range, or None."""
        index, end = rng
        if self.tx(index) == "<" and self.type_args(index):
            index = self.type_args(index)
        if self.tx(index) != "(" or index >= end:
            return None
        cursor = self.match[index] + 1
        if self.tx(cursor) in ("async", "sync"):
            cursor += 2 if self.tx(cursor + 1) == "*" else 1
        if self.tx(cursor) == "{":
            return (cursor + 1, self.match[cursor], True)
        if self.tx(cursor) == "=>":
            return (cursor + 1, end, False)
        return None

    def _starts_function(self, rng):
        return self.fn_body(rng) is not None

    def expected_literal(self, opened):
        """(matcher, start, end, kind) of the literal an expect call that opens at `opened` compares with, or None.

        The literal is the second argument itself or the argument of `equals(...)`: a list,
        map or set literal ("collection") or a multi-line string ("string").
        """
        positional, _named = self.arguments(opened)
        if len(positional) < 2:
            return None
        start, end = positional[1]
        matcher = "literal"
        if self.tx(start) == "equals" and self.tx(start + 1) == "(" and self.match[start + 1] == end - 1:
            matcher, start, end = "equals", start + 2, end - 1
        if self.tx(start) == "const":
            start += 1
        if self.tx(start) == "<" and self.type_args(start):
            start = self.type_args(start)
        if start >= end:
            return None
        if self.tx(start) in ("{", "[") and self.match[start] == end - 1:
            return matcher, start, end, "collection"
        if end - start == 1 and self.kind(start) == "str" and self.toks[start].eline > self.toks[start].line:
            return matcher, start, end, "string"
        return None

    def _line_counts(self, body, call):
        code, comments = _Js._line_counts(self, body, call)
        # Like an inline snapshot, the inside of an expected-value literal is data, not code.
        data = set()
        for index in range(body[0], body[1]):
            if self.kind(index) == "id" and self.tx(index) in ("expect", "expectLater") and self.tx(index + 1) == "(" and self.tx(index - 1) not in self.MEMBER:
                found = self.expected_literal(index + 1)
                if found and found[3] == "collection":
                    data.update(range(self.toks[found[1]].line + 1, self.toks[found[2] - 1].eline))
        if data:
            code -= len(data & set(line for tok in self.toks[body[0] : body[1]] for line in (tok.line, tok.eline)))
        return code, comments

    def source(self, start, end):
        return self.text[self.toks[start].start : self.toks[end - 1].end] if end > start else ""

    # ---- declarations

    def _skip_type(self, cursor):
        """Token after the type that starts at `cursor`, or None."""
        tok_kind, text = self.kind(cursor), self.tx(cursor)
        if text == "(":
            cursor = self.match[cursor] + 1  # record type
        elif tok_kind == "id" and (text not in _DART_HARD_KEYWORDS or text == "void"):
            cursor += 1
            while self.tx(cursor) == "." and self.kind(cursor + 1) == "id":
                cursor += 2
            if self.tx(cursor) == "<":
                cursor = self.type_args(cursor)
                if cursor is None:
                    return None
        else:
            return None
        while True:
            if self.tx(cursor) == "?":
                cursor += 1
            elif self.tx(cursor) == "Function" and self.tx(cursor + 1) in ("(", "<"):
                cursor = self.top(cursor + 1, self.n, ("(",))
                cursor = self.match[cursor] + 1 if cursor < self.n else self.n
            else:
                return cursor

    def _declared_name(self, cursor, modified):
        """Name token of the declarator at `cursor` (an optional type, then the name), or None."""
        ends = ("=", ";", ",", "in", ")")
        typed = self._skip_type(cursor)
        if typed is not None and typed > cursor and self.kind(typed) == "id" and self.tx(typed) not in _DART_HARD_KEYWORDS and self.tx(typed + 1) in ends:
            return typed
        if modified and self.kind(cursor) == "id" and self.tx(cursor) not in _DART_HARD_KEYWORDS and self.tx(cursor + 1) in ends:
            return cursor
        return None

    def parse_decl(self, index, limit):
        """Variables the statement at `index` declares: [(name token, init range|None)]."""
        cursor = index
        words = []
        while self.kind(cursor) == "id" and self.tx(cursor) in _DART_MODIFIERS:
            words.append(self.tx(cursor))
            cursor += 1
        out = []
        if words and self.tx(cursor) in ("(", "[", "{") and self.tx(self.match[cursor] + 1) == "=":
            closed = self.match[cursor]
            init = (closed + 2, self.stmt_end(closed + 2, limit))
            out = [(name, init) for name in self.pattern_names(cursor, closed)]
        else:
            if words and self.kind(cursor) == "id" and self.tx(cursor + 1) == "(" and self.tx(self.match[cursor + 1] + 1) == "=":
                closed = self.match[cursor + 1]  # object pattern: final Point(:x, :y) = ...
                init = (closed + 2, self.stmt_end(closed + 2, limit))
                out = [(name, init) for name in self.pattern_names(cursor + 1, closed)]
            name = None if out else self._declared_name(cursor, bool(words))
            while name is not None:
                end = self.stmt_end(name + 1, limit)
                stop = name + 1
                if self.tx(name + 1) == "=":
                    stop = self.top(name + 2, end, (",",))
                    out.append((name, (name + 2, stop)))
                else:
                    out.append((name, None))
                following = stop + 1
                if self.tx(stop) == "," and self.kind(following) == "id" and self.tx(following + 1) in ("=", ";", ","):
                    name = following
                else:
                    name = None
        for name, init in out:
            self.decl_toks.add(name)
            if "const" in words:
                self.decl_kinds[name] = "const"
            else:
                self.decl_kinds[name] = "final" if "final" in words and init is not None else "var"
        return out

    def pattern_names(self, opened, closed):
        """Variables a destructuring pattern binds: `(:a, b: c, d: _)` binds a and c."""
        names = []
        for index in range(opened + 1, closed):
            tok = self.toks[index]
            if tok.kind != "id" or tok.text in _DART_NONREF or tok.text == "_":
                continue
            if self.tx(index + 1) in (",", ")", "]", "}") and self.tx(index - 1) not in (".", "?."):
                names.append(index)
        return names

    def declares(self, index):
        return index in self.decl_toks

    def named(self, declaration, name):
        # For a variable local to a function (the usual `late` fixture in `main`), the
        # Dart server has no symbol; Serena answers with the enclosing function.
        return declaration["name_path"].rsplit("/", 1)[-1] == name

    # ---- structure

    def _annotation(self, index, top_level):
        cursor = index + 1
        name = self.tx(cursor)
        cursor += 1
        while self.tx(cursor) == "." and self.kind(cursor + 1) == "id":
            cursor += 2
        args = None
        if self.tx(cursor) == "(" and self.toks[cursor].start == self.toks[cursor - 1].end:
            args = (cursor + 1, self.match[cursor])
            cursor = self.match[cursor] + 1
        if top_level:
            self.annotations.append((name, args, self.toks[index].line + 1))
        return cursor

    def _function(self, index, stop):
        """(name token, body) when the statement in [index, stop) declares a function, else None."""
        cursor = index
        while cursor < stop:
            tok = self.toks[cursor]
            if tok.kind == "punct":
                if tok.text in ("=", "=>", ";"):
                    return None
                if tok.text in ("(", "[", "{"):
                    cursor = self.match[cursor] + 1
                    continue
                if tok.text == "<" and self.type_args(cursor):
                    cursor = self.type_args(cursor)
                    continue
            elif tok.kind == "id" and tok.text not in _DART_HARD_KEYWORDS:
                opened = cursor + 1
                if self.tx(opened) == "<" and self.type_args(opened):
                    opened = self.type_args(opened)
                if self.tx(opened) == "(":
                    after = self.match[opened] + 1
                    if self.tx(after) in ("async", "sync"):
                        after += 2 if self.tx(after + 1) == "*" else 1
                    if self.tx(after) == "{":
                        return cursor, (after + 1, self.match[after], True)
                    if self.tx(after) == "=>":
                        return cursor, (after + 1, self.top(after + 1, stop, (";",)), False)
                    return None
            elif tok.kind == "id" and tok.text not in ("void", "static", "external", "final", "const", "late", "covariant"):
                return None
            cursor += 1
        return None

    def _class(self, index, stop):
        cursor = index
        while cursor < stop and self.tx(cursor) in _DART_CLASS_WORDS | frozenset(("final", "type")):
            cursor += 1
        if self.kind(cursor) == "id" and self.tx(cursor) != "on":  # `extension on T` declares no name
            self.classes.add(self.tx(cursor))
        opened = self.top(index, stop, ("{",))
        if opened >= stop:
            return
        member = opened + 1
        closed = self.match[opened]
        while member < closed:
            if self.tx(member) == "@":
                member = self._annotation(member, False)
                continue
            end = self.statement_stop(member, closed)
            found = self._function(member, end)
            if found:
                self.methods.setdefault(self.tx(found[0]), []).append((found[1][0], found[1][1]))
            member = max(end, member + 1)

    def _helpers(self, start, end):
        """Top-level functions and classes, known before the tests that use them are read."""
        index = start
        while index < end:
            if self.tx(index) == "@":
                index = self._annotation(index, False)
                continue
            stop = self.statement_stop(index, end)
            first = self.tx(index)
            if first in _DART_CLASS_WORDS or (first == "final" and self.tx(index + 1) in _DART_CLASS_WORDS):
                self._class(index, stop)
            elif first not in ("import", "export", "part", "library"):
                found = self._function(index, stop)
                if found and self.tx(found[0]) != "main":
                    self.helpers[self.tx(found[0])] = (found[1][0], found[1][1])
                    self.helper_bodies[self.tx(found[0])] = found[1]
            index = max(stop, index + 1)

    def _scan(self, start, end, suite):
        if suite is self.root and start == 0:
            self._helpers(start, end)
        index = start
        while index < end:
            if self.tx(index) == "@":
                index = self._annotation(index, suite is self.root and start == 0)
                continue
            stop = self.statement_stop(index, end)
            first = self.tx(index)
            if first in ("import", "export", "part", "library"):
                self._import(index, stop)
            elif first in _DART_CLASS_WORDS or (first == "final" and self.tx(index + 1) in _DART_CLASS_WORDS):
                pass  # read by _helpers
            elif first in _DART_RUNNER and self.kind(index) == "id" and self.tx(index + 1) == "(" and self.tx(self.match[index + 1] + 1) in (";", ""):
                self._register(self._runner_call(index), suite)
            else:
                found = self._function(index, stop) if self.kind(index) != "id" or first not in _DART_HARD_KEYWORDS or first == "void" else None
                if found:
                    name = self.tx(found[0])
                    if name == "main" and found[1][2]:
                        self._scan(found[1][0], found[1][1], suite)
                    else:
                        self.helpers[name] = (found[1][0], found[1][1])
                        self.helper_bodies[name] = found[1]
                        suite.decls[name] = {"kind": "function", "tok": found[0], "inits": []}
                else:
                    declared = self.parse_decl(index, stop) if self.kind(index) == "id" else []
                    for name_tok, init in declared:
                        name = self.tx(name_tok)
                        suite.decls[name] = {"kind": self.decl_kinds[name_tok], "tok": name_tok, "inits": [init]}
                        if init and self.fn_body(init):
                            self.helpers[name] = init
                            self.helper_bodies[name] = self.fn_body(init)
                    if not declared:
                        self._nested_runners(index, stop, suite)
            index = max(stop, index + 1)

    def _nested_runners(self, start, end, suite):
        """Tests and groups declared inside another statement (a loop over cases, a platform check)."""
        index = start
        while index < end:
            tok = self.toks[index]
            if tok.kind == "id" and tok.text in _DART_RUNNER and self.tx(index + 1) == "(" and self.tx(index - 1) not in self.MEMBER:
                closed = self.match[index + 1]
                if self.tx(closed + 1) == ";":
                    self._register(self._runner_call(index), suite)
                    index = closed + 1
                    continue
            index += 1

    def _import(self, index, stop):
        if self.tx(index) != "import" or self.kind(index + 1) != "str":
            return
        uri = _dart_string_value(self.tx(index + 1))
        self.uris.append(uri)
        cursor = index + 2
        while cursor < stop:
            if self.tx(cursor) == "as" and self.kind(cursor + 1) == "id":
                self.prefixes[self.tx(cursor + 1)] = uri
            elif self.tx(cursor) == "show":
                cursor += 1
                while cursor < stop and self.tx(cursor) not in (";", "hide"):
                    if self.kind(cursor) == "id":
                        self.shown[self.tx(cursor)] = uri
                    cursor += 1
                continue
            cursor += 1

    def _runner_call(self, index):
        opened = index + 1
        closed = self.match[opened]
        positional, named = self.arguments(opened)
        name = self.tx(index)
        body = None
        for arg in reversed(positional):
            body = self.fn_body(arg)
            if body:
                if name == "testWidgets" and self.kind(self.match[arg[0]] - 1) == "id":
                    self._tester_names.add(self.tx(self.match[arg[0]] - 1))
                break
        reference = None
        if body is None and positional and positional[-1][1] - positional[-1][0] == 1 and self.kind(positional[-1][0]) == "id":
            reference = self.tx(positional[-1][0])
        title, literal = "", False
        if positional and name not in _DART_HOOKS:
            first, last = positional[0]
            if all(self.kind(cursor) == "str" for cursor in range(first, last)):
                title = "".join(_dart_string_value(self.tx(cursor)) for cursor in range(first, last))
                literal = not any(cursor in self.interpolated for cursor in range(first, last))
            else:
                title = self.source(first, last)
        return {
            "name": name,
            "modifiers": [],
            "i": index,
            "open": opened,
            "close": closed,
            "title": title,
            "literal": literal,
            "named": named,
            "body": body,
            "reference": reference,
        }

    def _register(self, call, suite):
        if call["body"] is None and call["reference"] in self.helper_bodies:
            call["body"] = self.helper_bodies[call["reference"]]
        if call["body"] is None and call["name"] in _DART_HOOKS:
            # A hook passed by reference from another file: what it sets or resets is unknown.
            line = self.toks[call["i"]].line + 1
            suite.hooks.append({"name": call["name"], "body": (0, 0), "line": line, "end_line": self.toks[call["close"]].eline + 1, "suite": suite, "opaque": True})
            return
        if call["body"] is None and call["name"] in _DART_TESTS:
            suite.unread.append(self.toks[call["i"]].line + 1)  # a test whose body is declared in another file
        _Js._register(self, call, suite)

    # ---- references and call sites

    def refs(self, a, b):
        out = []
        for index in range(a, b):
            tok = self.toks[index]
            if tok.kind != "id" or tok.text in _DART_NONREF:
                continue
            previous = self.tx(index - 1)
            if previous in self.MEMBER:
                continue
            if self.tx(index + 1) == ":" and previous in ("{", ",", "("):
                continue  # a named argument or a record field label
            out.append(index)
        return out

    def names(self, a, b):
        found = _Js.names(self, a, b)
        for index in range(a, b):
            if index in self.interpolated:
                found.update(self.interpolated[index])
        return found

    def local_vars(self, a, b):
        """name -> init ranges for variables and closure parameters declared in [a, b)."""
        if (a, b) in self._locals:
            return self._locals[(a, b)]
        out = {}
        for index in range(a, b):
            tok = self.toks[index]
            if tok.kind == "id" and (index == a or self.tx(index - 1) in (";", "{", "}", "(")):
                for name_tok, init in self.parse_decl(index, b):
                    out.setdefault(self.tx(name_tok), []).append(init)
            elif tok.text == "(" and self.tx(index - 1) not in ("if", "for", "while", "switch", "catch") and self.fn_body((index, b)):
                closed = self.match[index]
                for cursor in range(index + 1, closed):
                    if self.kind(cursor) == "id" and self.tx(cursor + 1) in (",", ")", "=") and self.tx(cursor - 1) not in (".", ":") and self.tx(cursor) not in _DART_NONREF:
                        if self.parent[cursor] == index or self.tx(self.parent[cursor]) in ("{", "["):
                            self.decl_toks.add(cursor)
                            out.setdefault(self.tx(cursor), []).append(None)
        for index in range(a, b):
            if self.kind(index) == "id" and self.tx(index) in out and self.tx(index + 1) == "=" and self.tx(index - 1) in (";", "{", "}", ""):
                out[self.tx(index)].append((index + 2, self.stmt_end(index + 2, b)))
        self._locals[(a, b)] = out
        self._local_tags[id(out)] = "@%d" % a
        return out

    def call_open(self, index):
        opened = index + 1
        if self.tx(opened) == "<":
            opened = self.type_args(opened)
            if opened is None:
                return None
        return opened if self.tx(opened) == "(" else None

    def is_signature(self, index, closed):
        after = self.tx(closed + 1)
        return after in ("{", "=>", "async", "sync") and self.tx(index - 1) not in self.MEMBER

    def chain_previous(self, cursor):
        before = cursor - 1
        if self.tx(before) not in (".", "?."):
            return None
        before -= 1
        if self.tx(before) == "!":
            before -= 1
        if self.kind(before) == "id" and self.tx(before) not in _DART_HARD_KEYWORDS:
            return before
        return None

    def interaction(self, site):
        return any(opened < site["i"] < closed for opened, closed in self._interactions)

    def _callback_between(self, opened, index):
        return any(self.tx(cursor) in ("=>", "{") for cursor in range(opened + 1, index))

    def events(self, name, a, b):
        self.local_vars(a, b)  # marks the declaring tokens that `declares` skips
        return _Js.events(self, name, a, b)

    def checked_regions(self, regions):
        # expect(actual, matcher): the matcher builds the expected value, so only calls in
        # `actual` are checked. verify(...) checks an interaction with a test double, not a
        # production call. Other assertion helpers keep their whole statement.
        out = []
        for start, end in regions:
            narrowed = (start, end)
            for index in range(start, end):
                if self.kind(index) != "id" or self.tx(index + 1) != "(" or self.tx(index - 1) in self.MEMBER:
                    continue
                if self.tx(index) in _DART_INTERACTIONS:
                    narrowed = None
                    break
                if self.tx(index) in ("expect", "expectLater"):
                    positional, _named = self.arguments(index + 1)
                    if positional:
                        narrowed = positional[0]
                    break
                if _DART_ASSERT.match(self.tx(index)):
                    break
            if narrowed:
                out.append(narrowed)
        return out

    def resets_itself(self, name, test):
        a, b = test["body"]
        for site in self.sites_in(a, b):
            if site["chain"] == ["addTearDown"] and site["root"] is not None and name in self.names(site["open"], site["close"]):
                return True
        return False

    def shared_imports(self):
        """Names no declaration in the file explains and some test assigns or mutates."""
        if not self.project_imports or self.unresolved_imports:
            return []
        known = set(self.helpers) | self.classes | set(self.prefixes)
        for suite in _js_suites(self.root):
            known |= set(suite.decls)
        out = []
        for test in self.tests:
            a, b = test["body"]
            local = self.local_vars(a, b)
            for name in sorted(self.ref_names(test["body"])):
                if name in out or name in known or name in local or name in _DART_EXTERNAL_NAMES or name in self._tester_names or not name[:1].islower():
                    continue
                if any(kind != "r" for _index, kind in self.events(name, a, b)):
                    out.append(name)
        return out

    def env(self, suite, local):
        tag = self._local_tags.get(id(local), "")

        def lookup(name):
            if name in local:
                return ("var", local[name], tag)
            for scope in suite.chain():
                if name in scope.decls:
                    if name in self.helpers:
                        return ("helper", self.helpers[name])
                    return ("var", scope.decls[name]["inits"], "")
            if name in self.prefixes:
                return ("import", self.prefixes[name])
            if name in self.shown:
                return ("import", self.shown[name])
            if name in self.helpers:
                return ("helper", self.helpers[name])
            if name in self.classes:
                return ("class",)
            return None

        return lookup

    def origin(self, site, env, depth=0):
        """('cand', key) | ('helper', range) | ('ext',) | None for a call site."""
        if depth > 6:
            return None
        if site["root"] is None:
            base = self._site_by_i.get(site["base"]) if site["base"] is not None else None
            found = self.origin(base, env, depth + 1) if base else None
            if found and found[0] == "cand":
                return ("cand", found[1] + "()." + ".".join(site["chain"]))
            return found if found and found[0] == "ext" else None
        name, rest = site["chain"][0], site["chain"][1:]
        declared = env(name)
        if declared is None:
            # Dart imports do not name what they bring in: an unknown name is a candidate
            # when the file imports a project library, and the language server decides.
            if name in _DART_EXTERNAL_NAMES or name in self._tester_names or not self.project_imports:
                return ("ext",)
            return ("cand", ".".join(site["chain"]))
        if declared[0] == "import":
            return ("ext",) if _DART_EXTERNAL_URI.search(declared[1]) else ("cand", ".".join(site["chain"]))
        if declared[0] == "class":
            return ("ext",)  # a class of the test file: a mock, a fake, a page object
        if declared[0] == "helper":
            return ("helper", declared[1]) if not rest else None
        inits = [init for init in declared[1] if init]
        if not rest:
            for init in inits:
                body = self.fn_body(init)
                if body:
                    return ("helper", (body[0], body[1]))
            return None
        for init in inits:
            producers = [producer for producer in self.sites_in(init[0], init[1]) if not self.interaction(producer)]
            if producers:
                found = self.origin(producers[0], env, depth + 1)
                if found and found[0] == "cand":
                    return ("cand", found[1] + "#" + ".".join(rest))
                if found and found[0] == "ext":
                    return ("ext",)
        if name in self._tester_names and not inits:
            return ("ext",)  # the WidgetTester a testWidgets callback receives
        # A typed variable whose value the test file does not show (a parameter, a record
        # field, a `late` field set elsewhere): the server knows the receiver's static type.
        return ("cand", "var %s%s#%s" % (name, declared[2], ".".join(rest)))

    # ---- assertions and control flow

    def asserts(self, a, b, stack=()):
        """True when the code in [a, b), or a helper or method of this file it calls, asserts."""
        if (a, b) in self._asserts:
            return self._asserts[(a, b)]
        result = False
        for index in range(a, b):
            tok = self.toks[index]
            if tok.kind != "id" or self.tx(index + 1) not in ("(", "<"):
                continue
            member = self.tx(index - 1) in self.MEMBER
            if _DART_ASSERTION.match(tok.text):
                result = True
                break
            targets = self.methods.get(tok.text, []) if member else [self.helpers[tok.text]] if tok.text in self.helpers else []
            for target in targets:
                if target in stack or target[0] <= index < target[1]:
                    continue
                if self.asserts(target[0], target[1], stack + (target,)):
                    result = True
                    break
            if result:
                break
        if not stack:
            self._asserts[(a, b)] = result
        return result

    def assertion_tokens(self, a, b):
        return [
            index
            for index in range(a, b)
            if self.kind(index) == "id" and _DART_ASSERT.match(self.tx(index)) and self.tx(index + 1) in ("(", "<") and self.tx(index - 1) not in self.MEMBER
        ]

    def tries(self, a, b):
        """try statements in [a, b): body range, catch block ranges, and whether the lint covers them."""
        out = []
        for index in range(a, b):
            if self.tx(index) != "try" or self.kind(index) != "id" or self.tx(index + 1) != "{":
                continue
            closed = self.match[index + 1]
            catches = []
            cursor = closed + 1
            while cursor < b:
                if self.tx(cursor) == "on":
                    cursor += 1
                    while cursor < b and self.tx(cursor) not in ("catch", "{"):
                        cursor += 1
                if self.tx(cursor) == "catch" and self.tx(cursor + 1) == "(":
                    cursor = self.match[cursor + 1] + 1
                if self.tx(cursor) == "{" and self.tx(cursor - 1) != "finally":
                    catches.append((cursor + 1, self.match[cursor]))
                    cursor = self.match[cursor] + 1
                    continue
                break
            if not catches:
                continue
            last = closed - 1
            ends_with_fail = self.tx(last) == ";" and self.tx(last - 1) == ")" and self.tx(self.match[last - 1] - 1) == "fail"
            out.append(
                {
                    "line": self.toks[index].line + 1,
                    "body": (index + 2, closed),
                    "catches": catches,
                    # use_test_throws_matchers reports a try whose body ends with fail(...) and
                    # that has exactly one catch clause and no finally block.
                    "linted": ends_with_fail and len(catches) == 1 and self.tx(cursor) != "finally",
                }
            )
        return out

    def construct(self, index, floor, tries):
        """The conditional, loop or catch that decides whether token `index` runs, or None."""
        start = self.stmt_start(index, floor)
        first = self.tx(start)
        if first in ("if", "else"):
            return "if"
        if first in ("for", "while", "do") or (first == "await" and self.tx(start + 1) == "for"):
            return "loop"
        cursor = self.parent[index]
        while cursor is not None and cursor >= floor:
            text = self.tx(cursor)
            if text == "{":
                for entry in tries:
                    if any(block[0] - 1 == cursor for block in entry["catches"]):
                        return None if entry["linted"] else "catch"
                before = self.tx(cursor - 1)
                if before in ("else",):
                    return "if"
                if before == "do":
                    return "loop"
                if before == ")":
                    keyword = self.tx(self.match[cursor - 1] - 1)
                    if keyword == "if":
                        return "if"
                    if keyword in ("for", "while"):
                        return "loop"
                    if keyword == "switch":
                        return "switch"
            elif text == "(" and self.tx(cursor - 1) == "forEach":
                return "loop"
            inner = self.tx(self.stmt_start(cursor, floor))  # a control statement without braces around a callback
            if inner in ("if", "else"):
                return "if"
            if inner in ("for", "while", "do"):
                return "loop"
            cursor = self.parent[cursor]
        return None


def _dart_units(dart):
    """Tests, then hooks with a readable body: the places a syntactic test smell is reported on."""
    out = [(test, test["body"], True) for test in dart.tests]
    for suite in _js_suites(dart.root):
        for hook in suite.hooks:
            if not hook.get("opaque"):
                anchor = {"symbol": " > ".join(suite.titles() + [hook["name"]]), "line": hook["line"], "end_line": hook["end_line"]}
                out.append((anchor, hook["body"], False))
    return out


def _dart_factory_fixture(ctx, dart):
    """A factory declared in the test file whose returned record fields some callers never use."""
    for name, body in sorted(dart.helper_bodies.items()):
        keys = _dart_returned_fields(dart, body)
        if len(keys) < 2:
            continue
        usage = []
        for test in dart.tests:
            a, b = test["body"]
            used = None
            for site in dart.sites_in(a, b):
                if site["chain"] != [name] or site["root"] is None:
                    continue
                start = dart.stmt_start(site["i"], a)
                pattern = start + 1 if dart.tx(start) in ("final", "var") and dart.tx(start + 1) == "(" else None
                declared = dart.parse_decl(start, b) if pattern is None else []
                current = set(keys)
                if pattern is not None and dart.tx(dart.match[pattern] + 1) == "=":
                    current = set()
                    for first, last in dart.split_args(pattern, dart.match[pattern]):
                        if dart.tx(first) == ":":
                            current.add(dart.tx(last - 1))
                        elif dart.kind(first) == "id" and dart.tx(first + 1) == ":":
                            if dart.source(first + 2, last) != "_":
                                current.add(dart.tx(first))
                        else:
                            current = set(keys)
                            break
                elif len(declared) == 1 and declared[0][1] and declared[0][1][0] <= site["i"] < declared[0][1][1]:
                    bound = dart.tx(declared[0][0])
                    current = set()
                    for index in dart.refs(a, b):
                        if dart.tx(index) != bound or index == declared[0][0]:
                            continue
                        if dart.tx(index + 1) in (".", "?.") and dart.kind(index + 2) == "id":
                            current.add(dart.tx(index + 2))
                        else:
                            current = set(keys)
                            break
                    if any(bound in dart.interpolated.get(index, ()) for index in range(a, b)):
                        current = set(keys)
                elif dart.tx(site["close"] + 1) in (".", "?.") and dart.kind(site["close"] + 2) == "id":
                    current = set([dart.tx(site["close"] + 2)])
                used = current if used is None else used | current
            if used is not None:
                usage.append((test, used))
        if not usage:
            continue
        fields = [{"name": key, "line": line, "unused_by": [test["symbol"] for test, used in usage if key not in used]} for key, line in keys.items()]
        kept = _general_fields(ctx, fields, len(usage))
        if kept:
            first = dart.toks[body[0]].line + 1
            ctx.add(
                "general-fixture",
                dart.framework,
                dart.path,
                {"symbol": name, "line": first, "end_line": dart.toks[min(body[1], dart.n - 1)].eline + 1},
                "factory %s builds %s that some calling tests never use" % (name, ", ".join(field["name"] for field in kept)),
                {"setup": "factory", "fields": [_general_evidence(field, len(usage)) for field in kept]},
            )


def _dart_returned_fields(dart, body):
    """{field: line} of the named record a function returns, {} when it is not one."""
    a, b, is_block = body
    opened = None
    if not is_block:
        if dart.tx(a) == "(" and dart.match[a] == b - 1:
            opened = a
    else:
        returns = [index for index in range(a, b) if dart.tx(index) == "return" and dart.kind(index) == "id" and dart.parent[index] == a - 1]
        if len(returns) == 1 and dart.tx(returns[0] + 1) == "(" and dart.tx(dart.match[returns[0] + 1] + 1) == ";":
            opened = returns[0] + 1
    if opened is None:
        return {}
    keys = {}
    for start, _end in dart.split_args(opened, dart.match[opened]):
        if dart.kind(start) != "id" or dart.tx(start + 1) != ":":
            return {}
        keys[dart.tx(start)] = dart.toks[start].line + 1
    return keys


def _dart_package_root(path):
    """Directory of the package a test file belongs to: the part before test/ or integration_test/."""
    found = list(re.finditer(r"(?:^|/)(?:test|integration_test)/", path))
    return path[: found[-1].start()] if found else _dirname(path)


def _dart_snapshots(ctx, dart):
    """Expected values written out in the test: literal matchers and text files read for comparison.

    Image goldens (`matchesGoldenFile`) are binary and have no lines or nesting to measure.
    """
    for test in dart.tests:
        a, b = test["body"]
        for site in dart.sites_in(a, b):
            if site["root"] is None or site["chain"] not in (["expect"], ["expectLater"]):
                continue
            line = dart.toks[site["i"]].line + 1
            for index in range(site["open"], site["close"]):
                if dart.tx(index) == "File" and dart.tx(index + 1) == "(" and dart.kind(index + 2) == "str" and dart.tx(index + 3) == ")":
                    if dart.tx(index + 4) != "." or not dart.tx(index + 5).startswith("readAs") or (index + 2) in dart.interpolated:
                        continue
                    relative = _dart_string_value(dart.tx(index + 2))
                    for target in (_join(_dart_package_root(dart.path), relative), _join(_dirname(dart.path), relative)):
                        text = ctx.read(target)
                        if text is not None:
                            lines, depth = _measure_snapshot(text)
                            _snapshot_check(ctx, dart.framework, dart.path, test, "file", lines, depth, {"snapshot_file": target, "matcher_line": line})
                            break
            found = dart.expected_literal(site["open"])
            if found is None:
                continue
            matcher, start, end, kind = found
            if kind == "collection":
                depth = deepest = 0
                for index in range(start, end):
                    if dart.kind(index) == "punct" and dart.tx(index) in ("{", "["):
                        depth += 1
                        deepest = max(deepest, depth)
                    elif dart.kind(index) == "punct" and dart.tx(index) in ("}", "]"):
                        depth -= 1
                lines = sum(1 for text_line in dart.source(start, end).splitlines() if text_line.strip())
                _snapshot_check(ctx, dart.framework, dart.path, test, "inline", lines, deepest, {"matcher": matcher, "matcher_line": line})
            else:
                lines, depth = _measure_snapshot(_dart_string_value(dart.tx(start)))
                _snapshot_check(ctx, dart.framework, dart.path, test, "inline", lines, depth, {"matcher": matcher, "matcher_line": line})


def _dart_helper_asserts(ctx, dart, test):
    """True when a function the test calls, declared in another test-support file, asserts."""
    a, b = test["body"]
    env = dart.env(test["suite"], dart.local_vars(a, b))
    seen = set()
    for site in dart.sites_in(a, b):
        name = site["chain"][0]
        if site["root"] is None or len(site["chain"]) != 1 or name in seen or env(name) is not None:
            continue
        if name in _DART_EXTERNAL_NAMES or not name[:1].islower() or not dart.project_imports:
            continue
        seen.add(name)
        if dart.unresolved_imports:
            raise _Unresolved(dart.unresolved_imports)
        tok = dart.toks[site["i"]]
        declaration = ctx.lsp.declaration(dart.path, tok.line, tok.col, tok.text)
        if not declaration or declaration["path"] == dart.path or ctx.role(declaration["path"]) != "test":
            continue
        text = ctx.read(declaration["path"])
        if text is None:
            continue
        try:
            other = ctx.parsed(declaration["path"], text)
        except _ParseError as error:
            raise _Unresolved("cannot read helper %s in %s: %s" % (name, declaration["path"], error)) from None
        if name in other.helpers and other.asserts(*other.helpers[name]):
            return True
    return False


def _dart_literal(dart, start, end):
    """True when the tokens in [start, end) are a constant: no identifier but true, false and null."""
    if start >= end:
        return False
    for index in range(start, end):
        tok = dart.toks[index]
        if tok.kind == "id" and tok.text not in ("true", "false", "null"):
            return False
        if tok.kind == "str" and index in dart.interpolated:
            return False
        if tok.kind == "punct" and tok.text in ("(", "[", "{", "<"):
            return False
    return True


def _dart_redundant(dart, site):
    """Why an expect call cannot fail on the code under test, or None."""
    positional, _named = dart.arguments(site["open"])
    if not positional:
        return None
    start, end = positional[0]
    if _dart_literal(dart, start, end):
        return {"kind": "constant actual", "actual": dart.source(start, end)}

    def plain(first, last):
        return last > first and not any(dart.tx(index) == "(" for index in range(first, last))

    operator = dart.top(start, end, ("==", "!="))
    if operator < end and plain(start, end) and dart.slice_text(start, operator) == dart.slice_text(operator + 1, end):
        return {"kind": "self-comparison", "actual": dart.source(start, end)}
    if dart.tx(start) == "identical" and dart.tx(start + 1) == "(" and dart.match[start + 1] == end - 1:
        both = dart.split_args(start + 1, end - 1)
        if len(both) == 2 and plain(start + 2, end - 1) and dart.slice_text(*both[0]) == dart.slice_text(*both[1]):
            return {"kind": "self-comparison", "actual": dart.source(start, end)}
    if len(positional) < 2:
        return None
    first, last = positional[1]
    while dart.tx(first) in ("equals", "same") and dart.tx(first + 1) == "(" and dart.match[first + 1] == last - 1:
        first, last = first + 2, last - 1
    if plain(start, end) and dart.slice_text(start, end) == dart.slice_text(first, last):
        return {"kind": "self-comparison", "actual": dart.source(start, end), "expected": dart.source(*positional[1])}
    return None


def _dart_delays(dart, a, b, widget_test):
    """Fixed real-time waits in [a, b): [{call, line, argument}]."""
    out = []
    for site in dart.sites_in(a, b):
        chain = site["chain"]
        positional, _named = dart.arguments(site["open"])
        argument = dart.source(*positional[0]) if positional else ""
        call = None
        if chain == ["Future", "delayed"] or (chain == ["delayed"] and dart.tx(site["i"] - 2) == ">" and site["root"] is None):
            call = "Future.delayed"
        elif chain == ["sleep"] and site["root"] is not None:
            call = "sleep"
        elif chain[-1] == "pump" and len(chain) > 1 and dart.live_binding and "Duration" in argument:
            call = ".".join(chain)  # on a live binding the clock is real, so pump(duration) waits
        if call is None or re.sub(r"\s|const", "", argument) in ("Duration.zero", "Duration()", ""):
            continue
        enclosing = set()
        cursor = dart.parent[site["i"]]
        while cursor is not None and cursor >= a:
            if dart.tx(cursor) == "(" and dart.kind(cursor - 1) == "id":
                enclosing.add(dart.tx(cursor - 1))
            cursor = dart.parent[cursor]
        if "fakeAsync" in enclosing:
            continue  # virtual time
        if widget_test and not dart.live_binding and call != "sleep" and "runAsync" not in enclosing:
            continue  # testWidgets runs on a fake clock; only runAsync leaves it
        out.append({"call": call, "line": dart.toks[site["i"]].line + 1, "argument": argument})
    return out


def _dart_test_checks(ctx, dart):
    """The test smells a linter reports for JS/TS and no Dart lint reports."""
    path, framework = dart.path, dart.framework

    def add(smell, anchor, message, evidence):
        ctx.add(smell, framework, path, anchor, message, evidence)

    for name, args, line in dart.annotations:
        if name == "Skip" and (args is None or args[0] == args[1] or dart.source(*args) in ("''", '""')):
            add("skipped-without-reason", {"symbol": "@Skip", "line": line, "end_line": line}, "@Skip() skips the whole file and gives no reason", {"skip": "@Skip()", "scope": "file"})
    for suite in _js_suites(dart.root):
        if suite.parent is None:
            continue
        anchor = {"symbol": " > ".join(suite.titles()), "line": suite.line, "end_line": suite.end_line}
        unread = any(scope.unread for scope in _js_suites(suite))
        if not suite.all_tests() and not unread and (suite.parent.parent is None or suite.parent.all_tests()):
            add("empty-test", anchor, "group declares no test", {"kind": "group"})
        _dart_skip(dart, add, anchor, suite.call, "group")
    by_name = {}
    for test in dart.tests:
        node, literal = test["suite"], test["call"]["literal"]
        while node.parent is not None:
            literal = literal and node.call["literal"]
            node = node.parent
        if literal:
            by_name.setdefault(test["symbol"], []).append(test)
    for symbol, members in by_name.items():
        if len(members) > 1:
            add(
                "duplicate-test-name",
                members[1],
                "%d tests share the name %r" % (len(members), symbol),
                {"name": symbol, "lines": [member["line"] for member in members]},
            )
    for anchor, body, is_test in _dart_units(dart):
        a, b = body
        widget_test = is_test and anchor["call"]["name"] == "testWidgets"
        delays = _dart_delays(dart, a, b, widget_test)
        if delays:
            add("sleepy-test", anchor, "waits a fixed time (%s) instead of for the condition" % ", ".join(sorted(set(delay["call"] for delay in delays))), {"waits": delays})
        prints = [
            {"call": dart.tx(index), "line": dart.toks[index].line + 1}
            for index in range(a, b)
            if dart.kind(index) == "id" and dart.tx(index) in ("debugPrint", "debugPrintStack") and dart.tx(index + 1) == "(" and dart.tx(index - 1) not in dart.MEMBER
        ]
        if prints:
            add("print-in-test", anchor, "writes to the console with %s" % ", ".join(sorted(set(item["call"] for item in prints))), {"calls": prints})
        if not is_test:
            continue
        test = anchor
        _dart_skip(dart, add, test, test["call"], "test")
        if a == b and test["call"]["body"][2]:
            add("empty-test", test, "test body is empty", {"kind": "test"})
            continue
        tries = dart.tries(a, b)
        conditional = []
        for index in dart.assertion_tokens(a, b):
            construct = dart.construct(index, a, tries)
            if construct:
                conditional.append({"assertion": dart.tx(index), "line": dart.toks[index].line + 1, "inside": construct})
        if conditional:
            inside = sorted(set(item["inside"] for item in conditional))
            fix = "; assert the exception with a throwsA matcher" if "catch" in inside else ""
            add("conditional-assertion", test, "assertion runs only inside %s%s" % (" and ".join(inside), fix), {"assertions": conditional})
        handled = []
        for entry in tries:
            if entry["linted"]:
                continue
            blocks = entry["catches"]
            if any(dart.assertion_tokens(start, end) for start, end in blocks):
                continue  # reported as conditional-assertion inside catch
            if all(any(dart.tx(index) in ("rethrow", "throw") for index in range(start, end)) for start, end in blocks):
                continue  # cleanup that passes the exception on
            handled.append({"try_line": entry["line"], "catch_lines": [dart.toks[start - 1].line + 1 for start, _end in blocks]})
        if handled:
            add("exception-handling", test, "test catches an exception itself; assert it with a throwsA matcher", {"handlers": handled})
        redundant = []
        for site in dart.sites_in(a, b):
            if site["root"] is not None and site["chain"] in (["expect"], ["expectLater"]):
                reason = _dart_redundant(dart, site)
                if reason:
                    reason["line"] = dart.toks[site["i"]].line + 1
                    redundant.append(reason)
        if redundant:
            add("redundant-assertion", test, "assertion cannot fail: %s" % ", ".join(sorted(set(item["kind"] for item in redundant))), {"assertions": redundant})
        if dart.asserts(a, b):
            continue
        try:
            if _dart_helper_asserts(ctx, dart, test):
                continue
        except _Unresolved as error:
            ctx.unresolve("missing-assertion", path, test["symbol"], str(error))
            continue
        add("missing-assertion", test, "test makes no assertion", {"assertions": 0, "looked_for": "expect*, verify*, assert*, check, fail, and helpers that call them"})


def _dart_skip(dart, add, anchor, call, kind):
    skip = call["named"].get("skip") if call else None
    if skip is None:
        return
    value = dart.source(*skip)
    if value in ("true", "''", '""'):
        line = dart.toks[skip[0]].line + 1
        add("skipped-without-reason", anchor, "%s is skipped and gives no reason" % kind, {"skip": value, "skip_line": line, "scope": kind})


def _audit_dart(ctx, path, text):
    dart = ctx.parsed(path, text)
    framework = dart.framework
    _size_checks(ctx, framework, path, dart.tests)
    _dart_snapshots(ctx, dart)
    if dart.project_imports and dart.tests:
        # Without `pub get` the server resolves no `package:` import and would answer
        # "not production" for every call: say so instead of reporting a clean file.
        probe = dart.toks[dart.tests[0]["call"]["i"]]
        try:
            if not ctx.lsp.resolves_imports(path, probe.line, probe.col, probe.text):
                dart.unresolved_imports = "the Dart language server resolves no package import of this file (run `dart pub get` or `flutter pub get` first)"
        except _Unresolved:
            pass  # budget or server failure: every candidate below reports it
    if dart.unresolved_imports:
        for smell in ("eager-test", "lazy-test", "dependent-test"):
            ctx.unresolve(smell, path, "(every test)", dart.unresolved_imports)
    else:
        resolve = _js_resolver(ctx, dart)
        _call_checks(ctx, framework, path, dart.tests, resolve, lambda test, resolve: dart.facts(test["body"], test["suite"], resolve))
    _js_general_fixture(ctx, dart)
    _dart_factory_fixture(ctx, dart)
    _js_dependent(ctx, dart)
    _dart_test_checks(ctx, dart)


# --------------------------------------------------------------------------
# Entry points.
# --------------------------------------------------------------------------


def _git_lines(code, root, command):
    status, output, errors = code.run(command, root)
    if status != 0:
        raise AuditError("git failed (%s): %s" % (command, (errors or output or "").strip()[:300]))
    return [line.strip() for line in output.splitlines() if line.strip()]


def changed_test_files(code, base, root="."):
    """Test files changed since the merge base with `base`, plus uncommitted and untracked ones."""
    if not isinstance(base, str) or not _SAFE_REF.match(base):
        raise AuditError("base must be a plain git ref, got %r" % (base,))
    merge_base = _git_lines(code, root, "git merge-base %s HEAD" % base)
    if not merge_base:
        raise AuditError("no merge base between %s and HEAD" % base)
    names = _git_lines(code, root, "git -c core.quotePath=false diff --name-only --diff-filter=d --relative %s" % merge_base[0])
    names += _git_lines(code, root, "git -c core.quotePath=false ls-files --others --exclude-standard")
    return sorted(set(name for name in names if language_of(name)))


def all_test_files(code, root="."):
    """Every test file under `root` that the project does not ignore (paths relative to `root`)."""
    masks = ("*.test.*", "*.spec.*", "test_*.py", "*_test.py", "*_test.dart")
    found = set(path.replace("\\", "/") for path in code.find(masks, root))
    prefix = "" if root in (".", "") else root.strip("/") + "/"
    out = []
    for path in sorted(found):
        relative = path[len(prefix) :] if prefix and path.startswith(prefix) else path
        if language_of(relative):
            out.append(relative)
    return out


def _audit_files(code, options, prefix, selected):
    ctx = _Context(code, options)
    checked, unchecked = [], []
    for relative in selected:
        path = prefix + relative
        language = language_of(relative)
        if language is None:
            unchecked.append({"file": path, "reason": "not a Vitest, pytest or Dart test file"})
            continue
        text = ctx.read(path)
        if text is None:
            unchecked.append({"file": path, "reason": "file not found"})
            continue
        before = len(ctx.findings)
        try:
            if language == "js":
                _audit_js(ctx, path, text)
            elif language == "dart":
                _audit_dart(ctx, path, text)
            else:
                _audit_python(ctx, path, text)
        except (_ParseError, SyntaxError) as error:
            del ctx.findings[before:]
            unchecked.append({"file": path, "reason": "cannot parse: %s" % error})
            continue
        except Exception as error:  # one unreadable construct must not hide the other files
            del ctx.findings[before:]
            unchecked.append({"file": path, "reason": "analysis failed: %s: %s" % (type(error).__name__, error)})
            continue
        checked.append(path)
    return ctx, checked, unchecked


def audit(s, files=None, base=None, root=".", options=None):
    """Audit test files and return the result as a dict.

    `s`: the object of Serena's REPL, or an `OmaCode`. `files`: explicit test files,
    relative to `root`. `base`: a git ref; audits the test files changed against it.
    Neither: every test file under `root`. `root`: directory of the checkout,
    relative to the root of the project.
    """
    effective = _options(options)
    if files is not None and base is not None:
        raise AuditError("pass files or base, not both")
    code = s if isinstance(s, OmaCode) else _Serena(s)
    root = posixpath.normpath((root or ".").replace("\\", "/").strip("/"))
    prefix = "" if root == "." else root + "/"
    if files is not None:
        mode, selected = "files", sorted(set(posixpath.normpath(path.replace("\\", "/")) for path in files))
    elif base is not None:
        mode, selected = "changed", changed_test_files(code, base, root)
    else:
        mode, selected = "full", all_test_files(code, root)
    while True:
        ctx, checked, unchecked = _audit_files(code, effective, prefix, selected)
        if not code.ask_missed():
            break
    findings = sorted(ctx.findings, key=lambda item: (item["file"], item["line"], item["smell"], item["symbol"]))
    by_smell = dict((smell, 0) for smell in SMELLS)
    for finding in findings:
        by_smell[finding["smell"]] += 1
    return {
        "tool": "oma-test-smell-audit",
        "version": VERSION,
        "mode": mode,
        "base": base,
        "root": root,
        "options": effective,
        "checked": checked,
        "unchecked": unchecked,
        "findings": findings,
        "unresolved": ctx.unresolved,
        "summary": {"files_checked": len(checked), "findings": len(findings), "by_smell": by_smell},
        "lsp": {"calls": ctx.lsp.calls, "limit": ctx.lsp.limit, "failures": ctx.lsp.failures},
    }


def audit_json(s, files=None, base=None, root=".", options=None):
    """`audit` rendered as JSON text, which the REPL returns unchanged."""
    return json.dumps(audit(s, files=files, base=base, root=root, options=options), indent=2, sort_keys=True, ensure_ascii=False)


def _project(folder):
    """The repository around a folder, as `oma-code` finds it; without one the folder itself."""
    above = folder
    while not os.path.exists(os.path.join(above, ".git")):
        if os.path.dirname(above) == above:
            return folder
        above = os.path.dirname(above)
    return above


# What `explain` prints, so that a reader loads only what a result names.
# Per topic: the options that move it, and the text.
EXPLANATIONS = {
    "general-fixture": (
        ("general_fixture_min_unused_tests", "general_fixture_min_unused_share"),
        """A setup builds something that tests in its scope never use: a variable assigned in
beforeEach/beforeAll or Dart setUp/setUpAll, a field set in setUp/setup_method/setup_class,
a part of a dict or tuple a pytest fixture returns, a key of the object (Dart: a named field
of the record) a test-file factory returns, or a value-building pytest fixture that a test
requests and never touches. Reported when at least `general_fixture_min_unused_tests` tests
and `general_fixture_min_unused_share` of the tests in scope leave it unused (1.0: no test
uses it).
Evidence: field, line, `unused_by` tests, `resolution`.
Not seen: pytest injects fixtures by parameter name, which no code provider models, so their
use is read from the test's parameters and body. Vitest setup fields are confirmed with the
provider's references (`resolution: "lsp"`); factories and pytest setups are read from source.
Dart: covers variables that setUp/setUpAll assign and that are declared outside it, and named
record fields (`final (:a, b: _) = make()` leaves `b` unused); positional records, maps and
classes that a factory returns are not followed. Serena has no symbol for a variable local to
a Dart function, like a `late` one in `main()`, so its use is read from source
(`resolution: "source"`, string interpolation included); `oma-code` confirms it.
Fix: move the unused part to the tests that need it, or request a pytest fixture that is only
there for its side effect with @pytest.mark.usefixtures.""",
    ),
    "eager-test": (
        ("eager_max_checked_calls", "eager_count_unasserted_calls"),
        """One test checks more than `eager_max_checked_calls` distinct production callables with
assertions. `eager_count_unasserted_calls` counts every production call, asserted or not.
Evidence: the callables with declaration and lines.
Counted: a call in an assertion (`expect(...)`, `assert`, a `pytest.raises` body, an
`assert*`/`expect*` helper) or one that produces a variable an assertion reads; a call used
only as another production call's argument or receiver is input. Helpers declared in the test
file are followed.
Not seen: `foo<T>(x)` calls, calls in template-literal substitutions; pytest methods on a
fixture value resolve only when the fixture is in the same file and returns a constructor call.
Dart: a call needs parentheses, so getter and field reads, operators, calls in string
interpolation and in cascades (`..add(x)`) are not seen, and constructors are arrangement.
In `expect(actual, matcher)` only calls in `actual` count. Calls inside when, verify,
verifyNever, verifyInOrder and untilCalled (mocktail, mockito) and classes declared in the
test file are not production code.
Fix: split the test where that makes it clearer.""",
    ),
    "lazy-test": (
        ("lazy_min_tests",),
        """At least `lazy_min_tests` tests in one suite or class check the same call to one
production callable after the same arrange/act code, and differ only in what they assert.
Evidence: the callable and the tests.
Counted like eager-test (see it). Code is compared as written: the same call with different
arguments is a different fixture and is not reported.
Fix: merge them into one test with all assertions.""",
    ),
    "dependent-test": (
        (),
        """A test reads state declared outside the tests (a module or suite variable, imported
production state) that another test writes, with no per-test reset; a pytest test calls
another test; or a pytest test carries an order marker (order, run, dependency(depends=...)).
Evidence: the state and its declaration, writers, readers.
Writes: assignments, `x.prop = ...`, `x[k] = ...`, `delete` and the usual mutating methods
(push, set, add, append, update, ...). A reset is a beforeEach/afterEach hook, an autouse or
requested fixture, or an xunit setup/teardown that touches the state.
Not seen: mutation through other methods, helpers, environment variables, files and mocks;
pytest class attributes.
Dart: writes also are compound assignments, `++`/`--`, addAll, remove, clear, sort and
putIfAbsent, also in a cascade; a reset is a setUp/tearDown that touches the state or an
addTearDown(...) in the test that names it. Static members reached through a class name,
singletons, files, platform channels and mock state are not seen.
Fix: give each test its own state or a per-test reset.""",
    ),
    "verbose-test": (
        ("verbose_max_lines",),
        """More than `verbose_max_lines` code lines in the test body. Blank, comment-only and
docstring lines and the inside of multi-line string or snapshot literals do not count.
Evidence: code_lines.
Fix: shorten the test.""",
    ),
    "overcommented-test": (
        ("overcommented_max_density", "overcommented_min_comment_lines"),
        """Comment-only lines exceed `overcommented_max_density` of the body (comment-only /
(comment-only + code lines)), with at least `overcommented_min_comment_lines` of them.
Evidence: comment_lines, code_lines, density.
Fix: delete the comments that restate the code.""",
    ),
    "complex-snapshot": (
        ("snapshot_max_lines", "snapshot_max_depth"),
        """An inline, stored (__snapshots__/*.snap, syrupy *.ambr) or file snapshot has more than
`snapshot_max_lines` non-blank lines or nests {}/[] deeper than `snapshot_max_depth`.
Evidence: lines, depth, snapshot file and key.
Stored snapshots are matched to tests by Vitest's `suite > test N` key or syrupy's `# name:`;
an entry that matches no test (from it.each, say) is still reported under its key.
Dart: covers the list, map or set literal or multi-line string that is the second argument of
expect/expectLater or of equals(...) there, and a text file read with
File('<literal path>').readAs*() inside the expect (relative to the package root or the test
file). Its lines do not count toward verbose-test. A value held in a variable or built by
another matcher is not measured, and image goldens are not.
Fix: assert the values that matter instead of a large snapshot.""",
    ),
    "missing-assertion": (
        (),
        """Dart: a test/testWidgets body makes no assertion: no call named expect*, verify*,
assert*, check, fail, screenMatchesGolden or multiScreenGolden, no function or method of the
test file that makes one, and no function of another test-support file that makes one.
Evidence: assertions: 0.
Not seen: an assertion made by a function of another package under another name, so such a
test is reported. A function from another file is followed one file deep, and only when the
code provider places it in a test file or under `test_support_patterns`.
Fix: add the assertion.""",
    ),
    "conditional-assertion": (
        (),
        """Dart: an assertion (expect*, verify*, assert*, check) runs only inside if/else, a
for/while/do loop or forEach callback, a switch, or a catch block of the test body.
Evidence: each assertion with name, line and `inside`.
A loop or condition around the test(...) call itself (generated cases) is not one.
Not seen: assertions in a conditional expression (`a ? expect(...) : ...`) or in a helper.
Fix: assert unconditionally, one test per case, `throwsA(...)` for an exception.""",
    ),
    "exception-handling": (
        (),
        """Dart: the test body has a try with a catch/on clause that neither asserts in the clause
(that is conditional-assertion) nor rethrows: the outcome is kept in a flag or swallowed where
a throwsA matcher belongs. Only try statements written in the test body count.
Evidence: try_line, catch_lines.
Fix: assert the exception with throwsA(...).""",
    ),
    "sleepy-test": (
        (),
        """Dart: a test or hook waits a fixed real time: Future.delayed(d) or sleep(d) with a
duration other than Duration.zero; in a file that uses IntegrationTestWidgetsFlutterBinding or
LiveTestWidgetsFlutterBinding, also pump(duration).
Evidence: each wait with call, line and argument.
Under testWidgets the clock is fake, so Future.delayed counts only inside tester.runAsync(...).
Whether a pump(duration) on the fake clock stands in for a wait cannot be told from source.
Calls inside fakeAsync(...) are virtual time. Timer and polling loops are not seen.
Fix: wait for the condition instead of a duration (pumpAndSettle, expectLater with a stream or
future matcher, fakeAsync).""",
    ),
    "skipped-without-reason": (
        (),
        """Dart: `skip: true` or `skip: ''` on a test or group, or a file-level @Skip() with no
reason. A skip: that is a variable or another expression is not judged.
Evidence: the skip value, its line, `scope`.
Fix: give the skip a reason string.""",
    ),
    "duplicate-test-name": (
        (),
        """Dart: two tests have the same full name (group descriptions and test description, all
plain string literals). Descriptions with interpolation are not compared.
Evidence: the name and the lines.
Fix: rename or delete the duplicate.""",
    ),
    "empty-test": (
        (),
        """Dart: a test whose body is {}, or a group that declares no test.
Evidence: `kind`: test or group.
Fix: delete or fill it.""",
    ),
    "print-in-test": (
        (),
        """Dart: a test or hook calls debugPrint or debugPrintStack.
Evidence: each call and line.
Fix: remove it.""",
    ),
    "redundant-assertion": (
        (),
        """Dart: an expect/expectLater cannot fail on the code under test: the actual value is a
constant (expect(true, isTrue), expect(1 + 1, 2)), or a call-free expression is compared with
itself (expect(a, a), expect(a, equals(a)), expect(a == a, isTrue),
expect(identical(a, a), ...)).
Evidence: each assertion with `kind`, `actual` and line.
Fix: assert on a value that the code under test produced.""",
    ),
    "limits": (
        ("test_support_patterns", "max_lsp_calls"),
        """What the audit does not read, and where it gets its answers.
JS/TS and Dart are read with a lexer and bracket matching, not a full parser; a file it cannot
balance is listed under `unchecked`, not guessed at. There are no Testing Library rules.
"Production callable" means the code provider places the declaration in a file of the project
that is neither a test file nor under `test_support_patterns`. Questions about symbols stop at
`max_lsp_calls`; what is left goes to `unresolved`.
Dart: tests are calls of test and testWidgets, suites are group, hooks are setUp, setUpAll,
tearDown and tearDownAll, also inside a loop or an if. Other declaring functions (blocTest,
goldenTest, patrolTest, own wrappers) are not read: such a file is `checked` with nothing to
find. A test or hook whose body is a function from another file is not read; a hook passed
that way counts as a setup and a reset of everything in its scope. Imports name nothing, so a
call whose root name the test file does not declare is sent to the provider when the file
imports a library beyond the SDK and the test packages: about one request per distinct call.
Dart smells that very_good_analysis 11.1.0 already reports are left to it: print (avoid_print),
try { ...; fail(); } catch (use_test_throws_matchers, with the assertions in that catch), and
a variable that is never read (unused_local_variable).
With Serena, Flutter types resolve only when its Dart server runs with a Flutter SDK; without
one, calls through them stay unresolved or count as not production.""",
    ),
}


def explain(*topics):
    """What the smells (or `limits`) mean, as text. Without a topic: the topics."""
    unknown = [topic for topic in topics if topic not in EXPLANATIONS]
    if unknown or not topics:
        known = "topics: %s" % ", ".join(EXPLANATIONS)
        if unknown:
            raise AuditError("no explanation of %s; %s" % (", ".join(unknown), known))
        return known
    parts = []
    for topic in topics:
        options, text = EXPLANATIONS[topic]
        lines = ["## " + topic, text]
        lines += ["Option %s = %s" % (name, json.dumps(DEFAULT_OPTIONS[name])) for name in options]
        parts.append("\n".join(lines))
    return "\n\n".join(parts)


def main():
    parser = argparse.ArgumentParser(description="Finds test smells in Vitest, pytest and Dart tests and prints them as JSON.")
    parser.add_argument("files", nargs="*", help="test files, relative to --root (default: every test file)")
    parser.add_argument("--base", metavar="REF", help="only the test files changed against this Git ref")
    parser.add_argument("--root", default=".", metavar="FOLDER", help="a checkout or package below the root of the project")
    parser.add_argument("--options", type=json.loads, metavar="JSON", help="what counts as each smell, like '{\"verbose_max_lines\": 40}'")
    parser.add_argument("--explain", nargs="*", metavar="SMELL", help="what these smells mean, what they miss and the fix (or `limits`)")
    asked = parser.parse_args()
    try:
        if asked.explain is not None:
            sys.stdout.buffer.write(explain(*asked.explain).encode("utf-8") + b"\n")
            return
        program = os.environ.get("OMA_CODE_BIN") or shutil.which("oma-code")
        if not program:
            raise AuditError("the program `oma-code` is not on the PATH, and OMA_CODE_BIN does not name it")
        code = OmaCode(_project(os.getcwd()), program)
        found = audit_json(code, files=asked.files or None, base=asked.base, root=asked.root, options=asked.options)
    except AuditError as error:
        sys.exit("test-smell-audit: %s" % error)
    sys.stdout.buffer.write(found.encode("utf-8") + b"\n")


if __name__ == "__main__":
    main()
