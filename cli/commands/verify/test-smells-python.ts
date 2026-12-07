import { spawnSync } from "node:child_process";
import { findBinary } from "./check-utils.js";
import type { TestSmellFinding, TestSmellScan } from "./test-smells.js";
import { PYTHON_TEST_SMELLS_SCRIPT } from "./test-smells-python-script.js";

/** One interpreter invocation is far below a second; this only bounds a hang. */
const PYTHON_TIMEOUT_MS = 30_000;
/** Windows caps a command line near 32k characters; stay well under it. */
const MAX_ARGV_CHARS = 20_000;

/**
 * Interpreters to try, in order. `uv run --no-project python` uses uv's
 * managed interpreter without reading or syncing the project; `-I` keeps the
 * workspace off `sys.path`, so a file named `ast.py` there is never imported.
 */
export function pythonCommands(
  has: (name: string) => boolean = (name) => findBinary(name) !== null,
): string[][] {
  const commands: string[][] = [];
  if (has("uv")) commands.push(["uv", "run", "--no-project", "python"]);
  if (has("python3")) commands.push(["python3"]);
  if (has("python")) commands.push(["python"]);
  return commands;
}

function batches(files: string[]): string[][] {
  const out: string[][] = [];
  let current: string[] = [];
  let size = 0;
  for (const file of files) {
    if (current.length > 0 && size + file.length > MAX_ARGV_CHARS) {
      out.push(current);
      current = [];
      size = 0;
    }
    current.push(file);
    size += file.length + 1;
  }
  if (current.length > 0) out.push(current);
  return out;
}

function runScript(
  command: string[],
  workspace: string,
  files: string[],
): TestSmellScan | null {
  const [executable, ...prefix] = command;
  const result = spawnSync(
    executable as string,
    [...prefix, "-I", "-", workspace, ...files],
    {
      cwd: workspace,
      input: PYTHON_TEST_SMELLS_SCRIPT,
      encoding: "utf8",
      shell: false,
      timeout: PYTHON_TIMEOUT_MS,
      maxBuffer: 32 * 1024 * 1024,
      // A verification check never downloads an interpreter.
      env: { ...process.env, UV_PYTHON_DOWNLOADS: "never" },
      windowsHide: true,
    },
  );
  if (result.error || result.status !== 0) return null;
  try {
    const parsed = JSON.parse(result.stdout) as TestSmellScan;
    if (
      !Array.isArray(parsed.checked) ||
      !Array.isArray(parsed.findings) ||
      !Array.isArray(parsed.unchecked)
    )
      return null;
    return parsed;
  } catch {
    return null;
  }
}

/**
 * Analyze Python test files (workspace-relative paths). Files stay
 * `unchecked` when no interpreter is available or none runs the script.
 */
export function analyzePythonTests(
  workspace: string,
  files: string[],
  commands: string[][] = pythonCommands(),
): TestSmellScan {
  const scan: TestSmellScan = { checked: [], findings: [], unchecked: [] };
  const skip = (paths: string[], reason: string): void => {
    for (const path of paths) scan.unchecked.push({ path, reason });
  };
  if (commands.length === 0) {
    skip(files, "no Python interpreter (uv or python3) on PATH");
    return scan;
  }
  let working: string[] | undefined;
  for (const batch of batches(files)) {
    let result: TestSmellScan | null = null;
    for (const command of working ? [working] : commands) {
      result = runScript(command, workspace, batch);
      if (result) {
        working = command;
        break;
      }
    }
    if (!result) {
      skip(batch, "Python analyzer did not run");
      continue;
    }
    scan.checked.push(...result.checked);
    scan.findings.push(...(result.findings as TestSmellFinding[]));
    scan.unchecked.push(...result.unchecked);
  }
  return scan;
}
