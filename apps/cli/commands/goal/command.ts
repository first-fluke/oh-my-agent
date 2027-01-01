import fs from "node:fs";
import path from "node:path";
import type { Command } from "commander";
import {
  type CodeFingerprint,
  captureCodeFingerprint,
  sameCodeFingerprint,
} from "../../../../.agents/hooks/core/code-fingerprint.js";
import {
  getActiveSid,
  listSessionIds,
  readEvents,
  readIndex,
} from "../../state/events.js";
import {
  addOutputOptions,
  printResult,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { registerGoalCycle } from "./cycle.js";

/**
 * Gate keywords the persistent-mode Stop hook is allowed to execute
 * (mirrors GATE_KEYWORDS in `.agents/hooks/core/persistent-mode.ts`).
 * The hook re-validates on every run — this CLI check only fails fast.
 */
const GATE_KEYWORDS = new Set(["typecheck", "test", "lint"]);

/** The ends that need no gate. A completed run proves itself with one. */
const OPEN_ENDS = new Set(["partial", "failed"]);

interface PersistentModeState {
  workflow: string;
  sessionId: string;
  activatedAt: string;
  reinforcementCount: number;
  omaSid?: string;
  goal?: {
    description?: string;
    budget?: { wallClockMinutes?: number };
    completion?: { gate?: string };
    end?: { status: string; reason: string };
  };
}

function findStateFiles(
  projectDir: string,
  workflow?: string,
  session?: string,
): string[] {
  const stateDir = path.join(projectDir, ".agents", "state");
  if (!fs.existsSync(stateDir)) return [];
  return fs
    .readdirSync(stateDir)
    .filter(
      (f) =>
        /-state-.+\.json$/.test(f) &&
        (!workflow || f.startsWith(`${workflow}-state-`)) &&
        (!session || f.endsWith(`-state-${session}.json`)),
    )
    .map((f) => path.join(stateDir, f));
}

function readState(file: string): PersistentModeState {
  return JSON.parse(fs.readFileSync(file, "utf-8"));
}

interface GoalStatusOptions {
  workflow?: string;
  sessionId?: string;
  checkFresh?: boolean;
}

function resolveStatusSid(
  projectDir: string,
  options: GoalStatusOptions,
): string {
  if (!options.workflow && !options.sessionId) {
    const activeSid = getActiveSid(readIndex(projectDir));
    if (activeSid) return activeSid;
  }

  const candidates = findStateFiles(
    projectDir,
    options.workflow,
    options.sessionId,
  );
  if (!candidates.length && options.sessionId && !options.workflow) {
    return options.sessionId;
  }
  if (!candidates.length && !options.sessionId && !options.workflow) {
    const sessions = listSessionIds(projectDir)
      .map((sid) => {
        const events = readEvents(projectDir, sid);
        return {
          sid,
          createdAt:
            events.find((event) => event.kind === "session.created")?.ts ??
            events.at(-1)?.ts ??
            "",
        };
      })
      .sort((a, b) => b.createdAt.localeCompare(a.createdAt));
    if (sessions[0]) return sessions[0].sid;
  }
  if (candidates.length !== 1) {
    throw new Error(
      candidates.length
        ? "unverified (multiple workflows match; select --workflow/--session-id)"
        : "unverified (no session found; select an OMA session with --session-id)",
    );
  }
  const state = readState(candidates[0] as string);
  if (!state.omaSid) {
    throw new Error("unverified (selected workflow has no OMA session id)");
  }
  return state.omaSid;
}

function verifiedFingerprint(
  payload: Record<string, unknown> | undefined,
): CodeFingerprint | undefined {
  if (
    typeof payload?.head !== "string" ||
    !payload.head ||
    typeof payload.dirty !== "boolean" ||
    typeof payload.treeHash !== "string" ||
    !payload.treeHash
  ) {
    return undefined;
  }
  return {
    head: payload.head,
    dirty: payload.dirty,
    treeHash: payload.treeHash,
  };
}

function registerGoalStatus(program: Command): void {
  addOutputOptions(
    program
      .command("goal:status")
      .description("Show the latest gate pass for an OMA session")
      .option("--workflow <name>", "Persistent workflow to inspect")
      .option(
        "--session-id <id>",
        "OMA session id or vendor session id suffix of a persistent state file",
      )
      .option(
        "--check-fresh",
        "Verify that the latest gate pass checked the current commit and tree",
      ),
  ).action(
    runAction(
      async (options) => {
        const projectDir = resolveProjectRoot();
        const sid = resolveStatusSid(projectDir, options);
        const latestPass = readEvents(projectDir, sid)
          .filter((event) => event.kind === "gate.passed")
          .at(-1);
        let status = "passed";
        let message = `Gate ${String(latestPass?.payload?.gate ?? "unknown")} passed in session ${sid}`;
        let current: CodeFingerprint | undefined;
        const recorded = verifiedFingerprint(latestPass?.payload);

        if (!latestPass) {
          status = "unverified";
          message = "unverified (no gate.passed event in session)";
        } else if (options.checkFresh) {
          if (!recorded) {
            status = "unverified";
            message =
              "unverified (latest gate pass has no complete git fingerprint)";
          } else {
            current = await captureCodeFingerprint(projectDir);
            if (!current.head || !current.treeHash) {
              status = "unverified";
              message = "unverified (current git fingerprint is unavailable)";
            } else if (recorded.head !== current.head) {
              status = "stale";
              message = "stale (head moved)";
            } else if (!sameCodeFingerprint(recorded, current)) {
              status = "stale";
              message = "stale (tree changed)";
            } else {
              status = "fresh";
              message = "fresh";
            }
          }
        }

        printResult(
          options,
          {
            sid,
            status,
            message,
            eventId: latestPass?.eventId,
            gate: latestPass?.payload?.gate,
            fingerprint: recorded,
            current,
          },
          () => message,
        );
        if (status === "stale" || status === "unverified") process.exitCode = 1;
      },
      { supportsJsonOutput: true },
    ),
  );
}

export function registerGoal(program: Command): void {
  registerGoalStatus(program);
  registerGoalCycle(program);
  addOutputOptions(
    program
      .command("goal:set")
      .description(
        "Attach a goal contract (deterministic stop gate / wall-clock budget) to an active persistent workflow",
      )
      .option(
        "--workflow <name>",
        "Persistent workflow to target (required when several are active)",
      )
      .option(
        "--session <id>",
        "Session of the run, or the vendor session id suffix of its state file",
      )
      .option(
        "--gate <keyword>",
        "Stop gate keyword: typecheck | test | lint (maps to the package.json script of that name; free-form commands are rejected)",
      )
      .option(
        "--budget-minutes <n>",
        "Wall-clock budget in minutes from activation; exceeding it allows an honest partial stop",
      )
      .option(
        "--end <status>",
        "End a run that is not complete: partial | failed (with --session-id and --reason). The next stop ends the workflow",
      )
      .option("--reason <text>", "What ended the run (with --end)")
      .option("--description <text>", "Human description of the objective"),
  ).action(
    runAction(
      (options) => {
        const { gate, description, workflow, session, end } = options;
        const reason = options.reason?.trim();
        if (gate && !GATE_KEYWORDS.has(gate))
          throw new Error(
            `--gate must be one of: ${[...GATE_KEYWORDS].join(", ")} (got ${JSON.stringify(gate)}). ` +
              "Free-form commands are intentionally not supported: the gate value lives in an agent-writable state file and is executed by the Stop hook.",
          );
        const minutes = options.budgetMinutes && Number(options.budgetMinutes);
        if (minutes !== undefined && !(minutes > 0 && Number.isFinite(minutes)))
          throw new Error("--budget-minutes must be a positive number");
        if (end && !OPEN_ENDS.has(end))
          throw new Error(
            `--end must be one of: ${[...OPEN_ENDS].join(", ")} (got ${JSON.stringify(end)}). A completed run is proved with --gate.`,
          );
        if (Boolean(end) !== Boolean(reason))
          throw new Error("--end and --reason belong together");
        if (end && !session)
          throw new Error(
            "--end needs --session-id, so that it cannot end the run of another chat",
          );
        if (!gate && !minutes && !description && !end)
          throw new Error(
            "Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description",
          );
        const root = resolveProjectRoot();
        const named = findStateFiles(root, workflow, session);
        const [file, ...others] =
          session && named.length === 0
            ? findStateFiles(root, workflow).filter(
                (candidate) => readState(candidate).omaSid === session,
              )
            : named;
        if (!file)
          throw new Error(
            "No active persistent-workflow state file found. Start a persistent workflow (ultrawork/work/oma-mode) first, or check --workflow/--session-id.",
          );
        if (others.length > 0)
          throw new Error(
            `Multiple active state files match — disambiguate with --workflow/--session-id:\n${[file, ...others].map((f) => `  ${path.basename(f)}`).join("\n")}`,
          );
        const state = readState(file);
        const goal = { ...state.goal };
        if (description) goal.description = description;
        if (minutes)
          goal.budget = { ...goal.budget, wallClockMinutes: minutes };
        if (gate) goal.completion = { ...goal.completion, gate };
        if (end && reason) goal.end = { status: end, reason };
        fs.writeFileSync(file, JSON.stringify({ ...state, goal }, null, 2));
        printResult(options, { file: path.basename(file), goal }, () =>
          [
            `Goal contract written to ${path.basename(file)}:`,
            goal.description && `  description: ${goal.description}`,
            goal.completion?.gate &&
              `  stop gate: ${goal.completion.gate} (stop is allowed only when this package script passes)`,
            goal.budget?.wallClockMinutes &&
              `  budget: ${goal.budget.wallClockMinutes} minutes wall-clock (exceeding it allows an honest partial stop)`,
            goal.end &&
              `  end: ${goal.end.status} (${goal.end.reason}); the next stop ends the workflow`,
          ]
            .filter(Boolean)
            .join("\n"),
        );
      },
      { supportsJsonOutput: true },
    ),
  );
}
