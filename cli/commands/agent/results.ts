import { CommandExecution } from "../../io/command-execution.js";
import { detectRuntimeVendor } from "../../io/runtime-dispatch/detect.js";
import {
  type ExecutionOptions,
  ExecutionStoppedError,
} from "../../io/session-execution.js";
import {
  beginAgentRun,
  claimPath,
  finishAgentRun,
  handover,
  readAgentRun,
  verifyAgentRunAsync,
  verifyRequiredChecksAsync,
} from "../../state/agent-results.js";
import { readClaimFile } from "../../state/claim-file.js";
import { finishAndDecide } from "../../state/recheck.js";
import {
  changedDuring,
  changedInputs,
  listed,
} from "../../state/run-evidence.js";
import { loadSessionPlan, sessionPlanPath } from "../../state/task-contract.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { buildGraph, selectGraph } from "../../utils/graph.js";
import { beginSessionExecution } from "./common.js";

export function beginResult(
  agentId: string,
  taskId: string,
  sessionId: string,
  options: ExecutionOptions & { root?: string; workspace?: string },
): void {
  const root = options.root ?? resolveProjectRoot(process.cwd());
  const execution = beginSessionExecution(sessionId, root, options);
  try {
    execution.assertActive();
    if (!loadSessionPlan(root, sessionId))
      console.error(
        `No plan at ${sessionPlanPath(root, sessionId)}: this run has no required checks, so "completed" will only mean that the agent said so. If the plan is in another checkout, copy it here and begin again.`,
      );
    // The session that begins a native run is the one doing the work, so its
    // vendor is the run's vendor even when a coordinator on another vendor
    // reads the receipt later.
    const runtime = detectRuntimeVendor();
    const run = beginAgentRun({
      root,
      workspace: options.workspace ?? root,
      agentId,
      taskId,
      sessionId,
      vendor: "native",
      runtimeVendor: runtime === "unknown" ? undefined : runtime,
    });
    const earlier = handover(root, run);
    if (earlier) console.error(earlier);
    console.log(
      JSON.stringify(
        { ...run, claimPath: claimPath(root, run.runId) },
        null,
        2,
      ),
    );
  } finally {
    execution.dispose();
  }
}
export async function verifyResult(
  runId: string,
  command: string[],
  options: ExecutionOptions & {
    root?: string;
    required?: boolean;
    affected?: string[];
  },
): Promise<void> {
  const root = options.root ?? resolveProjectRoot(process.cwd());
  const execution = beginSessionExecution(
    readAgentRun(root, runId).sessionId,
    root,
    options,
  );
  try {
    execution.assertActive();
    if (
      [
        Boolean(command.length),
        Boolean(options.required),
        Boolean(options.affected),
      ].filter(Boolean).length !== 1
    )
      throw new Error("Choose a command, --required, or --affected");
    const selected = options.affected
      ? selectGraph(buildGraph(root), options.affected, "dependents")
      : null;
    if (selected && (selected.unmatched.length || !selected.checks.length))
      throw new Error(
        `No complete test selection for affected paths: ${selected.unmatched.join(", ") || "no declared test references"}`,
      );
    const receipts = options.required
      ? await verifyRequiredChecksAsync(root, runId, execution)
      : selected
        ? await (async () => {
            const receipts = [];
            for (const argv of selected.checks)
              receipts.push(
                await verifyAgentRunAsync(root, runId, argv, root, execution),
              );
            return receipts;
          })()
        : [
            await verifyAgentRunAsync(
              root,
              runId,
              command,
              undefined,
              execution,
            ),
          ];
    console.log(
      JSON.stringify(
        options.required || selected ? receipts : receipts[0],
        null,
        2,
      ),
    );
    for (const receipt of receipts) {
      if (receipt.before === receipt.after) continue;
      const run = readAgentRun(root, runId);
      const files = changedInputs(run, changedDuring(run, receipt));
      console.error(
        `${files.length > 0 ? listed(files) : "An input"} changed while ${receipt.checkId ?? receipt.command.join(" ")} ran, so this receipt does not count. Run the check again.`,
      );
    }
    if (
      receipts.some(
        (receipt) => receipt.exitCode !== 0 || receipt.before !== receipt.after,
      )
    )
      process.exitCode = 1;
  } catch (error) {
    if (error instanceof ExecutionStoppedError)
      finishAgentRun(root, runId, error.exitCode, undefined, {
        stopReason: error.reason,
      });
    throw error;
  } finally {
    execution.dispose();
  }
}
export async function finishResult(
  runId: string,
  resultFile: string,
  options: { root?: string; recheck?: boolean },
): Promise<void> {
  const root = options.root ?? resolveProjectRoot(process.cwd());
  const session = beginSessionExecution(
    readAgentRun(root, runId).sessionId,
    root,
  );
  let claim: unknown;
  try {
    session.assertActive();
    if (readAgentRun(root, runId).runnerPid)
      throw new Error(
        "The spawning parent finalizes managed runs; write the claim file instead",
      );
    claim = readClaimFile(root, runId, resultFile);
  } finally {
    session.dispose();
  }
  // Whoever stops the checks from here on, such as a shell with a time limit,
  // does not stop the session. Its deadline holds for them too.
  const { deadline } = session;
  const execution = new CommandExecution(
    deadline === undefined
      ? {}
      : { deadline: new Date(deadline).toISOString() },
  );
  try {
    const { run, checksRun, changed } = await finishAndDecide(
      root,
      runId,
      0,
      claim,
      { execution, recheck: options.recheck },
    );
    console.log(JSON.stringify({ ...run, checksRun, changed }, null, 2));
    if (run.status !== "completed") process.exitCode = 1;
    execution.assertActive();
  } finally {
    execution.dispose();
  }
}
