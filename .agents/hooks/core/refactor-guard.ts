// Refactor guard — force a refactor pass when a turn ends while a changed code
// file is over the line budget (default 500).
//
// On stop, the code files git reports as changed (staged, unstaged, or
// untracked) are counted. A file over budget blocks the stop with an
// instruction to dispatch the `refactor-engineer` subagent, at most
// MAX_STOP_BLOCKS times per file and session, so a turn can always end. Files
// already committed, and projects without git, are not checked.
//
// Enforcement needs a host whose Stop hook can block. kiro ignores Stop output,
// so there the guard starts `oma agent spawn refactor-engineer` itself.
//
// OFF by default (opt-in):
//     # .agents/oma-config.yaml
//     refactor_guard:
//       enabled: true      # default false — forced refactor is opt-in
//       max_lines: 500     # line budget (default 500)

import { execFileSync, spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { toPosixPath } from "./fs-utils.ts";
import { atomicWriteJson } from "./state-core.ts";
import type {
  HandlerCtx,
  HandlerResult,
  HookConfig,
  HookInput,
} from "./types.ts";

// --- Defaults ---

export const DEFAULT_MAX_LINES = 500;

/** Stop blocks emitted per file before giving up (termination guarantee). */
export const MAX_STOP_BLOCKS = 2;

/**
 * Vendors whose Stop hook output cannot block the stop (kiro: hook output is
 * not processed — aws/amazon-q lineage; verified 2026-08). A blocking reason
 * cannot force the model there, so the enforcer dispatches the refactor agent
 * DIRECTLY via a detached `oma agent spawn refactor-engineer` on the first
 * block of each offending file.
 */
const DIRECT_DISPATCH_VENDORS = new Set<string>(["kiro"]);

const STATE_RELDIR = join(".agents", "state", "refactor-guard");

/** Extensions the guard treats as refactorable source code. */
const CODE_EXTENSIONS = new Set([
  "ts",
  "tsx",
  "js",
  "jsx",
  "mjs",
  "cjs",
  "py",
  "go",
  "rs",
  "java",
  "kt",
  "kts",
  "swift",
  "dart",
  "rb",
  "php",
  "c",
  "cc",
  "cpp",
  "h",
  "hpp",
  "cs",
  "scala",
  "vue",
  "svelte",
  "m",
  "mm",
]);

/** Path segments that mark generated / dependency / artifact trees. */
const EXCLUDED_SEGMENTS = [
  "node_modules",
  "dist",
  "build",
  "out",
  "coverage",
  "vendor",
  ".git",
  ".next",
  ".agents/results",
  ".agents/state",
];

// --- Config ---

export interface GuardConfig {
  enabled: boolean;
  maxLines: number;
}

/**
 * Read `refactor_guard` from the config `oma hook run` loaded. Forced
 * refactoring is opt-in: enabled stays false until the project sets it. Accepts
 * the YAML 1.1 boolean spellings.
 */
export function loadGuardConfig(config?: HookConfig): GuardConfig {
  const result: GuardConfig = { enabled: false, maxLines: DEFAULT_MAX_LINES };
  const block = config?.refactor_guard;
  if (!block || typeof block !== "object" || Array.isArray(block)) {
    return result;
  }
  const { enabled, max_lines: maxLines } = block as Record<string, unknown>;
  result.enabled =
    enabled === true ||
    (typeof enabled === "string" && /^(true|yes|on)$/i.test(enabled.trim()));
  if (typeof maxLines === "number" && Number.isInteger(maxLines)) {
    if (maxLines >= 0) result.maxLines = maxLines;
  } else if (typeof maxLines === "string" && /^\d+$/.test(maxLines.trim())) {
    result.maxLines = Number.parseInt(maxLines, 10);
  }
  return result;
}

// --- File classification ---

export function isRefactorableFile(relPath: string): boolean {
  const posix = toPosixPath(relPath);
  if (posix.startsWith("..")) return false; // outside the project
  const ext = posix.match(/\.([^./]+)$/)?.[1]?.toLowerCase();
  if (!ext || !CODE_EXTENSIONS.has(ext)) return false;
  if (posix.endsWith(".d.ts")) return false; // generated declarations
  return !EXCLUDED_SEGMENTS.some(
    (seg) =>
      posix === seg ||
      posix.startsWith(`${seg}/`) ||
      posix.includes(`/${seg}/`),
  );
}

export function countLines(content: string): number {
  if (content.length === 0) return 0;
  const parts = content.split(/\r?\n/);
  // A trailing newline yields one empty final element — not a line.
  return parts[parts.length - 1] === "" ? parts.length - 1 : parts.length;
}

// --- Changed files ---

/** Project-relative POSIX paths git reports as staged, modified or untracked. */
function changedFiles(projectDir: string): string[] {
  const paths = [
    ["diff", "--cached", "--name-only", "--relative", "-z"],
    ["ls-files", "-m", "-o", "--exclude-standard", "-z"],
  ].flatMap((args) =>
    execFileSync("git", args, {
      cwd: projectDir,
      encoding: "utf8",
      timeout: 5_000,
      maxBuffer: 16 * 1024 * 1024,
      stdio: ["ignore", "pipe", "ignore"],
      windowsHide: true,
    }).split("\0"),
  );
  return [...new Set(paths)].filter(isRefactorableFile).sort();
}

// --- Stop blocks emitted per file, by session ---

function statePath(projectDir: string, sid: string): string {
  // sid comes from the vendor payload; sanitize for filesystem use.
  const safeSid = sid.replace(/[^A-Za-z0-9._-]/g, "_") || "unknown";
  return join(projectDir, STATE_RELDIR, `${safeSid}.json`);
}

function readStopBlocks(path: string): Record<string, number> {
  try {
    return JSON.parse(readFileSync(path, "utf-8")).stopBlocks ?? {};
  } catch {
    return {};
  }
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/** Blocks the stop while a changed file is over budget. */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "stop") return null;
  const projectDir = ctx.cwd || input.cwd;
  const config = loadGuardConfig(ctx.config);
  if (!projectDir || !config.enabled) return null;

  const sid = ctx.sid ?? "unknown";
  const path = statePath(projectDir, sid);
  const stopBlocks = readStopBlocks(path);
  const offenders: Array<{ relPath: string; lines: number }> = [];
  try {
    for (const relPath of changedFiles(projectDir)) {
      if ((stopBlocks[relPath] ?? 0) >= MAX_STOP_BLOCKS) continue;
      let lines: number;
      try {
        lines = countLines(readFileSync(join(projectDir, relPath), "utf-8"));
      } catch {
        continue; // deleted
      }
      if (lines > config.maxLines) offenders.push({ relPath, lines });
    }
  } catch {
    return null; // not a git repository
  }
  if (offenders.length === 0) return null;

  const firstTimers = offenders.filter((o) => !stopBlocks[o.relPath]);
  for (const { relPath } of offenders) {
    stopBlocks[relPath] = (stopBlocks[relPath] ?? 0) + 1;
  }
  try {
    atomicWriteJson(path, { stopBlocks });
  } catch {
    // Without the count the guard could block forever.
    return null;
  }
  if (DIRECT_DISPATCH_VENDORS.has(ctx.vendor) && firstTimers.length > 0) {
    spawnRefactorAgent(projectDir, sid, firstTimers, config.maxLines);
  }

  const fileList = offenders
    .map((o) => `${o.relPath} (${o.lines} lines)`)
    .join(", ");
  return {
    type: "block",
    reason:
      `[oma refactor-guard] Changed file(s) exceed the ${config.maxLines}-line ` +
      `budget: ${fileList}. Before ending this turn, dispatch the ` +
      `\`refactor-engineer\` subagent to split each file into smaller, ` +
      `cohesive modules (native Agent tool when the runtime supports it, ` +
      `otherwise \`oma agent spawn refactor-engineer\`). The refactor must be ` +
      `behavior-preserving and land as refactor-only changes. Adjust via ` +
      `\`refactor_guard.max_lines\` / \`refactor_guard.enabled\` in ` +
      `.agents/oma-config.yaml.`,
  };
}

/**
 * Detached, fire-and-forget cross-vendor dispatch of the refactor agent.
 * Resolves `oma` from PATH; silently skips when unavailable (fail-open — the
 * hook must never crash the host loop). stdio is ignored so the child cannot
 * outlive-block the hook process.
 */
function spawnRefactorAgent(
  projectDir: string,
  sid: string,
  offenders: Array<{ relPath: string; lines: number }>,
  maxLines: number,
): void {
  try {
    const files = offenders
      .map((o) => `${o.relPath} (${o.lines} lines)`)
      .join(", ");
    const prompt =
      `Refactor the following file(s) so each is at most ${maxLines} lines, ` +
      `splitting them into smaller cohesive modules. The refactor must be ` +
      `behavior-preserving and land as refactor-only changes: ${files}`;
    const child = spawn(
      "oma",
      [
        "agent",
        "spawn",
        "refactor-engineer",
        prompt,
        sid,
        "--workspace",
        projectDir,
      ],
      { detached: true, stdio: "ignore" },
    );
    // ENOENT (oma not on PATH) surfaces as an async 'error' event, not a
    // synchronous throw — swallow it or it crashes the hook process.
    child.on("error", () => {});
    child.unref();
  } catch {
    // Synchronous spawn failure — fail-open.
  }
}
