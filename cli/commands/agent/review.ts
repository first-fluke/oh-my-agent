import { spawn as spawnProcess } from "node:child_process";
import { randomUUID } from "node:crypto";
import fs from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import color from "picocolors";
import { committedChangesCommand, getHeadCommit } from "../../io/git.js";
import { formatSessionId } from "../../io/memory.js";
import {
  ownedProcessSpawnOptions,
  stopOwnedProcess,
  stopUnidentifiedOwnedChild,
} from "../../io/owned-process.js";
import { loadUserConfig } from "../../io/runtime-dispatch/config-loader.js";
import { planThinkingArgs } from "../../io/runtime-dispatch/plan-args.js";
import {
  hasReviewMode,
  type ReviewerLaunch,
  reviewerGap,
  reviewerLaunch,
} from "../../io/runtime-dispatch/reviewer-launch.js";
import type { AgentPlan } from "../../io/runtime-dispatch/types.js";
import {
  ConfigError,
  type Invocation,
  planDispatch,
  resolveAgentPlan,
} from "../../io/runtime-dispatch.js";
import {
  type ExecutionOptions,
  ExecutionStoppedError,
} from "../../io/session-execution.js";
import {
  forgetSubagentProcess,
  recordSubagentProcess,
  type SubagentProcessRecord,
} from "../../io/subagent-process.js";
import {
  resolveVendor,
  type VendorConfig,
} from "../../platform/agent-config.js";
import {
  probeFreeProvider,
  resolveFreeProvider,
} from "../../utils/free-provider.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { beginSessionExecution } from "./common.js";

const REVIEW_FALLBACK_VENDOR = "codex";

const DEFAULT_PROMPT =
  "Review for bugs, security vulnerabilities, performance issues, and code quality. Report findings with severity levels.";
/** Codex runs every command, inside its sandbox; the others refuse some. */
const READ_ONLY_NOTE =
  "You can read files and run commands that change nothing, such as `git diff`, `git show`, `git log` and `git status`. A command that writes a file, also with `>`, is refused and can end the review.";
/** Grok ends a run at the first call that needs a question, and reports success. */
const GROK_REFUSED = /was not run, as a headless run cannot ask for approval$/;

interface ReviewRequest {
  vendor: string;
  prompt?: string;
  uncommitted: boolean;
  cwd: string;
}

/** Names the exact commands, so that a reviewer looks at neither more nor less. */
function buildReviewPrompt({
  vendor,
  prompt = DEFAULT_PROMPT,
  uncommitted,
  cwd,
}: ReviewRequest): string {
  let changes: string;
  if (uncommitted) {
    const command = getHeadCommit(cwd) ? "git diff HEAD" : "git diff --cached";
    changes = `the uncommitted changes that \`${command}\` shows, and in full each file that \`git status --short --untracked-files=all\` marks with \`??\``;
  } else {
    const command = committedChangesCommand(cwd);
    if (!command) throw new Error(`There is no commit to review in ${cwd}`);
    changes = `the committed changes that \`${command}\` shows`;
  }
  return [
    `Review only ${changes}.`,
    ...(vendor === "codex" ? [] : [READ_ONLY_NOTE]),
    prompt,
  ].join(" ");
}

/** The model and effort a fixed preset or `agents.qa` give a Claude review, if any. */
function claudeReviewPlan(): AgentPlan | undefined {
  try {
    const plan = resolveAgentPlan("qa", "claude");
    // A provider's model needs its gateway environment, which this path lacks.
    if (plan.cli === "claude" && !plan.provider) return plan;
  } catch (error) {
    if (!(error instanceof ConfigError)) throw error;
  }
  return undefined;
}

function buildReviewArgs(
  request: ReviewRequest,
  vendorConfig: VendorConfig,
  reviewer: ReviewerLaunch,
): string[] {
  const { vendor, prompt, uncommitted } = request;

  if (vendor === "codex") {
    // `--uncommitted` takes no prompt, and `--base` makes Codex run `git diff
    // <merge base>`, which also shows what is not committed. A prompt gets the
    // same review and names the exact commands.
    const target =
      uncommitted && !prompt ? "--uncommitted" : buildReviewPrompt(request);
    return ["review", target, ...reviewer.args];
  }

  const promptFlag = vendorConfig.prompt_flag || "-p";
  const args = [promptFlag, buildReviewPrompt(request)];

  const plan = vendor === "claude" ? claudeReviewPlan() : undefined;
  const model = plan?.cliModel ?? vendorConfig.default_model;
  const modelFlag =
    vendorConfig.model_flag ?? (vendor === "claude" ? "--model" : undefined);
  if (modelFlag && model) {
    args.push(modelFlag, model);
  }
  if (plan) args.push(...planThinkingArgs(plan));

  args.push(...reviewer.args);

  if (vendor === "claude") {
    args.push("--output-format", "text");
  }

  return args;
}

export async function reviewAgent(
  options: ExecutionOptions & {
    prompt?: string;
    model?: string;
    workspace?: string;
    uncommitted?: boolean;
    session?: string;
  },
) {
  const sessionId = options.session ?? formatSessionId(new Date());
  const root = resolveProjectRoot(process.cwd());
  const execution = beginSessionExecution(sessionId, root, options);
  let launchedChild: ReturnType<typeof spawnProcess> | undefined;
  let launchedRecord: SubagentProcessRecord | undefined;
  let emergencyClose: (() => void) | undefined;
  try {
    execution.assertActive();
    const agentId = "review";
    const workspace = options.workspace || ".";
    const resolvedWorkspace = path.resolve(workspace);

    const { vendor: resolvedVendor, config } = resolveVendor(
      agentId,
      options.model,
    );
    const vendor = hasReviewMode(resolvedVendor)
      ? resolvedVendor
      : REVIEW_FALLBACK_VENDOR;
    if (vendor !== resolvedVendor) {
      console.log(
        color.yellow(
          `[${agentId}] "${resolvedVendor}" has no review mode, falling back to ${vendor}`,
        ),
      );
    }

    const vendorConfig = config?.vendors?.[vendor] || {};
    const request: ReviewRequest = {
      vendor,
      prompt: options.prompt || undefined,
      uncommitted: options.uncommitted ?? true,
      cwd: resolvedWorkspace,
    };
    const effectiveConfig = loadUserConfig(process.cwd());
    const program = vendorConfig.command || vendor;
    const reviewer = reviewerLaunch(vendor, program, resolvedWorkspace);
    let invocation: Invocation;
    if (effectiveConfig.model_preset === "free") {
      await execution.wait(
        probeFreeProvider(
          resolveFreeProvider(effectiveConfig),
          process.env,
          execution.signal,
        ),
      );
      invocation = planDispatch(
        "qa",
        vendor,
        vendorConfig,
        vendorConfig.prompt_flag ?? "-p",
        buildReviewPrompt(request),
        process.env,
        { workspace: resolvedWorkspace, restricted: reviewer.args },
      ).invocation;
    } else {
      invocation = {
        command: program,
        args: buildReviewArgs(request, vendorConfig, reviewer),
        env: process.env,
      };
    }
    const { command, args } = invocation;
    const env = { ...invocation.env, ...reviewer.env };

    const runId = `review-${sessionId}-${randomUUID()}`;
    const logFile = path.join(tmpdir(), `${runId}.log`);
    const pidFile = path.join(tmpdir(), `${runId}.pid`);

    console.log(color.dim(`  Session: ${sessionId}`));
    console.log(color.blue(`[${agentId}] Starting review...`));
    console.log(color.dim(`  Vendor: ${vendor}`));
    console.log(
      color.dim(`  Command: ${command} ${args.slice(0, 2).join(" ")}...`),
    );
    const gap = reviewerGap(vendor);
    if (gap) console.log(color.yellow(`  ${gap}`));

    const logStream = fs.openSync(logFile, "w", 0o600);
    execution.assertActive();
    const child = spawnProcess(command, args, {
      cwd: resolvedWorkspace,
      stdio: ["ignore", logStream, logStream],
      ...ownedProcessSpawnOptions(),
      env: execution.childEnv(env),
    });
    launchedChild = child;
    emergencyClose = () => fs.closeSync(logStream);

    if (!child.pid) {
      console.error(color.red(`[${agentId}] Failed to spawn process`));
      process.exit(1);
    }

    fs.writeFileSync(pidFile, child.pid.toString());
    const owned = recordSubagentProcess(pidFile, child.pid, root, {
      runId,
      sessionId,
      generatedPaths: [logFile],
      isolatedProcessGroup: process.platform !== "win32",
    });
    launchedRecord = owned;
    execution.recordResources([
      { kind: "process", id: String(child.pid) },
      { kind: "path", id: logFile },
    ]);
    console.log(color.green(`[${agentId}] Started with PID ${child.pid}`));

    const cleanup = (confirmedStopped: boolean) => {
      execution.dispose();
      fs.closeSync(logStream);
      try {
        if (confirmedStopped) {
          if (fs.existsSync(pidFile)) fs.unlinkSync(pidFile);
          forgetSubagentProcess(pidFile);
        }
      } catch {
        // ignore
      }
    };

    let terminating = false;
    const cleanAndExit = async (error: ExecutionStoppedError) => {
      if (terminating) return;
      terminating = true;
      const stopped = owned
        ? await stopOwnedProcess(owned)
        : await stopUnidentifiedOwnedChild(child);
      if (!stopped?.stopped)
        console.error(
          `[review] Process termination unconfirmed; retained ${pidFile}`,
        );
      fs.writeFileSync(
        path.join(tmpdir(), `review-${sessionId}.status`),
        `${error.reason}\n`,
      );
      unregisterStop();
      cleanup(stopped?.stopped ?? false);
      process.exit(error.exitCode);
    };

    const unregisterStop = execution.onStop((error) => {
      void cleanAndExit(error);
    });

    (child as unknown as NodeJS.EventEmitter).on(
      "exit",
      async (code: number | null, signal?: NodeJS.Signals) => {
        if (terminating) return;
        try {
          execution.assertActive();
        } catch (error) {
          if (error instanceof ExecutionStoppedError) {
            await cleanAndExit(error);
            return;
          }
          throw error;
        }
        const stopped = owned
          ? await stopOwnedProcess(owned)
          : await stopUnidentifiedOwnedChild(child);
        if (terminating) return;
        if (!stopped.stopped)
          console.warn(
            `[review] Process tree cleanup unverified; retained ${pidFile}`,
          );
        unregisterStop();
        const log = fs.existsSync(logFile)
          ? fs.readFileSync(logFile, "utf-8").trim()
          : "";
        if (log) {
          console.log("");
          console.log(log);
        }
        if (vendor === "grok" && GROK_REFUSED.test(log)) {
          console.log(
            color.red(
              `[${agentId}] Grok stopped at a command that a reviewer may not run. The review is not complete.`,
            ),
          );
          code = 1;
        } else {
          console.log(
            code === 0
              ? color.green(`[${agentId}] Done`)
              : color.red(`[${agentId}] Exited with code ${code}`),
          );
        }
        cleanup(stopped?.stopped ?? false);
        process.exit(
          code ?? (signal === "SIGINT" ? 130 : signal === "SIGTERM" ? 143 : 1),
        );
      },
    );
  } catch (error) {
    if (launchedChild) {
      if (launchedRecord) await stopOwnedProcess(launchedRecord);
      else await stopUnidentifiedOwnedChild(launchedChild);
      emergencyClose?.();
    }
    execution.dispose();
    if (error instanceof ExecutionStoppedError)
      process.exitCode = error.exitCode;
    throw error;
  }
}
