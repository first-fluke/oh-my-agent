/**
 * `oma test-smells`: wraps `.agents/skills/oma-qa/resources/test-smell-audit.py`
 * with a short human-readable summary by default and `--json` for agents.
 */
import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { findOmaCode } from "../../../../.agents/hooks/core/oma-code.js";
import { AGENTS_SKILLS_DIR } from "../../constants/paths.js";
import { findExecutable } from "../../utils/find-executable.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

const AUDIT_SCRIPT_REL = join(
  AGENTS_SKILLS_DIR,
  "oma-qa",
  "resources",
  "test-smell-audit.py",
);

export interface TestSmellFinding {
  file: string;
  line: number;
  symbol: string;
  smell: string;
  message: string;
  evidence?: Record<string, unknown>;
}

export interface TestSmellUnchecked {
  file: string;
  reason: string;
}

export interface TestSmellUnresolved {
  file: string;
  symbol: string;
  smell: string;
  reason: string;
}

export interface TestSmellAuditReport {
  tool: string;
  version: number;
  mode: "changed" | "files" | "full";
  base: string | null;
  root: string;
  options: Record<string, unknown>;
  checked: string[];
  unchecked: TestSmellUnchecked[];
  findings: TestSmellFinding[];
  unresolved: TestSmellUnresolved[];
  summary: {
    files_checked: number;
    findings: number;
    by_smell: Record<string, number>;
  };
  lsp?: {
    calls: number;
    limit: number;
    failures: number;
  };
}

export interface TestSmellsOptions {
  files?: string[];
  base?: string;
  root?: string;
  options?: string;
  explain?: boolean | string[];
  cwd?: string;
  home?: string;
  env?: NodeJS.ProcessEnv;
  platform?: NodeJS.Platform;
  scriptPath?: string;
}

/**
 * Locate the shipped `test-smell-audit.py` script in the current project,
 * global `~/.agents/skills`, or the repository checkout running this CLI.
 */
export function findAuditScript(
  cwd = process.cwd(),
  home = homedir(),
  moduleDir = dirname(fileURLToPath(import.meta.url)),
): string {
  const projectRoot = resolveProjectRoot(cwd);
  const candidates = [
    join(projectRoot, AUDIT_SCRIPT_REL),
    join(cwd, AUDIT_SCRIPT_REL),
    join(home, AUDIT_SCRIPT_REL),
    resolve(moduleDir, "../../../..", AUDIT_SCRIPT_REL),
    // Bundled CLI lives at `apps/cli/bin/cli-main.js` (three levels below repo root).
    resolve(moduleDir, "../../..", AUDIT_SCRIPT_REL),
  ];
  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate;
  }
  throw new Error(
    `test-smell-audit.py was not found (looked in ${projectRoot}, ${home}, and the OMA package). Run \`oma install\` or \`oma update\` to install the oma-qa skill.`,
  );
}

/** Find a Python 3 interpreter command (or `uv run --no-project python`). */
export function findPythonCommand(
  env: NodeJS.ProcessEnv = process.env,
  platform: NodeJS.Platform = process.platform,
): [string, ...string[]] {
  const python3 = findExecutable("python3", { env, platform });
  if (python3) return [python3];
  const python = findExecutable("python", { env, platform });
  if (python) return [python];
  const uv = findExecutable("uv", { env, platform });
  if (uv) return [uv, "run", "--no-project", "python"];
  throw new Error(
    "Python 3.9 or newer is required for `oma test-smells`, but no python3, python, or uv executable was found on PATH.",
  );
}

/** Build the argv passed to `test-smell-audit.py`. */
export function buildAuditArgs(
  scriptPath: string,
  opts: Pick<
    TestSmellsOptions,
    "files" | "base" | "root" | "options" | "explain"
  >,
): string[] {
  if (opts.explain !== undefined && opts.explain !== false) {
    const topics = Array.isArray(opts.explain) ? opts.explain : [];
    return [scriptPath, "--explain", ...topics];
  }
  const files = opts.files ?? [];
  if (files.length > 0 && opts.base) {
    throw new Error("Pass either file paths or --base, not both.");
  }
  const args = [scriptPath];
  if (opts.base) args.push("--base", opts.base);
  if (opts.root && opts.root !== ".") args.push("--root", opts.root);
  if (opts.options) args.push("--options", opts.options);
  if (files.length > 0) args.push("--", ...files);
  return args;
}

function plural(
  count: number,
  singular: string,
  pluralForm = `${singular}s`,
): string {
  return count === 1 ? singular : pluralForm;
}

/** Render a concise, human-readable summary of a test-smell audit report. */
export function formatTestSmellsReport(report: TestSmellAuditReport): string {
  const lines: string[] = [];
  const checkedCount = report.checked.length;
  const uncheckedCount = report.unchecked.length;
  const totalSelected = checkedCount + uncheckedCount;

  if (report.mode === "changed") {
    lines.push(
      `${totalSelected} changed test ${plural(totalSelected, "file")}, ${checkedCount} checked`,
    );
  } else if (report.mode === "files") {
    lines.push(
      `${totalSelected} test ${plural(totalSelected, "file")}, ${checkedCount} checked`,
    );
  } else {
    lines.push(`${checkedCount} test ${plural(checkedCount, "file")} checked`);
  }

  const [firstFinding] = report.findings;
  if (firstFinding) {
    lines.push("");
    const rows = report.findings.map((finding) => ({
      loc: `${finding.file}:${finding.line}`,
      smell: finding.smell,
      message: finding.message,
    }));
    const locWidth = Math.max(...rows.map((r) => r.loc.length));
    const smellWidth = Math.max(...rows.map((r) => r.smell.length));
    for (const row of rows) {
      lines.push(
        `${row.loc.padEnd(locWidth)}   ${row.smell.padEnd(smellWidth)}   ${row.message}`,
      );
    }
    lines.push("");
    lines.push(
      `${report.findings.length} ${plural(report.findings.length, "candidate")}. What does one mean?  oma test-smells --explain ${firstFinding.smell}`,
    );
  } else {
    lines.push("");
    lines.push("No test smell candidates.");
  }

  if (uncheckedCount > 0) {
    lines.push("");
    lines.push(
      `Unchecked (${uncheckedCount}):`,
      ...report.unchecked.map((u) => `  ${u.file}: ${u.reason}`),
    );
  }

  if (report.unresolved.length > 0) {
    lines.push("");
    lines.push(
      `Unresolved (${report.unresolved.length}):`,
      ...report.unresolved.map(
        (u) => `  ${u.file} (${u.symbol}) ${u.smell}: ${u.reason}`,
      ),
    );
  }

  return lines.join("\n");
}

async function execAudit(
  pythonCmd: [string, ...string[]],
  auditArgs: string[],
  cwd: string,
  env: NodeJS.ProcessEnv,
): Promise<string> {
  const [program, ...prefix] = pythonCmd;
  try {
    const { stdout } = await promisify(execFile)(
      program,
      [...prefix, ...auditArgs],
      {
        cwd,
        env: { ...env, PYTHONUTF8: "1" },
        maxBuffer: 64 * 1024 * 1024,
      },
    );
    return stdout;
  } catch (error) {
    const stderr = (error as { stderr?: string }).stderr?.trim();
    throw stderr ? new Error(stderr) : error;
  }
}

/** Run `oma test-smells --explain [smells...]` and return the explanation text. */
export async function explainTestSmells(
  opts: TestSmellsOptions,
): Promise<string> {
  const cwd = opts.cwd ?? process.cwd();
  const env = opts.env ?? process.env;
  const platform = opts.platform ?? process.platform;
  const scriptPath = opts.scriptPath ?? findAuditScript(cwd, opts.home);
  const pythonCmd = findPythonCommand(env, platform);
  const args = buildAuditArgs(scriptPath, {
    explain: opts.explain ?? true,
  });
  return (await execAudit(pythonCmd, args, cwd, env)).trimEnd();
}

/** Run the test-smell audit and return the parsed JSON report. */
export async function runTestSmells(
  opts: TestSmellsOptions = {},
): Promise<TestSmellAuditReport> {
  const cwd = opts.cwd ?? process.cwd();
  const env = { ...(opts.env ?? process.env) };
  const platform = opts.platform ?? process.platform;
  const scriptPath = opts.scriptPath ?? findAuditScript(cwd, opts.home);
  const pythonCmd = findPythonCommand(env, platform);
  const args = buildAuditArgs(scriptPath, opts);

  if (!env.OMA_CODE_BIN) {
    const omaCode =
      findOmaCode() ?? findExecutable("oma-code", { env, platform });
    if (!omaCode) {
      throw new Error(
        "oma-code is not installed. Run `oma code install` or set OMA_CODE_BIN.",
      );
    }
    env.OMA_CODE_BIN = omaCode;
  }

  const stdout = await execAudit(pythonCmd, args, cwd, env);
  return JSON.parse(stdout) as TestSmellAuditReport;
}
