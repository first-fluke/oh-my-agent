import { type ChildProcess, spawn } from "node:child_process";
import path from "node:path";
import type { Readable, Writable } from "node:stream";
import { text as readAll } from "node:stream/consumers";
import { setTimeout as delay } from "node:timers/promises";
import { resolveOmaInvocation } from "../../utils/oma-invocation.js";
import { AcpConnection } from "./acp-client.js";
import type { Invocation } from "./types.js";

/**
 * Antigravity CLI (agy) subagents run through agy's Agent Client Protocol
 * server (`agy acp`), not its print mode (`agy -p`).
 *
 * The invocation builders keep emitting agy-shaped argv (`--model`, `--mode`,
 * `--add-dir`, `-p <prompt>`, …) so model plans, restrictions and vendor
 * config compose exactly as they do for every other vendor. planDispatch then
 * hands that argv to `oma agent:acp`, which:
 *
 *   1. starts `agy acp` with the process-level flags (`--add-dir`, `--agent`,
 *      `--dangerously-skip-permissions`, `--sandbox`, …),
 *   2. opens one session in the spawn cwd and applies the session-level flags
 *      (`--model` → session/set_model, `--mode` → session/set_mode,
 *      `--effort` → the `thought_level` config option),
 *   3. sends the prompt and streams the agent's message text to stdout,
 *   4. answers permission requests: approve when the launch carries
 *      `--dangerously-skip-permissions`, deny otherwise (read-only / edit-only /
 *      pictures),
 *   5. names the session and every denied request on stderr, for a caller that
 *      needs them (`readAgyAcpReport`),
 *   6. exits 0 on `end_turn`, non-zero on any other stop reason or failure.
 *
 * ACP is stdio JSON-RPC, so the agent's output no longer depends on a TTY
 * (print mode dropped stdout on non-TTY runs), the turn runs to completion
 * without a print timeout, and a cancel stops the session's subagents and
 * background tasks. Workspace hooks (`.agents/hooks.json`) fire in ACP
 * sessions as they do interactively.
 *
 * Requires agy 1.5.10+ (MIN_AGY_ACP_VERSION). On 1.5.9 a turn that hands work
 * to a background subagent (e.g. `image-generator`) can end before that work
 * finishes, and the agent's wake-up output is withheld until the next prompt,
 * so the client never sees the result. 1.5.10 keeps `session/prompt` open
 * until the woken agent answers. Verified against agy 1.5.10 (2026-11-18).
 */

/** Oldest `agy acp` whose turns include background-subagent completion. */
export const MIN_AGY_ACP_VERSION = "1.5.10";

/** A dev or renamed build should not be refused on a format guess. */
export const isSupportedAgyVersion = (version: unknown): boolean =>
  !/^\d+\.\d+\.\d+/.test(String(version).trim()) ||
  String(version)
    .trim()
    .localeCompare(MIN_AGY_ACP_VERSION, "en", { numeric: true }) >= 0;

/** Flags that take a value and never reach the `agy acp` process. */
const CONSUMED = new Map<
  string,
  "prompt" | "model" | "mode" | "effort" | "ignored"
>([
  ["-p", "prompt"],
  ["--print", "prompt"],
  ["--prompt", "prompt"],
  ["--model", "model"],
  ["--mode", "mode"],
  ["--effort", "effort"],
  // Print mode only: `agy acp` rejects them, and a vendor config written for
  // `agy -p` should keep working.
  ["--print-timeout", "ignored"],
  ["--output-format", "ignored"],
  ["--input-format", "ignored"],
  ["--json-schema", "ignored"],
]);
const AUTO_APPROVE_FLAG = "--dangerously-skip-permissions";

export interface AgyAcpArgs {
  command: string;
  /** Flags passed to `agy acp` verbatim, in order. */
  serverArgs: string[];
  /** Undefined → read from stdin. */
  prompt?: string;
  model?: string;
  mode?: string;
  effort?: string;
  ignored: string[];
}

/** Split agy print-mode argv into `agy acp` flags and session settings. */
export function parseAgyAcpArgs(argv: readonly string[]): AgyAcpArgs {
  const [command, ...rest] = argv;
  if (!command) throw new Error("missing agy command");
  const parsed: AgyAcpArgs = { command, serverArgs: [], ignored: [] };
  while (rest.length > 0) {
    const token = rest.shift() as string;
    const [flag = token, inline] = token.startsWith("--")
      ? token.split(/=(.*)/s)
      : [token];
    if (flag === "--disable-slash-commands") {
      parsed.ignored.push(flag);
      continue;
    }
    const target = CONSUMED.get(flag);
    if (!target) {
      parsed.serverArgs.push(token);
      continue;
    }
    // A caller that pipes a dash-leading prompt through stdin leaves the flag.
    if (target === "prompt" && inline === undefined && !takesPrompt(rest[0]))
      continue;
    const value = inline ?? rest.shift();
    if (target === "ignored") parsed.ignored.push(flag);
    else if (!value) throw new Error(`${flag} needs a value`);
    else parsed[target] = value;
  }
  return parsed;
}
/** A prompt may start with a dash; only a single flag-shaped word is a flag. */
const takesPrompt = (next?: string) =>
  next !== undefined && !/^--?[a-z][a-z-]*(=\S*)?$/.test(next);

/** One entry of `session/new` → `models.availableModels`. */
export interface AgyModelInfo {
  modelId: string;
  name?: string;
}

/** Accept an ACP model id or the display name that `agy models` prints. */
export function resolveAgyModelId(
  requested: string,
  models: readonly AgyModelInfo[],
): string | undefined {
  const wanted = requested.trim();
  return (
    models.find((model) => model.modelId === wanted) ??
    models.find(
      (model) => model.name?.trim().toLowerCase() === wanted.toLowerCase(),
    )
  )?.modelId;
}

interface PermissionRequest {
  options?: Array<{ optionId: string; kind?: string }>;
  toolCall?: { title?: string; name?: string };
}

/** Pick the reply to a `session/request_permission` request. */
export function choosePermissionOutcome(
  { options = [] }: PermissionRequest,
  autoApprove: boolean,
) {
  const verb = autoApprove ? "allow" : "reject";
  const option =
    options.find(({ kind }) => kind === `${verb}_once`) ??
    options.find(({ kind }) => kind === `${verb}_always`);
  return {
    outcome: option
      ? { outcome: "selected", optionId: option.optionId }
      : { outcome: "cancelled" },
  };
}

/** What the driver says about a run on stderr. */
export interface AgyAcpReport {
  /** Also the name of the folder where agy keeps what the session made. */
  sessionId?: string;
  /** Titles of the tool calls that asked for a permission and got none. */
  denied: string[];
}

export function readAgyAcpReport(stderr: string): AgyAcpReport {
  return {
    // The id names a folder, so reject anything that could escape it.
    sessionId: /^\[agy-acp\] session ([\w-]+)$/m.exec(stderr)?.[1],
    denied: Array.from(
      stderr.matchAll(
        /^\[agy-acp\] denied permission for (.+) \(restricted launch\)$/gm,
      ),
      ([, title]) => title as string,
    ),
  };
}

/** Reply that means "nothing of mine is still running" in a settle turn. */
export const AGY_SETTLED_MARKER = "OMA_SETTLED";
const MAX_SETTLE_TURNS = 3;

/**
 * Follow-up turn sent after a turn that started a background subagent.
 *
 * agy (1.5.10) may end a turn while a subagent it launched is still running,
 * ACP exposes no running-task state, and closing the session stops the
 * subagent, so the driver asks the agent, which can list its own tasks.
 */
export const AGY_SETTLE_PROMPT = [
  "Before this session closes: check whether any subagent or background task you started in this conversation is still running (list your subagents and tasks).",
  "If one is still running, wait until it finishes, then complete the original request using its result and give the final answer in the format the original request asked for.",
  `If nothing you started is still running and you already gave the final answer, reply with exactly ${AGY_SETTLED_MARKER} and nothing else.`,
].join("\n");

/** Run the finished agy argv through the driver; `vendorCommand` keeps the real CLI. */
export function wrapAgyInvocationForAcp(
  { command, args, env, vendorCommand = command }: Invocation,
  oma: { command: string; prefixArgs: string[] } = resolveOmaInvocation(),
): Invocation {
  // Subagents run from the workspace, not from where oma was launched.
  const prefix = oma.prefixArgs.map((arg) => path.resolve(arg));
  return {
    command: oma.command,
    args: [...prefix, "agent:acp", command, ...args],
    env,
    vendorCommand,
  };
}

export interface AgyAcpIo {
  stdin: Readable;
  stdout: Writable;
  stderr: Writable;
  cwd: string;
  env: NodeJS.ProcessEnv;
  spawnAgent: (
    command: string,
    args: string[],
    options: { cwd: string; env: NodeJS.ProcessEnv },
  ) => ChildProcess;
  /** Emitter for SIGINT/SIGTERM (process in production). */
  signals: Pick<NodeJS.Process, "on" | "off">;
}

const waitFor = <T>(promise: Promise<T>, ms: number) =>
  Promise.race([
    promise.catch(() => undefined),
    delay(ms, undefined, { ref: false }),
  ]);

interface SessionUpdate {
  update?: {
    sessionUpdate?: string;
    name?: string;
    content?: { type?: string; text?: string };
  };
}

/**
 * Run one agy prompt over ACP. `argv` is `<agy> [agy flags…]` as produced by
 * the invocation builders. Resolves with the process exit code.
 */
export async function runAgyAcp(
  argv: readonly string[],
  overrides: Partial<AgyAcpIo> = {},
): Promise<number> {
  const { stdin, stdout, stderr, cwd, env, spawnAgent, signals }: AgyAcpIo = {
    stdin: process.stdin,
    stdout: process.stdout,
    stderr: process.stderr,
    cwd: process.cwd(),
    env: process.env,
    spawnAgent: (command, args, options) =>
      spawn(command, args, {
        ...options,
        stdio: ["pipe", "pipe", "inherit"],
        windowsHide: true,
      }),
    signals: process,
    ...overrides,
  };
  // A parent that gives up destroys our pipes before signalling us; a late
  // write must not crash the driver while it is still stopping agy.
  for (const stream of [stdout, stderr]) stream.on("error", () => {});
  const write = (stream: Writable, text: string) =>
    stream.writable && stream.write(text);
  const log = (text: string) => write(stderr, `[agy-acp] ${text}\n`);

  let args: AgyAcpArgs;
  let prompt: string;
  try {
    args = parseAgyAcpArgs(argv);
    prompt =
      args.prompt ??
      ((stdin as { isTTY?: boolean }).isTTY ? "" : await readAll(stdin));
    if (!prompt.trim())
      throw new Error("no prompt given (-p <prompt> or stdin)");
  } catch (error) {
    log((error as Error).message);
    return 2;
  }
  if (args.ignored.length > 0)
    log(`ignoring print-mode flags under ACP: ${args.ignored.join(", ")}`);
  const autoApprove = args.serverArgs.includes(AUTO_APPROVE_FLAG);
  const child = spawnAgent(args.command, ["acp", ...args.serverArgs], {
    cwd,
    env,
  });
  if (!child.stdin || !child.stdout) {
    child.kill();
    log(`${args.command} acp started without stdio pipes`);
    return 1;
  }

  let last = "\n";
  const emit = (text: string) => {
    if (!text) return;
    write(stdout, text);
    last = text;
  };
  // The text of a settle turn is held back until it proves to be an answer.
  let held: string | undefined;
  let launchedSubagent = false;
  const connection = new AcpConnection(child.stdin, child.stdout, {
    onNotification: (method, params) => {
      const { update } = (params ?? {}) as SessionUpdate;
      if (method !== "session/update" || !update) return;
      if (
        update.sessionUpdate === "tool_call" &&
        update.name === "invoke_subagent"
      )
        launchedSubagent = true;
      if (
        update.sessionUpdate !== "agent_message_chunk" ||
        update.content?.type !== "text"
      )
        return;
      const { text = "" } = update.content;
      if (held === undefined) emit(text);
      else held += text;
    },
    onRequest: (method, params) => {
      if (method !== "session/request_permission") return undefined;
      const request = (params ?? {}) as PermissionRequest;
      if (!autoApprove) {
        const { title, name = "a tool call" } = request.toolCall ?? {};
        // The title of a command is the command, which can have many lines.
        const what = (title ?? name).replace(/\s+/g, " ").trim();
        log(`denied permission for ${what} (restricted launch)`);
      }
      return choosePermissionOutcome(request, autoApprove);
    },
    onStrayOutput: (line) => write(stderr, `${line}\n`),
  });
  const exited = new Promise<true>((resolve) => {
    const end = (reason: string) => {
      connection.close(new Error(reason));
      resolve(true);
    };
    child.once("close", (code) =>
      end(`${args.command} acp exited with code ${code}`),
    );
    child.once("error", (error) =>
      end(`failed to start ${args.command} acp: ${error.message}`),
    );
  });

  let sessionId: string | undefined;
  let signalled: NodeJS.Signals | undefined;
  const onSignal = (signal: NodeJS.Signals) => {
    if (signalled) child.kill("SIGKILL");
    else if (sessionId) {
      connection.notify("session/cancel", { sessionId });
      setTimeout(() => child.kill("SIGTERM"), 10_000).unref();
    } else child.kill("SIGTERM");
    signalled ??= signal;
  };
  signals.on("SIGINT", onSignal);
  signals.on("SIGTERM", onSignal);

  /** Usage errors end the driver with 2, everything else with 1. */
  const usageError = (text: string) =>
    Object.assign(new Error(text), { exitCode: 2 });
  let exitCode = 1;
  try {
    const { agentInfo } = await connection.request<{
      agentInfo?: { version?: unknown };
    }>("initialize", {
      protocolVersion: 1,
      clientCapabilities: {
        fs: { readTextFile: false, writeTextFile: false },
        terminal: false,
      },
    });
    if (!isSupportedAgyVersion(agentInfo?.version))
      throw usageError(
        `agy ${agentInfo?.version} is too old: oma needs agy ${MIN_AGY_ACP_VERSION}+ for ACP subagents (run \`agy update\`)`,
      );
    const session = await connection.request<{
      sessionId: string;
      models?: { availableModels?: AgyModelInfo[] };
    }>("session/new", { cwd, mcpServers: [] });
    sessionId = session.sessionId;
    log(`session ${sessionId}`);

    if (args.model) {
      const available = session.models?.availableModels ?? [];
      const modelId = resolveAgyModelId(args.model, available);
      if (!modelId)
        throw usageError(
          `unknown model '${args.model}'; available: ${available.map((model) => model.name ?? model.modelId).join(", ") || "(none reported)"}`,
        );
      await connection.request("session/set_model", { sessionId, modelId });
    }
    if (args.effort)
      await connection.request("session/set_config_option", {
        sessionId,
        configId: "thought_level",
        value: args.effort,
      });
    if (args.mode)
      await connection.request("session/set_mode", {
        sessionId,
        modeId: args.mode,
      });

    const runTurn = async (text: string): Promise<number> => {
      const { stopReason } = await connection.request<{ stopReason?: string }>(
        "session/prompt",
        { sessionId, prompt: [{ type: "text", text }] },
      );
      if (stopReason === "end_turn") return 0;
      if (stopReason === "cancelled") return 130;
      log(`turn ended with stop reason '${stopReason}'`);
      return 1;
    };
    exitCode = await runTurn(prompt);
    // Ask until the agent answers with the bare settled marker: anything else
    // either delivered the finished work or is still waiting.
    let unsettled = launchedSubagent;
    for (let round = 0; unsettled && exitCode === 0 && !signalled; round++) {
      if (round === MAX_SETTLE_TURNS) {
        log(
          `background work still unsettled after ${MAX_SETTLE_TURNS} follow-up turns; closing the session`,
        );
        break;
      }
      held = "";
      try {
        exitCode = await runTurn(AGY_SETTLE_PROMPT);
      } finally {
        const extra = held.replaceAll(AGY_SETTLED_MARKER, "").trim();
        held = undefined;
        unsettled = extra !== "";
        if (extra) emit(last.endsWith("\n") ? extra : `\n${extra}`);
      }
    }
  } catch (error) {
    log((error as Error).message);
    exitCode = (error as { exitCode?: number }).exitCode ?? 1;
  } finally {
    signals.off("SIGINT", onSignal);
    signals.off("SIGTERM", onSignal);
    if (!last.endsWith("\n")) emit("\n");
    // Close the session first so agy stops its subagents and background
    // tasks, then end stdin: `agy acp` shuts down when the client disconnects.
    if (sessionId)
      await waitFor(connection.request("session/close", { sessionId }), 5_000);
    child.stdin.end();
    for (const signal of ["SIGTERM", "SIGKILL"] as const) {
      if (await waitFor(exited, signal === "SIGTERM" ? 10_000 : 5_000)) break;
      child.kill(signal);
    }
  }
  if (signalled) return signalled === "SIGTERM" ? 143 : 130;
  return exitCode;
}
