import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const skillsRoot = fileURLToPath(new URL("../../../skills/", import.meta.url));
const fixturePath = fileURLToPath(
  new URL("./fixtures/test-smell-audit.json", import.meta.url),
);

// Runs the shipped oma-qa test-smell audit against a fixture project. Doubles
// stand in for the Serena REPL facades and for the program `oma-code`. Both replay
// the answers the language servers (TypeScript, Python, Dart) gave for the same
// files (recorded from live serena_repl runs), so each case has to end the same
// with either, and no Serena, `oma-code` or language server is needed.
const regressionScript = String.raw`import copy
import fnmatch
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

SKILLS = Path(sys.argv[1])
FIXTURE = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
MODULE = SKILLS / "oma-qa/resources/test-smell-audit.py"

tsa = {"__name__": "oma_test_smell_audit"}
exec(compile(MODULE.read_text(encoding="utf-8"), str(MODULE), "exec"), tsa)
audit = tsa["audit"]
AuditError = tsa["AuditError"]


class Symbol:
    def __init__(self, path, name_path, kind, line):
        self.relative_path = path
        self.symbol_kind_name = kind
        self.line = line
        self._name_path = name_path

    def get_name_path(self):
        return self._name_path


class Box:
    def __init__(self, **fields):
        self.__dict__.update(fields)


class Fs:
    def __init__(self, files):
        self.files = files

    def read_file(self, relative_path, *args, **kwargs):
        if relative_path not in self.files:
            raise FileNotFoundError(relative_path)
        return Box(text=self.files[relative_path])

    def find_file(self, file_mask, relative_path, skip_ignored_files=False):
        return [path for path in self.files if fnmatch.fnmatch(path.rsplit("/", 1)[-1], file_mask)]


class Lsp:
    def __init__(self, files, broken=False, external=None):
        self.files = files
        self.broken = broken
        self.external = FIXTURE["external"] if external is None else external
        self.calls = 0

    def find_declaration(self, relative_path, regex, **kwargs):
        self.calls += 1
        if self.broken:
            raise RuntimeError("language server is not running")
        text = self.files[relative_path]
        match = re.search(regex, text, re.MULTILINE | re.DOTALL)
        name = match.group(1)
        before = text[: match.start(1)]
        language = {"py": "py", "dart": "dart"}.get(relative_path.rsplit(".", 1)[-1], "ts")
        if language == "dart" and name in self.external:
            # What Serena answers for a declaration in a dependency (here package:test).
            raise ValueError("Path /pub-cache/hosted/pub.dev/test_api/lib/src/frontend.dart is outside of configured workspaces.")
        for rule in FIXTURE["untyped"]:
            if rule["path"] == relative_path and before.endswith(rule["receiver"] + "."):
                raise ValueError("No symbol declaration found")
        table = FIXTURE["declarations"][language]
        if name not in table:
            raise ValueError("No symbol declaration found")
        path, name_path, kind, line = table[name]
        return Box(symbol=Symbol(relative_path if path == "@self" else path, name_path, kind, line))

    def find_referencing_symbols(self, name_path, relative_path, **kwargs):
        self.calls += 1
        name = re.escape(name_path.rsplit("/", 1)[-1])
        lines = [
            number
            for number, line in enumerate(self.files[relative_path].splitlines())
            if re.search(r"\b" + name + r"\b", line) and not re.search(r"\b(?:let|const|var)\s+" + name + r"\b", line)
        ]
        return Box(references=[Box(line=number, symbol=Symbol(relative_path, "", "Function", number)) for number in lines])

    def find_symbol(self, name_path_pattern, relative_path="", **kwargs):
        self.calls += 1
        known = FIXTURE["symbols"].get(relative_path, [])
        return [name_path_pattern] if name_path_pattern.lstrip("/") in known else []


class Shell:
    def __init__(self, outputs):
        self.outputs = outputs
        self.commands = []

    def execute_shell_command(self, command, cwd=None, capture_stderr=True, **kwargs):
        self.commands.append(command)
        for prefix, stdout in self.outputs:
            if command.startswith(prefix):
                return Box(stdout=stdout, stderr="", return_code=0, cwd=cwd)
        return Box(stdout="", stderr="unexpected command", return_code=1, cwd=cwd)


class SerenaRepl:
    def __init__(self, files=None, git=(), broken=False, external=None):
        files = copy.deepcopy(FIXTURE["files"]) if files is None else files
        self.fs = Fs(files)
        self.lsp = Lsp(files, broken, external)
        self.shell = Shell(git)


class OmaCode(SerenaRepl, tsa["OmaCode"]):
    """What the doubles above know, in the words of the program."""

    def __init__(self, *known, left_open=None, **options):
        tsa["OmaCode"].__init__(self, "/project", "oma-code")
        SerenaRepl.__init__(self, *known, **options)
        self.left_open = left_open or {}  # name -> why nobody knows what it means
        # The recorded paths do not have the folder in which one case puts the project.
        self.folder = "app/" if "app/src/cart.ts" in self.fs.files else ""

    def read(self, path):
        return self.fs.read_file(path).text

    def run(self, command, root):
        output = self.shell.execute_shell_command(command)
        return output.return_code, output.stdout, output.stderr

    def _reply(self, question):
        left_open = []
        try:
            if question["operation"] == "files":
                found = [path for glob in question["globs"] for path in self.fs.find_file(glob, "")]
            elif question["operation"] == "symbols":
                found = self.outline(question["path"])
            else:
                places = [(place, self.why(**place)) for place in question["places"]]
                found = [[] if why else self.definition(**place) for place, why in places]
                left_open = [dict(place, why=why, message="nobody knows this") for place, why in places if why]
        except RuntimeError as error:
            return {"status": "refused", "reason": "engineFailed", "message": str(error)}
        if left_open:
            return {"status": "incomplete", "partial": found, "open": left_open, "omitted": 0}
        return {"status": "complete", "result": found}

    def why(self, path, line, column):
        text = self.read(path).split("\n")[line - 1]
        receivers = tuple(rule["receiver"] + "." for rule in FIXTURE["untyped"] if rule["path"] == path)
        if text[: column - 1].endswith(receivers):
            return "untyped"
        return self.left_open.get(re.match(r"\w+", text[column - 1 :]).group())

    def place(self, path, line, name):
        column = re.search(r"\b" + name + r"\b", self.read(path).split("\n")[line]).start()
        return {"path": path, "line": line + 1, "column": column + 1}

    def outline(self, path):
        tables = FIXTURE["declarations"].values()
        declared = [entry for table in tables for entry in table.values() if self.folder + entry[0] == path]
        return [
            {
                "name": name_path,
                "kind": {"Constant": "variable"}.get(kind, kind.lower()),
                "startLine": line + 1,
                "endLine": line + 1,
                **self.place(path, line, name_path.rsplit("/", 1)[-1]),
            }
            for _path, name_path, kind, line in declared
        ]

    def definition(self, path, line, column):
        regex = r"\A(?:[^\n]*\n){%d}[^\n]{%d}(\w+)" % (line - 1, column - 1)
        text = self.read(path)
        name = re.search(regex, text).group(1)
        try:
            symbol = self.lsp.find_declaration(path, regex).symbol
        except ValueError as error:
            return [{"path": "/pub-cache/frontend.dart", "line": 1, "column": 1}] if "outside" in str(error) else []
        if symbol.relative_path != path:
            return [self.place(self.folder + symbol.relative_path, symbol.line, name)]
        # For a local variable of Dart, Serena names the function around it. Its own place is the first one.
        first = re.search(r"\b" + name + r"\b", text).start()
        return [self.place(path, text.count("\n", 0, first), name)]


PROVIDER = sys.argv[4]
Repl = {"serena": SerenaRepl, "oma-code": OmaCode}[PROVIDER]


DART_FILES = sorted(path for path in FIXTURE["files"] if path.endswith("_test.dart"))

# The shapes of a mocktail-based Flutter test file: a class with no body, a record
# type as return type, record destructuring, tear-offs, generic calls.
DART_SHAPES = """
import 'package:app/auth.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';

class _MockStorage extends Mock implements TokenStorage;

({
  Session session,
  _MockStorage storage,
  List<int> calls,
})
_build() {
  final storage = _MockStorage();
  final calls = <int>[];
  return (session: Session(storage: storage), storage: storage, calls: calls);
}

Map<String, Object?> _options() => {
  'public_key': <String, dynamic>{'challenge': 'AQID'},
};

void main() {
  setUpAll(() {
    registerFallbackValue(Options.fromJson(_options()['public_key']! as Map<String, dynamic>));
  });

  group('Session', () {
    test(
      'restores tokens',
      () async {
        final (:session, :storage, calls: _) = _build();
        addTearDown(session.dispose);
        when(storage.read).thenAnswer((_) async => 'at');
        when(() => storage.write('at', any(named: 'ttl'))).thenAnswer((_) async {});

        final state = await session.restore();

        expect(state, isA<Restored>());
        verify(() => storage.write('at', any(named: 'ttl'))).called(1);
      },
    );

    test('logs out', () async {
      final (:session, :storage, :calls) = _build();
      when(storage.clear).thenAnswer((_) async {});

      await session.logout();

      verify(storage.clear).called(1);
      expect(calls, isEmpty);
    });
  });
}
"""
DART_BROKEN = "void main() {\n  test('never closes', () {\n    expect(1, 1);\n}\n"


# Stands in for the program itself: knows the functions of src/prices.py, and notes what it is asked.
PROGRAM = r"""#!/usr/bin/env python3
import json, re, sys
from pathlib import Path

question = json.load(sys.stdin)
with open(Path(__file__).with_name("asked"), "a") as asked:
    print(json.dumps([sys.argv[1:], question]), file=asked)
project = Path(sys.argv[sys.argv.index("--project") + 1])
lines = (project / "src/prices.py").read_text().splitlines()
declared = [
    {"name": text[4:-8], "kind": "function", "path": "src/prices.py", "line": line, "column": 5, "startLine": line, "endLine": line}
    for line, text in enumerate(lines, 1)
    if text.startswith("def ")
]


def definition(path, line, column):
    text = (project / path).read_text(encoding="utf-8-sig").splitlines()[line - 1]
    return [symbol for symbol in declared if text.startswith(symbol["name"] + "(", column - 1)]


found = declared if question["operation"] == "symbols" else [definition(**place) for place in question["places"]]
print(json.dumps({"status": "complete", "result": found}))
"""


def keys(result):
    return [[item["file"], item["line"], item["smell"], item["symbol"]] for item in result["findings"]]


def smells(result):
    return sorted(set(item["smell"] for item in result["findings"]))


def one(result, smell, path):
    found = [item for item in result["findings"] if item["smell"] == smell and item["file"] == path]
    assert len(found) == 1, found
    return found[0]


class TestSmellAudit(unittest.TestCase):
    maxDiff = None

    def test_reports_every_offending_case_and_no_clean_case(self):
        result = audit(Repl())
        self.assertEqual(keys(result), FIXTURE["expected"])
        self.assertEqual(result["mode"], "full")
        self.assertEqual(result["unresolved"], [])
        self.assertEqual([entry["file"] for entry in result["unchecked"]], ["tests/broken.test.ts"])
        self.assertTrue(result["unchecked"][0]["reason"].startswith("cannot parse"))
        self.assertEqual(result["summary"]["findings"], len(FIXTURE["expected"]))
        self.assertEqual(sorted(result["summary"]["by_smell"]), sorted(tsa["SMELLS"]))
        self.assertTrue(all(count > 0 for count in result["summary"]["by_smell"].values()))
        self.assertEqual(json.loads(tsa["audit_json"](Repl()))["findings"], result["findings"])

    def test_evidence_names_declarations_lines_and_tests(self):
        result = audit(Repl())
        eager = one(result, "eager-test", "tests/eager.test.ts")
        self.assertEqual(
            eager["evidence"]["callables"],
            [
                {"callable": "src/cart.ts::Cart/count", "lines": [9]},
                {"callable": "src/cart.ts::Cart/total", "lines": [8]},
                {"callable": "src/cart.ts::buildReport", "lines": [11]},
                {"callable": "src/cart.ts::formatPrice", "lines": [10]},
            ],
        )
        lazy = one(result, "lazy-test", "tests/test_lazy.py")
        self.assertEqual(lazy["evidence"]["callable"], "src/cartpy.py::format_price")
        self.assertEqual(
            [test["symbol"] for test in lazy["evidence"]["tests"]],
            ["test_returns_a_string", "test_uses_two_decimals"],
        )
        hook = [item for item in result["findings"] if item["symbol"] == "general fixture offending > beforeEach"][0]
        self.assertEqual(
            hook["evidence"]["fields"],
            [
                {
                    "name": "backup",
                    "line": 9,
                    "tests_in_scope": 2,
                    "used_by": 1,
                    "unused_by": ["general fixture offending > totals the cart"],
                    "unused_by_count": 1,
                    "resolution": "lsp",
                }
            ],
        )
        dependent = [
            item
            for item in result["findings"]
            if item["file"] == "tests/dependent.test.ts" and item["evidence"].get("state") == "registry"
        ][0]
        self.assertEqual(dependent["evidence"]["declared"], {"file": "src/cart.ts", "line": 26})
        self.assertEqual(dependent["evidence"]["writers"], [{"symbol": "dependent offending > registers a name", "line": 17}])
        self.assertEqual(dependent["evidence"]["resolution"], "lsp")
        untyped = [item for item in result["findings"] if item["symbol"] == "test_never_touches_the_spare"]
        self.assertEqual([item["smell"] for item in untyped], ["general-fixture"])

    def test_changed_mode_audits_only_changed_test_files(self):
        git = [
            ("git merge-base origin/main HEAD", "abc123\n"),
            ("git -c core.quotePath=false diff", "tests/eager.test.ts\nsrc/cart.ts\n"),
            ("git -c core.quotePath=false ls-files", "tests/test_lazy.py\nnotes.md\n"),
        ]
        repl = Repl(git=git)
        result = audit(repl, base="origin/main")
        self.assertEqual(result["mode"], "changed")
        self.assertEqual(result["checked"], ["tests/eager.test.ts", "tests/test_lazy.py"])
        self.assertEqual(smells(result), ["eager-test", "lazy-test"])
        self.assertIn("abc123", repl.shell.commands[1])
        refused = Repl(git=git)
        with self.assertRaises(AuditError):
            audit(refused, base="origin/main; touch pwned")
        self.assertEqual(refused.shell.commands, [])
        with self.assertRaises(AuditError):
            audit(Repl(), base="origin/main", files=["tests/eager.test.ts"])

    def test_explicit_files_and_root_prefix(self):
        files = dict(("app/" + path, text) for path, text in FIXTURE["files"].items())
        result = audit(Repl(files=files), files=["tests/verbose.test.ts", "README.md", "tests/missing.test.ts"], root="app")
        self.assertEqual(result["checked"], ["app/tests/verbose.test.ts"])
        self.assertEqual(
            sorted(entry["file"] for entry in result["unchecked"]),
            ["app/README.md", "app/tests/missing.test.ts"],
        )
        self.assertEqual(keys(result), [["app/tests/verbose.test.ts", 5, "verbose-test", "verbose > adds many items one by one"]])

    def test_thresholds_define_what_counts(self):
        loose = audit(
            Repl(),
            options={
                "verbose_max_lines": 61,
                "overcommented_max_density": 0.6,
                "snapshot_max_lines": 100,
                "snapshot_max_depth": 10,
                "eager_max_checked_calls": 4,
                "lazy_min_tests": 3,
                "general_fixture_min_unused_share": 1.0,
            },
        )
        # Thresholds define seven smells; the Dart-only ones have none to move.
        self.assertEqual(smells(loose), sorted(["dependent-test", "general-fixture"] + list(tsa["DART_SMELLS"])))
        self.assertEqual(
            sorted(item["symbol"] for item in loose["findings"] if item["smell"] == "general-fixture"),
            ["test_never_touches_the_spare"],
        )
        self.assertEqual(loose["options"]["verbose_max_lines"], 61)
        short = audit(Repl(), options={"verbose_max_lines": 30})
        self.assertEqual(
            sorted(item["file"] for item in short["findings"] if item["smell"] == "verbose-test"),
            ["test/verbose_test.dart", "tests/test_verbose.py", "tests/verbose.test.ts"],
        )
        strict = audit(
            Repl(), files=["tests/eager.test.ts"], options={"eager_count_unasserted_calls": True, "eager_max_checked_calls": 1}
        )
        self.assertEqual(
            [item["symbol"] for item in strict["findings"]],
            ["eager > checks total, count and formatting at once", "eager > checks the total only"],
        )
        tight = audit(Repl(), files=["tests/test_overcommented.py"], options={"overcommented_min_comment_lines": 1, "overcommented_max_density": 0.2})
        self.assertEqual(
            [item["symbol"] for item in tight["findings"]],
            ["test_explains_every_step", "test_states_only_the_surprising_part"],
        )

    def test_default_limits_leave_ordinary_tests_alone(self):
        files = copy.deepcopy(FIXTURE["files"])

        def edit(path, old, new):
            self.assertIn(old, files[path])
            files[path] = files[path].replace(old, new, 1)

        # Three checked functions, a body of 60 lines, and a setup value that one test of three leaves alone.
        edit("tests/eager.test.ts", "    expect(buildReport(1)).toEqual({ \"row-1\": 1 });\n", "")
        edit("tests/verbose.test.ts", "    cart.add(\"item-59\", 1);\n", "")
        marker = "  it(\"copies into the backup\""
        added = "  it(\"totals the backup\", () => {\n    backup.add(\"milk\", 3);\n    expect(backup.total() + cart.count()).toBe(3);\n  });\n\n"
        edit("tests/general-fixture.test.ts", marker, added + marker)
        paths = ["tests/eager.test.ts", "tests/general-fixture.test.ts", "tests/verbose.test.ts"]

        def reported(**options):
            result = audit(Repl(files=files), files=paths, options=options)
            self.assertEqual(result["unresolved"], [])
            names = ("eager >", "verbose >", "general fixture offending >")
            return [item["smell"] for item in result["findings"] if item["symbol"].startswith(names)]

        self.assertEqual(reported(), [])
        self.assertEqual(
            reported(eager_max_checked_calls=2, verbose_max_lines=59, general_fixture_min_unused_share=0.0),
            ["eager-test", "general-fixture", "verbose-test"],
        )

    def test_findings_cannot_be_suppressed(self):
        for options in ({"ignore": ["verbose-test"]}, {"severity": "warn"}, {"smells": []}, {"verbose_max_lines": "off"}, {"lazy_min_tests": 1}):
            with self.assertRaises(AuditError):
                audit(Repl(), options=options)
        files = copy.deepcopy(FIXTURE["files"])
        marker = "  it(\"adds many items one by one\", () => {"
        self.assertIn(marker, files["tests/verbose.test.ts"])
        files["tests/verbose.test.ts"] = files["tests/verbose.test.ts"].replace(
            marker, "  // test-smell: ignore[verbose-test] long on purpose\n" + marker
        )
        result = audit(Repl(files=files), files=["tests/verbose.test.ts"])
        self.assertEqual(smells(result), ["verbose-test"])

    def test_language_server_budget_is_reported_not_dropped(self):
        repl = Repl()
        result = audit(repl, options={"max_lsp_calls": 0})
        self.assertEqual(repl.lsp.calls, 0)
        self.assertEqual(result["lsp"], {"calls": 0, "limit": 0, "failures": []})
        self.assertNotIn("eager-test", smells(result))
        self.assertNotIn("lazy-test", smells(result))
        unresolved = set(entry["smell"] for entry in result["unresolved"])
        self.assertEqual(unresolved, {"eager-test", "lazy-test", "dependent-test", "general-fixture", "missing-assertion"})
        self.assertTrue(all("max_lsp_calls=0" in entry["reason"] for entry in result["unresolved"]))
        self.assertIn("verbose-test", smells(result))

    def test_language_server_failure_is_unresolved_not_clean(self):
        result = audit(Repl(broken=True), files=["tests/eager.test.ts", "tests/test_lazy.py"])
        self.assertEqual(result["findings"], [])
        self.assertEqual(result["lsp"]["failures"], ["RuntimeError: language server is not running"])
        self.assertEqual(
            sorted(set(entry["file"] for entry in result["unresolved"])),
            ["tests/eager.test.ts", "tests/test_lazy.py"],
        )

    def test_dart_reports_the_shared_smells_with_evidence(self):
        result = audit(Repl(), files=DART_FILES)
        self.assertEqual(result["checked"], DART_FILES)
        self.assertEqual((result["unchecked"], result["unresolved"]), ([], []))
        self.assertEqual(keys(result), [entry for entry in FIXTURE["expected"] if entry[0].endswith(".dart")])
        self.assertEqual(sorted(result["summary"]["by_smell"]), sorted(tsa["SMELLS"]))
        self.assertTrue(all(count > 0 for count in result["summary"]["by_smell"].values()))
        self.assertEqual(
            sorted(set(item["framework"] for item in result["findings"])), ["flutter_test", "package:test"]
        )
        eager = one(result, "eager-test", "test/eager_test.dart")
        self.assertEqual(
            eager["evidence"]["callables"],
            [
                {"callable": "lib/cart.dart::Cart/count", "lines": [13]},
                {"callable": "lib/cart.dart::Cart/total", "lines": [12]},
                {"callable": "lib/cart.dart::buildReport", "lines": [15]},
                {"callable": "lib/cart.dart::formatPrice", "lines": [14]},
            ],
        )
        lazy = one(result, "lazy-test", "test/lazy_test.dart")
        self.assertEqual(lazy["evidence"]["callable"], "lib/cart.dart::formatPrice")
        self.assertEqual(
            [test["symbol"] for test in lazy["evidence"]["tests"]], ["lazy > returns a string", "lazy > uses two decimals"]
        )
        fixtures = dict(
            (item["symbol"], item["evidence"]["fields"][0])
            for item in result["findings"]
            if item["smell"] == "general-fixture"
        )
        # A top-level variable is a symbol the server can list references of; a variable
        # local to main() or to a group is not, and is read from source. oma-code knows both.
        local = "source" if PROVIDER == "serena" else "lsp"
        self.assertEqual(
            dict((symbol, (field["name"], field["resolution"])) for symbol, field in fixtures.items()),
            {
                "top-level fixture offending > setUp": ("spareCart", "lsp"),
                "general fixture offending > setUp": ("backup", local),
                "makeContext": ("log", "source"),
            },
        )
        self.assertEqual(fixtures["makeContext"]["unused_by"], ["factory offending > uses the cart only"])
        states = dict(
            (item["evidence"]["state"], item["evidence"]) for item in result["findings"] if item["smell"] == "dependent-test"
        )
        self.assertEqual(
            dict((state, (evidence["declared"], evidence["resolution"])) for state, evidence in states.items()),
            {
                "counter": ({"file": "test/dependent_test.dart", "line": 4}, "lsp"),
                "registry": ({"file": "lib/cart.dart", "line": 26}, "lsp"),
                "seen": ({"file": "test/dependent_test.dart", "line": 7}, local),
            },
        )
        snapshots = [item["evidence"] for item in result["findings"] if item["smell"] == "complex-snapshot"]
        self.assertEqual(
            [(evidence["snapshot"], evidence["lines"], evidence["depth"]) for evidence in snapshots],
            [("inline", 54, 1), ("inline", 11, 6), ("file", 60, 0)],
        )
        self.assertEqual(snapshots[2]["snapshot_file"], "test/goldens/report.txt")
        # The 52 entries of the expected map are data, not code lines of the test.
        short = audit(Repl(), files=DART_FILES, options={"verbose_max_lines": 30})
        self.assertEqual(
            [item["symbol"] for item in short["findings"] if item["smell"] == "verbose-test"],
            ["verbose > adds many items one by one"],
        )

    def test_dart_reports_what_no_dart_lint_reports(self):
        result = audit(Repl(), files=["test/assertions_test.dart", "test/skipped_file_test.dart", "test/widget_test.dart"])
        found = {}
        for item in result["findings"]:
            if item["smell"] in tsa["DART_SMELLS"]:
                found.setdefault(item["smell"], []).append(item["symbol"])
        self.assertEqual(
            found,
            {
                "missing-assertion": [
                    "missing assertion > adds an item and checks nothing",
                    "missing assertion > calls a helper that checks nothing",
                    "renders without checking anything",
                ],
                "conditional-assertion": [
                    "conditional assertion > asserts only when the cart has items",
                    "conditional assertion > asserts once per price",
                    "conditional assertion > asserts in the catch block",
                ],
                "exception-handling": ["exception handling > records the failure in a flag"],
                "sleepy-test": ["sleepy > waits a fixed time for the total", "waits in real time inside runAsync"],
                "skipped-without-reason": ["skipped > is skipped without a reason", "@Skip"],
                "duplicate-test-name": ["duplicate names > formats a price"],
                "empty-test": ["empty > does nothing yet", "empty > has no test"],
                "print-in-test": ["printing > logs the total"],
                "redundant-assertion": ["redundant > compares a value with itself", "redundant > compares two literals"],
            },
        )
        inside = [
            entry["inside"]
            for item in result["findings"]
            if item["smell"] == "conditional-assertion"
            for entry in item["evidence"]["assertions"]
        ]
        self.assertEqual(inside, ["if", "loop", "catch"])
        waits = [item["evidence"]["waits"] for item in result["findings"] if item["smell"] == "sleepy-test"]
        self.assertEqual(
            waits,
            [
                [{"call": "Future.delayed", "line": 98, "argument": "const Duration(milliseconds: 10)"}],
                [{"call": "Future.delayed", "line": 13, "argument": "const Duration(milliseconds: 50)"}],
            ],
        )
        duplicate = one(result, "duplicate-test-name", "test/assertions_test.dart")
        self.assertEqual(duplicate["evidence"], {"name": "duplicate names > formats a price", "lines": [120, 124]})
        kinds = [
            entry["kind"]
            for item in result["findings"]
            if item["smell"] == "redundant-assertion"
            for entry in item["evidence"]["assertions"]
        ]
        self.assertEqual(kinds, ["self-comparison", "constant actual"])

    def test_dart_leaves_to_the_lint_what_the_lint_reports(self):
        files = copy.deepcopy(FIXTURE["files"])
        marker = "      debugPrint('total " + "$" + "{cart.total()}');"
        self.assertIn(marker, files["test/assertions_test.dart"])
        # avoid_print reports print(); the audit reports only what it does not.
        files["test/assertions_test.dart"] = files["test/assertions_test.dart"].replace(
            marker, "      print('total');\n      // ignore: test-smell\n" + marker
        )
        result = audit(Repl(files=files), files=["test/assertions_test.dart"])
        printing = one(result, "print-in-test", "test/assertions_test.dart")
        self.assertEqual(printing["evidence"]["calls"], [{"call": "debugPrint", "line": 150}])
        # use_test_throws_matchers reports try { ...; fail(...); } catch: no second report here.
        linted = "exception handling > leaves try, fail and catch to the lint"
        self.assertEqual([item["smell"] for item in result["findings"] if item["symbol"] == linted], [])
        clean = [
            "missing assertion > asserts through a helper of this file",
            "missing assertion > asserts through a helper of another file",
            "conditional assertion > asserts unconditionally",
            "exception handling > uses a matcher with a message check",
            "sleepy > yields to the event loop",
            "skipped > is skipped with a reason",
            "duplicate names > formats $amount",
            "empty > has a body",
            "printing > reports through the assertion",
            "redundant > compares with the expected value",
        ]
        self.assertEqual([item["symbol"] for item in result["findings"] if item["symbol"] in clean], [])

    def test_dart_parser_reads_records_patterns_and_test_doubles(self):
        result = audit(Repl(files={"test/session_test.dart": DART_SHAPES, "test/broken_test.dart": DART_BROKEN}))
        self.assertEqual(result["checked"], ["test/session_test.dart"])
        self.assertEqual([entry["file"] for entry in result["unchecked"]], ["test/broken_test.dart"])
        self.assertTrue(result["unchecked"][0]["reason"].startswith("cannot parse"))
        self.assertEqual(result["unresolved"], [])
        # The record factory, its two destructuring callers and the mock interactions are
        # read: one field is unused by one caller, and stubbing or verifying the mock is
        # neither a production call nor a missing assertion.
        self.assertEqual(keys(result), [["test/session_test.dart", 14, "general-fixture", "_build"]])
        self.assertEqual(
            result["findings"][0]["evidence"]["fields"],
            [
                {
                    "name": "calls",
                    "line": 16,
                    "tests_in_scope": 2,
                    "used_by": 1,
                    "unused_by": ["Session > restores tokens"],
                    "unused_by_count": 1,
                    "resolution": "source",
                }
            ],
        )

    def test_dart_unresolved_imports_are_reported_not_clean(self):
        # Without pub get the Dart server resolves no package import: it has no declaration
        # even for package:test, and would call every production callee "not production".
        files = ["test/eager_test.dart", "test/assertions_test.dart", "test/widget_test.dart"]
        result = audit(Repl(external=[]), files=files)
        self.assertNotIn("eager-test", smells(result))
        self.assertEqual(
            sorted(set((entry["file"], entry["smell"], entry["symbol"]) for entry in result["unresolved"])),
            [
                ("test/assertions_test.dart", "dependent-test", "(every test)"),
                ("test/assertions_test.dart", "eager-test", "(every test)"),
                ("test/assertions_test.dart", "lazy-test", "(every test)"),
                ("test/assertions_test.dart", "missing-assertion", "missing assertion > asserts through a helper of another file"),
                ("test/assertions_test.dart", "missing-assertion", "missing assertion > calls a helper that checks nothing"),
                ("test/eager_test.dart", "dependent-test", "(every test)"),
                ("test/eager_test.dart", "eager-test", "(every test)"),
                ("test/eager_test.dart", "lazy-test", "(every test)"),
            ],
        )
        self.assertTrue(all("pub get" in entry["reason"] for entry in result["unresolved"]))
        # What needs no language server is still reported.
        self.assertEqual(
            [item["symbol"] for item in result["findings"] if item["smell"] == "missing-assertion"],
            ["missing assertion > adds an item and checks nothing", "renders without checking anything"],
        )
        broken = audit(Repl(broken=True), files=["test/assertions_test.dart"])
        self.assertEqual(broken["lsp"]["failures"], ["RuntimeError: language server is not running"])
        self.assertEqual(
            sorted(set(entry["smell"] for entry in broken["unresolved"])), ["eager-test", "lazy-test", "missing-assertion"]
        )

    def test_oma_code_names_and_chooses_declarations(self):
        # name -> places as path, line and column; and what src/cart.ts declares, with its last line.
        declared = {
            "Cart": [("src/cart.ts", 2, 3), ("src/cart.ts", 1, 7)],
            "total": [("src/cart.ts", 7, 5)],
            "makeCart": [("node_modules/shop/index.d.ts", 1, 1), ("src/cart.ts", 6, 10)],
            "expect": [("/usr/lib/vitest.d.ts", 1, 1)],
            "missing": [],
            "untyped": [],
            "noName": [],
        }
        outline = [("Cart", "class", 1, 7, 4), ("Cart/constructor", "constructor", 2, 3, 2), ("makeCart", "function", 6, 10, 8)]
        unread = []
        asked = []

        class Program(tsa["OmaCode"]):
            MOST_PLACES = 3

            def read(self, path):
                return " ".join(declared)

            def _reply(self, question):
                asked.append(question)
                if question["operation"] == "symbols":
                    keys = ("name", "kind", "line", "column", "endLine")
                    symbols = [dict(zip(keys, symbol), startLine=symbol[2]) for symbol in outline]
                    if unread:
                        return {"status": "incomplete", "partial": symbols, "open": unread}
                    return {"status": "complete", "result": symbols}
                if question["places"][0]["path"].endswith(".py"):
                    return {"status": "refused", "reason": "notInstalled", "message": "ty is not installed"}
                names = [re.compile(r"\w+").match(self.read(""), place["column"] - 1).group() for place in question["places"]]
                return {
                    "status": "incomplete",
                    "partial": [[dict(zip(("path", "line", "column"), at)) for at in declared[name]] for name in names],
                    # Three reasons have the name of what they are about.
                    "open": [dict(place, why=name, message="nobody knows") for place, name in zip(question["places"], names) if not declared[name]],
                }

        code = Program("/shop", "oma-code")

        def ask(question, path, name):
            return question(path, 0, code.read(path).index(name), name)

        def known(path):
            return [ask(code.declaration, path, name) for name in declared if name not in ("missing", "untyped")]

        self.assertEqual(known("a.test.ts"), [None] * 5)
        self.assertEqual([ask(code.declaration, "a.test.ts", name) for name in ("missing", "untyped")], [None, None])
        with self.assertRaises(LookupError):
            code.declaration("a.test.ts", 0, 1, "Cart")
        ask(code.declaration, "test_a.py", "Cart")
        self.assertTrue(code.ask_missed())
        self.assertEqual([len(question["places"]) for question in asked if question["operation"] == "definitions"], [3, 3, 1, 1])
        self.assertEqual([question["path"] for question in asked if question["operation"] == "symbols"], ["src/cart.ts"])
        self.assertEqual(
            [found and (found["path"], found["name_path"], found["kind"], found["line"]) for found in known("a.test.ts")],
            [
                # The class, not the constructor that a call of it runs.
                ("src/cart.ts", "Cart", "Class", 0),
                # In the object that a function returns: no outline has it.
                ("src/cart.ts", "makeCart/total", "Variable", 6),
                # The source, not the package.
                ("src/cart.ts", "makeCart", "Function", 5),
                None,
                None,
            ],
        )
        self.assertEqual([ask(code.resolves_imports, "a.test.ts", name) for name in ("expect", "missing")], [True, False])
        self.assertEqual([code.has_symbol(name, "src/cart.ts") for name in ("Cart/constructor", "Cart/total")], [True, False])
        for question in (code.declaration, code.resolves_imports):
            with self.assertRaisesRegex(tsa["_Open"], r"nobody knows \(a\.test\.ts:1\)"):
                ask(question, "a.test.ts", "untyped")
        # A language without its compiler does not spoil the others.
        with self.assertRaisesRegex(RuntimeError, "ty is not installed"):
            ask(code.declaration, "test_a.py", "Cart")
        self.assertFalse(code.ask_missed())

        # A part of the file that nobody can read may declare what the rest does not.
        unread.append({"path": "src/cart.ts", "line": 9, "column": 1, "why": "syntax", "message": "unknown syntax"})
        code = Program("/shop", "oma-code")
        for name in ("Cart", "total"):
            ask(code.declaration, "a.test.ts", name)
        self.assertTrue(code.ask_missed())
        self.assertEqual(ask(code.declaration, "a.test.ts", "Cart")["name_path"], "Cart")
        self.assertTrue(code.has_symbol("Cart/constructor", "src/cart.ts"))
        with self.assertRaisesRegex(tsa["_Open"], r"unknown syntax \(src/cart\.ts:9\)"):
            ask(code.declaration, "a.test.ts", "total")
        with self.assertRaisesRegex(tsa["_Open"], "unknown syntax"):
            code.has_symbol("Cart/total", "src/cart.ts")

    def test_what_oma_code_leaves_open_is_unresolved(self):
        def told(path, **left_open):
            # A limit of two, so that the callables of these files are enough for a finding.
            result = audit(Repl(left_open=left_open), files=["./" + path], options={"eager_max_checked_calls": 2})
            self.assertEqual((result["checked"], result["lsp"]["failures"]), ([path], []))
            unresolved = [(entry["smell"], entry["symbol"].split(" > ")[-1], entry["reason"]) for entry in result["unresolved"]]
            return smells(result), unresolved

        def reason(path, line):
            return "nobody knows this (%s:%d)" % (path, line)

        eager, lazy = "tests/eager.test.ts", "tests/lazy.test.ts"
        # Two of the three callables are enough for this finding. And whatever is behind the only
        # call that the second test checks, it checks no more than one.
        self.assertEqual(told(eager, total="untyped"), (["eager-test"], []))
        self.assertEqual(
            told(eager, total="untyped", count="untyped"),
            ([], [("eager-test", "checks total, count and formatting at once", reason(eager, 8))]),
        )
        # The third test does something else, so nothing is lazy about it.
        self.assertEqual(
            told(lazy, formatPrice="missing"),
            ([], [("lazy-test", name, reason(lazy, 6)) for name in ("returns a string", "uses two decimals")]),
        )
        self.assertEqual(
            told("tests/dependent.test.ts", registry="missing"),
            (["dependent-test"], [("dependent-test", "finds the registered name :: registry", reason("tests/dependent.test.ts", 17))]),
        )
        self.assertEqual(
            told("tests/general-fixture.test.ts", backup="undecided"),
            (["general-fixture"], [("general-fixture", "beforeEach :: backup", reason("tests/general-fixture.test.ts", 9))]),
        )
        # Without the package of the test runner nothing in a Dart file can be known.
        found, unresolved = told("test/eager_test.dart", test="missing")
        self.assertEqual((found, [entry[1] for entry in unresolved]), ([], ["(every test)"] * 3))
        self.assertEqual(told("test/eager_test.dart", test="undecided"), (["eager-test"], []))

    def test_explains_smells_without_asking_a_provider(self):
        environment = dict(os.environ, OMA_CODE_BIN="/nowhere/oma-code")

        def run(*topics):
            return subprocess.run([sys.executable, str(MODULE), "--explain", *topics], env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE)

        done = run("eager-test", "limits")
        self.assertEqual((done.returncode, done.stderr), (0, b""))
        for expected in (b"## eager-test", b"Option eager_max_checked_calls = 3", b"## limits"):
            self.assertIn(expected, done.stdout)
        self.assertNotIn(b"## lazy-test", done.stdout)
        # Every smell that a result can name has its text.
        for smell in tsa["SMELLS"]:
            self.assertIn("## " + smell, tsa["explain"](smell))
        unknown = run("eager")
        self.assertEqual(unknown.returncode, 1)
        self.assertIn(b"no explanation of eager; topics: general-fixture", unknown.stderr)

    def test_runs_as_a_script_that_asks_oma_code(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            shop = home / "shop"
            # Git tells its hooks in the environment which repository they are about.
            environment = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
            environment["OMA_CODE_BIN"] = str(home / "oma-code")

            def run(*command, cwd=shop):
                return subprocess.run(command, cwd=cwd, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE)

            def write(path, text):
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(text.encode("utf-8"))

            write(home / "oma-code", PROGRAM)
            (home / "oma-code").chmod(0o755)
            write(shop / "src/prices.py", "def net(value):\n    return value\n\n\ndef gross(value):\n    return value\n")
            write(shop / "tests/test_old.py", "from src.prices import net\n\n\ndef test_net():\n    assert net(1) == 1\n")
            for command in ("init -q", "add .", "-c user.name=a -c user.email=a@example.invalid commit -q -m one"):
                self.assertEqual(run("git", *command.split()).stderr, b"")
            # Python counts these columns in bytes; the program counts characters, and not the mark in front.
            write(
                shop / "tests/test_prices.py",
                "\ufefffrom src.prices import gross, net\r\n\r\n\r\n"
                "def test_both():\r\n    assert '\uac12' == net('\uac12') and '\uac12' == gross('\uac12')\r\n",
            )

            done = run(sys.executable, str(MODULE), "--base", "HEAD", "--options", '{"eager_max_checked_calls": 1}', cwd=shop / "src")
            self.assertEqual((done.returncode, done.stderr), (0, b""))
            result = json.loads(done.stdout)
            self.assertEqual((result["mode"], result["checked"], result["unresolved"]), ("changed", ["tests/test_prices.py"], []))
            self.assertEqual(
                one(result, "eager-test", "tests/test_prices.py")["evidence"]["callables"],
                [{"callable": "src/prices.py::gross", "lines": [5]}, {"callable": "src/prices.py::net", "lines": [5]}],
            )
            # Both callees in one question, and one more for the names in the file that declares them.
            asked = [json.loads(line) for line in (home / "asked").read_text().splitlines()]
            self.assertEqual([question["operation"] for _arguments, question in asked], ["definitions", "symbols"])
            self.assertEqual(asked[0][0], ["ask", "--project", str(shop), "--timeout", "300"])

            environment["OMA_CODE_BIN"] = str(home / "gone")
            failed = run(sys.executable, str(MODULE))
            self.assertEqual((failed.returncode, failed.stdout), (1, b""))
            self.assertIn(b"cannot list the test files", failed.stderr)


unittest.main(argv=[sys.argv[0], "TestSmellAudit." + sys.argv[3]], verbosity=2)
`;

/** Runs one TestSmellAudit case with each provider; PASSED matches when it succeeded with all of them. */
function runRegression(name: string, providers = ["serena", "oma-code"]) {
  const results = providers.map((provider) => {
    const result = spawnSync(
      "python3",
      ["-c", regressionScript, skillsRoot, fixturePath, name, provider],
      {
        encoding: "utf8",
        env: { ...process.env, PYTHONDONTWRITEBYTECODE: "1" },
        timeout: 60_000,
        maxBuffer: 4 * 1024 * 1024,
      },
    );
    return {
      provider,
      error: result.error,
      status: result.status,
      output: result.stderr || result.stdout,
    };
  });
  return results.find((result) => result.status !== 0) ?? results[0];
}
const PASSED = { error: undefined, status: 0 };

// POSIX-only, like the other skill recipe helpers: Windows runners do not
// guarantee a `python3` on PATH. The module itself is platform-neutral.
describe("oma-qa test-smell audit", {
  skip: process.platform === "win32",
}, () => {
  it("reports every offending fixture case and no clean one, for Vitest, pytest and Dart", () => {
    expect(
      runRegression("test_reports_every_offending_case_and_no_clean_case"),
    ).toMatchObject(PASSED);
  });

  it("backs each finding with declarations, lines and test names", () => {
    expect(
      runRegression("test_evidence_names_declarations_lines_and_tests"),
    ).toMatchObject(PASSED);
  });

  it("audits only the test files changed against a base ref", () => {
    expect(
      runRegression("test_changed_mode_audits_only_changed_test_files"),
    ).toMatchObject(PASSED);
  });

  it("accepts an explicit file list below a project sub-directory", () => {
    expect(runRegression("test_explicit_files_and_root_prefix")).toMatchObject(
      PASSED,
    );
  });

  it("lets thresholds define each smell", () => {
    expect(runRegression("test_thresholds_define_what_counts")).toMatchObject(
      PASSED,
    );
  });

  it("leaves three checked functions, 60 lines and a mostly used setup alone by default", () => {
    expect(
      runRegression("test_default_limits_leave_ordinary_tests_alone"),
    ).toMatchObject(PASSED);
  });

  it("offers no option or comment that suppresses a finding", () => {
    expect(runRegression("test_findings_cannot_be_suppressed")).toMatchObject(
      PASSED,
    );
  });

  it("lists candidates left over by the language-server budget as unresolved", () => {
    expect(
      runRegression("test_language_server_budget_is_reported_not_dropped"),
    ).toMatchObject(PASSED);
  });

  it("reports a failing language server as unresolved instead of clean", () => {
    expect(
      runRegression("test_language_server_failure_is_unresolved_not_clean"),
    ).toMatchObject(PASSED);
  });

  it("reports the seven shared smells for Dart tests with declarations and lines", () => {
    expect(
      runRegression("test_dart_reports_the_shared_smells_with_evidence"),
    ).toMatchObject(PASSED);
  });

  it("reports for Dart the test smells that no Dart lint reports", () => {
    expect(
      runRegression("test_dart_reports_what_no_dart_lint_reports"),
    ).toMatchObject(PASSED);
  });

  it("leaves print and try/fail/catch in Dart tests to the lints that report them", () => {
    expect(
      runRegression("test_dart_leaves_to_the_lint_what_the_lint_reports"),
    ).toMatchObject(PASSED);
  });

  it("reads Dart records, destructuring patterns and mocktail doubles", () => {
    expect(
      runRegression("test_dart_parser_reads_records_patterns_and_test_doubles"),
    ).toMatchObject(PASSED);
  });

  it("reports unresolved Dart package imports instead of a clean file", () => {
    expect(
      runRegression("test_dart_unresolved_imports_are_reported_not_clean"),
    ).toMatchObject(PASSED);
  });

  it("names what oma-code declares, also inside of functions, and takes a source before a package", () => {
    expect(
      runRegression("test_oma_code_names_and_chooses_declarations", [
        "oma-code",
      ]),
    ).toMatchObject(PASSED);
  });

  it("reports what oma-code leaves open as unresolved, where it can change the result", () => {
    expect(
      runRegression("test_what_oma_code_leaves_open_is_unresolved", [
        "oma-code",
      ]),
    ).toMatchObject(PASSED);
  });

  it("explains each smell on request, without a code provider", () => {
    expect(
      runRegression("test_explains_smells_without_asking_a_provider", [
        "oma-code",
      ]),
    ).toMatchObject(PASSED);
  });

  it("runs as a script that asks oma-code about all callees in one go", () => {
    expect(
      runRegression("test_runs_as_a_script_that_asks_oma_code", ["oma-code"]),
    ).toMatchObject(PASSED);
  });
});
