import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import {
  clearBridgeRuntimeListeners,
  runMcpHttpStdioBridge,
} from "../../io/mcp-bridge.js";
import { validateSerenaConfigs } from "../../io/serena-config.js";
import {
  daemonKey,
  detachClient,
  ensureSerenaDaemon,
  isUnservableProjectRoot,
  resolveProjectRoot,
  STARTUP_PROBE_TIMEOUT_MS,
} from "../../io/serena-daemon.js";
import { prepareSerenaRuntime } from "../../io/serena-managed-runtime.js";
import { OMA_SERENA_CONTEXT, omaSerenaContext } from "../../vendors/serena.js";

export { validateSerenaConfigs };

const CODE_INTELLIGENCE_UNAVAILABLE_REL = join(
  ".agents",
  "state",
  "code-intelligence-unavailable.json",
);

function recordSerenaUnavailable(root: string): void {
  try {
    const markerPath = join(root, CODE_INTELLIGENCE_UNAVAILABLE_REL);
    mkdirSync(dirname(markerPath), { recursive: true });
    writeFileSync(
      markerPath,
      `${JSON.stringify(
        {
          provider: "serena",
          reason: "daemon_unavailable",
          recordedAt: Date.now(),
        },
        null,
        2,
      )}\n`,
      "utf-8",
    );
  } catch {
    // Best-effort fail-open marker for code-intelligence guard.
  }
}

function clearSerenaUnavailable(root: string): void {
  try {
    const markerPath = join(root, CODE_INTELLIGENCE_UNAVAILABLE_REL);
    if (existsSync(markerPath)) {
      rmSync(markerPath, { force: true });
    }
  } catch {
    // Best-effort marker cleanup.
  }
}

export interface BridgeOptions {
  /**
   * Serena context for the daemon, which decides its tool set and prompts.
   * Daemons are keyed by it, so vendors asking for different contexts do not
   * have to share one.
   */
  context?: string;
  /** Working directory the project root is resolved from. */
  cwd?: string;
  /** Deadline for an MCP initialize response. */
  initializeTimeoutMs?: number;
}

export async function bridge(mcpUrlArg?: string, opts: BridgeOptions = {}) {
  clearBridgeRuntimeListeners();

  // The registry key must match the context passed to the actual server.
  const context = omaSerenaContext(opts.context ?? "ide");
  const cwd = opts.cwd ?? process.cwd();
  const root = resolveProjectRoot(cwd);
  /** Set once this proxy is counted as a client, so exit knows to detach. */
  let attachedKey: string | null = null;

  validateSerenaConfigs(root);

  // An explicit URL (argument or env) means the caller manages the server;
  // otherwise oma resolves the project's shared daemon and starts it on demand.
  const explicitUrl = mcpUrlArg || process.env.OMA_BRIDGE_URL;
  let mcpUrl: string;

  if (explicitUrl) {
    mcpUrl = explicitUrl;
  } else {
    if (isUnservableProjectRoot(root)) {
      throw new Error(
        `Shared Serena needs a project directory, but ${root} is outside any project. ` +
          "Start the session inside a repository (a directory with .git or .serena/project.yml).",
      );
    }
    const agentInterface = context === OMA_SERENA_CONTEXT ? "repl" : undefined;
    const runtime = agentInterface ? prepareSerenaRuntime(root) : undefined;
    const key = daemonKey(root, context, agentInterface);
    const daemon = await ensureSerenaDaemon({
      root,
      context,
      agentInterface,
      runtimeRevision: runtime?.runtimeRevision,
    });
    if (!daemon) {
      detachClient(key);
      recordSerenaUnavailable(root);
      throw new Error(
        `Shared Serena is unavailable for ${root}. Check 'oma doctor' and retry the MCP connection. ` +
          "Automatic stdio fallback is disabled because it duplicates the language-server stack under memory pressure. " +
          "Use serena.mode: stdio only when a dedicated server is intended.",
      );
    }
    clearSerenaUnavailable(root);
    console.error(
      daemon.recoveredFromPid !== undefined
        ? `[Bridge] Restarted unresponsive shared serena for ${root} (replaced pid ${daemon.recoveredFromPid}) on port ${daemon.port}`
        : daemon.started
          ? `[Bridge] Started shared serena for ${root} on port ${daemon.port}`
          : `[Bridge] Reusing shared serena for ${root} on port ${daemon.port}`,
    );
    mcpUrl = daemon.url;
    attachedKey = key;

    // The shared server survives this bridge. Keep its idle cleanup scheduled
    // even when every bridge process has exited.
    try {
      const { scheduleSerenaDaemonCleanup } = await import(
        "../../platform/serena-daemon-gc-service.js"
      );
      scheduleSerenaDaemonCleanup((message) =>
        console.error(`[Bridge] ${message}`),
      );
    } catch (err) {
      console.error(
        `[Bridge] Serena daemon cleanup timer failed: ${err instanceof Error ? err.message : err}`,
      );
    }
  }

  await runMcpHttpStdioBridge({
    mcpUrl,
    probeReachability: Boolean(explicitUrl),
    probeTimeoutMs: STARTUP_PROBE_TIMEOUT_MS,
    initializeTimeoutMs: opts.initializeTimeoutMs,
    connectedMessage: `Connected to existing Serena server at ${mcpUrl}`,
    unreachableMessage: `No MCP server reachable at ${mcpUrl}. Retry the MCP connection when the server is available.`,
    onCleanup: () => {
      if (attachedKey) detachClient(attachedKey);
    },
  });
}
