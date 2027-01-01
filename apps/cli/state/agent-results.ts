import {
  execFileSync,
  type StdioOptions,
  spawn,
  spawnSync,
} from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import {
  dirname,
  isAbsolute,
  join,
  posix,
  relative,
  resolve,
  sep,
} from "node:path";
import { z } from "zod";
import { withStateIndexLock } from "../../../.agents/hooks/core/state-index-lock.ts";
import { AGENTS_RESULTS_DIR } from "../constants/paths.js";
import type { CheckExecution } from "../io/command-execution.js";
import { runGit } from "../io/git.js";
import {
  nativeResultOutput,
  nativeSessionId,
} from "../io/native-transcript/identity.js";
import {
  ownedProcessSpawnOptions,
  stopOwnedProcess,
  stopUnidentifiedOwnedChild,
} from "../io/owned-process.js";
import {
  forgetSubagentProcess,
  recordSubagentProcess,
  type SubagentProcessRecord,
} from "../io/subagent-process.js";
import { joinNames } from "../utils/join-names.js";
import { isProcessAlive } from "../utils/process-alive.js";
import { isPathWithin } from "../utils/run-dir.js";
import { type PreparedCommand, prepareCommand } from "../utils/windows-cmd.js";
import { listAgentDecisionSubjects } from "./agent-decision-catalog.js";
import {
  AgentDecisionSchema,
  deliverAgentDecisionMemory,
  RequiredDecisionSchema,
  recordAgentDecisions,
  verifyAgentDecisions,
} from "./agent-decisions.js";
import { placeOfAgent } from "./check-place.js";
import {
  hasProjectionSources,
  syncCoordinationViews,
} from "./coordination-projection.js";
import type { RequiredDecision } from "./decision-verifier.js";
import { keepDelivered, readCopy } from "./delivered-files.js";
import { atomicWriteJson, emitEvent } from "./events.js";
import {
  type ChangedDelivery,
  changedDeliveries,
  claimAgainst,
  claimedAs,
  deliveredAs,
  foundAs,
  hasLeft,
  lastClaim,
  noteChanged,
} from "./file-claims.js";
import { recordHarnessEvolutionEvidence } from "./harness-evolution.js";
import { runtimeStateDir } from "./project-runtime.js";
import {
  changedInputs,
  checkKey,
  checkProblems,
  claimStands,
  evidenceRoot,
  FilesNow,
  filesInQuestion,
  inBrackets,
  lastReceipts,
  listed,
  othersInQuestion,
  runProblem,
} from "./run-evidence.js";
import {
  contractStillCurrent,
  loadSessionPlan,
  loadTaskContract,
  loadTaskDecisionRequirements,
  pinSessionPlan,
  type TaskContract,
  TaskContractSchema,
} from "./task-contract.js";
import { isGeneratedEvidencePath, saveSnapshot } from "./tree-snapshot.js";

/**
 * Notes decide nothing, so their form does not either: a single text or an
 * object is kept as it is, and does not make the claim invalid.
 */
function readNotes(notes: unknown): string[] {
  return [notes ?? []]
    .flat()
    .map((note) => (typeof note === "string" ? note : JSON.stringify(note)));
}

export const AgentClaimSchema = z.object({
  status: z.enum(["completed", "partial", "blocked", "failed"]),
  changedFiles: z.array(z.string()),
  /** The open points: what the task still lacks. */
  unresolved: z.array(z.string()),
  /** What else a person should know. */
  notes: z.unknown().transform(readNotes).optional(),
  artifacts: z.array(z.string()),
  decisions: z.array(AgentDecisionSchema).optional(),
  verificationSkipped: z.string().trim().min(10).optional(),
});
export type AgentClaim = z.infer<typeof AgentClaimSchema>;
export interface VerificationReceipt {
  command: string[];
  cwd?: string;
  checkId?: string;
  startedAt: string;
  finishedAt: string;
  exitCode: number | null;
  before: string;
  after: string;
  /** Names of the snapshots of what Git saw before and after the check. */
  tree?: { before: string; after: string };
  /** OMA ran this check itself to decide about the claim. The agent did not. */
  recheck?: boolean;
  /** No other run was at work in the folder, so what changed is its own output. */
  alone?: boolean;
  /**
   * The session of an agent in which it ran, with the signs of a sandbox. Not
   * there when it ran outside of every agent, and in receipts of older releases.
   */
  place?: string;
}
export interface AgentRun {
  schemaVersion: 1;
  runId: string;
  sequence: number;
  taskId: string;
  sessionId: string;
  lineageId?: string;
  goalId?: string;
  evidenceRepair?: boolean;
  /** The delivered files that a repair has to claim, because they changed. */
  filesInQuestion?: string[];
  agentId: string;
  vendor: string;
  /**
   * Vendor of the session that ran `oma agent begin` for a `native` run. A
   * worker on another vendor than its coordinator (an Orca worker) begins its
   * own run, so this names the vendor that did the work.
   */
  runtimeVendor?: string;
  runnerPid?: number;
  workspace: string;
  artifactRoot: string;
  startedAt: string;
  finishedAt?: string;
  status: "running" | AgentClaim["status"];
  exitCode?: number | null;
  before: string;
  after?: string;
  /** Snapshots of what Git saw: at the claim, and at the start of a repair. */
  tree?: { before?: string; after?: string };
  checks: VerificationReceipt[];
  changedFiles: string[];
  /**
   * SHA-256 of the changed files at the claim, or null for one that was gone.
   * They tell who stands for the content of a file. The run itself is bound to
   * its `artifacts` alone.
   */
  changedHashes?: Record<string, string | null>;
  /**
   * What delivered files of other tasks were like when this run began, if they
   * were not as claimed, and no earlier run of its own task has left them so.
   */
  foundChanged?: Record<string, string | null>;
  /**
   * The same for its end, without the files that it found so, and without those
   * that it has named. Whoever goes on with its work has to claim these files,
   * or to bring them back.
   */
  leftChanged?: Record<string, string | null>;
  unresolved: string[];
  /** What the agent wants a person to know. No decision depends on it. */
  notes?: string[];
  artifacts: Record<string, string>;
  verificationSkipped?: string;
  /**
   * Nothing but its checks keeps this claim from being accepted, so it is as
   * soon as they pass. Older records do not say.
   */
  onlyChecksOpen?: boolean;
  /** The process that still decides about a claim that it has just recorded. */
  recheckPid?: number;
  /** When OMA accepted the claim later than `finish`, and what had been open. */
  recheck?: {
    at: string;
    because: string;
    changed: string[];
    /** Hash of the inputs then. The one in the run stays that of the claim. */
    after: string;
    /** Later runs that have claimed what is in delivered files now. */
    claimedBy?: Record<string, string>;
  };
  decisionEventIds?: string[];
  decisionEventHashes?: Record<string, string>;
  requiredDecisions?: RequiredDecision[];
  contract?: TaskContract;
  dispatch?: {
    prompt: string;
    readOnly?: boolean;
    editOnly?: boolean;
    model?: string;
  };
  resumedFrom?: string;
  /**
   * Tail of the agent's captured stdout/stderr, kept beside the run so a
   * failure can become an incident with its observed output. Absent when the
   * runner had no log to preserve.
   */
  output?: { path: string; bytes: number; truncated: boolean };
}

const hashSchema = z.string().regex(/^[a-f0-9]{64}$/);
const treesSchema = z.object({ before: hashSchema, after: hashSchema });
/** How the open points begin that `finish` itself adds because of the checks. */
export const STALE_EVIDENCE = "Verification failed or evidence became stale";
export const MISSING_CHECKS = "Missing declared checks";
/** The open point of a repair that leaves out what it was there for. */
const UNNAMED_FILES =
  "The claim of a repair has to name each file in question, in artifacts, or in changedFiles when it is gone";
/** How the open points begin that are about the claim and not about the work. */
const CLAIM_PROBLEMS = [
  "Missing or invalid structured result:",
  "Missing or invalid decision evidence:",
  "Missing required decisions:",
  UNNAMED_FILES,
];
export const RunSchema = z.object({
  schemaVersion: z.literal(1),
  runId: z.string().uuid(),
  sequence: z.number().int().positive(),
  taskId: z.string().min(1),
  sessionId: z.string().min(1),
  lineageId: z.string().min(1).optional(),
  goalId: z.string().min(1).optional(),
  evidenceRepair: z.boolean().optional(),
  filesInQuestion: z.array(z.string()).optional(),
  agentId: z.string().min(1),
  vendor: z.string().min(1),
  runtimeVendor: z.string().min(1).optional(),
  runnerPid: z.number().int().positive().optional(),
  workspace: z.string().min(1),
  artifactRoot: z.string().min(1),
  startedAt: z.string().datetime(),
  finishedAt: z.string().datetime().optional(),
  status: z.enum(["running", "completed", "partial", "blocked", "failed"]),
  exitCode: z.number().int().nullable().optional(),
  before: hashSchema,
  after: hashSchema.optional(),
  tree: treesSchema.partial().optional(),
  checks: z.array(
    z.object({
      command: z.array(z.string()).min(1),
      cwd: z.string().optional(),
      checkId: z.string().optional(),
      startedAt: z.string().datetime(),
      finishedAt: z.string().datetime(),
      exitCode: z.number().int().nullable(),
      before: hashSchema,
      after: hashSchema,
      tree: treesSchema.optional(),
      recheck: z.boolean().optional(),
      alone: z.boolean().optional(),
      place: z.string().min(1).optional(),
    }),
  ),
  changedFiles: z.array(z.string()),
  changedHashes: z.record(z.string(), hashSchema.nullable()).optional(),
  foundChanged: z.record(z.string(), hashSchema.nullable()).optional(),
  leftChanged: z.record(z.string(), hashSchema.nullable()).optional(),
  unresolved: z.array(z.string()),
  notes: z.array(z.string()).optional(),
  artifacts: z.record(z.string(), hashSchema),
  verificationSkipped: z.string().optional(),
  onlyChecksOpen: z.boolean().optional(),
  recheckPid: z.number().int().positive().optional(),
  recheck: z
    .object({
      at: z.string().datetime(),
      because: z.string(),
      changed: z.array(z.string()),
      after: hashSchema,
      claimedBy: z.record(z.string(), z.string().uuid()).optional(),
    })
    .optional(),
  decisionEventIds: z.array(z.string().min(1)).optional(),
  decisionEventHashes: z.record(z.string(), hashSchema).optional(),
  requiredDecisions: z.array(RequiredDecisionSchema).optional(),
  contract: TaskContractSchema.optional(),
  dispatch: z
    .object({
      prompt: z.string(),
      readOnly: z.boolean().optional(),
      editOnly: z.boolean().optional(),
      model: z.string().optional(),
    })
    .optional(),
  resumedFrom: z.string().uuid().optional(),
  output: z
    .object({
      path: z.string().min(1),
      bytes: z.number().int().nonnegative(),
      truncated: z.boolean(),
    })
    .optional(),
});

function digest(content: string | Buffer): string {
  return createHash("sha256").update(content).digest("hex");
}

/**
 * What Git ignores in the declared folders, such as the __pycache__ that a test
 * run leaves there. It does not count, as in a contract without inputs. But
 * whoever declares a folder in which Git ignores everything means these files.
 * When Git cannot answer, everything counts.
 */
function ignoredInside(root: string, folders: string[]): Set<string> {
  if (folders.length === 0) return new Set();
  const listing = runGit(root, [
    "--literal-pathspecs",
    "ls-files",
    "-z",
    "--others",
    "--ignored",
    "--exclude-standard",
    "--directory",
    "--",
    ...folders,
  ]);
  const names = (stdout: string) =>
    stdout.split("\0").flatMap((name) => name.replace(/\/$/, "") || []);
  const ignored = listing.ok ? names(listing.stdout) : [];
  const inside = (folder: string) => (name: string) =>
    folder === "." || name === folder || name.startsWith(`${folder}/`);
  const found = folders.filter((folder) => ignored.some(inside(folder)));
  if (found.length === 0) return new Set();

  const anyFile = (folder: string) => posix.join(folder, "oma-any-file");
  // Git exits with 1 and says nothing when it ignores none of them.
  const { ok, stdout, message } = runGit(
    root,
    ["check-ignore", "-z", "--stdin"],
    found.map(anyFile).join("\0"),
  );
  if (!ok && message) return new Set();
  const rules = names(stdout);
  const meant = found.filter(
    (folder) => ignored.includes(folder) || rules.includes(anyFile(folder)),
  );
  return new Set(
    ignored.filter((name) => !meant.some((folder) => inside(folder)(name))),
  );
}

/** Hash actual contents, including staged/unstaged and untracked files. Runtime
 * evidence is excluded so writing a receipt cannot invalidate itself. */
export function workspaceFingerprint(
  workspace: string,
  inputs?: string[],
): string {
  if (inputs) {
    const root = resolve(workspace);
    const names = [
      ...new Set(
        inputs.map((input) =>
          relative(root, resolve(root, input)).replaceAll("\\", "/"),
        ),
      ),
    ].sort();
    const ignored = ignoredInside(
      root,
      names
        .filter((name) =>
          lstatSync(join(root, name), { throwIfNoEntry: false })?.isDirectory(),
        )
        .map((name) => name || "."),
    );
    const hash = createHash("sha256");
    const visit = (name: string) => {
      if (
        isGeneratedEvidencePath(name) ||
        name === ".git" ||
        name.startsWith(".git/")
      )
        return;
      const file = resolve(root, name);
      hash.update(`${name}\0`);
      try {
        const stat = lstatSync(file);
        hash.update(`${stat.mode}\0`);
        if (stat.isSymbolicLink())
          throw new Error(`Scoped inputs cannot follow symlinks: ${name}`);
        if (stat.isDirectory()) {
          for (const entry of readdirSync(file).sort()) {
            const inner = name ? `${name}/${entry}` : entry;
            if (!ignored.has(inner)) visit(inner);
          }
        } else if (stat.isFile()) hash.update(digest(readFileSync(file)));
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
        hash.update("missing");
      }
      hash.update("\0");
    };
    for (const name of names) {
      // lstat on the final file alone would miss a symlink in its parents.
      let prefix = root;
      for (const component of name.split("/").filter(Boolean)) {
        prefix = join(prefix, component);
        try {
          if (lstatSync(prefix).isSymbolicLink())
            throw new Error(`Scoped inputs cannot follow symlinks: ${name}`);
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
          break;
        }
      }
      visit(name);
    }
    return hash.digest("hex");
  }
  let root = resolve(workspace);
  let head = "unversioned";
  let files: string[];
  try {
    root = execFileSync("git", ["rev-parse", "--show-toplevel"], {
      cwd: root,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    files = execFileSync(
      "git",
      ["ls-files", "-z", "--cached", "--others", "--exclude-standard"],
      { cwd: root, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
    )
      .split("\0")
      .filter(Boolean);
    try {
      head = execFileSync("git", ["rev-parse", "HEAD"], {
        cwd: root,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
      }).trim();
    } catch {
      head = "unborn";
    }
  } catch {
    files = [];
    const walk = (dir: string) => {
      for (const entry of readdirSync(join(root, dir), {
        withFileTypes: true,
      })) {
        if ([".git", "node_modules"].includes(entry.name)) continue;
        const name = dir ? `${dir}/${entry.name}` : entry.name;
        if (isGeneratedEvidencePath(name)) continue;
        if (entry.isDirectory()) walk(name);
        else files.push(name);
      }
    };
    walk("");
  }
  const hash = createHash("sha256").update(`${head}\0`);
  for (const name of [...new Set(files)]
    .filter((name) => !isGeneratedEvidencePath(name))
    .sort()) {
    hash.update(`${name}\0`);
    try {
      const file = join(root, name);
      const stat = lstatSync(file);
      hash.update(`${stat.mode}\0`);
      if (stat.isSymbolicLink()) hash.update(readlinkSync(file));
      else if (stat.isFile()) hash.update(digest(readFileSync(file)));
      else hash.update("directory");
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      hash.update("deleted");
    }
    hash.update("\0");
  }
  return hash.digest("hex");
}

function runPath(root: string, runId: string): string {
  if (!/^[a-zA-Z0-9_-]+$/.test(runId)) throw new Error("Invalid agent run ID");
  return join(runtimeStateDir(root, "agent-runs"), `${runId}.json`);
}
export function claimPath(root: string, runId: string): string {
  return runPath(root, runId).replace(/\.json$/, ".claim.json");
}
export function readAgentRun(root: string, runId: string): AgentRun {
  const run = RunSchema.parse(
    JSON.parse(readFileSync(runPath(root, runId), "utf8")),
  );
  if (run.runId !== runId) throw new Error("Invalid agent run record");
  return run;
}
/** Change the record of a run as it is now: others may have written it since. */
export function updateAgentRun(
  root: string,
  runId: string,
  change: (run: AgentRun) => void,
): AgentRun {
  return withStateIndexLock(root, () => {
    const run = readAgentRun(root, runId);
    change(run);
    atomicWriteJson(runPath(root, runId), run);
    return run;
  });
}
export function beginAgentRun(args: {
  root: string;
  workspace: string;
  agentId: string;
  sessionId: string;
  taskId: string;
  vendor: string;
  runtimeVendor?: string;
  managed?: boolean;
  dispatch?: AgentRun["dispatch"];
  resumedFrom?: string;
}): AgentRun {
  const contract =
    loadTaskContract(args.root, args.sessionId, args.taskId) ?? undefined;
  const requiredDecisions = loadTaskDecisionRequirements(
    args.root,
    args.sessionId,
    args.taskId,
  );
  const plan = loadSessionPlan(args.root, args.sessionId);
  if (args.resumedFrom) {
    const previous = readAgentRun(args.root, args.resumedFrom);
    if (
      previous.sessionId !== args.sessionId ||
      previous.taskId !== args.taskId
    )
      throw new Error("A retry must belong to the same session and task");
  }
  const run: AgentRun = {
    schemaVersion: 1,
    runId: randomUUID(),
    sequence: 0,
    taskId: args.taskId,
    sessionId: args.sessionId,
    lineageId: plan?.lineage_id ?? args.sessionId,
    goalId:
      plan?.tasks.find((task) => task.id === args.taskId)?.goal_id ??
      args.taskId,
    agentId: args.agentId,
    vendor: args.vendor,
    ...(args.runtimeVendor ? { runtimeVendor: args.runtimeVendor } : {}),
    runnerPid: args.managed ? process.pid : undefined,
    workspace: resolve(args.workspace),
    artifactRoot: resolve(args.root),
    startedAt: new Date().toISOString(),
    status: "running",
    before: workspaceFingerprint(
      contract?.inputs ? args.root : args.workspace,
      contract?.inputs,
    ),
    contract,
    ...(requiredDecisions.length > 0 ? { requiredDecisions } : {}),
    dispatch: args.dispatch,
    resumedFrom: args.resumedFrom,
    checks: [],
    changedFiles: [],
    unresolved: [],
    artifacts: {},
  };
  const started = withStateIndexLock(args.root, () => {
    // Freeze the entire plan, including task IDs and replay prompts, at dispatch.
    // Re-read under the lock so concurrent dispatches share one identity/budget.
    const current = loadTaskContract(args.root, args.sessionId, args.taskId);
    if (JSON.stringify(current ?? undefined) !== JSON.stringify(contract))
      throw new Error("Task acceptance contract changed before dispatch");
    const currentDecisions = loadTaskDecisionRequirements(
      args.root,
      args.sessionId,
      args.taskId,
    );
    if (JSON.stringify(currentDecisions) !== JSON.stringify(requiredDecisions))
      throw new Error("Task decision requirements changed before dispatch");
    const currentPlan = loadSessionPlan(args.root, args.sessionId);
    if (JSON.stringify(currentPlan) !== JSON.stringify(plan))
      throw new Error("Plan changed before dispatch");
    if (plan) {
      const history = goalRuns(
        listAgentRuns(args.root),
        run.lineageId ?? args.sessionId,
        run.goalId ?? args.taskId,
      );
      if (history.length >= plan.max_attempts)
        throw new Error(
          "Attempt limit reached for workflow lineage and logical goal",
        );
      const previous = history.at(-1);
      const now = new FilesNow();
      if (
        previous &&
        classifyRunFailure(previous, now) === "WORKFLOW_EVIDENCE_FAILURE"
      ) {
        if (!canRepairEvidence(history, plan.max_attempts))
          throw new Error(evidenceFailureHandoff(previous, false, now));
        run.evidenceRepair = true;
        if (claimStands(previous))
          run.filesInQuestion = filesInQuestion(previous, now).map(
            ({ name }) => name,
          );
        run.tree = { before: noteTree(run) };
      }
      run.foundChanged = othersChanged(
        run,
        now,
        ({ owner, ...file }) => !previous || !hasLeft(previous, owner, file),
      );
      pinSessionPlan(args.root, args.sessionId);
    }
    const directory = runtimeStateDir(args.root, "agent-runs");
    mkdirSync(directory, { recursive: true, mode: 0o700 });
    const counter = join(directory, "_sequence.json");
    const previous: unknown = existsSync(counter)
      ? JSON.parse(readFileSync(counter, "utf8"))
      : 0;
    if (
      typeof previous !== "number" ||
      !Number.isSafeInteger(previous) ||
      previous < 0
    )
      throw new Error("Invalid agent run sequence");
    run.sequence = previous + 1;
    atomicWriteJson(counter, run.sequence);
    atomicWriteJson(runPath(args.root, run.runId), run);
    return run;
  });
  if (
    !process.env.MEMORIES_DIR &&
    hasProjectionSources(args.root, started.sessionId)
  ) {
    try {
      syncCoordinationViews(args.root, started.sessionId);
    } catch {
      // Best-effort coordination projection must never fail an agent run.
    }
  }
  return started;
}
/** What the last run of a planned task has left to do. Nothing for a first one. */
export function handover(root: string, run: AgentRun): string {
  if (!run.contract) return "";
  const last = goalRuns(
    listAgentRuns(root),
    run.lineageId ?? run.sessionId,
    run.goalId ?? run.taskId,
  )
    .filter((earlier) => earlier.sequence < run.sequence)
    .at(-1);
  // One that is still at work has not left anything yet.
  if (!last || (last.runnerPid && isAtWork(last))) return "";
  const now = new FilesNow();
  const problem = run.evidenceRepair
    ? `This run repairs the evidence of an earlier one, in one attempt. Do not spawn planning or review tasks. ${evidenceFailureHandoff(last, true, now)}`
    : last.status === "running" ||
        classifyRunFailure(last, now) === "PRODUCT_FAILURE"
      ? `An earlier run has worked on this task. ${runProblem(last, now)}.`
      : "";
  const left = othersInQuestion(run, now).filter(({ owner, ...file }) =>
    hasLeft(last, owner, file),
  );
  if (left.length === 0) return problem;
  const names = [...new Set(left.map(({ name }) => name))];
  const tasks = [...new Set(left.map(({ owner }) => owner.taskId))];
  const restore = restoreCommands(left, now.runs(root));
  const one = names.length === 1;
  return [
    ...(problem ? [problem] : []),
    `It has ${last.finishedAt ? "" : "perhaps "}left ${one ? "a delivered file" : "delivered files"} of ${listed(tasks)} changed: ${listed(names)}.`,
    `Your claim has to name ${one ? "it" : "each of them"} as it is then, in artifacts or in changedFiles, because nobody else stands for ${one ? "it" : "them"}.`,
    // A repair of the evidence changes no other file.
    ...(run.evidenceRepair || restore.length === 0
      ? []
      : [`Or bring the claimed content back: ${joinNames(restore)}.`]),
  ].join(" ");
}

/** Whether a run is not finished and can still be, for all that anybody knows. */
export function isAtWork({ status, runnerPid }: AgentRun): boolean {
  return status === "running" && (!runnerPid || isProcessAlive(runnerPid));
}
/**
 * Which list of a claim a sentence belongs in. An agent has to get this right at
 * the first try: right work with a mere remark among its open points is refused.
 */
const CLAIM_LISTS =
  'Claim "completed" only when all of the work is done and its required checks pass. The one exception is a required check that could not run, or that failed only because of the place where you work: no network, a missing tool, no login. Claim "completed" all the same and say so in "notes", and OMA runs it itself. A check that fails because of the work is no such case. "unresolved" lists what the task still lacks, such as an acceptance criterion that is not met or a doubt about your own work. One entry there blocks the claim, so claim "partial" then. "notes" lists what else a person should know, such as an old failure somewhere else or a change that is not yours.';

export function agentResultInstructions(
  root: string,
  run: AgentRun,
  readOnly = false,
  editOnly = false,
): string {
  const decisions =
    `Required decisions: ${JSON.stringify(run.requiredDecisions ?? run.contract?.required_decisions ?? [])}. Suggested decision subjects: ${JSON.stringify(listAgentDecisionSubjects(run.agentId)[run.agentId] ?? [])}. Report material choices made during this task, including optional choices, as {"subject":"declared or relevant subject","decision":"chosen approach","rationale":"reason","alternatives":[],"evidence":[]}; decisions and rationales must be nonblank. Do not invent decisions. Only required_decisions are mandatory. The parent records decisions for this run and checks every declared subject before completion. Routine work without declared decisions may return decisions: [].\n` +
    (["pm-planner", "pm"].includes(run.agentId)
      ? 'When authoring a plan, declare task.required_decisions as [{"subject":"relevant subject","description":"choice the task must resolve"}] before dispatch for substantive choices downstream agents must make; omit this field for routine execution. Use oma state decisions list --agent <agent-id> --json to find suggested subjects.\n'
      : "");
  const before = handover(root, run);
  const earlier = before ? `${before}\n` : "";
  if (readOnly)
    return `## Read-only result contract\nRun ${run.runId}, task ${run.taskId}, session ${run.sessionId}. ${earlier}Do not write coordination or result files. Return one final line: OMA_RESULT_JSON: {"status":"completed|partial|blocked|failed","changedFiles":[],"unresolved":[],"notes":[],"artifacts":[],"decisions":[],"verificationSkipped":"specific explanation of the read-only inspection performed"}. ${CLAIM_LISTS} The parent records this inspection; it does not count as executable verification.\n${decisions}`;
  // An edit-only run has no approved shell, so it can neither execute checks
  // nor reliably write outside its workspace: it reports through its output,
  // and the parent verifies.
  if (editOnly)
    return `## Edit-only result contract\nRun ${run.runId}, task ${run.taskId}, session ${run.sessionId}. ${earlier}This run approves file edits and nothing else: edit files under ${JSON.stringify(run.workspace)}, do not attempt shell commands, and do not write coordination or result files. Return one final line: OMA_RESULT_JSON: {"status":"completed|partial|blocked|failed","changedFiles":[],"unresolved":[],"notes":[],"artifacts":[],"decisions":[],"verificationSkipped":"edit-only run without shell access; the parent verifies the change"}. ${CLAIM_LISTS} List every file you changed, moved or removed in changedFiles, relative to ${JSON.stringify(run.artifactRoot)}. The parent records this result; it does not count as executable verification.\n${decisions}`;
  return (
    `## Execution result contract\nRun: ${run.runId}\nTask: ${run.taskId}\nSession: ${run.sessionId}\n` +
    earlier +
    `Execute the pinned required checks with: oma agent verify ${run.runId} --required (from ${JSON.stringify(root)}).\nRequired checks: ${JSON.stringify(run.contract?.required_checks ?? [])}. A missing contract cannot prove acceptance criteria; define it in the session plan before starting a new run.\n` +
    decisions +
    `Write the human-readable report to ${AGENTS_RESULTS_DIR}/result-${run.agentId}-${run.taskId}-${run.runId}-${run.sessionId}.md under ${JSON.stringify(run.artifactRoot)}. Keep progress and coordination notes in .agents/state/memories/. Include this report path in artifacts; preserve the injected claim path below.\n` +
    `Write ${claimPath(root, run.runId)} as JSON: {"status":"completed|partial|blocked|failed","changedFiles":[],"unresolved":[],"notes":[],"artifacts":[],"decisions":[]}.
${CLAIM_LISTS}
Paths are relative to ${run.artifactRoot}. List every file you changed, moved or removed in changedFiles. Include the report and relevant plan/phase artifacts. Work that needs no executable check gives the reason in verificationSkipped. Do not invent checks. Never run a build unless the user explicitly requested it.\n`
  );
}

/**
 * What a check prints goes to stderr as it comes: stdout belongs to the JSON of
 * the command that runs it, so its caller can read it without a filter.
 */
const CHECK_STDIO: StdioOptions = ["inherit", 2, "inherit"];

export function verifyAgentRun(
  root: string,
  runId: string,
  command: string[],
  cwd?: string,
): VerificationReceipt {
  const context = prepareVerification(root, runId, command, cwd);
  const result = spawnSync(context.prepared.command, context.prepared.args, {
    cwd: context.directory,
    stdio: CHECK_STDIO,
    shell: false,
    windowsVerbatimArguments: context.prepared.windowsVerbatimArguments,
  });
  return recordVerification(root, runId, command, context, result.status);
}

function prepareVerification(
  root: string,
  runId: string,
  command: string[],
  cwd?: string,
) {
  if (!command[0]) throw new Error("A verification executable is required");
  const run = readAgentRun(root, runId);
  if (run.status !== "running")
    throw new Error("Cannot verify a finished run; start a new run");
  if (!contractStillCurrent(root, run.sessionId, run.taskId, run.contract))
    throw new Error("Task verification contract changed; start a new run");
  const directory = resolve(cwd ?? run.workspace);
  const declared = run.contract?.required_checks.find(
    (check) =>
      JSON.stringify(check.command) === JSON.stringify(command) &&
      resolve(run.artifactRoot, check.cwd) === directory,
  );
  // On Windows, npm and other launchers are .cmd files, which need cmd.exe.
  const prepared = prepareCommand(command[0], command.slice(1), {
    cwd: directory,
  });
  const startedAt = new Date().toISOString();
  const now = new FilesNow();
  return {
    run,
    directory,
    declared,
    startedAt,
    before: now.inputs(run),
    treeBefore: noteTree(run, now),
    prepared,
  };
}

/** Keep what Git sees around the checks of a run, unless it cannot tell. */
export function noteTree(
  run: AgentRun,
  now = new FilesNow(),
): string | undefined {
  const tree = now.tree(run);
  return tree ? saveSnapshot(run.artifactRoot, tree) : undefined;
}

function recordVerification(
  root: string,
  runId: string,
  command: string[],
  context: ReturnType<typeof prepareVerification>,
  exitCode: number | null,
): VerificationReceipt {
  const { run, directory, declared, startedAt, before, treeBefore } = context;
  const now = new FilesNow();
  const treeAfter = noteTree(run, now);
  const receipt: VerificationReceipt = {
    command,
    cwd: directory,
    checkId: declared?.id,
    startedAt,
    finishedAt: new Date().toISOString(),
    exitCode,
    before,
    after: now.inputs(run),
    ...(treeBefore && treeAfter
      ? { tree: { before: treeBefore, after: treeAfter } }
      : {}),
    alone: runsBeside(root, run, startedAt)?.length === 0,
    place: placeOfAgent(run),
  };
  // Verification commands run serially per run, so no receipt gets lost.
  updateAgentRun(root, runId, (latest) => {
    if (latest.status !== "running")
      throw new Error("Run finished before verification was recorded");
    latest.checks.push(receipt);
  });
  return receipt;
}

/** CLI verification owns its process group and uses the session's original deadline. */
export async function verifyAgentRunAsync(
  root: string,
  runId: string,
  command: string[],
  cwd: string | undefined,
  execution: CheckExecution,
): Promise<VerificationReceipt> {
  execution.assertActive();
  const context = prepareVerification(root, runId, command, cwd);
  const code = await runCheck(root, context, execution);
  let receipt: VerificationReceipt;
  try {
    receipt = recordVerification(root, runId, command, context, code);
  } catch (error) {
    // A parent can finalize the run while this owned check is shutting down.
    // Preserve the shared cancellation outcome instead of masking it with a
    // concurrent receipt-write error.
    execution.assertActive();
    throw error;
  }
  execution.assertActive();
  return receipt;
}

/** Run a check in a process group of its own, until it ends or has to stop. */
export async function runCheck(
  root: string,
  context: { run: AgentRun; directory: string; prepared: PreparedCommand },
  execution: CheckExecution,
): Promise<number | null> {
  execution.assertActive();
  const { runId } = context.run;
  const child = spawn(context.prepared.command, context.prepared.args, {
    cwd: context.directory,
    stdio: CHECK_STDIO,
    shell: false,
    windowsVerbatimArguments: context.prepared.windowsVerbatimArguments,
    ...ownedProcessSpawnOptions(),
    env: execution.childEnv(),
  });
  const childExit = new Promise<number | null>((resolve) => {
    child.once("error", () => resolve(null));
    child.once("exit", resolve);
  });
  const pidFile = join(
    root,
    ".agents",
    "state",
    "executions",
    `verify-${runId}-${randomUUID()}.pid`,
  );
  let owned: SubagentProcessRecord | undefined;
  try {
    if (child.pid) {
      mkdirSync(dirname(pidFile), { recursive: true });
      writeFileSync(pidFile, String(child.pid));
    }
    owned = child.pid
      ? recordSubagentProcess(pidFile, child.pid, root, {
          runId,
          sessionId: context.run.sessionId,
          isolatedProcessGroup: process.platform !== "win32",
        })
      : undefined;
    if (child.pid)
      execution.recordResources([{ kind: "process", id: String(child.pid) }]);
  } catch (error) {
    if (owned) await stopOwnedProcess(owned);
    else await stopUnidentifiedOwnedChild(child);
    throw error;
  }
  let stopping: Promise<boolean> | undefined;
  const stop = () =>
    (stopping ??= owned
      ? stopOwnedProcess(owned).then((result) => {
          if (!result.stopped)
            console.error(
              `[verify] Process termination unconfirmed; retained ${pidFile}`,
            );
          return result.stopped;
        })
      : stopUnidentifiedOwnedChild(child).then(() => {
          console.warn(
            `[verify] Process tree cleanup unverified; retained ${pidFile}`,
          );
          return false;
        }));
  const unregister = execution.onStop(() => {
    void stop();
  });
  try {
    const code = await childExit;
    if (await stop()) {
      rmSync(pidFile, { force: true });
      forgetSubagentProcess(pidFile);
    }
    return code;
  } finally {
    unregister();
  }
}

export async function verifyRequiredChecksAsync(
  root: string,
  runId: string,
  execution: CheckExecution,
): Promise<VerificationReceipt[]> {
  execution.assertActive();
  const run = readAgentRun(root, runId);
  if (!run.contract)
    throw new Error(
      "No task verification contract; declare acceptance_criteria and required_checks in the session plan",
    );
  const receipts: VerificationReceipt[] = [];
  for (const check of run.contract.required_checks)
    receipts.push(
      await verifyAgentRunAsync(
        root,
        runId,
        check.command,
        resolve(run.artifactRoot, check.cwd),
        execution,
      ),
    );
  return receipts;
}

function artifactPath(workspace: string, name: string): string {
  const target = resolve(workspace, name);
  const rel = relative(workspace, target);
  if (isAbsolute(name) || rel === ".." || rel.startsWith(`..${sep}`))
    throw new Error(`Artifact must be workspace-relative: ${name}`);
  if (!lstatSync(target).isFile())
    throw new Error(`Artifact must be a regular file: ${name}`);
  return target;
}

/** Bind a run to the content that a delivered file has now, and keep a copy. */
export function deliver(run: AgentRun, name: string): void {
  const content = readFileSync(artifactPath(run.artifactRoot, name));
  run.artifacts[name.replaceAll("\\", "/")] = digest(content);
  keepDelivered(run.artifactRoot, content);
}

export function readOnlyClaim(log: string): unknown {
  const vendor = nativeSessionId("codex", log) ? "codex" : "claude";
  if (vendor === "claude") {
    try {
      const envelope: unknown = JSON.parse(log);
      if (
        envelope !== null &&
        typeof envelope === "object" &&
        "is_error" in envelope &&
        envelope.is_error === true
      )
        return undefined;
    } catch {
      // Plain-text output remains a supported result format.
    }
  }
  const line = nativeResultOutput(vendor, log)
    .split(/\r?\n/)
    .filter((line) => line.startsWith("OMA_RESULT_JSON: "))
    .at(-1);
  if (!line) return undefined;
  try {
    return JSON.parse(line.slice("OMA_RESULT_JSON: ".length));
  } catch {
    return undefined;
  }
}

/** Bytes of captured agent output kept beside the run record. */
export const RUN_OUTPUT_LIMIT = 64 * 1024;

export function runOutputPath(root: string, runId: string): string {
  return join(dirname(runPath(root, runId)), `${runId}.output.txt`);
}

/** Preserve the tail of a runner log as the run's observed output. */
function preserveRunOutput(
  root: string,
  runId: string,
  logPath: string,
): AgentRun["output"] | undefined {
  let log: string;
  try {
    log = readFileSync(logPath, "utf8");
  } catch {
    return undefined;
  }
  if (!log.trim()) return undefined;
  const truncated = Buffer.byteLength(log) > RUN_OUTPUT_LIMIT;
  const kept = truncated ? log.slice(-RUN_OUTPUT_LIMIT) : log;
  const path = runOutputPath(root, runId);
  writeFileSync(path, kept, { encoding: "utf8", mode: 0o600 });
  return {
    path: relative(root, path),
    bytes: Buffer.byteLength(kept),
    truncated,
  };
}

export function finishAgentRun(
  root: string,
  runId: string,
  exitCode: number | null,
  claim?: unknown,
  options: {
    logPath?: string;
    stopReason?: "cancelled" | "timed_out";
    /** The caller runs open checks on these files, and publishes the decision. */
    recheckOn?: FilesNow;
  } = {},
): AgentRun {
  const now = options.recheckOn ?? new FilesNow();
  const after = now.inputs(readAgentRun(root, runId));
  const treeAfter = noteTree(readAgentRun(root, runId), now);
  let newlyFinished = false;
  /** What this adds itself when the claim lacks nothing but its checks. */
  let openChecks: string | undefined;
  const finished = withStateIndexLock(root, () => {
    const run = readAgentRun(root, runId);
    if (run.status !== "running") return run;
    run.exitCode = exitCode;
    run.finishedAt = new Date().toISOString();
    run.after = after;
    if (treeAfter) run.tree = { ...run.tree, after: treeAfter };
    if (options.logPath) {
      const output = preserveRunOutput(root, runId, options.logPath);
      if (output) run.output = output;
    }
    try {
      const parsed = AgentClaimSchema.parse(
        claim ?? JSON.parse(readFileSync(claimPath(root, runId), "utf8")),
      );
      run.status = parsed.status;
      run.changedFiles = parsed.changedFiles;
      noteChanged(run, parsed.changedFiles);
      run.unresolved = parsed.unresolved;
      if (parsed.notes?.length) run.notes = parsed.notes;
      run.verificationSkipped = parsed.verificationSkipped;
      recordAgentDecisions(run, parsed.decisions ?? []);
      for (const name of parsed.artifacts) deliver(run, name);
      if (run.status === "completed") {
        const unnamed = (run.filesInQuestion ?? []).filter(
          (name) => !deliveredAs(run, name) && claimedAs(run, name) !== null,
        );
        if (unnamed.length > 0)
          run.unresolved.push(`${UNNAMED_FILES}: ${listed(unnamed)}`);
        if (
          !contractStillCurrent(root, run.sessionId, run.taskId, run.contract)
        ) {
          run.status = "failed";
          run.unresolved.push(
            "Task acceptance contract changed during execution",
          );
        } else if (!hasCurrentDecisionRequirements(run)) {
          run.status = "failed";
          run.unresolved.push(
            "Task decision requirements changed during execution",
          );
        } else if (run.checks.length > 0 && !hasCurrentChecks(run)) {
          run.status = "failed";
          openChecks = `${STALE_EVIDENCE}: ${checkProblems(run, now).join("; ")}`;
          run.unresolved.push(openChecks);
        } else if (run.unresolved.length > 0) {
          run.status = "partial";
        } else if (
          !hasCurrentChecks(run) &&
          (!run.verificationSkipped || run.contract)
        ) {
          run.status = "partial";
          openChecks = `${MISSING_CHECKS}: ${checkProblems(run, now).join("; ")}`;
          run.unresolved.push(openChecks);
        }
      }
    } catch (error) {
      run.status = "partial";
      run.unresolved.push(
        `Missing or invalid structured result: ${(error as Error).message}`,
      );
    }
    try {
      const requiredDecisions =
        run.requiredDecisions ?? run.contract?.required_decisions ?? [];
      const decisionEvidence = verifyAgentDecisions(run, requiredDecisions);
      if (
        requiredDecisions.length > 0 ||
        decisionEvidence.eventIds.length > 0
      ) {
        run.decisionEventIds = decisionEvidence.eventIds;
        run.decisionEventHashes = decisionEvidence.eventHashes;
      }
      if (!decisionEvidence.ok) {
        if (run.status === "completed") run.status = "partial";
        run.unresolved.push(
          `Missing required decisions: ${decisionEvidence.missing.map((decision) => decision.subject).join(", ")}`,
        );
        emitEvent(run.artifactRoot, run.sessionId, {
          kind: "decision.missing",
          vendor: run.vendor,
          payload: {
            workflow: "agent",
            checkpoint: run.agentId,
            instanceId: run.runId,
            runId: run.runId,
            taskId: run.taskId,
            agentId: run.agentId,
            missing: decisionEvidence.missing,
            remediation:
              "Report decisions with each required subject, decision, and rationale in the structured claim for the metadata repair run.",
          },
        });
      }
    } catch (error) {
      if (run.status === "completed") run.status = "partial";
      run.unresolved.push(
        `Missing or invalid decision evidence: ${(error as Error).message}`,
      );
    }
    run.leftChanged = othersChanged(
      run,
      now,
      ({ name, current }) =>
        claimedAs(run, name) !== current && foundAs(run, name) !== current,
    );
    if (exitCode !== 0) run.status = "failed";
    if (options.stopReason) {
      run.status = "failed";
      run.unresolved.push(`Execution ${options.stopReason}`);
    }
    if (run.evidenceRepair && run.before !== run.after) {
      const files = changedInputs(run, now.changedSince(run, run.tree?.before));
      const place = (name: string) => resolve(run.artifactRoot, name);
      const own = run.filesInQuestion?.map(place) ?? [];
      const others = files.filter(
        (file) => !own.includes(resolve(evidenceRoot(run), file)),
      );
      // When Git names nothing, nobody can tell what the repair has changed.
      if (files.length === 0 || others.length > 0) {
        run.status = "failed";
        run.unresolved.push(
          `Evidence repair changed product inputs${inBrackets(others)}; preserve the product and report the unresolved work`,
        );
      }
    }
    if (run.status !== "completed")
      run.onlyChecksOpen =
        exitCode === 0 &&
        run.contract !== undefined &&
        run.unresolved.length === 1 &&
        run.unresolved[0] === openChecks;
    if (options.recheckOn) run.recheckPid = process.pid;
    atomicWriteJson(runPath(root, runId), run);
    newlyFinished = true;
    return run;
  });
  if (newlyFinished) {
    try {
      deliverAgentDecisionMemory(finished);
    } catch {
      // Memory delivery cannot change the canonical completion receipt.
    }
  }
  if (!options.recheckOn) publishDecision(root, finished, newlyFinished);
  return finished;
}

/** Tell those parts of OMA about a decision that keep a view of their own. */
export function publishDecision(
  root: string,
  run: AgentRun,
  syncViews = true,
): void {
  // Passive evidence capture must never change the completed run result. The
  // recorder stores only references to existing output and verification data.
  try {
    recordHarnessEvolutionEvidence(root, run);
  } catch {
    // A later evolution tick can still scan the canonical agent-run state.
  }
  if (
    syncViews &&
    !process.env.MEMORIES_DIR &&
    hasProjectionSources(root, run.sessionId)
  ) {
    try {
      syncCoordinationViews(root, run.sessionId);
    } catch {
      // Best-effort coordination projection must never fail an agent run.
    }
  }
}

export function hasCurrentDecisionRequirements(run: AgentRun): boolean {
  return (
    JSON.stringify(
      loadTaskDecisionRequirements(run.artifactRoot, run.sessionId, run.taskId),
    ) ===
    JSON.stringify(
      run.requiredDecisions ?? run.contract?.required_decisions ?? [],
    )
  );
}

/** Hash of the inputs on which OMA accepted a claim last. */
export function acceptedInputs(run: AgentRun): string | undefined {
  return run.recheck?.after ?? run.after;
}

/**
 * Whether every check of the contract passed on these inputs, or else on those
 * that the claim stands for. The last run of a command counts. Another command
 * than the checks counts only when it failed on these inputs.
 */
export function hasCurrentChecks(
  run: AgentRun,
  inputs = acceptedInputs(run),
): boolean {
  const last = lastReceipts(run);
  const declared = run.contract?.required_checks;
  if (
    !declared?.length ||
    !contractStillCurrent(
      run.artifactRoot,
      run.sessionId,
      run.taskId,
      run.contract,
    )
  )
    return false;
  return (
    declared.every((check) => {
      const receipt = last.get(checkKey(run, check));
      return (
        receipt?.exitCode === 0 &&
        receipt.before === inputs &&
        receipt.after === inputs
      );
    }) &&
    [...last.values()].every(
      ({ exitCode, after }) => exitCode === 0 || after !== inputs,
    )
  );
}

export function listAgentRuns(root: string): AgentRun[] {
  const dir = runtimeStateDir(root, "agent-runs");
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter(
      (file) =>
        file.endsWith(".json") &&
        !file.endsWith(".claim.json") &&
        file !== "_sequence.json",
    )
    .map((file) => {
      try {
        return readAgentRun(root, file.slice(0, -5));
      } catch {
        // A broken latest record must not expose an older success as current.
        throw new Error(`Invalid agent run record: ${join(dir, file)}`);
      }
    })
    .sort((a, b) => a.sequence - b.sequence);
}

/** The last run of each task among these runs. */
export function lastRuns(runs: AgentRun[]): AgentRun[] {
  const task = ({ sessionId, taskId }: AgentRun) =>
    JSON.stringify([sessionId, taskId]);
  return [...new Map(runs.map((run) => [task(run), run])).values()];
}

const DAY = 24 * 60 * 60 * 1000;
/**
 * Other runs at work in the folder of this one, now or at some time since a
 * moment. One without a process id that nobody has finished counts for a day.
 * Null when a record is broken, so nobody can tell.
 */
export function runsBeside(
  root: string,
  run: AgentRun,
  since?: string,
): AgentRun[] | null {
  let runs: AgentRun[];
  try {
    runs = listAgentRuns(root);
  } catch {
    return null;
  }
  const folder = evidenceRoot(run);
  const atWork = ({ status, runnerPid, startedAt, finishedAt }: AgentRun) =>
    status === "running"
      ? runnerPid
        ? isProcessAlive(runnerPid)
        : Date.now() - Date.parse(startedAt) < DAY
      : since !== undefined && finishedAt !== undefined && finishedAt >= since;
  return runs.filter(
    (other) =>
      other.runId !== run.runId &&
      atWork(other) &&
      (isPathWithin(other.workspace, folder) ||
        isPathWithin(folder, other.workspace)),
  );
}

/**
 * Whether a claim holds as far as its inputs tell. Without `requireChecks`, a
 * claim without a check holds too, but not one whose check has failed since.
 */
export function resultEvidenceValid(
  run: AgentRun,
  requireChecks = true,
  now = new FilesNow(),
): boolean {
  try {
    const inputs = now.inputs(run);
    return (
      run.status === "completed" &&
      run.exitCode === 0 &&
      run.unresolved.length === 0 &&
      acceptedInputs(run) === inputs &&
      [...lastReceipts(run).values()].every(
        ({ exitCode, after }) => exitCode === 0 || after !== inputs,
      ) &&
      contractStillCurrent(
        run.artifactRoot,
        run.sessionId,
        run.taskId,
        run.contract,
      ) &&
      hasCurrentDecisionRequirements(run) &&
      (!requireChecks || hasCurrentChecks(run)) &&
      verifyAgentDecisions(
        run,
        run.requiredDecisions ?? run.contract?.required_decisions ?? [],
        run.decisionEventIds ?? [],
        run.decisionEventHashes ?? {},
      ).ok &&
      filesInQuestion(run, now).length === 0
    );
  } catch {
    return false;
  }
}

/** Attempts belong to a logical goal, even without a resumedFrom chain. */
export function goalRuns(
  runs: AgentRun[],
  lineageId: string,
  goalId: string,
): AgentRun[] {
  return runs.filter(
    (run) =>
      (run.lineageId ?? run.sessionId) === lineageId &&
      (run.goalId ?? run.taskId) === goalId,
  );
}

export function classifyRunFailure(
  run: AgentRun,
  now = new FilesNow(),
): "PRODUCT_FAILURE" | "WORKFLOW_EVIDENCE_FAILURE" | null {
  if (run.status === "running" || resultEvidenceValid(run, true, now))
    return null;
  try {
    // A changed delivered file, an invalid claim and a missing artifact add a
    // diagnostic, not a product finding.
    if (
      run.exitCode === 0 &&
      hasCurrentChecks(run, now.inputs(run)) &&
      (claimStands(run)
        ? filesInQuestion(run, now).length > 0
        : run.unresolved.every((point) =>
            CLAIM_PROBLEMS.some((problem) => point.startsWith(problem)),
          ))
    )
      return "WORKFLOW_EVIDENCE_FAILURE";
  } catch {
    // Without current product evidence it is unsafe to claim product success.
  }
  return "PRODUCT_FAILURE";
}

/** `run R of task T`, with its session when that is another one. */
export function runOfTask(
  {
    runId,
    taskId,
    sessionId,
  }: Pick<AgentRun, "runId" | "taskId" | "sessionId">,
  hereIn: string,
): string {
  const elsewhere = sessionId === hereIn ? "" : ` in session ${sessionId}`;
  return `run ${runId} of task ${taskId}${elsewhere}`;
}

/**
 * A goal gets one run that repairs its evidence, within its attempts. Once its
 * claim was accepted, that repair is over, and a later change is a new matter.
 */
export function canRepairEvidence(
  history: AgentRun[],
  maxAttempts: number,
): boolean {
  const accepted = history.findLastIndex(
    ({ status }) => status === "completed",
  );
  return (
    history.length < maxAttempts &&
    !history.slice(accepted + 1).some((attempt) => attempt.evidenceRepair)
  );
}

/** Whether `restore` can bring back what a run has claimed. */
function hasCopy({ run, content }: ReturnType<typeof lastClaim>, name: string) {
  return deliveredAs(run, name) && readCopy(run.artifactRoot, content);
}

/** A changed delivered file, and the run that has delivered it. */
type FileInQuestion = ChangedDelivery & { owner: AgentRun };

/** What some of the delivered files of other tasks are like, if not as claimed. */
function othersChanged(
  run: AgentRun,
  now: FilesNow,
  fits: (file: FileInQuestion) => boolean,
): Record<string, string | null> | undefined {
  try {
    const files = othersInQuestion(run, now).filter(fits);
    if (files.length === 0) return undefined;
    return Object.fromEntries(files.map((file) => [file.name, file.current]));
  } catch {
    // A broken record of another run says nothing about this one.
    return undefined;
  }
}

/**
 * The commands that bring changed files back as somebody has claimed them last.
 * Several tasks can write one file, and then the last accepted content is the
 * one to go back to, because the earlier claims hold with it too.
 */
export function restoreCommands(
  files: FileInQuestion[],
  runs: AgentRun[],
): string[] {
  const claims = files.flatMap(({ name, owner }) => {
    const claim = lastClaim(owner, name, runs);
    return hasCopy(claim, name) ? [{ name, owner, last: claim.run }] : [];
  });
  const groups = Map.groupBy(claims, ({ last }) => last.runId);
  return [...groups.values()].flatMap((group) => {
    const { last } = group[0] ?? {};
    if (!last) return [];
    const names = [...new Set(group.map(({ name }) => name))];
    const all =
      group.every(({ owner }) => owner.runId === last.runId) &&
      names.length === changedDeliveries(last).length;
    const files = names.map((name) =>
      /[^\w./@+-]/.test(name) ? JSON.stringify(name) : name,
    );
    return ["oma agent restore", last.runId, ...(all ? [] : files)].join(" ");
  });
}

/**
 * What is wrong with a claim whose checks hold, and what leads out of it. A
 * person reads this in the report of `resume`, and an agent gets it as its task.
 */
export function evidenceFailureHandoff(
  run: AgentRun,
  repairLeft = true,
  now = new FilesNow(),
): string {
  const files = claimStands(run) ? filesInQuestion(run, now) : [];
  const newRun = (claim: string) =>
    repairLeft
      ? `A new run of task ${run.taskId} (yours, if you were given one for this) needs its checks, oma agent verify RUN --required, and a claim that ${claim}.`
      : `Task ${run.taskId} cannot get a new run: its repair run or its attempts are used up.`;
  const failure = `WORKFLOW_EVIDENCE_FAILURE: the checks of run ${run.runId} pass on the files as they are, but`;
  if (files.length === 0)
    return [
      `${failure} its claim does not hold: ${
        run.unresolved.join("; ") ||
        (run.status === "completed"
          ? "the decisions that it reported are not on record as they were"
          : `it says ${run.status} and names no open point`)
      }.`,
      "Leave the product and the plan as they are.",
      `The record of the run is ${runPath(run.artifactRoot, run.runId)}.`,
      newRun("corrects this"),
    ].join(" ");

  const runs = now.runs(run.artifactRoot);
  const states = files.map((file) => {
    const last = lastClaim(run, file.name, runs);
    const other = claimAgainst(last.run, file.name, runs);
    return { ...file, last, other };
  });
  const lost = states.filter(({ last, name }) => !hasCopy(last, name));
  const restore = restoreCommands(
    files.map((file) => ({ ...file, owner: run })),
    runs,
  );
  const one = files.length === 1;
  const it = one ? "it" : "them";
  const bring =
    restore.length > 0
      ? `${joinNames(restore)} ${restore.length > 1 ? "bring" : "brings"}`
      : "bring";
  const back = [
    `${bring} ${it} back byte for byte, and the claim holds again.`,
    ...(lost.length > 0
      ? [
          `OMA has no copy of ${listed(lost.map(({ name }) => name))}, so that one is up to you.`,
        ]
      : []),
  ].join(" ");
  return [
    `${failure} ${one ? "a delivered file is" : "delivered files are"} not what was claimed: ${states
      .map(({ name, last, current }) => {
        const claim =
          last.run.runId === run.runId
            ? "the claim"
            : `the claim of ${runOfTask(last.run, run.sessionId)}`;
        return `${name} (SHA-256 at ${claim} ${last.content}, now ${current ?? "there is no such file"})`;
      })
      .join("; ")}.`,
    "Leave the rest of the product and the plan as they are.",
    `Compare ${one ? "the file" : "each file"} with the work that it belongs to${restore.length > 0 ? `: ${joinNames(restore.map((command) => `${command} --dry-run`))} shows what changed` : ""}.`,
    repairLeft
      ? `Then take one of two ways. 1. The claimed content was right: ${back} 2. The new content is right, or you make the file again: claim it in a new run.`
      : `If the claimed content was right, ${back}`,
    ...states.flatMap(({ name, last, other }) =>
      other
        ? [
            `But ${runOfTask(other, run.sessionId)} has claimed the content of ${name} that is there now. Bringing the old one back would break that claim, so oma agent restore ${last.run.runId} leaves this file as it is${repairLeft ? ": take the second way for it" : ""}.`,
          ]
        : [],
    ),
    newRun(
      `names ${one ? "the file" : "each file"} in artifacts, or in changedFiles when it is gone`,
    ),
  ].join(" ");
}

export function verifyRequiredChecks(
  root: string,
  runId: string,
): VerificationReceipt[] {
  const run = readAgentRun(root, runId);
  if (!run.contract)
    throw new Error(
      "No task verification contract; declare acceptance_criteria and required_checks in the session plan",
    );
  return run.contract.required_checks.map((check) =>
    verifyAgentRun(
      root,
      runId,
      check.command,
      resolve(run.artifactRoot, check.cwd),
    ),
  );
}
