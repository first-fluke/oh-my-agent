import { execFileSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { collectVerifyReport } from "./report.js";
import {
  changedTestFiles,
  checkTestSmells,
  scanTestSmells,
  testFileLanguage,
} from "./test-smells.js";
import { pythonCommands } from "./test-smells-python.js";

const CLEAN = 'it("adds", () => {\n  expect(add(1, 2)).toBe(3);\n});\n';
const SMELLY = 'it("adds", () => {\n  add(1, 2);\n});\n';

describe("test file classification", () => {
  it.each([
    ["src/add.test.ts", "js"],
    ["src/add.spec.tsx", "js"],
    ["src/add.test.mjs", "js"],
    ["src/add.test.cjs", "js"],
    ["src/__tests__/add.ts", "js"],
    ["tests/test_add.py", "python"],
    ["tests/add_test.py", "python"],
    ["src\\add.test.ts", "js"],
    ["src/add.ts", null],
    ["src/add.test.d.ts", null],
    ["src/__tests__/fixtures/data.json", null],
    ["tests/conftest.py", null],
    ["tests/helpers.py", null],
    ["node_modules/pkg/add.test.js", null],
    [".venv/lib/test_add.py", null],
  ])("%s -> %s", (path, language) => {
    expect(testFileLanguage(path)).toBe(language);
  });
});

describe("Test Smells check", () => {
  let workspace: string;

  const git = (...args: string[]): void => {
    execFileSync(
      "git",
      [
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.com",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "core.autocrlf=false",
        ...args,
      ],
      { cwd: workspace, stdio: "ignore" },
    );
  };

  const write = (path: string, content: string): void => {
    const file = join(workspace, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
  };

  const commitAll = (): void => {
    git("add", "-A");
    git("commit", "--quiet", "-m", "snapshot");
  };

  beforeEach(() => {
    workspace = mkdtempSync(join(tmpdir(), "oma-verify-test-smells-"));
  });

  afterEach(() => {
    rmSync(workspace, { recursive: true, force: true });
  });

  describe("outside a git work tree", () => {
    it("skips, because there is no diff to read", () => {
      write("src/add.test.ts", SMELLY);
      expect(changedTestFiles(workspace)).toBeNull();
      expect(checkTestSmells(workspace)).toEqual({
        name: "Test Smells",
        status: "skip",
        message: "Not a git repository",
      });
    });
  });

  describe("inside a git work tree", () => {
    beforeEach(() => {
      git("init", "--quiet");
      write("src/add.ts", "export const add = (a, b) => a + b;\n");
      write("src/add.test.ts", CLEAN);
      commitAll();
    });

    it("skips when the diff changes no test file", () => {
      write("src/add.ts", "export const add = (a, b) => b + a;\n");
      write("src/sub.ts", "export const sub = (a, b) => a - b;\n");
      expect(changedTestFiles(workspace)).toEqual([]);
      expect(checkTestSmells(workspace)).toMatchObject({
        status: "skip",
        message: "No changed test files",
      });
    });

    it("fails on a smell in a modified tracked test file", () => {
      write("src/add.test.ts", SMELLY);
      const check = checkTestSmells(workspace);
      expect(check.status).toBe("fail");
      expect(check.message).toBe(
        "1 found: src/add.test.ts:1: JS001 no assertion [adds]",
      );
      expect(check.details).toEqual([
        "src/add.test.ts:1: JS001 no assertion [adds]",
      ]);
    });

    it("fails on a smell in a new untracked test file and counts the rest", () => {
      write(
        "src/sub.test.ts",
        'it.only("subtracts", () => {\n  expect(true).toBe(true);\n});\n',
      );
      const check = checkTestSmells(workspace);
      expect(check.status).toBe("fail");
      expect(check.message).toBe(
        "2 found: src/sub.test.ts:1: JS002 focused test [subtracts] +1",
      );
      expect(check.details).toHaveLength(2);
    });

    it("checks staged changes as well as unstaged ones", () => {
      write("src/add.test.ts", SMELLY);
      git("add", "-A");
      expect(changedTestFiles(workspace)).toEqual(["src/add.test.ts"]);
      expect(checkTestSmells(workspace).status).toBe("fail");
    });

    it("reads only the diff: a smell committed earlier is not reported", () => {
      write("src/old.test.ts", SMELLY);
      commitAll();
      write("src/add.test.ts", `${CLEAN}// reviewed\n`);
      expect(changedTestFiles(workspace)).toEqual(["src/add.test.ts"]);
      expect(checkTestSmells(workspace)).toEqual({
        name: "Test Smells",
        status: "pass",
        message: "1 changed test file(s) clean",
      });
    });

    it("ignores deleted and ignored test files", () => {
      unlinkSync(join(workspace, "src/add.test.ts"));
      write(".gitignore", "dist/\n");
      write("dist/add.test.js", SMELLY);
      expect(changedTestFiles(workspace)).toEqual([]);
    });

    it("warns instead of passing when a changed test file cannot be parsed", () => {
      write("src/add.test.ts", "const = ;\n");
      const check = checkTestSmells(workspace);
      expect(check.status).toBe("warn");
      expect(check.message).toContain("1 not checked: src/add.test.ts");
      expect(check.details).toHaveLength(1);
      expect(check.details?.[0]).toContain(
        "not checked: src/add.test.ts (cannot parse:",
      );
    });

    it("lists an unparsable file beside the findings of the others", () => {
      write("src/add.test.ts", "const = ;\n");
      write("src/sub.test.ts", SMELLY);
      const check = checkTestSmells(workspace);
      expect(check.status).toBe("fail");
      expect(check.details).toHaveLength(2);
      expect(check.details?.[0]).toBe(
        "src/sub.test.ts:1: JS001 no assertion [adds]",
      );
      expect(check.details?.[1]).toContain("not checked: src/add.test.ts");
    });

    it("reports paths relative to a workspace below the repository root", () => {
      write("packages/app/src/app.test.ts", SMELLY);
      write("packages/other/src/other.test.ts", SMELLY);
      const app = join(workspace, "packages/app");
      expect(changedTestFiles(app)).toEqual(["src/app.test.ts"]);
      expect(checkTestSmells(app).message).toContain("src/app.test.ts:1");
    });

    it("joins the agent check battery beside Hardcoded Secrets", () => {
      write("src/add.test.ts", SMELLY);
      const report = collectVerifyReport("qa", workspace);
      const names = report.checks.map((check) => check.name);
      expect(names.indexOf("Test Smells")).toBe(
        names.indexOf("Hardcoded Secrets") + 1,
      );
      expect(report.ok).toBe(false);
      expect(report.summary.failed).toBe(1);
    });

    it("leaves a clean change passing the battery", () => {
      write("src/add.test.ts", `${CLEAN}// reviewed\n`);
      const report = collectVerifyReport("qa", workspace);
      expect(
        report.checks.find((check) => check.name === "Test Smells")?.status,
      ).toBe("pass");
      expect(report.ok).toBe(true);
    });

    it.skipIf(pythonCommands().length === 0)(
      "checks Python and JS/TS test files in one run",
      () => {
        write("src/add.test.ts", SMELLY);
        write("tests/test_add.py", "def test_add():\n    add(1, 2)\n");
        const scan = scanTestSmells(
          workspace,
          changedTestFiles(workspace) ?? [],
        );
        expect(scan.checked).toEqual(["src/add.test.ts", "tests/test_add.py"]);
        expect(
          scan.findings.map((finding) => `${finding.path}:${finding.code}`),
        ).toEqual(["src/add.test.ts:JS001", "tests/test_add.py:TS001"]);
      },
    );
  });
});
