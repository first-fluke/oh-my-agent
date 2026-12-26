/**
 * What a run still proves on the files as they are now: which of its checks
 * hold, and which files are not as they were when the others ran.
 */
import { posix, resolve } from "node:path";
import { joinNames } from "../utils/join-names.js";
import {
  type AgentRun,
  changedDeliveries,
  hasCurrentDecisionRequirements,
  MISSING_CHECKS,
  STALE_EVIDENCE,
  type VerificationReceipt,
  workspaceFingerprint,
} from "./agent-results.js";
import { contractStillCurrent } from "./task-contract.js";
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

  /** Hash of the declared inputs of a run, or of the whole tree without them. */
  inputs(run: AgentRun): string {
    const root = evidenceRoot(run);
    const inputs = run.contract?.inputs;
    const key = JSON.stringify([root, inputs]);
    const hash = this.hashes.get(key) ?? workspaceFingerprint(root, inputs);
    this.hashes.set(key, hash);
    return hash;
  }

  /** What Git sees around the checks of a run, or null when it cannot tell. */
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

  /** The files that changed since a snapshot of this run, or null as above. */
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
}

/** The files that changed while a check ran, or null when nobody can tell. */
export function changedDuring(
  run: AgentRun,
  { tree }: VerificationReceipt,
): string[] | null {
  const before = loadSnapshot(run.artifactRoot, tree?.before);
  const after = loadSnapshot(run.artifactRoot, tree?.after);
  return before && after
    ? changedFiles(evidenceRoot(run), before, after)
    : null;
}

/** Whether a file is an input of a run: without declared ones, all of them are. */
function isInput(run: AgentRun, name: string): boolean {
  const { inputs } = run.contract ?? {};
  if (!inputs) return true;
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

export interface CheckEvidence {
  /** The id of a pinned check, or the command of another one. */
  name: string;
  pinned: boolean;
  /** Its last receipt, unless it has not run. */
  receipt?: VerificationReceipt;
  /** Whether the inputs are as they were when it began and when it ended. */
  current: boolean;
  /** The changed inputs, as far as Git can name them. */
  inputs: string[];
  /**
   * What changed around the inputs, without the delivered files, which have a
   * hash of their own. Null when nobody can tell.
   */
  outside: string[] | null;
}

/** The last run of every command counts, whether it is pinned or not. */
export function checkEvidence(run: AgentRun, now: FilesNow): CheckEvidence[] {
  const key = (command: string[], cwd: string) =>
    JSON.stringify([command, resolve(cwd)]);
  const last = new Map(
    run.checks.map((receipt) => [
      key(receipt.command, receipt.cwd ?? run.workspace),
      receipt,
    ]),
  );
  const state = (
    name: string,
    pinned: boolean,
    receipt?: VerificationReceipt,
  ): CheckEvidence => {
    if (!receipt)
      return { name, pinned, current: false, inputs: [], outside: [] };
    const hash = now.inputs(run);
    const current = receipt.before === hash && receipt.after === hash;
    const changed = now.changedSince(run, receipt.tree?.before);
    return {
      name,
      pinned,
      receipt,
      current,
      inputs: current ? [] : changedInputs(run, changed),
      outside:
        changed?.filter(
          (file) => !isInput(run, file) && !(file in run.artifacts),
        ) ?? null,
    };
  };
  const pinned = (run.contract?.required_checks ?? []).map((check) => {
    const id = key(check.command, resolve(run.artifactRoot, check.cwd));
    const receipt = last.get(id);
    last.delete(id);
    return state(check.id, true, receipt);
  });
  return [
    ...pinned,
    ...[...last.values()].map((receipt) =>
      state(receipt.command.join(" "), false, receipt),
    ),
  ];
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
function byFiles(
  checks: CheckEvidence[],
  files: (check: CheckEvidence) => string[] | null,
): [files: string[], names: string][] {
  const groups = Map.groupBy(checks, (check) => JSON.stringify(files(check)));
  return [...groups.values()].map((group) => [
    files(group[0] as CheckEvidence) ?? [],
    listed(group.map(({ name }) => name)),
  ]);
}

/** Why the checks of a run do not prove it, with the names of the files. */
export function checkProblems(run: AgentRun, now: FilesNow): string[] {
  const checks = checkEvidence(run, now);
  const missing = checks.filter(({ receipt }) => !receipt);
  const failed = checks.filter(
    ({ receipt }) => receipt && receipt.exitCode !== 0,
  );
  const old = checks.filter(({ receipt, current }) => receipt && !current);
  return [
    ...(run.contract
      ? []
      : [
          "create acceptance_criteria and required_checks in the session plan, then verify a new run",
        ]),
    ...(missing.length > 0
      ? [
          `${listed(missing.map(({ name }) => name))} ${missing.length > 1 ? "have" : "has"} not run`,
        ]
      : []),
    ...failed.map(
      ({ name, receipt }) =>
        `${name} ${receipt?.exitCode == null ? "could not run to its end" : `failed with exit code ${receipt.exitCode}`}`,
    ),
    ...byFiles(old, ({ inputs }) => inputs).map(
      ([files, names]) =>
        `${whichInputs(run, files)} not as ${files.length > 1 ? "they were" : "it was"} when ${names} ran`,
    ),
  ];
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

/** Why a finished run does not prove its task on the files as they are now. */
export function runProblem(run: AgentRun, now: FilesNow): string {
  const { artifactRoot, sessionId, taskId, status, exitCode } = run;
  if (status === "running") return "The last run stopped without a claim";
  if (!contractStillCurrent(artifactRoot, sessionId, taskId, run.contract))
    return "The contract of the task has changed since the last run began";
  if (!hasCurrentDecisionRequirements(run))
    return "The decisions that the task requires have changed since the last run began";
  const problems = [
    ...(exitCode === 0
      ? []
      : [`its agent ended with exit code ${exitCode ?? "unknown"}`]),
    // What `finish` said about the checks can be out of date itself.
    ...run.unresolved.filter(
      (point) =>
        !point.startsWith(STALE_EVIDENCE) && !point.startsWith(MISSING_CHECKS),
    ),
    ...changedDeliveries(run).map(
      ({ name }) => `the delivered file ${name} is not what was claimed`,
    ),
  ];
  try {
    problems.push(...checkProblems(run, now));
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
  return `${status === "completed" ? "The evidence of the last run is old" : `The last run is ${status}`}: ${problems.join("; ")}`;
}

/** What changed around the inputs since the checks ran, and nobody checked. */
export function unchecked(run: AgentRun, now: FilesNow): string[] {
  if (!run.contract?.inputs) return [];
  const checks = checkEvidence(run, now).filter(
    ({ pinned, outside }) => pinned && outside?.length,
  );
  return byFiles(checks, ({ outside }) => outside).map(
    ([files, names]) =>
      `${listed(files)} changed after ${names} ran. ${files.length > 1 ? "They are" : "It is"} not among the declared inputs, so nobody has checked that`,
  );
}
