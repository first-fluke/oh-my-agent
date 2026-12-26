/**
 * What a run still proves on the files as they are now: which of its checks
 * hold, and which files are not as they were when the others ran.
 */
import { posix, resolve } from "node:path";
import { joinNames } from "../utils/join-names.js";
import { verifyAgentDecisions } from "./agent-decisions.js";
import {
  type AgentRun,
  hasCurrentDecisionRequirements,
  isAtWork,
  lastRuns,
  listAgentRuns,
  MISSING_CHECKS,
  STALE_EVIDENCE,
  type VerificationReceipt,
  workspaceFingerprint,
} from "./agent-results.js";
import { claimedLater } from "./delivered-files.js";
import {
  type ChangedDelivery,
  changedDeliveries,
  claimantOf,
} from "./file-claims.js";
import { contractStillCurrent, type TaskContract } from "./task-contract.js";
import {
  changedFiles,
  loadSnapshot,
  type TreeSnapshot,
  takeSnapshot,
} from "./tree-snapshot.js";

/** The folder whose files decide whether the checks of a run hold. */
export function evidenceRoot(run: AgentRun): string {
  return run.contract?.inputs ? run.artifactRoot : run.workspace;
}

/** The files as they are now. Each hash and each snapshot is taken once. */
export class FilesNow {
  private readonly hashes = new Map<string, string>();
  private readonly trees = new Map<string, TreeSnapshot | null>();
  private readonly changes = new Map<string, string[] | null>();
  private readonly outputs = new Map<string, string[]>();

  /** `known`: all runs, from a caller that has their records at hand. */
  constructor(private readonly known?: () => AgentRun[]) {}

  /** Another look at the files. */
  again(): FilesNow {
    return new FilesNow(this.known);
  }

  /** The runs on record, whose claims tell who stands for a file. */
  runs(root: string): AgentRun[] {
    return this.known?.() ?? listAgentRuns(root);
  }

  /** Changed delivered files, with the later run that stands for each, if any. */
  deliveries(run: AgentRun): (ChangedDelivery & { claimedBy?: AgentRun })[] {
    const files = changedDeliveries(run);
    if (files.length === 0) return [];
    const runs = this.runs(run.artifactRoot);
    return files.map((file) => ({
      ...file,
      claimedBy: claimantOf(run, file.name, file.current, runs),
    }));
  }

  /** Hash of the declared inputs of a run, or of the whole tree without them. */
  inputs(run: AgentRun): string {
    const root = evidenceRoot(run);
    const inputs = run.contract?.inputs;
    const key = JSON.stringify([root, inputs]);
    const hash = this.hashes.get(key) ?? workspaceFingerprint(root, inputs);
    this.hashes.set(key, hash);
    return hash;
  }

  /** What Git sees around the checks of a run, or null when nobody can tell. */
  tree(run: AgentRun): TreeSnapshot | null {
    const root = evidenceRoot(run);
    let tree = this.trees.get(root);
    if (tree === undefined) {
      try {
        tree = takeSnapshot(root);
      } catch {
        tree = null;
      }
      this.trees.set(root, tree);
    }
    return tree;
  }

  /**
   * The files that changed since a snapshot of this run, or null when nobody
   * can tell. Null never means that nothing has changed.
   */
  changedSince(run: AgentRun, name: string | undefined): string[] | null {
    const key = `${evidenceRoot(run)}\0${name}`;
    let changed = this.changes.get(key);
    if (changed === undefined) {
      const before = loadSnapshot(run.artifactRoot, name);
      const now = before && this.tree(run);
      changed = now ? changedFiles(evidenceRoot(run), before, now) : null;
      this.changes.set(key, changed);
    }
    return changed;
  }

  /** What the checks of a run and of the other tasks write in its folder. */
  written(run: AgentRun): Set<string> {
    const others = lastRuns(this.known?.() ?? []).filter(
      (other) =>
        other.sessionId === run.sessionId &&
        other.runId !== run.runId &&
        evidenceRoot(other) === evidenceRoot(run),
    );
    return new Set(
      [run, ...others].flatMap((one) => {
        const key = `${one.runId} ${one.checks.length}`;
        const files = this.outputs.get(key) ?? writtenByChecks(one, this);
        this.outputs.set(key, files);
        return files;
      }),
    );
  }
}

/** The files that changed while a check ran, or null when nobody can tell. */
export function changedDuring(
  run: AgentRun,
  { tree }: VerificationReceipt,
): string[] | null {
  return changedBetween(run, tree?.before, tree?.after);
}

function changedBetween(
  run: AgentRun,
  from: string | undefined,
  to: string | undefined,
): string[] | null {
  const before = loadSnapshot(run.artifactRoot, from);
  const after = loadSnapshot(run.artifactRoot, to);
  return before && after
    ? changedFiles(evidenceRoot(run), before, after)
    : null;
}

/** Whether a file is an input of a run: without declared ones, all of them are. */
function isInput(run: AgentRun, name: string): boolean {
  const { inputs } = run.contract ?? {};
  if (!inputs) return true;
  // The rest of the repository, when the project is a folder in it.
  if (name.startsWith("../")) return false;
  return inputs.some((input) => {
    const path = posix.normalize(input.replaceAll("\\", "/"));
    const folder = path.endsWith("/") ? path : `${path}/`;
    return folder === "./" || `${name}/` === folder || name.startsWith(folder);
  });
}

/** The inputs of a run among the changed files, as far as Git can name them. */
export function changedInputs(
  run: AgentRun,
  changed: string[] | null,
): string[] {
  return (changed ?? []).filter((file) => isInput(run, file));
}

type RequiredCheck = TaskContract["required_checks"][number];

/** One command in one folder. Its last receipt counts. */
export function receiptKey(command: string[], cwd: string): string {
  return JSON.stringify([command, resolve(cwd)]);
}

export function checkKey(
  { artifactRoot }: AgentRun,
  { command, cwd }: RequiredCheck,
): string {
  return receiptKey(command, resolve(artifactRoot, cwd));
}

export function lastReceipts(run: AgentRun): Map<string, VerificationReceipt> {
  return new Map(
    run.checks.map((receipt) => [
      receiptKey(receipt.command, receipt.cwd ?? run.workspace),
      receipt,
    ]),
  );
}

export interface CheckEvidence {
  /** The id of a check, or the command of a receipt that belongs to none. */
  name: string;
  /** Undefined for such another command, which OMA never runs itself. */
  check?: RequiredCheck;
  /** Its last receipt, unless it has not run. */
  receipt?: VerificationReceipt;
  /** Whether the inputs are as they were when it began and when it ended. */
  current: boolean;
  /** The changed inputs, as far as Git can name them. */
  inputs: string[];
  /**
   * What changed around the inputs, without the delivered files that are as
   * claimed, and without what checks write themselves. Null when nobody can
   * tell.
   */
  around: string[] | null;
  /** Tasks that this one builds on, with a result newer than the receipt. */
  newer: string[];
  /** It failed, and nothing has changed since: it would fail again. */
  failed: boolean;
  /** It has to run before anybody can decide about the claim. */
  open: boolean;
}

/** What each check of the contract says about the files as they are now. */
export function checkEvidence(
  run: AgentRun,
  now: FilesNow,
  parents: AgentRun[] = [],
): CheckEvidence[] {
  const last = lastReceipts(run);
  const unlike = changedDeliveries(run).map(({ name }) => name);
  const asClaimed = (file: string) =>
    file in run.artifacts && !unlike.includes(file);
  const evidence = (key: string, check?: RequiredCheck): CheckEvidence => {
    const receipt = last.get(key);
    const name = check?.id ?? receipt?.command.join(" ") ?? key;
    if (!receipt)
      return {
        name,
        check,
        current: false,
        inputs: [],
        around: [],
        newer: [],
        failed: false,
        open: true,
      };
    const hash = now.inputs(run);
    const current = receipt.before === hash && receipt.after === hash;
    const begin = now.changedSince(run, receipt.tree?.before);
    const end = now.changedSince(run, receipt.tree?.after);
    const changed = begin && end && [...new Set([...begin, ...end])].sort();
    // The hash of the inputs covers the whole tree when none are declared.
    const around = run.contract?.inputs
      ? changed &&
        withoutOutput(
          run,
          now,
          changed.filter((file) => !isInput(run, file) && !asClaimed(file)),
        )
      : [];
    const newer = parents
      .filter(
        ({ finishedAt }) =>
          finishedAt && Date.parse(finishedAt) > Date.parse(receipt.startedAt),
      )
      .map(({ taskId }) => taskId);
    const same = current && around?.length === 0 && newer.length === 0;
    return {
      name,
      check,
      receipt,
      current,
      inputs: current ? [] : changedInputs(run, changed),
      around,
      newer,
      failed: check
        ? same && receipt.exitCode !== null && receipt.exitCode !== 0
        : receipt.exitCode !== 0 && receipt.after === hash,
      open: check !== undefined && (!same || receipt.exitCode === null),
    };
  };
  const checks = (run.contract?.required_checks ?? []).map((check) => {
    const key = checkKey(run, check);
    const result = evidence(key, check);
    last.delete(key);
    return result;
  });
  return [...checks, ...[...last.keys()].map((key) => evidence(key))];
}

/**
 * What the checks of a run write themselves, such as a report: a check changed
 * it in both of its last two runs, and nobody else did since the first of them.
 * A formatter does that only when somebody else changes the file in between,
 * and after one run nobody can tell it from the edit of a person.
 */
function writtenByChecks(run: AgentRun, now: FilesNow): string[] {
  const checks = run.contract?.required_checks ?? [];
  return checks.flatMap((check) => {
    const key = checkKey(run, check);
    const [previous, last] = run.checks
      .filter(
        ({ command, cwd }) => receiptKey(command, cwd ?? run.workspace) === key,
      )
      .slice(-2);
    if (!previous?.alone || !last?.alone) return [];
    const first = new Set(changedDuring(run, previous));
    const between = changedBetween(
      run,
      previous.tree?.after,
      last.tree?.before,
    );
    const since = now.changedSince(run, last.tree?.after);
    if (!between || !since) return [];
    const others = new Set([...between, ...since]);
    return (changedDuring(run, last) ?? []).filter(
      (file) => first.has(file) && !others.has(file),
    );
  });
}

/** Without what checks write themselves. */
function withoutOutput(
  run: AgentRun,
  now: FilesNow,
  files: string[],
): string[] {
  if (files.length === 0) return files;
  const written = now.written(run);
  return files.filter((file) => !written.has(file));
}

/** Changed delivered files that no accepted claim stands for as they are now. */
export function filesInQuestion(
  run: AgentRun,
  now: FilesNow,
): ChangedDelivery[] {
  return now.deliveries(run).filter(({ claimedBy }) => !claimedBy);
}

/**
 * The same for the other tasks in the session of a run. It can have changed such
 * a file, and then its next claim has to name it, because nobody else does.
 */
export function othersInQuestion(
  run: AgentRun,
  now: FilesNow,
): (ChangedDelivery & { owner: AgentRun })[] {
  return lastRuns(now.runs(run.artifactRoot))
    .filter(
      ({ sessionId, taskId }) =>
        sessionId === run.sessionId && taskId !== run.taskId,
    )
    .filter(
      (other) => changedDeliveries(other).length > 0 && claimStands(other),
    )
    .flatMap((owner) =>
      filesInQuestion(owner, now).map((file) => ({ ...file, owner })),
    );
}

/** What a finished run proves on the files as they are now. */
export type Evidence =
  /** Its claim holds. */
  | { state: "current" }
  /** Nothing is wrong with its claim, but these checks have to run first. */
  | {
      state: "open";
      checks: RequiredCheck[];
      /** They passed on the same inputs, and only something else has changed. */
      inputsCurrent: boolean;
      /** Delivered files that nobody stands for as they are now. */
      files: ChangedDelivery[];
      /** The files that changed, as far as Git can name them. */
      changed: string[];
      because: string;
    }
  /** Its checks hold, but nobody stands for these delivered files. */
  | { state: "changed"; files: ChangedDelivery[] }
  /** It needs an agent or a person. */
  | { state: "refused" };

/**
 * Decide about a finished run without running anything. `parents` are the
 * accepted runs of the tasks that it builds on.
 */
export function weigh(
  run: AgentRun,
  now: FilesNow,
  parents: AgentRun[] = [],
): Evidence {
  try {
    if (!claimStands(run)) return { state: "refused" };
    const checks = checkEvidence(run, now, parents);
    if (checks.some(({ failed }) => failed)) return { state: "refused" };
    // The checks come first: a file is worth a decision only when they pass.
    const files = filesInQuestion(run, now);
    const open = checks.filter((check) => check.open);
    if (open.length === 0)
      return files.length > 0
        ? { state: "changed", files }
        : { state: "current" };
    return {
      state: "open",
      checks: open.flatMap(({ check }) => check ?? []),
      inputsCurrent: open.every(
        ({ current, receipt }) => current && receipt?.exitCode === 0,
      ),
      files,
      changed: [
        ...new Set(
          open.flatMap(({ inputs, around }) => [...inputs, ...(around ?? [])]),
        ),
      ].sort(),
      because: sentences(run, now, open).join("; "),
    };
  } catch {
    // Nobody can hash an input, such as a link, or read the plan.
    return { state: "refused" };
  }
}

/** Whether nothing but its checks and its files can be wrong with a claim. */
export function claimStands(run: AgentRun): boolean {
  const { artifactRoot, sessionId, taskId, contract, unresolved } = run;
  // Records of older releases say it only in the words of their one point.
  const onlyChecksOpen =
    run.onlyChecksOpen ??
    (["failed", "partial"].includes(run.status) &&
      unresolved.length === 1 &&
      isAboutChecks(unresolved[0] ?? ""));
  return (
    contract !== undefined &&
    run.exitCode === 0 &&
    (run.status === "completed" ? unresolved.length === 0 : onlyChecksOpen) &&
    contractStillCurrent(artifactRoot, sessionId, taskId, contract) &&
    hasCurrentDecisionRequirements(run) &&
    verifyAgentDecisions(
      run,
      run.requiredDecisions ?? contract.required_decisions ?? [],
      run.decisionEventIds ?? [],
      run.decisionEventHashes ?? {},
    ).ok
  );
}

/** Whether `finish` added an open point because of the checks. */
function isAboutChecks(point: string): boolean {
  return point.startsWith(STALE_EVIDENCE) || point.startsWith(MISSING_CHECKS);
}

/** The open points of a claim, in one part of a sentence. */
function openPoints(run: AgentRun): string[] {
  // What `finish` said about the checks can be out of date itself.
  const points = run.unresolved.filter((point) => !isAboutChecks(point));
  const quoted = joinNames(points.map((point) => `"${point}"`));
  return points.length > 0
    ? [`it has the open point${points.length > 1 ? "s" : ""} ${quoted}`]
    : [];
}

/** Names for a sentence that stays readable when there are many. */
export function listed(names: string[]): string {
  return names.length > 10
    ? `${names.slice(0, 10).join(", ")} and ${names.length - 10} more`
    : joinNames(names);
}

/** Names to put behind a word, or nothing when there are none. */
export function inBrackets(names: string[]): string {
  return names.length > 0 ? ` (${listed(names)})` : "";
}

/** The same sentence once for all checks that it is true for. */
function together(
  checks: CheckEvidence[],
  subject: (check: CheckEvidence) => string[],
  sentence: (subject: string[], names: string, many: boolean) => string,
): string[] {
  const groups = Map.groupBy(checks, (check) => JSON.stringify(subject(check)));
  return [...groups.values()].map((group) =>
    sentence(
      subject(group[0] as CheckEvidence),
      listed(group.map(({ name }) => name)),
      group.length > 1,
    ),
  );
}

/** What is wrong with these checks, with the names of the files. */
function sentences(
  run: AgentRun,
  now: FilesNow,
  checks: CheckEvidence[],
): string[] {
  const ran = checks.filter(({ receipt }) => receipt);
  // Files around the inputs decide nothing about another command.
  const own = ran.filter(({ check }) => check);
  return [
    ...ran
      .filter(({ receipt, check, failed }) =>
        check ? receipt?.exitCode !== 0 : failed,
      )
      .map((check) => failure(run, now, check)),
    ...together(
      checks.filter(({ receipt }) => !receipt),
      () => [],
      (_, names, many) => `${names} ${many ? "have" : "has"} not run`,
    ),
    ...together(
      own.filter(({ current }) => !current),
      ({ inputs }) => inputs,
      (files, names) =>
        `${whichInputs(run, files)} not as ${files.length > 1 ? "they were" : "it was"} when ${names} ran`,
    ),
    ...together(
      own.filter(({ around }) => around?.length),
      ({ around }) => around ?? [],
      (files, names) => `${listed(files)} changed after ${names} ran`,
    ),
    ...together(
      own.filter(({ around }) => !around),
      () => [],
      (_, names) =>
        `nobody can tell what changed around the inputs after ${names} ran`,
    ),
    ...together(
      own.filter(({ newer }) => newer.length > 0),
      ({ newer }) => newer,
      (tasks, names) =>
        `${listed(tasks)} ${tasks.length > 1 ? "have" : "has"} a new result since ${names} ran`,
    ),
  ];
}

/** That a command failed, and what had changed since it passed last. */
function failure(
  run: AgentRun,
  now: FilesNow,
  { name, receipt }: CheckEvidence,
): string {
  if (!receipt || receipt.exitCode === null)
    return `${name} could not run to its end`;
  const words = `${name} failed with exit code ${receipt.exitCode}`;
  if (!receipt.recheck) return words;
  const key = receiptKey(receipt.command, receipt.cwd ?? run.workspace);
  const passed = run.checks.findLast(
    ({ command, cwd, exitCode }) =>
      exitCode === 0 && receiptKey(command, cwd ?? run.workspace) === key,
  );
  const files = withoutOutput(
    run,
    now,
    changedBetween(run, passed?.tree?.after, receipt.tree?.before) ?? [],
  );
  return `${words} in a recheck${files.length > 0 ? `, and ${listed(files)} had changed since it passed` : ""}`;
}

function whichInputs(run: AgentRun, files: string[]): string {
  if (files.length > 0)
    return `${listed(files)} ${files.length > 1 ? "are" : "is"}`;
  // Line endings, a mode, an ignored file, or a receipt without a snapshot.
  const { inputs } = run.contract ?? {};
  return inputs
    ? `one of the inputs (${listed(inputs)}) is`
    : "the commit or a file is";
}

/** Why the checks of a run do not prove it, with the names of the files. */
export function checkProblems(
  run: AgentRun,
  now: FilesNow,
  parents: AgentRun[] = [],
): string[] {
  return [
    ...(run.contract
      ? []
      : [
          "create acceptance_criteria and required_checks in the session plan, then verify a new run",
        ]),
    ...sentences(run, now, checkEvidence(run, now, parents)),
  ];
}

/** Why a finished run does not prove its task on the files as they are now. */
export function runProblem(
  run: AgentRun,
  now: FilesNow,
  parents: AgentRun[] = [],
): string {
  const { artifactRoot, sessionId, taskId, status, exitCode } = run;
  if (status === "running")
    return isAtWork(run)
      ? "The last run has no claim on record"
      : "The last run stopped without a claim";
  if (!contractStillCurrent(artifactRoot, sessionId, taskId, run.contract))
    return "The contract of the task has changed since the last run began";
  if (!hasCurrentDecisionRequirements(run))
    return "The decisions that the task requires have changed since the last run began";
  const problems = [
    ...(exitCode === 0
      ? []
      : [`its agent ended with exit code ${exitCode ?? "unknown"}`]),
    ...openPoints(run),
  ];
  try {
    problems.push(
      ...filesInQuestion(run, now).map(
        ({ name }) => `the delivered file ${name} is not what was claimed`,
      ),
      ...checkProblems(run, now, parents),
    );
  } catch (error) {
    // An input that nobody can hash, such as a link.
    problems.push((error as Error).message);
  }
  if (problems.length === 0)
    problems.push(
      status === "completed"
        ? "the decisions that it reported are not on record as they were"
        : "it names no open point",
    );
  const state =
    status === "completed"
      ? "The claim of the last run does not hold any more"
      : `The last run is ${status}`;
  return [`${state}: ${problems.join("; ")}`, ...claimedLater(run, now)].join(
    ". ",
  );
}
