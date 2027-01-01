import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, posix, relative } from "node:path";
import { AGENTS_RESULTS_DIR } from "../constants/paths.js";
import { getCoordinationStoreDirs } from "../io/memory.js";
import { loadUserConfig } from "../io/runtime-dispatch/config-loader.js";
import { detectRuntimeVendor } from "../io/runtime-dispatch/detect.js";
import { resolveAgentPlanFromConfig } from "../io/runtime-dispatch/resolve-plan.js";
import { normalizeAgentId } from "../platform/agent-config/agent-ids.js";
import type { OmaConfig } from "../platform/agent-config.js";
import {
  type AgentRun,
  listAgentRuns,
  resultEvidenceValid,
} from "./agent-results.js";
import { emitEventWithMemory, getActiveSid, readIndex } from "./events.js";
import { changedInputs, FilesNow, inBrackets } from "./run-evidence.js";
import { isGeneratedEvidencePath } from "./tree-snapshot.js";

/**
 * Deterministic gate for the `/oma-mode` judge (oma-mode.md Step 5). The
 * workflow tells the coordinator to dispatch a fresh-context `judge`; prose
 * alone cannot show that it happened. This module checks the durable artifacts
 * instead: the judge report must be bound, by content hash, to a finished judge
 * run receipt of the judge session whose evidence is still current, or the
 * session file must carry the inline-fallback record. It also holds the limit
 * on the number of judgments.
 *
 * Pure artifact inspection: no command is executed and no model is called.
 */

export type JudgeVerdict = "COMPLETED" | "PARTIAL" | "FAIL";

export interface JudgeRunIdentity {
  runId: string | null;
  agentId: string;
  vendor: string;
  model: string | null;
}

export interface JudgeVerificationResult {
  ok: boolean;
  sessionId: string;
  iteration: number | null;
  /** Project-relative judge report path, when one was found. */
  report: string | null;
  verdict: JudgeVerdict | null;
  mode: "independent" | "inline-fallback" | null;
  judge: JudgeRunIdentity | null;
  implementers: JudgeRunIdentity[];
  problems: string[];
  /** Non-blocking notes for the final report, one line each. */
  warnings: string[];
  remediation: string | null;
  /** True when a gate.failed L1 event was appended for this failure. */
  emitted: boolean;
}

/** oma-mode.md, Limits: a goal gets this many routes, each with its judgment. */
const MAX_JUDGE_ITERATIONS = 5;

const LIMIT_REMEDIATION =
  "Start no further route or judgment (oma-mode.md, Limits). Report the criterion states as partial.";

const REMEDIATION =
  "Dispatch the judge again on the current workspace (oma-mode.md Step 5): " +
  "start its run in the judge session with oma agent begin (run by the judge itself when it is an Orca worker) or oma agent spawn, list the judge report in the claim's artifacts, and finish the run. " +
  "Only when the runtime cannot dispatch a subagent, record `judge-inline-fallback at iteration {N}` in the session file. " +
  "Do not report the goal as judged until this gate passes.";

const SESSION_ID = /^[\w-]+$/;
const VERDICT = /\bverdict\b\W{0,6}(COMPLETED|PARTIAL|FAIL)\b/gi;
const SESSION_AGENT = "this session";

/**
 * Receipt session of the judge's runs. The route's plan for `{sessionId}` is
 * frozen at first dispatch and rejects task IDs it does not list, so the
 * judge, which is outside that plan and its attempt budget, runs beside it.
 */
export function judgeSessionId(sessionId: string): string {
  return `${sessionId}-judge`;
}

function judgeReportName(sessionId: string, iteration: number): string {
  return `result-judge-${sessionId}-iter${iteration}.md`;
}

function sessionFileName(sessionId: string): string {
  return `session-oma-mode-${sessionId}.md`;
}

/** Reports live in `.agents/results/`; coordination stores are a read fallback. */
function reportDirs(projectDir: string): { dir: string; rel: string }[] {
  const results = AGENTS_RESULTS_DIR.replaceAll("\\", "/");
  return [
    { dir: join(projectDir, AGENTS_RESULTS_DIR), rel: results },
    ...getCoordinationStoreDirs(projectDir).map((dir) => ({
      dir,
      rel: relative(projectDir, dir).replaceAll("\\", "/"),
    })),
  ];
}

function listJudgeIterations(projectDir: string, sessionId: string): number[] {
  const pattern = new RegExp(`^result-judge-${sessionId}-iter(\\d+)\\.md$`);
  const found = new Set<number>();
  for (const { dir } of reportDirs(projectDir)) {
    let names: string[];
    try {
      names = readdirSync(dir);
    } catch {
      continue;
    }
    for (const name of names) {
      const match = pattern.exec(name);
      if (match) found.add(Number(match[1]));
    }
  }
  return [...found].sort((a, b) => a - b);
}

function findReport(
  projectDir: string,
  sessionId: string,
  iteration: number,
): string | null {
  const name = judgeReportName(sessionId, iteration);
  for (const { dir, rel } of reportDirs(projectDir))
    if (existsSync(join(dir, name))) return `${rel}/${name}`;
  return null;
}

function parseVerdict(report: string): JudgeVerdict | null {
  let verdict: JudgeVerdict | null = null;
  for (const match of report.matchAll(VERDICT))
    verdict = (match[1] as string).toUpperCase() as JudgeVerdict;
  return verdict;
}

function hasInlineFallbackRecord(
  projectDir: string,
  sessionId: string,
  iteration: number,
): boolean {
  const record = new RegExp(
    `judge-inline-fallback at iteration\\s+${iteration}(?!\\d)`,
    "i",
  );
  return getCoordinationStoreDirs(projectDir).some((dir) => {
    try {
      return record.test(
        readFileSync(join(dir, sessionFileName(sessionId)), "utf8"),
      );
    } catch {
      return false;
    }
  });
}

/** `qa-reviewer` judged before there was a `judge` role; those receipts count. */
function isJudgeRole(run: AgentRun): boolean {
  const role = normalizeAgentId(run.agentId);
  return role === "judge" || role === "qa";
}

function bindsReport(run: AgentRun, report: string): boolean {
  return Object.keys(run.artifacts).some(
    (name) => posix.normalize(name) === report,
  );
}

/** First reason the bound judge run does not prove an independent judgment. */
function invalidRunReason(run: AgentRun, report: string): string {
  const id = `judge run ${run.runId}`;
  if (run.status === "running") return `${id} has not finished`;
  if (run.exitCode !== 0)
    return `${id} exited with code ${run.exitCode ?? "unknown"}`;
  if (run.status !== "completed" || run.unresolved.length > 0)
    return `${id} finished as ${run.status}${run.unresolved[0] ? `: ${run.unresolved[0]}` : ""}`;
  const recorded = Object.entries(run.artifacts).find(
    ([name]) => posix.normalize(name) === report,
  )?.[1];
  let current: string | null = null;
  try {
    current = createHash("sha256")
      .update(readFileSync(join(run.artifactRoot, report)))
      .digest("hex");
  } catch {
    // Reported below as a changed report.
  }
  if (recorded !== current)
    return `the judge report changed after ${id} recorded it`;
  try {
    const now = new FilesNow();
    if (run.after !== now.inputs(run)) {
      const files = changedInputs(run, now.changedSince(run, run.tree?.after));
      return `the workspace changed after ${id} finished${inBrackets(files)}; its verdict covers an older tree`;
    }
  } catch {
    // Fall through to the generic reason.
  }
  return `${id} no longer has valid evidence`;
}

function identity(
  run: AgentRun,
  runtimeVendor: string,
  config: Partial<OmaConfig> | null,
  env: NodeJS.ProcessEnv,
): JudgeRunIdentity {
  // `oma agent begin` records a native run as "native" plus the vendor of the
  // session that began it. Receipts written before that field existed fall
  // back to this session's vendor.
  const vendor =
    run.vendor === "native" ? (run.runtimeVendor ?? runtimeVendor) : run.vendor;
  // An explicit --model-id wins; otherwise the role's configured model. The
  // auto preset leaves the model to the vendor session, so it stays unknown.
  let model = run.dispatch?.model ?? null;
  if (!model && config) {
    try {
      model =
        resolveAgentPlanFromConfig(run.agentId, config, undefined, env)
          .cliModel ?? null;
    } catch {
      // An unresolvable plan leaves the model unknown.
    }
  }
  return { runId: run.runId, agentId: run.agentId, vendor, model };
}

/**
 * One warning line when the judge shares its vendor with an implementer and
 * nothing recorded shows a different model. A same-model judge shares the
 * implementer's blind spots; the run is not blocked.
 */
function sameModelWarning(
  judge: JudgeRunIdentity,
  implementers: JudgeRunIdentity[],
): string | null {
  const matches = implementers.filter(
    (implementer) =>
      implementer.vendor === judge.vendor &&
      (!implementer.model || !judge.model || implementer.model === judge.model),
  );
  if (matches.length === 0) return null;
  const names = [...new Set(matches.map((match) => match.agentId))].join(", ");
  const shared = matches.every((match) => match.model && judge.model)
    ? `vendor ${judge.vendor} and model ${judge.model}`
    : `vendor ${judge.vendor}, with no different model recorded`;
  return `the judge and implementer ${names} share ${shared}; the verdict is not an independent model's opinion`;
}

export async function verifyJudgeArtifacts(args: {
  projectDir: string;
  sessionId: string;
  iteration?: number;
  emitOnFail?: boolean;
  env?: NodeJS.ProcessEnv;
}): Promise<JudgeVerificationResult> {
  const { projectDir, sessionId } = args;
  const env = args.env ?? process.env;
  if (!SESSION_ID.test(sessionId))
    throw new Error(`Invalid session id: ${sessionId}`);
  if (
    args.iteration !== undefined &&
    (!Number.isInteger(args.iteration) || args.iteration < 1)
  )
    throw new Error("--iteration must be a positive integer");

  const result: JudgeVerificationResult = {
    ok: false,
    sessionId,
    iteration: args.iteration ?? null,
    report: null,
    verdict: null,
    mode: null,
    judge: null,
    implementers: [],
    problems: [],
    warnings: [],
    remediation: null,
    emitted: false,
  };

  const iteration =
    args.iteration ?? listJudgeIterations(projectDir, sessionId).at(-1);
  if (iteration === undefined) {
    result.problems.push(
      `no judge report for session ${sessionId}: expected ${AGENTS_RESULTS_DIR}/${judgeReportName(sessionId, 1)}`,
    );
  } else {
    result.iteration = iteration;
    if (iteration > MAX_JUDGE_ITERATIONS)
      result.problems.push(
        `iteration ${iteration} is past the limit of ${MAX_JUDGE_ITERATIONS}: stop and report the open criteria as partial`,
      );
    result.report = findReport(projectDir, sessionId, iteration);
    if (!result.report)
      result.problems.push(
        `no judge report for iteration ${iteration}: expected ${AGENTS_RESULTS_DIR}/${judgeReportName(sessionId, iteration)}`,
      );
  }

  if (result.report && iteration !== undefined) {
    const report = result.report;
    let content = "";
    try {
      content = readFileSync(join(projectDir, report), "utf8");
    } catch {
      // An unreadable report is an empty one.
    }
    result.verdict = parseVerdict(content);
    if (!content.trim()) result.problems.push(`${report} is empty`);
    else if (!result.verdict)
      result.problems.push(
        `${report} has no verdict line (verdict: COMPLETED | PARTIAL | FAIL)`,
      );

    let runs: AgentRun[] = [];
    try {
      runs = listAgentRuns(projectDir);
    } catch (error) {
      result.problems.push((error as Error).message);
    }
    // A plan-less session may also keep the judge in the session itself.
    const judgeRuns = runs.filter(
      (run) =>
        isJudgeRole(run) &&
        (run.sessionId === judgeSessionId(sessionId) ||
          run.sessionId === sessionId),
    );
    const runtime = detectRuntimeVendor(env);
    const runtimeVendor = runtime === "unknown" ? "native" : runtime;
    let config: Partial<OmaConfig> | null = null;
    try {
      config = loadUserConfig(projectDir, env);
    } catch {
      // Without a readable config only recorded vendors and models compare.
    }

    const bound = judgeRuns.filter((run) => bindsReport(run, report)).at(-1);
    if (bound) {
      result.judge = identity(bound, runtimeVendor, config, env);
      if (!resultEvidenceValid(bound, false))
        result.problems.push(invalidRunReason(bound, report));
      const changed = bound.changedFiles.filter(
        (file) => !isGeneratedEvidencePath(file),
      );
      if (changed.length > 0)
        result.problems.push(
          `judge run ${bound.runId} reports product changes (${changed[0]}); a judge that edits the change is not independent of it`,
        );
      if (result.problems.length === 0) result.mode = "independent";
    } else if (hasInlineFallbackRecord(projectDir, sessionId, iteration)) {
      if (result.problems.length === 0) result.mode = "inline-fallback";
      result.warnings.push(
        `judge ran inline in the implementing session at iteration ${iteration}; the verdict is not independent`,
      );
    } else {
      const unbound =
        judgeRuns.length > 0
          ? "a judge run exists but its claim does not list the report in artifacts"
          : `no judge run receipt exists in session ${judgeSessionId(sessionId)}`;
      result.problems.push(
        `${report} is not bound to an independent judge run (${unbound}), and the session file records no judge-inline-fallback at iteration ${iteration}`,
      );
    }

    // The latest run of each non-judge role; with none, this session did the work.
    const implementerRuns = [
      ...new Map(
        runs
          .filter((run) => run.sessionId === sessionId && !isJudgeRole(run))
          .map((run) => [run.agentId, run]),
      ).values(),
    ];
    result.implementers =
      implementerRuns.length > 0
        ? implementerRuns.map((run) =>
            identity(run, runtimeVendor, config, env),
          )
        : [
            {
              runId: null,
              agentId: SESSION_AGENT,
              vendor: runtimeVendor,
              model: null,
            },
          ];
    if (result.mode === "independent" && result.judge) {
      const warning = sameModelWarning(result.judge, result.implementers);
      if (warning) result.warnings.push(warning);
    }
  }

  result.ok = result.problems.length === 0;
  if (!result.ok) {
    result.mode = null;
    // Past the limit, another dispatch would be the wrong advice.
    const remediation =
      (result.iteration ?? 0) > MAX_JUDGE_ITERATIONS
        ? LIMIT_REMEDIATION
        : REMEDIATION;
    result.remediation = remediation;
    if (args.emitOnFail !== false) {
      const activeSid = getActiveSid(readIndex(projectDir), "main");
      if (activeSid) {
        try {
          await emitEventWithMemory(projectDir, activeSid, {
            kind: "gate.failed",
            payload: {
              workflow: "oma-mode",
              gate: "judge-artifacts",
              reason: "judge_unverified",
              summary: result.problems[0],
              sessionId,
              iteration: result.iteration,
              problems: result.problems,
              remediation,
            },
          });
          result.emitted = true;
        } catch {
          // The event trail is best-effort; the verdict above stands without it.
        }
      }
    }
  }
  return result;
}
