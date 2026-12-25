/**
 * oh-my-agent — Stop Hook (Persistent Mode)
 *
 * Works with: Claude Code (Stop), Codex CLI (Stop)
 *
 * Prevents the agent from stopping while a long-running workflow
 * (ultrawork, work, oma-mode) is active.
 */

import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import {
  existsSync,
  readdirSync,
  readFileSync,
  statSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import {
  captureCodeFingerprint,
  sameCodeFingerprint,
} from "./code-fingerprint.ts";
import { UNKNOWN_SESSION_ID } from "./constants.ts";
import {
  deactivateAllPersistentModes,
  normalizeForMatching,
  stripSystemEchoes,
} from "./keyword-detector.ts";
import { hasOpenSubagents } from "./open-subagents.ts";
import { isOrcaSession } from "./orca-session.ts";
import embeddedTriggers from "./triggers.json" with { type: "json" };
import type {
  HandlerCtx,
  HandlerResult,
  HookInput,
  ModeGoal,
  ModeState,
} from "./types.ts";
import type { MissingDecision } from "./workflow-decisions.ts";
import { DEACTIVATION_PHRASES } from "./workflow-stop.ts";

const MAX_REINFORCEMENTS = 5;

/**
 * A workflow without a user message or a Stop for this long is an orphan: its
 * session crashed or was closed.
 */
const ORPHAN_STATE_HOURS = 24;

// ── Goal contract: deterministic stop gate + wall-clock budget ─
// (design-prime-agent-adoption Track B — no-exec-of-agent-writable-strings)

/**
 * The only gate values the Stop hook will ever execute. Each maps to a
 * package.json script of the same name, run as an argv array WITHOUT a shell.
 * The gate value lives in an agent-writable state file; executing anything
 * outside this allowlist would be an arbitrary-command path that bypasses the
 * PreToolUse permission layer. Never widen this to free-form strings.
 */
const GATE_KEYWORDS = new Set(["typecheck", "test", "lint"]);

/**
 * Gates the hook itself proposes as proof of finished work, in this order. A
 * test suite runs only when the user or a workflow asks for it.
 */
const PROOF_GATES = ["typecheck", "lint"];

const ABANDON_HINT = `To abandon instead, ask the user to say "workflow done".`;

/**
 * Hard cap on a gate run. The Stop budget chain, smallest to largest, keeps a
 * gate inside the hook so THIS code stops it — never the vendor, which would
 * kill the hook silently and fail open with nothing recorded:
 *
 *   GATE_TIMEOUT_MS (25s)
 *     < persistent-mode Stop handler timeout in every
 *       `.agents/hooks/variants/*.json` (30s — `oma hook run` races it, and
 *       the pi/opencode bridges spawn this script with the same budget)
 *     < vendor Stop timeout = chain sum + 5s margin
 *       (`chainTimeoutSeconds` in cli/platform/hooks-composer.ts → 40s).
 *
 * `cli/__tests__/hook-timeout-budget.test.ts` locks the chain.
 */
export const GATE_TIMEOUT_MS = 25_000;

/** Below this much remaining budget a gate is deferred instead of started. */
const MIN_GATE_RUN_MS = 1_000;

/** After the gate exits, wait this long for its pipes to drain. */
const EXIT_FLUSH_GRACE_MS = 500;

/** Tail of gate output carried back into the block reason. */
const GATE_OUTPUT_TAIL_CHARS = 2_000;

/** Rolling output buffer; trimmed to its latter half when exceeded. */
const GATE_OUTPUT_BUFFER_CHARS = 64_000;

/** Signals that, aimed at this hook process, must take the gate run down too. */
const FORWARDED_SIGNALS: NodeJS.Signals[] = ["SIGTERM", "SIGINT", "SIGHUP"];

/**
 * Effective gate budget in ms. `OMA_GATE_TIMEOUT_MS` may only LOWER it
 * (tests, slow CI): raising it past the handler budget would bring back the
 * silent vendor kill.
 */
export function gateTimeoutMs(): number {
  const raw = Number(process.env.OMA_GATE_TIMEOUT_MS);
  return Number.isFinite(raw) && raw > 0
    ? Math.min(raw, GATE_TIMEOUT_MS)
    : GATE_TIMEOUT_MS;
}

/** `25s`, `0.5s` — budget wording for block reasons. */
function formatSeconds(ms: number): string {
  return `${Number((ms / 1000).toFixed(1))}s`;
}

/**
 * Resolve an allowlisted gate keyword to a package-runner argv, or null when
 * the keyword is not allowlisted, package.json is absent, or it defines no
 * script of that name. Pure node:fs — no shell, no third-party imports.
 */
export function resolveGateArgv(
  gateKeyword: string,
  projectDir: string,
): string[] | null {
  if (!GATE_KEYWORDS.has(gateKeyword)) return null;
  const pkgPath = join(projectDir, "package.json");
  if (!existsSync(pkgPath)) return null;
  try {
    const pkg = JSON.parse(readFileSync(pkgPath, "utf-8")) as {
      scripts?: Record<string, unknown>;
    };
    if (typeof pkg.scripts?.[gateKeyword] !== "string") return null;
  } catch {
    return null;
  }
  if (
    existsSync(join(projectDir, "bun.lock")) ||
    existsSync(join(projectDir, "bun.lockb"))
  ) {
    return ["bun", "run", gateKeyword];
  }
  if (existsSync(join(projectDir, "pnpm-lock.yaml"))) {
    return ["pnpm", "run", gateKeyword];
  }
  if (existsSync(join(projectDir, "yarn.lock"))) {
    return ["yarn", gateKeyword];
  }
  return ["npm", "run", gateKeyword];
}

export interface GateRunResult {
  passed: boolean;
  timedOut: boolean;
  outputTail: string;
}

/**
 * Stop a gate run and everything it forked. POSIX gates lead their own
 * process group (spawned detached), so the negative pid also reaches the
 * test-runner workers; Windows has no process groups — taskkill /T walks the
 * tree. `leaderAlive: false` (after exit) never falls back to the bare pid,
 * which the OS may already have handed to an unrelated process.
 */
function killGateTree(pid: number | undefined, leaderAlive: boolean): void {
  if (!pid) return;
  if (process.platform === "win32") {
    if (!leaderAlive) return;
    try {
      spawnSync("taskkill", ["/pid", String(pid), "/T", "/F"], {
        stdio: "ignore",
        windowsHide: true,
      });
    } catch {
      // already gone
    }
    return;
  }
  try {
    process.kill(-pid, "SIGKILL");
  } catch {
    if (!leaderAlive) return;
    try {
      process.kill(pid, "SIGKILL");
    } catch {
      // already gone
    }
  }
}

/**
 * Run a resolved gate argv with a hard timeout. Async so the dispatcher's
 * per-handler timeout can still preempt it; on timeout, or when this hook
 * process is itself signalled (vendor kill, Ctrl-C), the whole gate process
 * tree is killed — no orphaned test runners.
 *
 * POSIX: no shell — the argv is executed directly. win32: npm/pnpm/yarn
 * resolve to `.cmd` shims, which Node >= 18.20 refuses to spawn without a
 * shell (EINVAL/ENOENT), so those runners go through the system shell.
 * Injection-safe HERE because the argv is fully allowlisted by
 * resolveGateArgv: `command` ∈ {bun, npm, pnpm, yarn} and the only other
 * token is `gateKeyword` ∈ {typecheck, test, lint}. No agent-writable string
 * ever reaches this spawn. `bun` is a real `.exe` and stays shell-less;
 * taskkill /T still reaps the shell's whole child tree on timeout.
 */
export function runGateCommand(
  argv: string[],
  projectDir: string,
  timeoutMs: number = gateTimeoutMs(),
): Promise<GateRunResult> {
  const [command, ...args] = argv;
  return new Promise((resolve) => {
    let output = "";
    let timedOut = false;
    let settled = false;
    let exitCode: number | null = null;
    let spawnError = "";
    let child: ChildProcess | undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let flushTimer: ReturnType<typeof setTimeout> | undefined;

    const append = (chunk: Buffer | string): void => {
      output += chunk.toString();
      if (output.length > GATE_OUTPUT_BUFFER_CHARS) {
        output = output.slice(-GATE_OUTPUT_BUFFER_CHARS / 2);
      }
    };
    const onSignal = (signal: NodeJS.Signals): void => {
      killGateTree(child?.pid, true);
      // Keep the signal's default effect when nothing else handles it.
      if (process.listenerCount(signal) <= 1) {
        detachSignals();
        process.kill(process.pid, signal);
      }
    };
    const detachSignals = (): void => {
      for (const signal of FORWARDED_SIGNALS) {
        process.removeListener(signal, onSignal);
      }
    };
    const finish = (): void => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      clearTimeout(flushTimer);
      detachSignals();
      if (spawnError) append(`\n${spawnError}`);
      resolve({
        passed: exitCode === 0 && !timedOut && !spawnError,
        timedOut,
        outputTail: output.trim().slice(-GATE_OUTPUT_TAIL_CHARS),
      });
    };

    try {
      child = spawn(command as string, args, {
        cwd: projectDir,
        detached: process.platform !== "win32",
        stdio: ["ignore", "pipe", "pipe"],
        windowsHide: true,
        // .cmd shims (npm/pnpm/yarn) need a shell on win32; argv is allowlisted.
        shell: process.platform === "win32" && command !== "bun",
      });
    } catch (error) {
      spawnError = error instanceof Error ? error.message : String(error);
      finish();
      return;
    }
    const gate = child;
    for (const signal of FORWARDED_SIGNALS) process.on(signal, onSignal);
    gate.stdout?.on("data", append);
    gate.stderr?.on("data", append);
    timer = setTimeout(() => {
      timedOut = true;
      killGateTree(gate.pid, true);
    }, timeoutMs);
    gate.on("error", (error) => {
      spawnError = error.message;
      finish();
    });
    gate.on("exit", (code) => {
      exitCode = code;
      // The verdict is the leader's exit code. Give its pipes a moment to
      // drain, then settle even if a straggler still holds stdout open.
      flushTimer = setTimeout(() => {
        killGateTree(gate.pid, false);
        finish();
      }, EXIT_FLUSH_GRACE_MS);
    });
    gate.on("close", (code) => {
      exitCode ??= code;
      // Reap stragglers the runner left in its group (leaked workers, servers).
      killGateTree(gate.pid, false);
      finish();
    });
  });
}

/** True when the goal's wall-clock budget (from activatedAt) is exhausted. */
export function isBudgetExhausted(state: ModeState): boolean {
  const minutes = state.goal?.budget?.wallClockMinutes;
  if (
    typeof minutes !== "number" ||
    !Number.isFinite(minutes) ||
    minutes <= 0
  ) {
    return false;
  }
  const elapsedMs = Date.now() - new Date(state.activatedAt).getTime();
  return elapsedMs >= minutes * 60_000;
}

/**
 * Emit a gate event onto the L1 trail recorded at activation. Best-effort:
 * older state files carry no omaSid, and event emission must never break the
 * Stop decision itself.
 */
async function emitGateEvent(
  projectDir: string,
  state: ModeState,
  kind: "gate.passed" | "gate.failed",
  payload: Record<string, unknown>,
): Promise<void> {
  if (!state.omaSid) return;
  try {
    const { emitEvent } = await import("./state-emit.ts");
    await emitEvent(projectDir, state.omaSid, {
      kind,
      payload: {
        workflow: state.workflow,
        ...("head" in payload ? {} : await captureCodeFingerprint(projectDir)),
        ...payload,
      },
    });
  } catch {
    // best-effort — never let event I/O change the stop decision
  }
}

/** The end that the agent declared with `oma goal set --end`, or null. */
function declaredEnd(state: ModeState): NonNullable<ModeGoal["end"]> | null {
  const end = state.goal?.end;
  return (end?.status === "partial" || end?.status === "failed") &&
    typeof end.reason === "string"
    ? end
    : null;
}

/** The decisions that the run has not recorded; none when that is unreadable. */
async function unrecordedDecisions(
  projectDir: string,
  workflow: string,
  sid: string | undefined,
  completed: boolean,
): Promise<MissingDecision[]> {
  if (!sid) return [];
  try {
    const { missingDecisions } = await import("./workflow-decisions.ts");
    return missingDecisions({ projectDir, sid, workflow, completed });
  } catch {
    return [];
  }
}

/**
 * The block that asks for the decisions that the run has not recorded, or null.
 * It comes once: a step that did not take place has none. What is missing at the
 * next stop as well goes into the session record.
 */
async function askForDecisions(
  projectDir: string,
  sessionId: string,
  workflow: string,
  state: ModeState,
  completed: boolean,
): Promise<HandlerResult | null> {
  const { omaSid: sid } = state;
  const missing = await unrecordedDecisions(
    projectDir,
    workflow,
    sid,
    completed,
  );
  const [first] = missing;
  if (!sid || !first) return null;

  if (!state.decisionsAsked) {
    state.decisionsAsked = true;
    saveModeState(projectDir, workflow, sessionId, state);
    return {
      type: "block",
      reason: [
        `[OMA PERSISTENT MODE: ${workflow.toUpperCase()}]`,
        `Not recorded before the end of /${workflow}:`,
        ...missing.map(
          ({ subject, instanceId }) => `  ${subject}: ${instanceId}`,
        ),
        `Record each with \`oma state emit\`, as .agents/workflows/${first.subject.split(".")[0]}.md shows, and stop again.`,
        "Leave out a decision that was never made. This question comes once.",
      ].join("\n"),
    };
  }

  try {
    const { emitEvent } = await import("./state-emit.ts");
    for (const { subject, instanceId } of missing) {
      const [owner, checkpoint] = subject.split(".");
      await emitEvent(projectDir, sid, {
        kind: "decision.missing",
        payload: {
          workflow: owner,
          checkpoint,
          instanceId,
          missing: [{ subject }],
          remediation: "Record it with `oma state emit`.",
        },
      });
    }
  } catch {
    // best-effort, as with the gate events
  }
  return null;
}

interface SessionEnding {
  state: ModeState;
  status: "completed" | "failed";
  reason: string;
  /** In words, when the reason is one of several. */
  summary?: string;
}

async function finishPersistentSessions(
  projectDir: string,
  sessionId: string,
  endings: SessionEnding[],
): Promise<void> {
  const bySid = new Map<string, SessionEnding>();
  for (const ending of endings) {
    const sid = ending.state.omaSid;
    if (!sid) continue;
    const previous = bySid.get(sid);
    if (previous?.status !== "failed") bySid.set(sid, ending);
  }
  for (const [sid, ending] of bySid) {
    // Several persistent workflows can share one L1 session. Keep it active
    // while any sibling mode still needs work or a gate retry.
    if (
      loadPersistentWorkflows().some(
        (workflow) =>
          readModeState(projectDir, workflow, sessionId)?.omaSid === sid,
      )
    )
      continue;
    try {
      const { readEvents } = await import("./state-core.ts");
      const { emitEvent } = await import("./state-emit.ts");
      const previousStopFailure =
        ending.reason === "workflow_done"
          ? undefined
          : readEvents(projectDir, sid).findLast(
              (event) =>
                event.kind === "gate.failed" &&
                ["budget_exhausted", "reinforcement_exhausted"].includes(
                  String(event.payload?.reason ?? ""),
                ),
            );
      await emitEvent(projectDir, sid, {
        kind: "session.ended",
        payload: {
          workflow: ending.state.workflow,
          status: previousStopFailure ? "failed" : ending.status,
          reason: previousStopFailure
            ? String(previousStopFailure.payload?.reason)
            : ending.reason,
          ...(ending.summary ? { summary: ending.summary } : {}),
        },
      });
    } catch (error) {
      process.stderr.write(
        `[oma] Could not record the end of ${sid}: ${error instanceof Error ? error.message : String(error)}\n`,
      );
      continue;
    }
    // Summary export is optional and follows successful terminal persistence.
    try {
      const { exportSessionSummary } = await import("./session-summary.ts");
      await exportSessionSummary({ projectDir, sid });
    } catch {
      // Optional export failure must not undo the terminal event or stop.
    }
  }
}

// ── Config Loading ────────────────────────────────────────────

interface TriggerConfig {
  workflows: Record<string, { persistent: boolean }>;
}

/**
 * Persistent workflows that no longer ship. Nothing activates or blocks on
 * them, but a project upgraded mid-session can still hold their state files,
 * so the orphan sweep keeps recognising the prefix.
 */
const RETIRED_PERSISTENT_WORKFLOWS = ["orchestrate", "ralph"];

function loadPersistentWorkflows(): string[] {
  try {
    const config = embeddedTriggers as TriggerConfig;
    return Object.entries(config.workflows)
      .filter(([, def]) => def.persistent)
      .map(([name]) => name);
  } catch {
    return ["ultrawork", "work", "oma-mode"];
  }
}

// ── State ─────────────────────────────────────────────────────

function getStateDir(projectDir: string): string {
  return join(projectDir, ".agents", "state");
}

function readModeState(
  projectDir: string,
  workflow: string,
  sessionId: string,
): ModeState | null {
  const path = join(
    getStateDir(projectDir),
    `${workflow}-state-${sessionId}.json`,
  );
  if (!existsSync(path)) return null;
  try {
    return JSON.parse(readFileSync(path, "utf-8")) as ModeState;
  } catch {
    return null;
  }
}

export function deactivate(
  projectDir: string,
  workflow: string,
  sessionId: string,
): void {
  const path = join(
    getStateDir(projectDir),
    `${workflow}-state-${sessionId}.json`,
  );
  if (existsSync(path)) unlinkSync(path);
}

/**
 * H4 guard: true ONLY when `text` is a deactivation phrase standing alone —
 * never a substring of a longer narration.
 *
 * `stopWish` reads a genuine USER prompt. Assistant/response/transcript text
 * narrates: "the workflow completed successfully" contains "workflow
 * complete", and the hook's OWN block reason contains `say "workflow done"`,
 * which vendors that echo prior messages would feed back into the next Stop.
 *
 * This matcher (1) strips oma's system-echo lines, then (2) requires the whole
 * remaining text — modulo surrounding quotes/whitespace and trailing sentence
 * punctuation — to EQUAL a phrase. Embedded narration therefore never matches.
 */
export function isStandaloneDeactivation(text: string): boolean {
  const cleaned = normalizeForMatching(stripSystemEchoes(text)).trim();
  if (!cleaned) return false;
  const core = cleaned
    .replace(/^[\s"'“”‘’]+/, "")
    .replace(/[\s"'“”‘’.!?。！？]+$/, "")
    .trim();
  if (!core) return false;
  return Object.values(DEACTIVATION_PHRASES)
    .flat()
    .some((phrase) => normalizeForMatching(phrase) === core);
}

/** Last sign of life in a state file, or its mtime when that is unreadable. */
function stateTimestampMs(path: string): number {
  try {
    const parsed = JSON.parse(readFileSync(path, "utf-8")) as {
      activatedAt?: unknown;
      lastActiveAt?: unknown;
    };
    const last = parsed?.lastActiveAt ?? parsed?.activatedAt;
    const ms = typeof last === "string" ? Date.parse(last) : Number.NaN;
    if (Number.isFinite(ms)) return ms;
  } catch {
    // corrupt or half-written — judge by mtime instead
  }
  return statSync(path).mtimeMs;
}

/**
 * Remove persistent-workflow state files of OTHER sessions that are silent
 * since ORPHAN_STATE_HOURS. Only that session's own Stop deletes its file, so a
 * session that ended without one (crash, closed terminal) left it behind
 * forever. The current session's file is never touched. Returns the removed
 * file names; best-effort, never throws.
 */
export function sweepOrphanedModeStates(
  projectDir: string,
  currentSessionId: string,
  now: number = Date.now(),
): string[] {
  const stateDir = getStateDir(projectDir);
  let files: string[];
  try {
    files = readdirSync(stateDir);
  } catch {
    return [];
  }
  const prefixes = [
    ...loadPersistentWorkflows(),
    ...RETIRED_PERSISTENT_WORKFLOWS,
  ].map((w) => `${w}-state-`);
  const cutoff = now - ORPHAN_STATE_HOURS * 60 * 60 * 1000;
  const removed: string[] = [];
  for (const file of files) {
    if (!file.endsWith(".json")) continue;
    const prefix = prefixes.find((p) => file.startsWith(p));
    if (!prefix) continue;
    const sid = file.slice(prefix.length, -".json".length);
    if (!sid || sid === currentSessionId) continue;
    const path = join(stateDir, file);
    try {
      if (stateTimestampMs(path) < cutoff) {
        unlinkSync(path);
        removed.push(file);
      }
    } catch {
      // raced with another remover or unreadable — leave it
    }
  }
  return removed;
}

/** Write the state back; every Stop is a sign of life. */
function saveModeState(
  projectDir: string,
  workflow: string,
  sessionId: string,
  state: ModeState,
): void {
  state.lastActiveAt = new Date().toISOString();
  writeFileSync(
    join(getStateDir(projectDir), `${workflow}-state-${sessionId}.json`),
    JSON.stringify(state, null, 2),
  );
}

function incrementReinforcement(
  projectDir: string,
  workflow: string,
  sessionId: string,
  state: ModeState,
): void {
  // Coalesce malformed/hand-edited state files (missing field -> NaN forever).
  state.reinforcementCount = (Number(state.reinforcementCount) || 0) + 1;
  saveModeState(projectDir, workflow, sessionId, state);
}

// ── Pure handler (canonical ABI) ─────────────────────────────

/**
 * Pure decision function — the single logic source for persistent-mode blocking.
 *
 * Returns a `block` HandlerResult when a persistent workflow is still active and
 * the stop should be blocked, or `null` when no workflow is active, the session
 * waits for its workers, the user asked it to wait, or every workflow has used
 * up its reinforcements.
 *
 * Deactivation (H4): a genuine user "workflow done" arrives through the PROMPT
 * hook (keyword-detector's run() → deactivateAllPersistentModes), which deletes
 * the state file BEFORE Stop fires. Assistant/response/transcript text must
 * NEVER deactivate — narration like "the workflow completed successfully" and
 * the hook's own echoed block reason both contain the phrases. The sole vendor
 * with no prompt-submit event is commandcode (commandcode.json registers only
 * SessionStart/PostToolUse/Stop), so it alone keeps a guarded fallback: the
 * response text must be a STANDALONE phrase after system echoes are stripped
 * (isStandaloneDeactivation). Every other vendor ignores `responseText`.
 *
 * `ctx.cwd` must be the resolved git-root project directory;
 * `ctx.sid` is the vendor session id.
 */
export async function run(
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  if (input.kind !== "stop") return null;

  const { cwd: projectDir, sid: sessionId = UNKNOWN_SESSION_ID } = ctx;

  // Every gate in this Stop shares one budget so the chain stays inside the
  // persistent-mode handler timeout (see GATE_TIMEOUT_MS).
  const gateBudgetMs = gateTimeoutMs();
  const gateDeadline = Date.now() + gateBudgetMs;
  let gateRanThisStop = false;

  // Housekeeping: other sessions' long-dead persistent state.
  sweepOrphanedModeStates(projectDir, sessionId);

  // A stop event whose session id resolves to the fallback cannot be isolated:
  // blocking on an `-unknown` state file would freeze unrelated sessions that
  // also lack a resolvable id. Sweep any such orphan files (they should no
  // longer be created — see activateMode) and never block under this id.
  if (sessionId === UNKNOWN_SESSION_ID) {
    deactivateAllPersistentModes(projectDir, UNKNOWN_SESSION_ID);
    return null;
  }

  // H4: a deactivation phrase may arrive in the stop payload's response text
  // (standalone pi/antigravity stdin, or vendors without a prompt-submit
  // event). It deactivates ONLY as a STANDALONE phrase after oma's system
  // echoes are stripped (isStandaloneDeactivation): assistant narration like
  // "the workflow completed successfully" is a substring and never matches,
  // and the hook's own block reason (which contains "workflow done") is
  // removed by stripSystemEchoes before matching.
  if (input.responseText && isStandaloneDeactivation(input.responseText)) {
    const endings = loadPersistentWorkflows()
      .map((workflow) => readModeState(projectDir, workflow, sessionId))
      .filter((state): state is ModeState => state !== null)
      .map(
        (state): SessionEnding => ({
          state,
          status: "completed",
          reason: "workflow_done",
        }),
      );
    deactivateAllPersistentModes(projectDir, sessionId);
    await finishPersistentSessions(projectDir, sessionId, endings);
    return null;
  }

  // Somebody still works for this session: it waits, it did not stall. An Orca
  // worker is a session of its own that this hook cannot see, so every stop
  // inside Orca counts as waiting.
  const waiting =
    isOrcaSession() ||
    (input.backgroundWork ?? hasOpenSubagents(projectDir, sessionId));

  const persistentWorkflows = loadPersistentWorkflows();
  const endings: SessionEnding[] = [];

  for (const workflow of persistentWorkflows) {
    const state = readModeState(projectDir, workflow, sessionId);
    if (!state) continue;

    // (1) Wall-clock budget: exhausted → failed terminal stop. A machine
    // verdict, not model discretion — the stop is allowed and the exhaustion
    // is recorded on the L1 trail.
    if (isBudgetExhausted(state)) {
      deactivate(projectDir, workflow, sessionId);
      await emitGateEvent(projectDir, state, "gate.failed", {
        gate: "budget",
        reason: "budget_exhausted",
        summary: `wall-clock budget (${state.goal?.budget?.wallClockMinutes}m) exhausted for /${workflow}; stopping with failed status`,
      });
      endings.push({ state, status: "failed", reason: "budget_exhausted" });
      continue;
    }

    // The agent ends the run without completing it. It says so, so it does not
    // wait for anyone.
    const end = declaredEnd(state);
    if (end) {
      const question = await askForDecisions(
        projectDir,
        sessionId,
        workflow,
        state,
        false,
      );
      if (question) {
        await finishPersistentSessions(projectDir, sessionId, endings);
        return question;
      }
      deactivate(projectDir, workflow, sessionId);
      endings.push({
        state,
        status: "failed",
        reason: `ended_${end.status}`,
        summary: end.reason,
      });
      continue;
    }

    if (waiting || state.paused) {
      saveModeState(projectDir, workflow, sessionId, state);
      continue;
    }

    if (state.reinforcementCount >= MAX_REINFORCEMENTS) {
      deactivate(projectDir, workflow, sessionId);
      const reason = "reinforcement_exhausted";
      await emitGateEvent(projectDir, state, "gate.failed", {
        gate: "persistent-mode",
        reason,
        summary: `persistent stop released for /${workflow}: ${reason}`,
      });
      endings.push({
        state,
        status: "failed",
        reason,
      });
      continue;
    }

    const goalSet = `oma goal set --workflow ${workflow} --session-id ${sessionId}`;
    const partialHint = `If a limit of the workflow or a missing permission ended it: report it as partial, run \`${goalSet} --end partial --reason "<what ended it>"\` and stop again.`;

    // (2) Deterministic completion gate. Only allowlisted keywords resolve to
    // a runnable argv; anything else (including free-form shell strings an
    // agent may have written into the state file) is NEVER executed and falls
    // through to the plain reinforcement block below.
    const gateKeyword = state.goal?.completion?.gate;
    let ignoredGateNote = "";
    if (gateKeyword) {
      const argv = resolveGateArgv(gateKeyword, projectDir);
      if (argv) {
        const fingerprint = await captureCodeFingerprint(projectDir);
        const budgetMs = Math.max(1, gateDeadline - Date.now());
        if (gateRanThisStop && budgetMs < MIN_GATE_RUN_MS) {
          // An earlier workflow's gate spent this Stop's budget. That gate's
          // workflow is now settled, so the next Stop runs this one in full —
          // not a failure, no reinforcement charged.
          saveModeState(projectDir, workflow, sessionId, state);
          await finishPersistentSessions(projectDir, sessionId, endings);
          return {
            type: "block",
            reason: [
              `[OMA PERSISTENT MODE: ${workflow.toUpperCase()}]`,
              `Stop gate '${gateKeyword}' deferred: another gate used this stop's ${formatSeconds(gateBudgetMs)} gate budget.`,
              `Finish your current step and stop again — the gate runs then.`,
              ABANDON_HINT,
            ].join("\n"),
          };
        }
        gateRanThisStop = true;
        const gate = await runGateCommand(argv, projectDir, budgetMs);
        const codeChanged = !sameCodeFingerprint(
          fingerprint,
          await captureCodeFingerprint(projectDir),
        );
        if (gate.passed && !codeChanged) {
          const question = await askForDecisions(
            projectDir,
            sessionId,
            workflow,
            state,
            true,
          );
          if (question) {
            await finishPersistentSessions(projectDir, sessionId, endings);
            return question;
          }
          // The gate is the mechanical proof of completion: allow the stop.
          deactivate(projectDir, workflow, sessionId);
          await emitGateEvent(projectDir, state, "gate.passed", {
            ...fingerprint,
            gate: gateKeyword,
            summary: `stop gate '${gateKeyword}' passed for /${workflow}`,
          });
          endings.push({
            state,
            status: "completed",
            reason: "completion_gate_passed",
          });
          continue;
        }
        // Failure and timeout both count toward MAX_REINFORCEMENTS so a
        // permanently red (or permanently slow) gate cannot block stops
        // forever. Recorded before anything else can go wrong.
        incrementReinforcement(projectDir, workflow, sessionId, state);
        const budget = formatSeconds(gateBudgetMs);
        await emitGateEvent(projectDir, state, "gate.failed", {
          ...fingerprint,
          gate: gateKeyword,
          timedOut: gate.timedOut,
          ...(gate.timedOut ? { budgetMs } : {}),
          // cli/state/event-spec.md: gate.failed payload requires {gate, reason}.
          reason: codeChanged
            ? "code_changed_during_gate"
            : gate.timedOut
              ? "gate_timeout"
              : "gate_failed",
          summary: codeChanged
            ? "code changed during gate"
            : gate.timedOut
              ? `stop gate '${gateKeyword}' timed out after ${budget} (Stop-hook gate budget) for /${workflow}`
              : `stop gate '${gateKeyword}' failed for /${workflow}`,
        });
        const quicker = ["lint", "typecheck"]
          .filter((keyword) => keyword !== gateKeyword)
          .map((keyword) => `\`${goalSet} --gate ${keyword}\``)
          .join(" or ");
        const reason = [
          `[OMA PERSISTENT MODE: ${workflow.toUpperCase()}]`,
          gate.timedOut
            ? `Stop gate '${gateKeyword}' timed out after ${budget} — the Stop-hook gate budget — and its process tree was stopped (reinforcement ${state.reinforcementCount}/${MAX_REINFORCEMENTS}).`
            : codeChanged
              ? `Stop gate '${gateKeyword}' FAILED: code changed during gate (reinforcement ${state.reinforcementCount}/${MAX_REINFORCEMENTS}).`
              : `Stop gate '${gateKeyword}' FAILED (reinforcement ${state.reinforcementCount}/${MAX_REINFORCEMENTS}).`,
          gate.timedOut
            ? `A gate runs inside the Stop hook and must finish within ${budget}: make the \`${gateKeyword}\` script faster (e.g. only the affected tests), or switch to a quicker gate with ${quicker}.`
            : codeChanged
              ? "Run the gate again after code changes are finished."
              : `Fix the failures below, then finish the workflow — the stop is allowed only when the gate passes.`,
          gate.outputTail
            ? `--- gate output (tail) ---\n${gate.outputTail}`
            : "",
          partialHint,
          ABANDON_HINT,
        ]
          .filter(Boolean)
          .join("\n");
        await finishPersistentSessions(projectDir, sessionId, endings);
        return { type: "block", reason };
      }
      ignoredGateNote = `Note: configured stop gate ${JSON.stringify(gateKeyword)} is not an allowed keyword (typecheck|test|lint) or has no matching package.json script — it was NOT executed.`;
    }

    incrementReinforcement(projectDir, workflow, sessionId, state);

    const proof = PROOF_GATES.find((gate) => resolveGateArgv(gate, projectDir));
    const stateFile = `.agents/state/${workflow}-state-${sessionId}.json`;
    // Nothing asks for them once the agent has deleted the state file.
    const missing = proof
      ? []
      : await unrecordedDecisions(projectDir, workflow, state.omaSid, true);
    const reason = [
      `[OMA PERSISTENT MODE: ${workflow.toUpperCase()}]`,
      `The /${workflow} workflow is still active (reinforcement ${state.reinforcementCount}/${MAX_REINFORCEMENTS}).`,
      `Read .agents/workflows/${workflow}.md again and compare it with the session record (session-${workflow}*.md).`,
      `Continue at the first step that has no result, and name that step before you go on.`,
      `If all tasks are genuinely complete:`,
      proof
        ? `  1. Prove it: run \`${goalSet} --gate ${proof}\` and stop again. The stop is allowed when the check passes.`
        : missing.length > 0
          ? `  1. Record with \`oma state emit\` what is missing: ${missing.map(({ subject, instanceId }) => `${subject} (${instanceId})`).join(", ")}. Then delete the state file: ${stateFile}`
          : `  1. Delete the state file: ${stateFile}`,
      `  2. Or ask the user to say "워크플로우 완료" / "workflow done"`,
      partialHint,
      ignoredGateNote,
    ]
      .filter(Boolean)
      .join("\n");

    await finishPersistentSessions(projectDir, sessionId, endings);
    return { type: "block", reason };
  }

  await finishPersistentSessions(projectDir, sessionId, endings);
  return null;
}
