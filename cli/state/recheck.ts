/**
 * OMA gets missing or old evidence itself: it runs the checks of a finished
 * run on the files as they are, and decides about the claim after that.
 */
import { resolve } from "node:path";
import type { CheckExecution } from "../io/command-execution.js";
import { ExecutionStoppedError } from "../io/session-execution.js";
import { type PreparedCommand, prepareCommand } from "../utils/windows-cmd.js";
import {
  type AgentRun,
  acceptedInputs,
  deliver,
  finishAgentRun,
  listAgentRuns,
  noteTree,
  publishDecision,
  runCheck,
  runsBeside,
  STALE_EVIDENCE,
  updateAgentRun,
  type VerificationReceipt,
} from "./agent-results.js";
import { placeHere } from "./check-place.js";
import { changedDeliveries, noteChanged } from "./file-claims.js";
import {
  changedDuring,
  checkEvidence,
  checkKey,
  checkProblems,
  type Evidence,
  evidenceRoot,
  FilesNow,
  listed,
  rerunHint,
  weigh,
} from "./run-evidence.js";

type OpenChecks = Extract<Evidence, { state: "open" }>;
type RequiredCheck = OpenChecks["checks"][number];

export interface Decision {
  run: AgentRun;
  /** What is still open after the recheck: nothing, or what a new one needs. */
  evidence: Evidence;
  /** Checks that ran for this decision, also when they ran for others too. */
  checksRun: number;
  /** The files that made them necessary. */
  changed: string[];
  /** The files as they are after that. */
  now: FilesNow;
}

export class Recheck {
  /** Checks that this command ran, each time once. */
  checksRun = 0;
  /** Receipts for other runs that have the same check, by its command. */
  private readonly shared = new Map<string, Map<string, VerificationReceipt>>();

  constructor(
    private readonly root: string,
    private readonly execution: CheckExecution,
  ) {}

  /**
   * Run the open checks of a finished run, and record that its claim holds if
   * they pass. `peers` are other runs that this command decides about: a check
   * that they have in common runs once for each state of the files.
   *
   * A look at the files can hash the whole tree, so there is one after each
   * check and no other. What changes in between counts as if it had changed
   * during the next check.
   */
  async decide(
    run: AgentRun,
    now: FilesNow,
    parents: AgentRun[] = [],
    peers: AgentRun[] = [],
  ): Promise<Decision> {
    const first = weigh(run, now, parents);
    let evidence: Evidence = first;
    let checksRun = 0;
    // A check that changes files itself, such as a formatter, needs two rounds.
    for (let round = 0; round < 2 && evidence.state === "open"; round++) {
      console.error(
        `[recheck] OMA runs ${listed(evidence.checks.map(({ id }) => id))} of ${run.taskId}, because ${evidence.because}`,
      );
      let passed = true;
      for (const check of evidence.checks) {
        let receipt = this.receiptFromPeer(run, check, now, parents);
        if (!receipt)
          [receipt, now] = await this.runCheck(run, check, now, peers);
        const { exitCode } = receipt;
        run = updateAgentRun(this.root, run.runId, (latest) => {
          latest.checks.push(receipt);
          claimFormatted(latest, receipt);
        });
        checksRun++;
        passed = exitCode === 0;
        if (!passed) break;
      }
      evidence = weigh(run, now, parents);
      if (!passed) break;
      // Nobody can tell what changes around the inputs, but the checks passed.
      if (
        evidence.state === "open" &&
        evidence.inputsCurrent &&
        evidence.changed.length === 0
      )
        evidence =
          evidence.files.length > 0
            ? { state: "changed", files: evidence.files }
            : { state: "current" };
    }
    if (evidence.state === "current") run = this.accept(run, first, now);
    const changed = first.state === "open" ? first.changed : [];
    return { run, evidence, checksRun, changed, now };
  }

  /** A receipt from the check of a peer, if it says what this run needs. */
  private receiptFromPeer(
    run: AgentRun,
    check: RequiredCheck,
    now: FilesNow,
    parents: AgentRun[],
  ): VerificationReceipt | undefined {
    const receipts = this.shared.get(checkKey(run, check));
    const receipt = receipts?.get(run.runId);
    if (!receipt) return undefined;
    receipts?.delete(run.runId);
    const checks = checkEvidence(
      { ...run, checks: [...run.checks, receipt] },
      now,
      parents,
    );
    return checks.some((one) => one.check?.id === check.id && !one.open)
      ? receipt
      : undefined;
  }

  /** Run a check, and make a receipt for each run that has the same one. */
  private async runCheck(
    run: AgentRun,
    check: RequiredCheck,
    now: FilesNow,
    peers: AgentRun[],
  ): Promise<[VerificationReceipt, FilesNow]> {
    const key = checkKey(run, check);
    const having = new Map([[run, check]]);
    for (const peer of peers) {
      const same = peer.contract?.required_checks.find(
        (one) => checkKey(peer, one) === key,
      );
      if (same && peer.runId !== run.runId) having.set(peer, same);
    }
    const look = (files: FilesNow) => {
      const states = new Map<AgentRun, { inputs: string; tree?: string }>();
      for (const one of having.keys())
        try {
          const inputs = files.inputs(one);
          states.set(one, { inputs, tree: noteTree(one, files) });
        } catch (error) {
          // Nobody can hash an input of another run. That one gets no receipt.
          if (one === run) throw error;
        }
      return states;
    };

    const directory = resolve(run.artifactRoot, check.cwd);
    const before = look(now);
    const startedAt = new Date().toISOString();
    const [executable = "", ...args] = check.command;
    let prepared: PreparedCommand | undefined;
    try {
      prepared = prepareCommand(executable, args, { cwd: directory });
    } catch (error) {
      console.error(`[recheck] ${check.id}: ${(error as Error).message}`);
    }
    const exitCode = prepared
      ? await runCheck(this.root, { run, directory, prepared }, this.execution)
      : null;
    // A check that somebody stopped proves nothing, so it gets no receipt.
    this.execution.assertActive();
    this.checksRun++;

    const next = now.again();
    const after = look(next);
    const finishedAt = new Date().toISOString();
    const alone = runsBeside(this.root, run, startedAt)?.length === 0;
    const place = placeHere();
    const receipts = new Map<string, VerificationReceipt>();
    for (const [one, { id }] of having) {
      const begin = before.get(one);
      const end = after.get(one);
      if (!begin || !end) continue;
      receipts.set(one.runId, {
        command: check.command,
        cwd: directory,
        checkId: id,
        startedAt,
        finishedAt,
        exitCode,
        before: begin.inputs,
        after: end.inputs,
        ...(begin.tree && end.tree
          ? { tree: { before: begin.tree, after: end.tree } }
          : {}),
        recheck: true,
        alone,
        place,
      });
    }
    const own = receipts.get(run.runId) as VerificationReceipt;
    receipts.delete(run.runId);
    this.shared.set(key, receipts);
    return [own, next];
  }

  /** Record that a claim holds, and what had put it in doubt. */
  private accept(run: AgentRun, doubt: Evidence, now: FilesNow): AgentRun {
    if (doubt.state !== "open" && isRecorded(run, now)) return run;
    const claimedBy = claimants(run, now);
    const files = Object.keys(claimedBy);
    return updateAgentRun(this.root, run.runId, (latest) => {
      latest.recheck = {
        at: new Date().toISOString(),
        // No check had to run when somebody stopped a recheck after its last
        // one, when the inputs are again as they were, or when only a delivered
        // file was in question, and somebody has settled that.
        because:
          doubt.state === "open"
            ? doubt.because
            : [
                ...latest.unresolved,
                ...files.map((name) => `${name} is not what was claimed`),
              ].join("; ") || "its checks had to run again after the claim",
        changed: doubt.state === "open" ? doubt.changed : files,
        after: now.inputs(latest),
        ...(files.length > 0 ? { claimedBy } : {}),
      };
      latest.status = "completed";
      latest.unresolved = [];
      delete latest.onlyChecksOpen;
    });
  }
}

/** Later runs that stand for changed delivered files of this one, by the file. */
function claimants(run: AgentRun, now: FilesNow): Record<string, string> {
  return Object.fromEntries(
    now
      .deliveries(run)
      .flatMap(({ name, claimedBy }) =>
        claimedBy ? [[name, claimedBy.runId]] : [],
      ),
  );
}

/** Whether the record of a claim that holds says so for the files as they are. */
export function isRecorded(run: AgentRun, now: FilesNow): boolean {
  return (
    run.status === "completed" &&
    acceptedInputs(run) === now.inputs(run) &&
    Object.entries(claimants(run, now)).every(
      ([name, runId]) => run.recheck?.claimedBy?.[name] === runId,
    )
  );
}

/**
 * A formatter among the checks can change a file after the claim that names it.
 * Its version counts as the claimed one then, as if it had run before. But a
 * claim that was accepted once stands for the files of that time.
 */
function claimFormatted(run: AgentRun, receipt: VerificationReceipt): void {
  if (run.status === "completed" || !receipt.alone) return;
  const written = (changedDuring(run, receipt) ?? []).map((file) =>
    resolve(evidenceRoot(run), file),
  );
  const isWritten = (name: string) =>
    written.includes(resolve(run.artifactRoot, name));
  for (const { name, current } of changedDeliveries(run))
    if (current && isWritten(name)) deliver(run, name);
  noteChanged(run, Object.keys(run.changedHashes ?? {}).filter(isWritten));
}

/**
 * Record the claim of a run, then run the checks that it still needs. The claim
 * is on record before the first one starts, so whoever stops this leaves the
 * rest to the next decision.
 */
export async function finishAndDecide(
  root: string,
  runId: string,
  exitCode: number | null,
  claim: unknown,
  {
    execution,
    recheck = true,
    logPath,
  }: { execution: CheckExecution; recheck?: boolean; logPath?: string },
): Promise<Decision> {
  const now = new FilesNow(() => {
    try {
      return listAgentRuns(root);
    } catch {
      return []; // A broken record of another run says nothing about this one.
    }
  });
  const run = finishAgentRun(root, runId, exitCode, claim, {
    logPath,
    recheckOn: now,
  });
  const checks = new Recheck(root, execution);
  const evidence = weigh(run, now);
  let decision: Decision = {
    run,
    evidence,
    checksRun: 0,
    changed: evidence.state === "open" ? evidence.changed : [],
    now,
  };
  if (evidence.state === "open") {
    let why = "";
    const others = (evidence.inputsCurrent && runsBeside(root, run)) || [];
    if (others.length > 0)
      why = `Other work in this folder is not finished: ${listed(others.map((other) => `${other.taskId} (run ${other.runId})`))}. `;
    else if (recheck)
      try {
        decision = await recheckClaim(root, run, now, checks);
      } catch (error) {
        decision.checksRun = checks.checksRun;
        why =
          error instanceof ExecutionStoppedError
            ? `The recheck was stopped (${error.reason}). `
            : `The recheck broke off: ${(error as Error).message}. `;
      }
    const left = decision.evidence;
    if (left === evidence || (left.state === "open" && left.inputsCurrent))
      console.error(
        `Nobody has checked this: ${(left as OpenChecks).because}. ${why}To run the checks and decide: oma agent resume ${run.sessionId} --no-agents`,
      );
  }
  const { evidence: result } = decision;
  if (result.state === "refused" && result.failed)
    console.error(rerunHint(run, result.failed));
  decision.run = updateAgentRun(root, runId, (latest) => {
    delete latest.recheckPid;
  });
  publishDecision(root, decision.run);
  return decision;
}

/** Run the checks, and write into the record what they say about the claim. */
async function recheckClaim(
  root: string,
  run: AgentRun,
  now: FilesNow,
  checks: Recheck,
): Promise<Decision> {
  const decision = await checks.decide(run, now);
  const { evidence } = decision;
  if (evidence.state === "current") return decision;
  const problems = checkProblems(decision.run, decision.now);
  // The checks passed, but other files go on changing, around the inputs or
  // among the delivered ones. The next decision finds that.
  const passed =
    evidence.state === "open" ? evidence.inputsCurrent : problems.length === 0;
  decision.run = updateAgentRun(root, run.runId, (latest) => {
    latest.status = passed ? "completed" : "failed";
    latest.unresolved = passed
      ? []
      : [`${STALE_EVIDENCE}: ${problems.join("; ")}`];
    latest.onlyChecksOpen = passed ? undefined : true;
  });
  return decision;
}
