import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  buildAuditArgs,
  explainTestSmells,
  findAuditScript,
  formatTestSmellsReport,
  runTestSmells,
  type TestSmellAuditReport,
} from "./run.js";

const tempDirs: string[] = [];

function makeTempDir(prefix: string): string {
  const dir = mkdtempSync(join(tmpdir(), prefix));
  tempDirs.push(dir);
  return dir;
}

afterEach(() => {
  while (tempDirs.length > 0) {
    const dir = tempDirs.pop();
    if (dir) rmSync(dir, { recursive: true, force: true });
  }
});

describe("buildAuditArgs", () => {
  it("passes --base, --root, and --options cleanly", () => {
    expect(
      buildAuditArgs("/s/test-smell-audit.py", {
        base: "origin/main",
        root: "packages/app",
        options: '{"verbose_max_lines":40}',
      }),
    ).toEqual([
      "/s/test-smell-audit.py",
      "--base",
      "origin/main",
      "--root",
      "packages/app",
      "--options",
      '{"verbose_max_lines":40}',
    ]);
  });

  it("omits default --root . and passes explicit files after --", () => {
    expect(
      buildAuditArgs("/s/test-smell-audit.py", {
        root: ".",
        files: ["src/cart.test.ts", "tests/test_cart.py"],
      }),
    ).toEqual([
      "/s/test-smell-audit.py",
      "--",
      "src/cart.test.ts",
      "tests/test_cart.py",
    ]);
  });

  it("rejects passing both files and --base", () => {
    expect(() =>
      buildAuditArgs("/s/test-smell-audit.py", {
        base: "main",
        files: ["src/cart.test.ts"],
      }),
    ).toThrow(/not both/);
  });

  it("passes --explain with or without topics", () => {
    expect(buildAuditArgs("/s/test-smell-audit.py", { explain: true })).toEqual(
      ["/s/test-smell-audit.py", "--explain"],
    );
    expect(
      buildAuditArgs("/s/test-smell-audit.py", {
        explain: ["dependent-test", "eager-test"],
      }),
    ).toEqual([
      "/s/test-smell-audit.py",
      "--explain",
      "dependent-test",
      "eager-test",
    ]);
  });
});

describe("formatTestSmellsReport", () => {
  const baseReport: TestSmellAuditReport = {
    tool: "oma-test-smell-audit",
    version: 1,
    mode: "changed",
    base: "main",
    root: ".",
    options: {},
    checked: ["src/a.test.ts", "src/b.test.ts", "src/cart.test.ts"],
    unchecked: [],
    findings: [
      {
        file: "src/cart.test.ts",
        line: 41,
        symbol: "resets cart",
        smell: "dependent-test",
        message:
          "reads `cart`, which the test at line 12 changes; nothing resets it",
      },
      {
        file: "src/cart.test.ts",
        line: 88,
        symbol: "checks checkout",
        smell: "eager-test",
        message: "checks 5 production functions (limit 3)",
      },
    ],
    unresolved: [],
    summary: { files_checked: 3, findings: 2, by_smell: {} },
  };

  it("renders concise aligned lines and --explain hint", () => {
    const out = formatTestSmellsReport(baseReport);
    expect(out).toBe(
      [
        "3 changed test files, 3 checked",
        "",
        "src/cart.test.ts:41   dependent-test   reads `cart`, which the test at line 12 changes; nothing resets it",
        "src/cart.test.ts:88   eager-test       checks 5 production functions (limit 3)",
        "",
        "2 candidates. What does one mean?  oma test-smells --explain dependent-test",
      ].join("\n"),
    );
  });

  it("reports clean results and lists unchecked and unresolved items when present", () => {
    const out = formatTestSmellsReport({
      ...baseReport,
      mode: "files",
      checked: ["src/a.test.ts"],
      unchecked: [{ file: "src/broken.test.ts", reason: "cannot parse" }],
      findings: [],
      unresolved: [
        {
          file: "src/a.test.ts",
          symbol: "calls foo",
          smell: "eager-test",
          reason: "type unresolved",
        },
      ],
      summary: { files_checked: 1, findings: 0, by_smell: {} },
    });
    expect(out).toContain("2 test files, 1 checked");
    expect(out).toContain("No test smell candidates.");
    expect(out).toContain("Unchecked (1):");
    expect(out).toContain("src/broken.test.ts: cannot parse");
    expect(out).toContain("Unresolved (1):");
    expect(out).toContain(
      "src/a.test.ts (calls foo) eager-test: type unresolved",
    );
  });
});

describe("findAuditScript", () => {
  it("prefers the project's installed oma-qa script", () => {
    const root = makeTempDir("oma-ts-proj-");
    const script = join(
      root,
      ".agents/skills/oma-qa/resources/test-smell-audit.py",
    );
    mkdirSync(join(root, ".agents/skills/oma-qa/resources"), {
      recursive: true,
    });
    writeFileSync(script, "# stub\n");
    expect(
      findAuditScript(root, makeTempDir("oma-ts-home-"), "/nonexistent"),
    ).toBe(script);
  });

  it("falls back to ~/.agents/skills when the project has none", () => {
    const proj = makeTempDir("oma-ts-empty-");
    const home = makeTempDir("oma-ts-home-");
    const script = join(
      home,
      ".agents/skills/oma-qa/resources/test-smell-audit.py",
    );
    mkdirSync(join(home, ".agents/skills/oma-qa/resources"), {
      recursive: true,
    });
    writeFileSync(script, "# stub\n");
    expect(findAuditScript(proj, home, "/nonexistent")).toBe(script);
  });

  it("throws a helpful error when no copy exists", () => {
    expect(() =>
      findAuditScript(
        makeTempDir("oma-ts-none-"),
        makeTempDir("oma-ts-nohome-"),
        "/nonexistent",
      ),
    ).toThrow(/test-smell-audit\.py was not found/);
  });
});

describe("runTestSmells and explainTestSmells", () => {
  it("executes the audit script, forwards OMA_CODE_BIN, and parses JSON", async () => {
    const dir = makeTempDir("oma-ts-run-");
    const fakeCode = join(dir, "oma-code");
    writeFileSync(fakeCode, "#!/bin/sh\nexit 0\n");
    chmodSync(fakeCode, 0o755);

    const script = join(dir, "test-smell-audit.py");
    writeFileSync(
      script,
      [
        "import json, os, sys",
        "if '--explain' in sys.argv:",
        "    print('## dependent-test\\nShared state across tests.')",
        "    sys.exit(0)",
        "print(json.dumps({",
        "    'tool': 'oma-test-smell-audit',",
        "    'version': 1,",
        "    'mode': 'changed',",
        "    'base': 'main',",
        "    'root': '.',",
        "    'options': {'argv': sys.argv[1:], 'bin': os.environ.get('OMA_CODE_BIN')},",
        "    'checked': ['src/cart.test.ts'],",
        "    'unchecked': [],",
        "    'findings': [{",
        "        'file': 'src/cart.test.ts',",
        "        'line': 41,",
        "        'symbol': 't1',",
        "        'smell': 'dependent-test',",
        "        'message': 'reads cart'",
        "    }],",
        "    'unresolved': [],",
        "    'summary': {'files_checked': 1, 'findings': 1, 'by_smell': {'dependent-test': 1}},",
        "}))",
      ].join("\n"),
    );

    const explanation = await explainTestSmells({
      cwd: dir,
      scriptPath: script,
      explain: ["dependent-test"],
    });
    expect(explanation).toContain("## dependent-test");

    const report = await runTestSmells({
      cwd: dir,
      scriptPath: script,
      base: "main",
      env: { ...process.env, OMA_CODE_BIN: fakeCode },
    });
    expect(report.findings).toHaveLength(1);
    expect(report.options.argv).toEqual(["--base", "main"]);
    expect(report.options.bin).toBe(fakeCode);
  });
});
