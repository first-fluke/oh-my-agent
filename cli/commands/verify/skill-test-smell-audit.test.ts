import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const skillsRoot = fileURLToPath(new URL("../../../skills/", import.meta.url));
const fixturePath = fileURLToPath(
  new URL("./fixtures/test-smell-audit.json", import.meta.url),
);

// Runs the shipped oma-qa test-smell audit against a fixture project with the
// Serena REPL facades replaced by doubles. The doubles replay the answers the
// language servers (TypeScript, Python, Dart) gave for the same files (recorded
// from live serena_repl runs), so no Serena, language server or Git is needed.
const regressionScript = String.raw`import copy
import fnmatch
import json
from pathlib import Path
import re
import sys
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


class Repl:
    def __init__(self, files=None, git=(), broken=False, external=None):
        files = copy.deepcopy(FIXTURE["files"]) if files is None else files
        self.fs = Fs(files)
        self.lsp = Lsp(files, broken, external)
        self.shell = Shell(git)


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
                "verbose_max_lines": 31,
                "overcommented_max_density": 0.6,
                "snapshot_max_lines": 100,
                "snapshot_max_depth": 10,
                "eager_max_checked_calls": 3,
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
        self.assertEqual(loose["options"]["verbose_max_lines"], 31)
        strict = audit(Repl(), files=["tests/eager.test.ts"], options={"eager_count_unasserted_calls": True})
        self.assertEqual(
            [item["symbol"] for item in strict["findings"]],
            ["eager > checks total, count and formatting at once", "eager > checks the total only"],
        )
        tight = audit(Repl(), files=["tests/test_overcommented.py"], options={"overcommented_min_comment_lines": 1, "overcommented_max_density": 0.2})
        self.assertEqual(
            [item["symbol"] for item in tight["findings"]],
            ["test_explains_every_step", "test_states_only_the_surprising_part"],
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
        # local to main() or to a group is not, and is read from source.
        self.assertEqual(
            dict((symbol, (field["name"], field["resolution"])) for symbol, field in fixtures.items()),
            {
                "top-level fixture offending > setUp": ("spareCart", "lsp"),
                "general fixture offending > setUp": ("backup", "source"),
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
                "seen": ({"file": "test/dependent_test.dart", "line": 7}, "source"),
            },
        )
        snapshots = [item["evidence"] for item in result["findings"] if item["smell"] == "complex-snapshot"]
        self.assertEqual(
            [(evidence["snapshot"], evidence["lines"], evidence["depth"]) for evidence in snapshots],
            [("inline", 54, 1), ("inline", 11, 6), ("file", 60, 0)],
        )
        self.assertEqual(snapshots[2]["snapshot_file"], "test/goldens/report.txt")
        # The 52 entries of the expected map are data, not code lines of the test.
        self.assertEqual(
            [item["symbol"] for item in result["findings"] if item["smell"] == "verbose-test"],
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
});
