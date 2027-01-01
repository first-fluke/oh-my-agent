// Hook router + merge — design 019, Section 2.
// This module owns routing (vendor × event → handler chain) and merge rules.

import { realpathSync } from "node:fs";
import { resolveProjectRoot } from "../../../../.agents/hooks/core/fs-utils.js";
import { HOST_OUTPUT } from "../../../../.agents/hooks/core/hook-output.js";
import { isOpencodeFamily } from "../../constants/opencode-family.js";
import type { StandaloneHookVendor } from "../../constants/standalone-hooks.js";
import { withDiagnosticFeedbackHookEvents } from "../../platform/hooks-composer/diagnostic-feedback.js";
import {
  isLifecycleHookEvent,
  withLifecycleHookEvents,
} from "../../platform/hooks-composer/lifecycle.js";
import type { HookVariant } from "../../platform/hooks-composer/variant-types.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import { withSelectedHookMemory } from "../../state/hook-memory.js";
import type { VendorType } from "../../types/vendors.js";
import { withQwenHookEvents } from "../../vendors/qwen/hooks.js";
import {
  coreHookVendor,
  extractCwd,
  nativeEventToKind,
  normalizeInput,
  parsePayload,
} from "./adapters.js";
import { deliversPromptContext, takeCliVersionNotice } from "./cli-version.js";
import {
  LEASE_MS,
  MAIN,
  pending,
  readWork,
  sessionDir,
  takeAnswer,
  thread,
} from "./diagnostic-state.js";
import { passHeldContext } from "./held-context.js";
import { type ResolvedHookConfig, resolveHookConfig } from "./hook-config.js";
import type {
  HandlerCtx,
  HandlerResult,
  HookInput,
  HookRequest,
  HookResponse,
  Vendor,
} from "./types.js";

// ---------------------------------------------------------------------------
// Handler registry — maps handler id (variant JSON basename minus .ts) to run().
// ---------------------------------------------------------------------------

type RunFn = (
  input: HookInput,
  ctx: HandlerCtx,
) => Promise<HandlerResult | null>;

/** Loads a handler when it is its turn, so that an event pays for its own only. */
function onDemand(load: () => Promise<{ run: RunFn }>): RunFn {
  return async (input, ctx) => (await load()).run(input, ctx);
}

export const HANDLER_REGISTRY: Readonly<Record<string, RunFn>> = {
  "keyword-detector": onDemand(
    () => import("../../../../.agents/hooks/core/keyword-detector.js"),
  ),
  "skill-injector": onDemand(
    () => import("../../../../.agents/hooks/core/skill-injector.js"),
  ),
  "skill-route": onDemand(
    () => import("../../../../.agents/hooks/core/skill-route.js"),
  ),
  "code-intelligence-primer": onDemand(
    () => import("../../../../.agents/hooks/core/code-intelligence-primer.js"),
  ),
  "state-boundary": onDemand(
    () => import("../../../../.agents/hooks/core/state-boundary.js"),
  ),
  "scm-guard": onDemand(
    () => import("../../../../.agents/hooks/core/scm-guard.js"),
  ),
  "code-intelligence-guard": onDemand(
    () => import("../../../../.agents/hooks/core/code-intelligence-guard.js"),
  ),
  "role-guard": onDemand(
    () => import("../../../../.agents/hooks/core/role-guard.js"),
  ),
  "refactor-guard": onDemand(
    () => import("../../../../.agents/hooks/core/refactor-guard.js"),
  ),
  "test-filter": onDemand(
    () => import("../../../../.agents/hooks/core/test-filter.js"),
  ),
  "persistent-mode": onDemand(
    () => import("../../../../.agents/hooks/core/persistent-mode.js"),
  ),
  "diagnostic-feedback": onDemand(() => import("./diagnostic-feedback.js")),
};

// ---------------------------------------------------------------------------
// Embedded variant route-tables — bundled at build time (see imports above).
// ---------------------------------------------------------------------------

/**
 * Vendor → embedded variant config. Self-contained; no filesystem read.
 *
 * Exported as the canonical table of hook-model vendors `oma hook run` can
 * dispatch for. Consumers (doctor wrapper checks, contract tests) derive
 * vendor/hookDir lists from this table instead of keeping their own copies.
 * Qwen's compatibility additions are shared with the settings composer.
 * A variant JSON without an entry here is dead config — the installer would
 * register its hooks but `oma hook run` would dispatch an empty chain (this is
 * exactly how commandcode shipped broken). `vendor-wiring.test.ts` fails
 * when this table and `.agents/hooks/variants/*.json` drift.
 */
// Exhaustive over hook vendors (VendorType): adding a vendor to VENDORS without
// a variant route here is a compile error. `pi`/`opencode` use extension
// composers, not settings-file variants, so they are intentionally absent.
export const VARIANT_ROUTES: Readonly<Record<VendorType, HookVariant>> = {
  ...HOOK_VARIANTS,
  claude: withLifecycleHookEvents(HOOK_VARIANTS.claude),
  codex: withLifecycleHookEvents(HOOK_VARIANTS.codex),
  copilot: withLifecycleHookEvents(HOOK_VARIANTS.copilot),
  qoder: withLifecycleHookEvents(HOOK_VARIANTS.qoder),
  qwen: withQwenHookEvents(HOOK_VARIANTS.qwen),
};

/**
 * Name the prompt-kind context injection is emitted for. Session-start events
 * (commandcode SessionStart / cursor sessionStart) name "SessionStart" so the
 * hookSpecificOutput matches the vendor's actual event; all other prompt events
 * are prompt-submit → "UserPromptSubmit".
 */
function promptHookEventName(nativeEvent: string): string {
  return nativeEvent === "SessionStart" || nativeEvent === "sessionStart"
    ? "SessionStart"
    : "UserPromptSubmit";
}

/** Look up the embedded variant config for a vendor (null if unknown). */
function loadVariant(vendor: Vendor): HookVariant | null {
  // Vendor includes pi (extension-based, no settings variant) → undefined → null.
  const variant = VARIANT_ROUTES[vendor as VendorType];
  return variant ? withDiagnosticFeedbackHookEvents(variant) : null;
}

// ---------------------------------------------------------------------------
// Chain resolution — look up events[nativeEvent] in the variant JSON and
// produce an ordered array of { runFn, timeoutMs } tuples.
// ---------------------------------------------------------------------------

interface ResolvedHandler {
  id: string;
  run: RunFn;
  timeoutMs: number;
}

function resolveChain(
  events: HookVariant["events"] | undefined,
  nativeEvent: string,
): ResolvedHandler[] {
  const entry = events?.[nativeEvent] ?? [];
  return (Array.isArray(entry) ? entry : [entry]).flatMap((e) => {
    const id = e.hook.replace(/\.ts$/, "");
    const run = HANDLER_REGISTRY[id];
    return run ? [{ id, run, timeoutMs: e.timeout * 1000 }] : [];
  });
}

/**
 * Handler ids `oma hook run --vendor <vendor> --event <nativeEvent>` runs, in
 * dispatch order. A settings file holds one oma-hook.sh entry per event, so
 * this table (not the settings file) is where the chain order lives; doctor
 * reads it to check the order of a wrapper entry.
 */
export function dispatchedHandlerIds(
  vendor: string,
  nativeEvent: string,
): string[] {
  return resolveChain(loadVariant(vendor as Vendor)?.events, nativeEvent).map(
    ({ id }) => id,
  );
}

// ---------------------------------------------------------------------------
// Per-handler timeout + isolation wrapper.
// ---------------------------------------------------------------------------

async function runWithTimeout(
  handler: ResolvedHandler,
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  // Capture the timer handle so we can clear it once the race settles. If the
  // handler wins (the common case), an uncleared setTimeout keeps Node's event
  // loop alive until it fires — adding ~timeoutMs to EVERY invocation's exit.
  let timer: ReturnType<typeof setTimeout> | undefined;
  const timeoutPromise = new Promise<never>((_, reject) => {
    timer = setTimeout(
      () =>
        reject(
          new Error(
            `handler "${handler.id}" timed out after ${handler.timeoutMs}ms`,
          ),
        ),
      handler.timeoutMs,
    );
  });

  try {
    return await Promise.race([handler.run(input, ctx), timeoutPromise]);
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    process.stderr.write(`[oma hook] warn: ${msg} — skipping (fail-open)\n`);
    return null;
  } finally {
    clearTimeout(timer);
  }
}

// ---------------------------------------------------------------------------
// runChain — execute the handler chain in order. A block ends it, the last
// mutation wins, and context is joined (it rides along with a mutation).
// ---------------------------------------------------------------------------

export async function runChain(
  handlers: ResolvedHandler[],
  input: HookInput,
  ctx: HandlerCtx,
): Promise<HandlerResult | null> {
  const context: (HandlerResult & { type: "context" })[] = [];
  let mutation: (HandlerResult & { type: "mutate" }) | null = null;
  for (const handler of handlers) {
    const result = await runWithTimeout(handler, input, ctx);
    if (result?.type === "block") return result;
    if (result?.type === "mutate") mutation = result;
    if (result?.type === "context") context.push(result);
  }
  if (context.length === 0) return mutation;
  const said = {
    additionalContext: context.map((c) => c.additionalContext).join("\n\n"),
    ...(context.every(({ quiet }) => quiet) ? { quiet: true } : {}),
  };
  return mutation ? { ...mutation, ...said } : { type: "context", ...said };
}

export function runConfiguredHookChain(
  chain: ResolvedHandler[],
  input: HookInput,
  ctx: Omit<HandlerCtx, "config">,
): Promise<HandlerResult | null> {
  // Read when a handler asks for it: most calls of a tool end before that.
  let resolved: ResolvedHookConfig | undefined;
  const config = () => {
    resolved ??= resolveHookConfig(ctx.cwd);
    return resolved;
  };
  const handlerCtx: HandlerCtx = {
    ...ctx,
    get config() {
      return config().config;
    },
  };
  const run = () => runChain(chain, input, handlerCtx);
  return withSelectedHookMemory(
    ctx.cwd,
    async () => {
      if (input.kind !== "stop" || !chain.length) return run();
      // A block short-circuits the chain. Capture surrounds it so even an
      // early gate verdict gets recorded without modifying the host response.
      const { withStopCapture } = await import(
        "../../state/handoff-capture.js"
      );
      return withStopCapture(ctx, run);
    },
    () => config().memory(),
  );
}

/** Render a chain result in the output dialect of its host. */
export function renderHookResult(
  result: HandlerResult | null,
  vendor: Vendor,
  kind: HookInput["kind"],
  contextEvent: string,
): HookResponse {
  const host = HOST_OUTPUT[vendor];
  switch (result?.type) {
    case "context":
      return {
        output: host.context(
          result.additionalContext,
          kind === "pre_tool" ? "PreToolUse" : contextEvent,
          result.quiet,
        ),
      };
    case "mutate":
      return {
        output: host.mutate(
          result.updatedInput,
          result.additionalContext,
          result.quiet,
        ),
      };
    case "block":
      return {
        output:
          kind === "pre_tool"
            ? host.deny(result.reason)
            : host.stop(result.reason),
      };
    default:
      // Antigravity expects a JSON object even without PostToolUse feedback.
      return {
        output: kind === "post_tool" && vendor === "antigravity" ? "{}" : "",
      };
  }
}

/** Put the CLI version notice ahead of a prompt chain's context. */
function withCliNotice(
  result: HandlerResult | null,
  notice: string | null,
): HandlerResult | null {
  if (!notice) return result;
  if (!result) return { type: "context", additionalContext: notice };
  if (result.type !== "context") return result;
  return {
    type: "context",
    additionalContext: `${notice}\n\n${result.additionalContext}`,
  };
}

// ---------------------------------------------------------------------------
// runHookDispatch — central dispatch entry point called by `oma hook run`.
// ---------------------------------------------------------------------------

export async function runHookDispatch(req: HookRequest): Promise<HookResponse> {
  const { vendor, nativeEvent, rawStdin, cwd, sid } = req;
  const shellHost = vendor === "claude" || vendor === "codex";
  if (isLifecycleHookEvent(vendor, nativeEvent)) {
    if (shellHost && sid && nativeEvent === "SubagentStop") {
      const root = resolveProjectRoot(extractCwd(vendor, rawStdin) || cwd);
      const reason = await stopFeedback(
        root,
        vendor,
        sid,
        rawStdin,
        true,
      ).catch(() => undefined);
      if (reason)
        return {
          // A blocking reason is repeated as two messages in Claude Code.
          output:
            vendor === "claude"
              ? JSON.stringify({
                  hookSpecificOutput: {
                    hookEventName: nativeEvent,
                    additionalContext: reason,
                  },
                })
              : HOST_OUTPUT[vendor].stop(reason),
        };
    }
    const { recordLifecycleHook } = await import("./lifecycle.js");
    recordLifecycleHook(req);
    return { output: "" };
  }
  // Copilot's PascalCase compatibility payloads use the canonical Claude
  // tool names. Core handlers stay shared; output is rendered below for Copilot.
  const handlerVendor = coreHookVendor(vendor);

  const projectRoot = resolveProjectRoot(extractCwd(vendor, rawStdin) || cwd);
  if (shellHost && nativeEvent === "SessionEnd") {
    if (sid) {
      const { DiagnosticSession } = await import("./diagnostic-session.js");
      new DiagnosticSession(realpathSync(projectRoot), vendor, sid).end();
    }
    return { output: "" };
  }
  // An independent SessionStart entry must not repeat the synchronous primer
  // or consume the once-per-session update notice.
  if (shellHost && req.background && nativeEvent === "SessionStart") {
    const { run } = await import("./diagnostic-feedback.js");
    await run(
      { kind: "prompt", prompt: "", cwd: projectRoot },
      {
        vendor,
        cwd: projectRoot,
        sid,
        config: resolveHookConfig(projectRoot).config,
      },
      true,
    );
    return { output: "" };
  }

  // Per-vendor normalization of the raw stdin payload into a canonical HookInput.
  // Warn early if the event has no mapped kind so drift is visible in logs.
  const kind = nativeEventToKind(vendor, nativeEvent);
  if (!kind) {
    process.stderr.write(
      `[oma hook] warn: unmapped event kind for vendor="${vendor}" event="${nativeEvent}" — no handler registered, empty chain (fail-open)\n`,
    );
    return { output: "" };
  }

  // Null for a malformed payload, and for an event that no handler is there for.
  const input = normalizeInput(vendor, nativeEvent, rawStdin);

  // A CLI older than the project: tell the agent once per session, through
  // the same context channel the prompt handlers use.
  const cliNotice =
    input &&
    req.cliVersionGap &&
    deliversPromptContext(vendor, kind, nativeEvent)
      ? takeCliVersionNotice(req.cliVersionGap, {
          sid,
          autoUpdate: req.cliUpdateStarted ? "started" : "pending",
        })
      : null;

  const chain = resolveChain(loadVariant(vendor)?.events, nativeEvent);
  const background = shellHost && req.background && kind === "post_tool";
  const agent =
    input && shellHost
      ? thread((parsePayload(rawStdin) as Record<string, unknown>)?.agent_id)
      : MAIN;
  if (background) {
    const diagnostic = chain.find(
      (handler) => handler.id === "diagnostic-feedback",
    );
    if (diagnostic) {
      diagnostic.timeoutMs = 2 * LEASE_MS + 1_000;
      const { run } = await import("./diagnostic-feedback.js");
      diagnostic.run = (value, ctx) => run(value, ctx, true, agent);
    }
  }
  // Run alongside the existing Stop gates. Neither a block there nor a
  // diagnostic should be able to short-circuit the other.
  const pending =
    vendor === "codex" && input?.kind === "stop" && sid
      ? stopFeedback(projectRoot, vendor, sid, rawStdin, false).catch(
          () => undefined,
        )
      : undefined;
  let chainResult =
    input && chain.length > 0
      ? await runConfiguredHookChain(chain, input, {
          vendor: handlerVendor,
          ...(handlerVendor !== vendor ? { host: vendor } : {}),
          cwd: projectRoot,
          sid,
        })
      : null;
  if (
    shellHost &&
    sid &&
    !background &&
    input &&
    (kind === "pre_tool" || kind === "post_tool") &&
    chainResult?.type !== "block"
  ) {
    const held = await toolFeedback(projectRoot, vendor, sid, agent).catch(
      () => undefined,
    );
    if (held)
      chainResult = {
        ...(chainResult ?? { type: "context", quiet: true }),
        additionalContext: [chainResult?.additionalContext, held]
          .filter(Boolean)
          .join("\n\n"),
      };
  }
  const reason = await pending;
  if (reason)
    chainResult = {
      type: "block",
      reason:
        chainResult?.type === "block"
          ? `${chainResult.reason}\n\n${reason}`
          : reason,
    };
  if (background && vendor === "claude" && chainResult?.type === "context")
    return { output: chainResult.additionalContext };
  return renderHookResult(
    passHeldContext(withCliNotice(chainResult, cliNotice), {
      vendor,
      kind,
      event: nativeEvent,
      projectRoot,
      sid,
    }),
    vendor,
    kind,
    kind === "post_tool" ? nativeEvent : promptHookEventName(nativeEvent),
  );
}

/** Empty inboxes cost one small read. Only a claim needs the locking code. */
async function toolFeedback(
  root: string,
  vendor: string,
  sid: string,
  agent: string,
) {
  const project = realpathSync(root);
  const work = readWork(sessionDir(project, vendor, sid));
  const delivery = work.mail?.[agent];
  if (!delivery?.answer && !delivery?.parent) return;
  const { DiagnosticSession } = await import("./diagnostic-session.js");
  return new DiagnosticSession(project, vendor, sid).update((state) => {
    // A new tool call from a stopped child means its thread has resumed.
    if (state.mail?.[agent]?.parent) delete state.mail[agent];
    return takeAnswer(state, agent);
  });
}

async function stopFeedback(
  root: string,
  vendor: string,
  sid: string,
  raw: string,
  child: boolean,
) {
  const payload = parsePayload(raw) as Record<string, unknown>;
  const agent = thread(payload?.agent_id);
  if (child && agent === MAIN) return;
  const project = realpathSync(root);
  // Even an empty SubagentStop records where a late answer should go.
  if (!child) {
    const work = readWork(sessionDir(project, vendor, sid));
    if (!work.mail?.[agent] && !pending(work, agent)) return;
  }
  const transcript = child
    ? payload.agent_transcript_path
    : payload.transcript_path;
  const { DiagnosticSession } = await import("./diagnostic-session.js");
  return new DiagnosticSession(project, vendor, sid).stop(
    agent,
    thread(payload.parent_agent_id),
    typeof transcript === "string" ? transcript : undefined,
  );
}

// ---------------------------------------------------------------------------
// runBridgeHook — `oma hook run --raw`, for hosts that load oma in-process.
// ---------------------------------------------------------------------------

/** What the pi, OpenCode, Kilo and Command Code bridges run per event. */
export const BRIDGE_EVENTS: HookVariant["events"] = {
  SessionStart: [
    { hook: "code-intelligence-primer.ts", timeout: 3 },
    { hook: "state-boundary.ts", timeout: 5 },
  ],
  UserPromptSubmit: [
    { hook: "keyword-detector.ts", timeout: 5 },
    { hook: "state-boundary.ts", timeout: 5 },
    { hook: "skill-injector.ts", timeout: 3 },
  ],
  PreToolUse: [
    { hook: "scm-guard.ts", timeout: 26 },
    { hook: "test-filter.ts", timeout: 5 },
  ],
  PostToolUse: { hook: "skill-route.ts", timeout: 3 },
  Stop: { hook: "persistent-mode.ts", timeout: 30 },
};

/** Run one bridge event; the output is the handler result itself, as JSON. */
export async function runBridgeHook(
  req: Omit<HookRequest, "vendor"> & { vendor: StandaloneHookVendor },
): Promise<HookResponse> {
  const { vendor, nativeEvent, rawStdin, cwd, sid } = req;
  // OpenCode and Kilo are no hook vendors of their own; their payload is
  // Claude-shaped.
  const handlerVendor = isOpencodeFamily(vendor) ? "claude" : vendor;
  const input = nativeEventToKind(handlerVendor, nativeEvent)
    ? normalizeInput(handlerVendor, nativeEvent, rawStdin)
    : null;
  if (!input) return { output: "" };
  const result = await runConfiguredHookChain(
    resolveChain(BRIDGE_EVENTS, nativeEvent),
    input,
    {
      vendor: handlerVendor,
      ...(handlerVendor !== vendor ? { host: vendor } : {}),
      cwd: resolveProjectRoot(input.cwd || cwd),
      sid,
    },
  );
  return { output: result ? JSON.stringify(result) : "" };
}
