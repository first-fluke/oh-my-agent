import { execFileSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import type { VerifyCheck } from "../../types/index.js";
import { createCheck } from "./check-utils.js";
import { analyzeJsTestSource, loadOxcParser } from "./test-smells-js.js";
import { analyzePythonTests } from "./test-smells-python.js";

/**
 * `Test Smells` check: finds changed tests that pass whatever the code under
 * test does, from the syntax alone. No test runs and no model is called.
 * Rule definitions live beside each analyzer (test-smells-js.ts for JS/TS,
 * test-smells-python-script.ts for Python).
 */
export interface TestSmellFinding {
  /** Workspace-relative path, "/"-separated. */
  path: string;
  line: number;
  code: string;
  message: string;
  /** Test name or the construct the finding points at. */
  test: string;
  detail: string;
}

export interface TestSmellScan {
  /** Test files a parser analyzed. */
  checked: string[];
  findings: TestSmellFinding[];
  /** Test files no rule ran on, with the reason. */
  unchecked: { path: string; reason: string }[];
}

const JS_TEST_FILE =
  /(?:\.(?:test|spec)\.[cm]?[jt]sx?|(?:^|\/)__tests__\/[^/]+\.[cm]?[jt]sx?)$/;
const PYTHON_TEST_FILE = /(?:^|\/)(?:test_[^/]*|[^/]*_test)\.py$/;
const SKIPPED_DIRECTORY = /(?:^|\/)(?:node_modules|\.git|\.venv|venv)\//;
/** Generated or vendored sources larger than this are not hand-written tests. */
const MAX_TEST_FILE_BYTES = 2 * 1024 * 1024;

export function testFileLanguage(path: string): "js" | "python" | null {
  const normalized = path.replaceAll("\\", "/");
  if (SKIPPED_DIRECTORY.test(normalized)) return null;
  if (normalized.endsWith(".d.ts")) return null;
  if (JS_TEST_FILE.test(normalized)) return "js";
  if (PYTHON_TEST_FILE.test(normalized)) return "python";
  return null;
}

function gitLines(workspace: string, args: string[]): string[] {
  return execFileSync("git", args, {
    cwd: workspace,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
    maxBuffer: 32 * 1024 * 1024,
  })
    .split("\0")
    .filter(Boolean);
}

/**
 * Test files the working tree changes against HEAD, plus untracked ones (a
 * new test file is the common case). Paths are relative to `workspace`.
 * Null when `workspace` is not inside a Git work tree.
 */
export function changedTestFiles(workspace: string): string[] | null {
  let changed: string[];
  try {
    changed = gitLines(workspace, [
      "diff",
      "--name-only",
      "--relative",
      "--diff-filter=d",
      "-z",
      "HEAD",
    ]);
  } catch {
    try {
      // No commit yet: everything staged is the change.
      changed = gitLines(workspace, [
        "diff",
        "--name-only",
        "--relative",
        "--diff-filter=d",
        "-z",
        "--cached",
      ]);
    } catch {
      return null;
    }
  }
  let untracked: string[] = [];
  try {
    untracked = gitLines(workspace, [
      "ls-files",
      "--others",
      "--exclude-standard",
      "-z",
    ]);
  } catch {
    // The tracked diff alone still names the changed tests.
  }
  return [...new Set([...changed, ...untracked])]
    .filter((path) => testFileLanguage(path) !== null)
    .sort();
}

/** Run every analyzer over `files` (workspace-relative test paths). */
export function scanTestSmells(
  workspace: string,
  files: string[],
): TestSmellScan {
  const scan: TestSmellScan = { checked: [], findings: [], unchecked: [] };
  const python: string[] = [];
  for (const path of files) {
    const language = testFileLanguage(path);
    if (!language) continue;
    const absolute = join(workspace, path);
    try {
      if (!statSync(absolute).isFile()) continue;
      if (statSync(absolute).size > MAX_TEST_FILE_BYTES) {
        scan.unchecked.push({ path, reason: "file too large" });
        continue;
      }
    } catch {
      continue;
    }
    if (language === "python") {
      python.push(path);
      continue;
    }
    if (!loadOxcParser()) {
      scan.unchecked.push({ path, reason: "oxc-parser is unavailable" });
      continue;
    }
    const result = analyzeJsTestSource(path, readFileSync(absolute, "utf8"));
    if (result.parseError) {
      scan.unchecked.push({
        path,
        reason: `cannot parse: ${result.parseError}`,
      });
      continue;
    }
    scan.checked.push(path);
    scan.findings.push(...result.findings);
  }
  if (python.length > 0) {
    const result = analyzePythonTests(workspace, python);
    scan.checked.push(...result.checked);
    scan.findings.push(...result.findings);
    scan.unchecked.push(...result.unchecked);
  }
  scan.checked.sort();
  scan.findings.sort(
    (a, b) =>
      a.path.localeCompare(b.path) ||
      a.line - b.line ||
      a.code.localeCompare(b.code),
  );
  return scan;
}

export function formatTestSmell(finding: TestSmellFinding): string {
  const detail = finding.detail ? ` (${finding.detail})` : "";
  return `${finding.path}:${finding.line}: ${finding.code} ${finding.message}${detail} [${finding.test}]`;
}

/**
 * Check battery entry. Findings fail the check; a changed test file no parser
 * could read downgrades a clean result to a warning, so "pass" always means
 * every changed test file was analyzed.
 */
export function checkTestSmells(workspace: string): VerifyCheck {
  const name = "Test Smells";
  const files = changedTestFiles(workspace);
  if (files === null) return createCheck(name, "skip", "Not a git repository");
  if (files.length === 0)
    return createCheck(name, "skip", "No changed test files");

  const scan = scanTestSmells(workspace, files);
  const unchecked = scan.unchecked.map(
    (file) => `not checked: ${file.path} (${file.reason})`,
  );
  if (scan.findings.length > 0) {
    const [first, ...rest] = scan.findings;
    return {
      ...createCheck(
        name,
        "fail",
        `${scan.findings.length} found: ${formatTestSmell(first as TestSmellFinding)}${rest.length > 0 ? ` +${rest.length}` : ""}`,
      ),
      details: [...scan.findings.map(formatTestSmell), ...unchecked],
    };
  }
  if (unchecked.length > 0) {
    const first = scan.unchecked[0] as { path: string; reason: string };
    return {
      ...createCheck(
        name,
        "warn",
        `${unchecked.length} not checked: ${first.path} (${first.reason})`,
      ),
      details: unchecked,
    };
  }
  return createCheck(
    name,
    "pass",
    `${scan.checked.length} changed test file(s) clean`,
  );
}
