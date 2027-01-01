import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const skillsRoot = fileURLToPath(
  new URL("../../../../skills/", import.meta.url),
);
const fixturePath = fileURLToPath(
  new URL("./fixtures/test-smell-audit.json", import.meta.url),
);

// Runs the shipped oma-qa test-smell audit against a fixture project. A double
// stands in for the program `oma-code`. It replays the answers that language
// servers (TypeScript, Python, Dart) gave for these files, so neither the program
// nor a compiler is needed.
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


class OmaCode(tsa["OmaCode"]):
    """The program for one project, with the recorded answers."""

    def __init__(self, files=None, git=(), broken=False, external=None, left_open=None):
        super().__init__("/project", "oma-code")
        self.files = copy.deepcopy(FIXTURE["files"]) if files is None else files
        self.git = git
        self.broken = broken
        self.external = FIXTURE["external"] if external is None else external
        self.left_open = left_open or {}  # name, or "*" for the whole file -> why nobody knows what it means
        self.asked = []
        self.commands = []
        # The recorded paths do not have the folder in which one case puts the project.
        self.folder = "app/" if "app/src/cart.ts" in self.files else ""

    def read(self, path):
        if path not in self.files:
            raise FileNotFoundError(path)
        return self.files[path]

    def run(self, command, root):
        self.commands.append(command)
        for prefix, output in self.git:
            if command.startswith(prefix):
                return 0, output, ""
        return 1, "", "unexpected command"

    def _reply(self, question):
        self.asked.append(question["operation"])
        left_open = []
        if question["operation"] == "files":
            found = [path for path in self.files if any(fnmatch.fnmatch(path.rsplit("/", 1)[-1], glob) for glob in question["globs"])]
        elif self.broken:
            return {"status": "refused", "reason": "engineFailed", "message": "language server is not running"}
        elif question["operation"] == "symbols":
            found = self.outline(question["path"])
        elif "*" in self.left_open:
            found = [[] for _place in question["places"]]
            left_open = [{"path": question["places"][0]["path"], "why": self.left_open["*"], "message": "nobody knows this"}]
        else:
            places = [(place, self.why(**place)) for place in question["places"]]
            found = [[] if why else self.definition(**place) for place, why in places]
            left_open = [dict(place, why=why, message="nobody knows this") for place, why in places if why]
        if left_open:
            return {"status": "incomplete", "partial": found, "open": left_open, "omitted": 0}
        return {"status": "complete", "result": found}

    def why(self, path, line, column):
        text = self.read(path).split("\n")[line - 1]
        receivers = tuple(rule["receiver"] + "." for rule in FIXTURE["untyped"] if rule["path"] == path)
        if text[: column - 1].endswith(receivers):
            return "untyped"
        if text[: column - 1].count('"') % 2:
            return "text"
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
        name = re.match(r"\w+", self.read(path).split("\n")[line - 1][column - 1 :]).group()
        language = {"py": "py", "dart": "dart"}.get(path.rsplit(".", 1)[-1], "ts")
        if language == "dart" and name in self.external:
            return [{"path": "/pub-cache/frontend.dart", "line": 1, "column": 1}]
        if name not in FIXTURE["declarations"][language]:
            return []
        where, _name_path, _kind, line = FIXTURE["declarations"][language][name]
        return [self.place(path if where == "@self" else self.folder + where, line, name)]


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
        result = audit(OmaCode())
        self.assertEqual(keys(result), FIXTURE["expected"])
        self.assertEqual(result["mode"], "full")
        self.assertEqual(result["unresolved"], [])
        self.assertEqual([entry["file"] for entry in result["unchecked"]], ["tests/broken.test.ts"])
        self.assertTrue(result["unchecked"][0]["reason"].startswith("cannot parse"))
        self.assertEqual(result["summary"]["findings"], len(FIXTURE["expected"]))
        self.assertEqual(sorted(result["summary"]["by_smell"]), sorted(tsa["SMELLS"]))
        self.assertTrue(all(count > 0 for count in result["summary"]["by_smell"].values()))
        self.assertEqual(json.loads(tsa["audit_json"](OmaCode()))["findings"], result["findings"])

    def test_evidence_names_declarations_lines_and_tests(self):
        result = audit(OmaCode())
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
        code = OmaCode(git=git)
        result = audit(code, base="origin/main")
        self.assertEqual(result["mode"], "changed")
        self.assertEqual(result["checked"], ["tests/eager.test.ts", "tests/test_lazy.py"])
        self.assertEqual(smells(result), ["eager-test", "lazy-test"])
        self.assertIn("abc123", code.commands[1])
        refused = OmaCode(git=git)
        with self.assertRaises(AuditError):
            audit(refused, base="origin/main; touch pwned")
        self.assertEqual(refused.commands, [])
        with self.assertRaises(AuditError):
            audit(OmaCode(), base="origin/main", files=["tests/eager.test.ts"])

    def test_explicit_files_and_root_prefix(self):
        files = dict(("app/" + path, text) for path, text in FIXTURE["files"].items())
        result = audit(OmaCode(files=files), files=["tests/verbose.test.ts", "README.md", "tests/missing.test.ts"], root="app")
        self.assertEqual(result["checked"], ["app/tests/verbose.test.ts"])
        self.assertEqual(
            sorted(entry["file"] for entry in result["unchecked"]),
            ["app/README.md", "app/tests/missing.test.ts"],
        )
        self.assertEqual(keys(result), [["app/tests/verbose.test.ts", 5, "verbose-test", "verbose > adds many items one by one"]])

    def test_thresholds_define_what_counts(self):
        loose = audit(
            OmaCode(),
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
        short = audit(OmaCode(), options={"verbose_max_lines": 30})
        self.assertEqual(
            sorted(item["file"] for item in short["findings"] if item["smell"] == "verbose-test"),
            ["test/verbose_test.dart", "tests/test_verbose.py", "tests/verbose.test.ts"],
        )
        strict = audit(
            OmaCode(), files=["tests/eager.test.ts"], options={"eager_count_unasserted_calls": True, "eager_max_checked_calls": 1}
        )
        self.assertEqual(
            [item["symbol"] for item in strict["findings"]],
            ["eager > checks total, count and formatting at once", "eager > checks the total only"],
        )
        tight = audit(OmaCode(), files=["tests/test_overcommented.py"], options={"overcommented_min_comment_lines": 1, "overcommented_max_density": 0.2})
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
            result = audit(OmaCode(files=files), files=paths, options=options)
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
                audit(OmaCode(), options=options)
        files = copy.deepcopy(FIXTURE["files"])
        marker = "  it(\"adds many items one by one\", () => {"
        self.assertIn(marker, files["tests/verbose.test.ts"])
        files["tests/verbose.test.ts"] = files["tests/verbose.test.ts"].replace(
            marker, "  // test-smell: ignore[verbose-test] long on purpose\n" + marker
        )
        result = audit(OmaCode(files=files), files=["tests/verbose.test.ts"])
        self.assertEqual(smells(result), ["verbose-test"])

    def test_question_budget_is_reported_not_dropped(self):
        code = OmaCode()
        result = audit(code, options={"max_questions": 0})
        self.assertEqual(code.asked, ["files"])
        self.assertEqual(result["lsp"], {"calls": 0, "limit": 0, "failures": []})
        self.assertNotIn("eager-test", smells(result))
        self.assertNotIn("lazy-test", smells(result))
        unresolved = set(entry["smell"] for entry in result["unresolved"])
        self.assertEqual(unresolved, {"eager-test", "lazy-test", "dependent-test", "general-fixture", "missing-assertion"})
        self.assertTrue(all("max_questions=0" in entry["reason"] for entry in result["unresolved"]))
        self.assertIn("verbose-test", smells(result))

    def test_language_server_failure_is_unresolved_not_clean(self):
        result = audit(OmaCode(broken=True), files=["tests/eager.test.ts", "tests/test_lazy.py"])
        self.assertEqual(result["findings"], [])
        self.assertEqual(result["lsp"]["failures"], ["RuntimeError: language server is not running"])
        self.assertEqual(
            sorted(set(entry["file"] for entry in result["unresolved"])),
            ["tests/eager.test.ts", "tests/test_lazy.py"],
        )

    def test_dart_reports_the_shared_smells_with_evidence(self):
        result = audit(OmaCode(), files=DART_FILES)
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
        self.assertEqual(
            dict((symbol, (field["name"], field["resolution"])) for symbol, field in fixtures.items()),
            {
                "top-level fixture offending > setUp": ("spareCart", "lsp"),
                # Local to main(), and known as well.
                "general fixture offending > setUp": ("backup", "lsp"),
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
                "seen": ({"file": "test/dependent_test.dart", "line": 7}, "lsp"),
            },
        )
        snapshots = [item["evidence"] for item in result["findings"] if item["smell"] == "complex-snapshot"]
        self.assertEqual(
            [(evidence["snapshot"], evidence["lines"], evidence["depth"]) for evidence in snapshots],
            [("inline", 54, 1), ("inline", 11, 6), ("file", 60, 0)],
        )
        self.assertEqual(snapshots[2]["snapshot_file"], "test/goldens/report.txt")
        # The 52 entries of the expected map are data, not code lines of the test.
        short = audit(OmaCode(), files=DART_FILES, options={"verbose_max_lines": 30})
        self.assertEqual(
            [item["symbol"] for item in short["findings"] if item["smell"] == "verbose-test"],
            ["verbose > adds many items one by one"],
        )

    def test_dart_reports_what_no_dart_lint_reports(self):
        result = audit(OmaCode(), files=["test/assertions_test.dart", "test/skipped_file_test.dart", "test/widget_test.dart"])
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
        result = audit(OmaCode(files=files), files=["test/assertions_test.dart"])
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
        result = audit(OmaCode(files={"test/session_test.dart": DART_SHAPES, "test/broken_test.dart": DART_BROKEN}))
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
        result = audit(OmaCode(external=[]), files=files)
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
        broken = audit(OmaCode(broken=True), files=["test/assertions_test.dart"])
        self.assertEqual(broken["lsp"]["failures"], ["RuntimeError: language server is not running"])
        self.assertEqual(
            sorted(set(entry["smell"] for entry in broken["unresolved"])), ["eager-test", "lazy-test", "missing-assertion"]
        )

    def test_oma_code_names_and_chooses_declarations(self):
        source = [
            "class Cart {",
            "  constructor() {}",
            "  @logged save() {}",
            "}",
            "",
            "function makeCart() {",
            "  return { total() {} };",
            "}",
            "function logged() {",
            "  return function wrapper() {};",
            "}",
        ]
        outline = [
            ("Cart", "class", 1, 7, 4),
            ("Cart/constructor", "constructor", 2, 3, 2),
            ("Cart/save", "method", 3, 11, 3),
            ("makeCart", "function", 6, 10, 8),
            ("logged", "function", 9, 10, 11),
        ]
        # name -> places as path, line and column.
        declared = {
            "Cart": [("src/cart.ts", 2, 3), ("src/cart.ts", 1, 7)],
            "total": [("src/cart.ts", 7, 12)],
            "makeCart": [("node_modules/shop/index.d.ts", 1, 1), ("src/cart.ts", 6, 10)],
            "save": [("src/cart.ts", 10, 19), ("src/cart.ts", 3, 11)],
            "logger": [("src/cart.ts", 10, 19)],
            "shop": [("src/cart.ts", 1, 1)],
            "expect": [("/usr/lib/vitest.d.ts", 1, 1)],
            "missing": [("a.test.ts", 1, 1)],
            "untyped": [],
            "noName": [],
        }
        unread = []
        asked = []

        class Program(tsa["OmaCode"]):
            MOST_PLACES = 3

            def read(self, path):
                return "\n".join(source) if path == "src/cart.ts" else " ".join(declared)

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
                # Three reasons have the name of what they are about.
                reasons = [(place, name) for place, name in zip(question["places"], names) if name in ("missing", "untyped", "noName")]
                return {
                    "status": "incomplete",
                    "partial": [[dict(zip(("path", "line", "column"), at)) for at in declared[name]] for name in names],
                    "open": [dict(place, why=name, message="nobody knows") for place, name in reasons],
                }

        code = Program("/shop", "oma-code")

        def ask(question, path, name):
            return question(path, 0, code.read(path).index(name), name)

        def known(path):
            return [ask(code.declaration, path, name) for name in declared if name not in ("missing", "untyped")]

        self.assertEqual(known("a.test.ts"), [None] * 8)
        self.assertEqual([ask(code.declaration, "a.test.ts", name) for name in ("missing", "untyped")], [None, None])
        with self.assertRaises(LookupError):
            code.declaration("a.test.ts", 0, 1, "Cart")
        ask(code.declaration, "test_a.py", "Cart")
        self.assertTrue(code.ask_missed())
        self.assertEqual([len(question["places"]) for question in asked if question["operation"] == "definitions"], [3, 3, 3, 1, 1])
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
                # The method, not what its decorator returns. That has the name which stands there.
                ("src/cart.ts", "Cart/save", "Method", 2),
                ("src/cart.ts", "logged/wrapper", "Variable", 9),
                ("src/cart.ts", "shop", "Module", 0),
                None,
                None,
            ],
        )
        # Two objects in one function can both have a member of this name.
        production = tsa["_Context"](code, tsa["_options"]({})).production
        self.assertEqual(
            [production(ask(code.declaration, "a.test.ts", name)) for name in ("total", "makeCart")],
            ["src/cart.ts::makeCart/total:7:12", "src/cart.ts::makeCart"],
        )
        self.assertEqual([ask(code.resolves_imports, "a.test.ts", name) for name in ("expect", "missing")], [True, False])
        self.assertEqual([code.has_symbol(name, "src/cart.ts") for name in ("Cart/constructor", "Cart/total")], [True, False])
        # For what is not installed the program names the line that imports it, which declares nothing.
        for question, name in ((code.declaration, "untyped"), (code.declaration, "missing"), (code.resolves_imports, "untyped")):
            with self.assertRaisesRegex(tsa["_Open"], r"nobody knows \(a\.test\.ts:1\)"):
                ask(question, "a.test.ts", name)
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
            result = audit(OmaCode(left_open=left_open), files=["./" + path], options={"eager_max_checked_calls": 2})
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
            told(eager, total="untyped", count="untyped", formatPrice="untyped"),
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
        # Nobody can read the whole file. The second test checks no more than one callable, whatever that is.
        nowhere = "nobody knows this (%s)" % eager
        self.assertEqual(told(eager, **{"*": "unread"}), ([], [("eager-test", "checks total, count and formatting at once", nowhere)]))
        # Without the package of the test runner nothing in a Dart file can be known.
        found, unresolved = told("test/eager_test.dart", test="missing")
        self.assertEqual((found, [entry[1] for entry in unresolved]), ([], ["(every test)"] * 3))
        self.assertEqual(told("test/eager_test.dart", test="undecided"), (["eager-test"], []))
        # All calls of a name that nobody knows are asked for together, however many there are.
        code = OmaCode(left_open={"formatPrice": "untyped"})
        audit(code, files=[lazy])
        self.assertEqual(code.asked.count("definitions"), 2)

    def test_what_is_certain_although_a_callable_is_unknown(self):
        def eager(path, *lines, **left_open):
            indent = "  " if path.endswith(".ts") else "    "
            head = {
                "a.test.ts": 'import { expect, it } from "vitest";\nimport { buildReport, formatPrice } from "../src/cart";\nit("a", () => {',
                "test_a.py": "from src.cartpy import Cart, format_price\n\ndef test_a():",
            }[path]
            text = "\n".join([head, *(indent + line for line in lines), *(["});"] if path.endswith(".ts") else [])]) + "\n"
            code = OmaCode(files=dict(FIXTURE["files"], **{path: text}), left_open=left_open)
            result = audit(code, files=[path], options={"eager_max_checked_calls": 1})
            self.assertEqual(result["checked"], [path])
            return [(item["message"], item["evidence"]) for item in result["findings"]], [entry["reason"] for entry in result["unresolved"]]

        price, rows = "expect(formatPrice(2)).toBe('$2.00');", "expect(buildReport(2).rows()).toEqual([]);"
        reason = "nobody knows this (a.test.ts:5)"
        # Either rows is production code, or buildReport is what the test checks.
        found, unresolved = eager("a.test.ts", price, rows, rows="untyped")
        self.assertEqual(unresolved, [])
        self.assertEqual(
            found,
            [
                (
                    "test checks 2 distinct production callables (limit 1)",
                    {
                        "callables": [{"callable": "rows", "lines": [5]}, {"callable": "src/cart.ts::formatPrice", "lines": [4]}],
                        "limit": 1,
                        "counted": "asserted production calls",
                        "open": [reason],
                    },
                )
            ],
        )
        self.assertEqual(eager("a.test.ts", rows, rows="untyped"), ([], []))
        # Two are certain, and the third may be another one.
        found, unresolved = eager("a.test.ts", price, rows, "expect(report.size()).toBe(1);", "expect(buildReport(1)).toEqual([]);", rows="untyped")
        self.assertEqual([message for message, _evidence in found], ["test checks at least 2 distinct production callables (limit 1)"])
        # Two unknown ones of the same name may be the same one.
        both = ("expect(buildReport(1).rows()).toEqual([]);", "expect(formatPrice(2).rows()).toEqual([]);")
        self.assertEqual(eager("a.test.ts", *both, rows="untyped"), ([], ["nobody knows this (a.test.ts:4)"]))
        # What a mock is asked for is never production code.
        mocked = ("assert Cart().total() == 2", "format_price.assert_called_once_with(2)")
        self.assertEqual(eager("test_a.py", *mocked, assert_called_once_with="untyped"), ([], []))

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

/** Runs one TestSmellAudit case; PASSED matches when it succeeded. */
function runRegression(name: string) {
  const result = spawnSync(
    "python3",
    ["-c", regressionScript, skillsRoot, fixturePath, name],
    {
      encoding: "utf8",
      env: { ...process.env, PYTHONDONTWRITEBYTECODE: "1" },
      timeout: 60_000,
      maxBuffer: 4 * 1024 * 1024,
    },
  );
  return {
    error: result.error,
    status: result.status,
    output: result.stderr || result.stdout,
  };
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

  it("lists candidates left over by the budget of questions as unresolved", () => {
    expect(
      runRegression("test_question_budget_is_reported_not_dropped"),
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
      runRegression("test_oma_code_names_and_chooses_declarations"),
    ).toMatchObject(PASSED);
  });

  it("reports what oma-code leaves open as unresolved, where it can change the result", () => {
    expect(
      runRegression("test_what_oma_code_leaves_open_is_unresolved"),
    ).toMatchObject(PASSED);
  });

  it("decides a test with an unknown callable where every case gives the same result", () => {
    expect(
      runRegression("test_what_is_certain_although_a_callable_is_unknown"),
    ).toMatchObject(PASSED);
  });

  it("explains each smell on request, without a code provider", () => {
    expect(
      runRegression("test_explains_smells_without_asking_a_provider"),
    ).toMatchObject(PASSED);
  });

  it("runs as a script that asks oma-code about all callees in one go", () => {
    expect(
      runRegression("test_runs_as_a_script_that_asks_oma_code"),
    ).toMatchObject(PASSED);
  });
});
