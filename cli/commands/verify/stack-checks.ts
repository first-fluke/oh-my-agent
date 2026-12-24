import {
  type Dirent,
  existsSync,
  readdirSync,
  readFileSync,
  statSync,
} from "node:fs";
import { join, relative, sep } from "node:path";
import { minimatch } from "minimatch";
import { parse as parseYaml } from "yaml";
import type { VerifyCheck } from "../../types/index.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import {
  type CommandResult,
  checkCommandResult,
  createCheck,
  findBinary,
  runCheckCommand,
} from "./check-utils.js";

type CommandCheck = {
  cmd: string;
  pass_signal?: string;
  skip_if_missing?: string;
};

type RawSqlCheck = {
  /** `finding` is the text that marks a hit in the output, such as a rule id. */
  linter?: { cmd: string; finding: string; skip_if_missing?: string };
  patterns: string[];
  include_glob?: string;
  exclude_dirs?: string[];
};

export type StackManifest = {
  language: string;
  framework?: string;
  orm?: string;
  source?: string;
  verify?: {
    detect?: string;
    cwd?: string;
    syntax?: CommandCheck;
    tests?: CommandCheck;
    raw_sql?: RawSqlCheck;
  };
};

export function loadStackManifest(
  workspace: string,
  skill: string,
): StackManifest | null {
  const path = join(
    workspace,
    ".agents",
    "skills",
    skill,
    "stack",
    "stack.yaml",
  );
  if (!existsSync(path)) return null;
  try {
    const parsed = parseYaml(readFileSync(path, "utf-8")) as unknown;
    if (
      parsed &&
      typeof parsed === "object" &&
      typeof (parsed as { language?: unknown }).language === "string"
    ) {
      return parsed as StackManifest;
    }
    return null;
  } catch {
    return null;
  }
}

/**
 * The stack.yaml for a workspace, and the folder its commands run in. A part of
 * a monorepo has no `.agents` of its own and uses the one of the project; its
 * `verify.cwd` names the part.
 */
export function findStackManifest(
  workspace: string,
  skill: string,
): { manifest: StackManifest; dir: string } | null {
  for (const root of [workspace, resolveProjectRoot(workspace)]) {
    const manifest = loadStackManifest(root, skill);
    if (manifest)
      return { manifest, dir: join(root, String(manifest.verify?.cwd ?? "")) };
  }
  return null;
}

/**
 * Run a manifest `cmd` string safely without passing it through a shell.
 *
 * The commands under stack.yaml `verify:` are plain strings like
 * `"bun run typecheck"` or `"npx tsc --noEmit"`. Passing them to execSync
 * routes them through `/bin/sh -c`, which interprets shell metacharacters —
 * a malicious manifest can therefore achieve RCE. Instead we split on
 * whitespace (honouring simple quoted tokens) and call spawnSync with an argv
 * array so the command is passed verbatim to the OS without shell interpretation.
 *
 * Preserve both output streams, exit code, signal, and spawn error. Output
 * is additional evidence; it must never override a failed process outcome.
 *
 * Limitations: the splitter is intentionally minimal (no nested quotes, no
 * env-var expansion). Stack manifests are expected to contain simple commands;
 * shell pipelines / redirects are not supported by design (no shell runs).
 */
export function runManifestCmd(cmd: string, cwd: string): CommandResult {
  // Tokenise on whitespace — handles simple `"quoted arg"` and `'quoted arg'`
  // tokens by stripping the outer quotes but NOT expanding anything.
  const tokens: string[] = [];
  const tokenRe = /(?:"([^"]*)")|(?:'([^']*)')|(\S+)/g;
  let m = tokenRe.exec(cmd);
  while (m !== null) {
    tokens.push(m[1] ?? m[2] ?? m[3] ?? "");
    m = tokenRe.exec(cmd);
  }
  const [bin, ...args] = tokens;
  return runCheckCommand(bin ?? "", args, cwd);
}

/**
 * Safe binary-existence check that avoids shell interpolation.
 *
 * `bin` originates from stack.yaml's `skip_if_missing` field (attacker-
 * controlled in a malicious project). findBinary validates the token against
 * a strict identifier allowlist and scans PATH directly (PATHEXT-aware on
 * win32), so no shell ever interprets the value. The previous `which`-based
 * lookup always failed on Windows, making every skip_if_missing check
 * over-skip there.
 */
export function hasBinary(bin: string, _workspace: string): boolean {
  return findBinary(bin) !== null;
}

export function checkBackendSyntax(
  manifest: StackManifest,
  workspace: string,
): VerifyCheck {
  const name = `${titleCase(manifest.language)} Syntax`;
  const cfg = manifest.verify?.syntax;
  if (!cfg) return createCheck(name, "skip", "No syntax check configured");
  if (cfg.skip_if_missing && !hasBinary(cfg.skip_if_missing, workspace)) {
    return createCheck(name, "skip", `${cfg.skip_if_missing} not available`);
  }
  return checkCommandResult(
    name,
    runManifestCmd(cfg.cmd, workspace),
    "Valid",
    "Syntax check failed",
  );
}

export function checkBackendTests(
  manifest: StackManifest,
  workspace: string,
): VerifyCheck {
  const name = `${titleCase(manifest.language)} Tests`;
  const cfg = manifest.verify?.tests;
  if (!cfg) return createCheck(name, "skip", "No tests check configured");
  if (cfg.skip_if_missing && !hasBinary(cfg.skip_if_missing, workspace)) {
    return createCheck(name, "skip", `${cfg.skip_if_missing} not available`);
  }
  const result = runManifestCmd(cfg.cmd, workspace);
  const check = checkCommandResult(name, result, "Tests pass", "Tests failed");
  if (check.status !== "pass") return check;
  const output = `${result.stdout}\n${result.stderr}`;
  const signal = cfg.pass_signal;
  if (signal && !output.includes(signal)) {
    return createCheck(name, "fail", "Expected test pass signal not found");
  }
  return check;
}

/**
 * The verdict of the manifest's linter, or null when it reached none: it is
 * not installed, or it stopped without a finding (no network to fetch it, a
 * file it cannot parse). Such a stop is not a clean result.
 */
function lintRawSql(
  name: string,
  linter: NonNullable<RawSqlCheck["linter"]>,
  workspace: string,
): VerifyCheck | null {
  if (linter.skip_if_missing && !hasBinary(linter.skip_if_missing, workspace)) {
    return null;
  }
  const result = runManifestCmd(linter.cmd, workspace);
  const hit = result.stdout
    .split(/\r?\n/)
    .find((line) => line.includes(linter.finding));
  if (hit) return createCheck(name, "fail", hit.trim());
  if (result.error || result.signal || result.exitCode !== 0) return null;
  return createCheck(
    name,
    "pass",
    `No ${linter.finding} finding (one linter rule, not a proof)`,
  );
}

/**
 * The first file whose text matches a pattern. Runs in-process, so that it
 * works without grep, and tests the whole text, so that a statement which
 * spans lines is found too. include_glob matches the basename (matchBase).
 */
function firstRawSqlFile(
  workspace: string,
  includeGlob: string | undefined,
  patterns: RegExp[],
  excludeDirs: string[],
): string | null {
  const excluded = new Set(["node_modules", ".git"]);
  for (const dir of excludeDirs) {
    excluded.add(dir.replace(/^\.\//, "").replace(/\/+$/, ""));
  }
  const walk = (dir: string): string | null => {
    let entries: Dirent[];
    try {
      entries = readdirSync(dir, { withFileTypes: true });
    } catch {
      return null; // Unreadable directory — nothing to scan.
    }
    for (const entry of entries) {
      const full = join(dir, entry.name);
      const rel = relative(workspace, full).split(sep).join("/");
      if (entry.isDirectory()) {
        // Whole folder names, or a path below the workspace: `test` must not
        // hide `src/latest_orders.py`.
        if (excluded.has(entry.name) || excluded.has(rel)) continue;
        const hit = walk(full);
        if (hit) return hit;
      } else if (entry.isFile()) {
        if (
          includeGlob &&
          !minimatch(rel, includeGlob, { matchBase: true, dot: true })
        ) {
          continue;
        }
        let content: string;
        try {
          if (statSync(full).size > 5 * 1024 * 1024) continue;
          content = readFileSync(full, "utf-8");
        } catch {
          continue; // Unreadable/binary file — skip like grep does.
        }
        if (patterns.some((pattern) => pattern.test(content))) {
          return `./${rel}`;
        }
      }
      // Symlinks are skipped entirely (avoids cycles; grep -r does not
      // follow directory symlinks either).
    }
    return null;
  };
  return walk(workspace);
}

const RAW_SQL = "SQL Injection";

/**
 * What the manifest answers without a read of the workspace: that it configures
 * no check, or the verdict of its linter. Null leaves the text search.
 */
export function lintBackendRawSql(
  manifest: StackManifest,
  commandDir: string,
): VerifyCheck | null {
  const cfg = manifest.verify?.raw_sql;
  if (!cfg || cfg.patterns.length === 0) {
    return createCheck(RAW_SQL, "skip", "No raw_sql check configured");
  }
  return cfg.linter ? lintRawSql(RAW_SQL, cfg.linter, commandDir) : null;
}

export function searchBackendRawSql(
  manifest: StackManifest,
  workspace: string,
): VerifyCheck {
  const name = RAW_SQL;
  const cfg = manifest.verify?.raw_sql;
  let patterns: RegExp[];
  try {
    patterns = (cfg?.patterns ?? []).map((pattern) => new RegExp(pattern, "m"));
  } catch {
    return createCheck(name, "warn", "Invalid raw_sql pattern in stack.yaml");
  }
  const file = firstRawSqlFile(
    workspace,
    cfg?.include_glob,
    patterns,
    cfg?.exclude_dirs ?? [],
  );
  if (file) {
    return createCheck(name, "fail", `Raw SQL pattern in ${file}`);
  }
  return createCheck(
    name,
    "pass",
    "No raw SQL pattern found (a text search, not a proof)",
  );
}

function titleCase(value: string): string {
  if (value.length === 0) return value;
  return value.charAt(0).toUpperCase() + value.slice(1);
}
