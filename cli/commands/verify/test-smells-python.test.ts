import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { analyzePythonTests, pythonCommands } from "./test-smells-python.js";

describe("python interpreter selection", () => {
  it("prefers uv without a project, then python3, then python", () => {
    expect(pythonCommands(() => true)).toEqual([
      ["uv", "run", "--no-project", "python"],
      ["python3"],
      ["python"],
    ]);
    expect(pythonCommands((name) => name === "python3")).toEqual([["python3"]]);
    expect(pythonCommands(() => false)).toEqual([]);
  });

  it("leaves every file unchecked when no interpreter is available", () => {
    const scan = analyzePythonTests("/nonexistent", ["tests/test_a.py"], []);
    expect(scan.checked).toEqual([]);
    expect(scan.findings).toEqual([]);
    expect(scan.unchecked).toEqual([
      {
        path: "tests/test_a.py",
        reason: "no Python interpreter (uv or python3) on PATH",
      },
    ]);
  });

  it("leaves files unchecked when the interpreter cannot run the analyzer", () => {
    const scan = analyzePythonTests(
      tmpdir(),
      ["tests/test_a.py"],
      [["oma-no-such-python-interpreter"]],
    );
    expect(scan.unchecked).toEqual([
      { path: "tests/test_a.py", reason: "Python analyzer did not run" },
    ]);
  });
});

// The analyzer itself needs an interpreter; CI images and dev machines have
// one, and a host without any reports the files as unchecked instead.
describe.skipIf(pythonCommands().length === 0)(
  "python test-smell rules",
  () => {
    let workspace: string;

    beforeEach(() => {
      workspace = mkdtempSync(join(tmpdir(), "oma-test-smells-py-"));
    });

    afterEach(() => {
      rmSync(workspace, { recursive: true, force: true });
    });

    function write(path: string, lines: string[]): void {
      const file = join(workspace, path);
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, `${lines.join("\n")}\n`);
    }

    const samplePath = "tests/test_sample.py";

    function scan(lines: string[]) {
      write(samplePath, lines);
      const result = analyzePythonTests(workspace, [samplePath]);
      return {
        checked: result.checked,
        unchecked: result.unchecked,
        findings: result.findings.map(
          (finding) => `${finding.line}:${finding.code}:${finding.test}`,
        ),
      };
    }

    // The sample file must parse and be checked; only the findings vary per test.
    function scanned(findings: string[]) {
      return { checked: [samplePath], unchecked: [], findings };
    }

    it("TS001 reports a test without any assertion", () => {
      expect(
        scan([
          "def test_runs():",
          "    run()",
          "",
          "class ServiceTests(unittest.TestCase):",
          "    def test_method(self):",
          "        run()",
          "",
          "class Helper:",
          "    def test_not_collected(self):",
          "        run()",
        ]),
      ).toEqual(
        scanned(["1:TS001:test_runs", "5:TS001:ServiceTests.test_method"]),
      );
    });

    it("TS001 accepts assertions in every supported form", () => {
      expect(
        scan([
          "def test_assert():",
          "    assert run() == 1",
          "",
          "def test_raises():",
          "    with pytest.raises(ValueError):",
          "        run()",
          "",
          "def test_mock():",
          "    mock = MagicMock()",
          "    run(mock)",
          "    mock.assert_called_once()",
          "",
          "def test_fail_guard():",
          "    if run() is None:",
          "        pytest.fail('no result')",
          "    assert state()",
          "",
          "class ServiceTests(unittest.TestCase):",
          "    def test_method(self):",
          "        self.assertEqual(run(), 1)",
        ]),
      ).toEqual(scanned([]));
    });

    it("TS001 accepts a smoke test named, documented or commented as one", () => {
      expect(
        scan([
          "def test_smoke_boot():",
          "    run()",
          "",
          "def test_empty_list():",
          '    """Must not raise for an empty list."""',
          "    run([])",
          "",
          "def test_commented():",
          "    run()  # no exception expected",
        ]),
      ).toEqual(scanned([]));
    });

    it("TS001 follows asserting helpers, local and imported", () => {
      write("tests/helpers.py", [
        "def assert_ok(value):",
        "    assert value.ok",
        "",
        "def build(value):",
        "    return value",
      ]);
      expect(
        scan([
          "from tests.helpers import assert_ok, build",
          "from .helpers import assert_ok as relative_ok",
          "",
          "def _check(value):",
          "    assert value",
          "",
          "def test_local():",
          "    _check(run())",
          "",
          "def test_imported():",
          "    assert_ok(run())",
          "",
          "def test_relative():",
          "    relative_ok(run())",
          "",
          "def test_plain_function():",
          "    build(run())",
        ]),
      ).toEqual(scanned(["16:TS001:test_plain_function"]));
    });

    it("TS002 reports assertions that only run inside a branch or loop", () => {
      expect(
        scan([
          "def test_loop(items):",
          "    for item in items:",
          "        assert item.ok",
          "",
          "def test_branch(result):",
          "    if result:",
          "        assert result.ok",
          "",
          "def test_literal_loop():",
          "    for value in [1, 2]:",
          "        assert run(value)",
          "",
          "def test_both_branches(flag):",
          "    if flag:",
          "        assert run()",
          "    else:",
          "        assert not run()",
          "",
          "def test_guarded(items):",
          "    assert items",
          "    for item in items:",
          "        assert item.ok",
        ]),
      ).toEqual(scanned(["1:TS002:test_loop", "5:TS002:test_branch"]));
    });

    it("TS003 reports a swallowed exception", () => {
      expect(
        scan([
          "def test_swallowed():",
          "    try:",
          "        run()",
          "    except ValueError:",
          "        pass",
          "    assert state()",
          "",
          "def test_suppress():",
          "    with contextlib.suppress(ValueError):",
          "        run()",
          "    assert state()",
          "",
          "def test_expected_raise():",
          "    try:",
          "        run()",
          "        pytest.fail('should raise')",
          "    except ValueError:",
          "        pass",
          "",
          "def test_recorded():",
          "    caught = None",
          "    try:",
          "        run()",
          "    except ValueError as exc:",
          "        caught = exc",
          "    assert caught is not None",
        ]),
      ).toEqual(scanned(["4:TS003:test_swallowed", "9:TS003:test_suppress"]));
    });

    it("TS004 reports tests that never run or cannot fail", () => {
      expect(
        scan([
          "@pytest.mark.skip(reason='later')",
          "def test_skipped():",
          "    assert run()",
          "",
          "@pytest.mark.skipif(True, reason='x')",
          "def test_skipif_constant():",
          "    assert run()",
          "",
          "@pytest.mark.xfail",
          "def test_xfail():",
          "    assert run()",
          "",
          "@pytest.mark.skipif(sys.platform == 'win32', reason='posix')",
          "def test_conditional_skip():",
          "    assert run()",
          "",
          "@pytest.mark.xfail(strict=True)",
          "def test_strict_xfail():",
          "    assert run()",
          "",
          "class ServiceTests(unittest.TestCase):",
          "    @unittest.skip('later')",
          "    def test_method(self):",
          "        self.assertTrue(run())",
        ]),
      ).toEqual(
        scanned([
          "1:TS004:test_skipped",
          "5:TS004:test_skipif_constant",
          "9:TS004:test_xfail",
          "22:TS004:ServiceTests.test_method",
        ]),
      );
    });

    it("TS004 accepts a bare xfail when the project makes xfail strict", () => {
      write("pyproject.toml", [
        "[tool.pytest.ini_options]",
        "xfail_strict = true",
      ]);
      expect(
        scan(["@pytest.mark.xfail", "def test_xfail():", "    assert run()"]),
      ).toEqual(scanned([]));
    });

    it("TS005 reports assertions no production value reaches", () => {
      expect(
        scan([
          "def test_literal():",
          "    expected = 3",
          "    assert expected == 3",
          "",
          "def test_mock_echo():",
          "    mock = MagicMock()",
          "    mock.return_value = 5",
          "    assert mock() == 5",
          "",
          "def test_self_compare():",
          "    value = run()",
          "    assert value == value",
          "",
          "def test_constant():",
          "    assert True",
          "",
          "def test_real_value():",
          "    expected = 3",
          "    assert run() == expected",
          "",
          "def test_mock_was_called():",
          "    mock = MagicMock()",
          "    run(mock)",
          "    assert mock.call_count == 1",
        ]),
      ).toEqual(
        scanned([
          "3:TS005:test_literal",
          "8:TS005:test_mock_echo",
          "12:TS005:test_self_compare",
          "15:TS005:test_constant",
        ]),
      );
    });

    it("honors an ignore pragma on the reported line or the def line", () => {
      expect(
        scan([
          "def test_inline():",
          "    assert 1 == 1  # test-smell: ignore[TS005] interpreter sanity",
          "",
          "def test_header():  # test-smell: ignore[TS001] exercised by the harness",
          "    run()",
          "",
          "def test_other_code():  # test-smell: ignore[TS002] wrong code",
          "    run()",
        ]),
      ).toEqual(scanned(["7:TS001:test_other_code"]));
    });

    it("reports an unparsable file as unchecked and keeps checking the rest", () => {
      write("tests/test_broken.py", ["def test_broken(:"]);
      write("tests/test_ok.py", ["def test_ok():", "    run()"]);
      const result = analyzePythonTests(workspace, [
        "tests/test_broken.py",
        "tests/test_ok.py",
      ]);
      expect(result.checked).toEqual(["tests/test_ok.py"]);
      expect(result.unchecked.map((file) => file.path)).toEqual([
        "tests/test_broken.py",
      ]);
      expect(result.unchecked[0]?.reason).toContain("cannot parse");
      expect(result.findings.map((finding) => finding.code)).toEqual(["TS001"]);
    });

    it("never imports modules from the analyzed workspace", () => {
      // A workspace file named like a standard-library module must not shadow it.
      write("ast.py", ["raise SystemExit('workspace code was executed')"]);
      write("json.py", ["raise SystemExit('workspace code was executed')"]);
      expect(scan(["def test_runs():", "    run()"])).toEqual(
        scanned(["1:TS001:test_runs"]),
      );
    });
  },
);
