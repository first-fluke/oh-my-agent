import {
  clearCodeIntelligenceUnavailable,
  recordCodeIntelligenceUnavailable,
} from "../../../.agents/hooks/core/code-intelligence-unavailable.js";
import { resolveProjectRoot as resolveHookProjectRoot } from "../../../.agents/hooks/core/fs-utils.js";
import {
  clearBridgeRuntimeListeners,
  runMcpHttpStdioBridge,
} from "../../io/mcp-bridge.js";
import { validateSerenaConfigs } from "../../io/serena-config.js";
import {
  formatDaemonFailure,
  readLastDaemonFailure,
} from "../../io/serena-daemon/failure.js";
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

/**
 * Record "Serena is not there" in the shape the PreToolUse guard reads, so the
 * guard stops blocking native search instead of sending the agent to tools
 * that cannot answer. The writer and schema are the hooks' own module — one
 * definition, not two copies kept in step by hand.
 */
function markSerenaUnavailable(root: string, reason: string): void {
  recordCodeIntelligenceUnavailable(root, "serena", reason);
}

/** Clear only Serena's entry; other providers' entries stay. */
function clearSerenaUnavailable(root: string): void {
  clearCodeIntelligenceUnavailable(root, "serena");
}

/**
 * Name the daemon log and show its last lines, so a failed start is
 * explainable without hunting through the state directory. The sweep deletes
 * that log ten minutes after the daemon is gone, so the tail is read from the
 * copy the daemon step saved. Only this project's failure is shown: another
 * root's record would point the reader at the wrong log.
 */
function daemonFailureDetail(root: string): string {
  const failure = readLastDaemonFailure();
  if (!failure || failure.root !== root) return "";
  return `\n${formatDaemonFailure(failure).join("\n")}`;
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
  /**
   * Where the hooks read the unavailability marker. The hooks resolve their own
   * project root (nearest OMA install, else the git root), which can differ
   * from the daemon's root inside a monorepo — writing to the daemon root
   * would leave the guard reading a file that does not exist.
   */
  const markerRoot = resolveHookProjectRoot(cwd);
  /** Set once this proxy is counted as a client, so exit knows to detach. */
  let attachedKey: string | null = null;

  validateSerenaConfigs(root);

  // An explicit URL (argument or env) means the caller manages the server;
  // otherwise oma resolves the project's shared daemon and starts it on demand.
  const explicitUrl = mcpUrlArg || process.env.OMA_BRIDGE_URL;
  let mcpUrl: string;
  let recoverTarget: ((error: Error) => Promise<string | null>) | undefined;

  if (explicitUrl) {
    mcpUrl = explicitUrl;
  } else {
    if (isUnservableProjectRoot(root)) {
      markSerenaUnavailable(markerRoot, "unservable_project_root");
      throw new Error(
        `Shared Serena needs a project directory, but ${root} is outside any project. ` +
          "Start the session inside a repository (a directory with .git or .serena/project.yml).",
      );
    }
    const agentInterface = context === OMA_SERENA_CONTEXT ? "repl" : undefined;
    let runtime: ReturnType<typeof prepareSerenaRuntime> | undefined;
    if (agentInterface) {
      try {
        runtime = prepareSerenaRuntime(root);
      } catch (error) {
        // An unusable runtime (e.g. Serena older than v2) never reaches the
        // daemon step, so this path has to record the marker itself.
        markSerenaUnavailable(markerRoot, "runtime_prepare_failed");
        throw error;
      }
    }
    const key = daemonKey(root, context, agentInterface);
    /** Same project key and runtime revision for the first start and recovery. */
    const acquire = () =>
      ensureSerenaDaemon({
        root,
        context,
        agentInterface,
        runtimeRevision: runtime?.runtimeRevision,
      });
    const daemon = await acquire();
    if (!daemon) {
      detachClient(key);
      markSerenaUnavailable(markerRoot, "daemon_unavailable");
      throw new Error(
        `Shared Serena is unavailable for ${root}. Check 'oma doctor' and retry the MCP connection. ` +
          "Automatic stdio fallback is disabled because it duplicates the language-server stack under memory pressure. " +
          "Use serena.mode: stdio only when a dedicated server is intended." +
          daemonFailureDetail(root),
      );
    }
    clearSerenaUnavailable(markerRoot);
    console.error(
      daemon.recoveredFromPid !== undefined
        ? `[Bridge] Restarted unresponsive shared serena for ${root} (replaced pid ${daemon.recoveredFromPid}) on port ${daemon.port}`
        : daemon.started
          ? `[Bridge] Started shared serena for ${root} on port ${daemon.port}`
          : `[Bridge] Reusing shared serena for ${root} on port ${daemon.port}`,
    );
    mcpUrl = daemon.url;
    attachedKey = key;

    // A shared daemon can die mid-session (crash, memory-pressure kill, a
    // manual kill). Re-run the same ensure step instead of leaving every later
    // call failing until the user reconnects the MCP server by hand.
    recoverTarget = async () => {
      const recovered = await acquire();
      if (!recovered) {
        detachClient(key);
        console.error(
          `[Bridge] Shared serena could not be restarted for ${root}.${daemonFailureDetail(root)}`,
        );
        return null;
      }
      console.error(
        `[Bridge] Recovered shared serena for ${root} on port ${recovered.port}`,
      );
      return recovered.url;
    };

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
    recoverTarget,
    onRecoveryFailed: () =>
      markSerenaUnavailable(markerRoot, "daemon_recovery_failed"),
    onTargetRecovered: () => clearSerenaUnavailable(markerRoot),
    onCleanup: () => {
      if (attachedKey) detachClient(attachedKey);
    },
  });
}
