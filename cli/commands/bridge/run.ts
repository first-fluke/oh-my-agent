import {
  clearCodeIntelligenceUnavailable,
  recordCodeIntelligenceUnavailable,
} from "../../../.agents/hooks/core/code-intelligence-unavailable.js";
import { resolveProjectRoot as resolveHookProjectRoot } from "../../../.agents/hooks/core/fs-utils.js";
import {
  clearBridgeRuntimeListeners,
  runMcpHttpStdioBridge,
} from "../../io/mcp-bridge.js";
import { runOmaCode } from "../../io/oma-code-command.js";
import { validateSerenaConfigs } from "../../io/serena-config.js";
import {
  formatDaemonFailure,
  readLastDaemonFailure,
} from "../../io/serena-daemon/failure.js";
import { serenaHandshakeCache } from "../../io/serena-daemon/handshake-cache.js";
import {
  missingProjectPath,
  projectPaths,
} from "../../io/serena-daemon/project-paths.js";
import {
  daemonKey,
  detachClient,
  ensureSerenaDaemon,
  isUnservableProjectRoot,
  resolveProjectRoot,
} from "../../io/serena-daemon.js";
import { prepareSerenaRuntime } from "../../io/serena-managed-runtime.js";
import { storeSerenaHandshakeDetached } from "../../platform/serena-handshake.js";
import { DEFAULT_CODE_PROVIDER } from "../../utils/providers.js";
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

export async function bridge(opts: BridgeOptions = {}) {
  // Projects from before the switch still start this command.
  if (DEFAULT_CODE_PROVIDER === "oma-code") return runOmaCode(["mcp"]);
  clearBridgeRuntimeListeners();
  if (process.env.OMA_BRIDGE_URL)
    console.error(
      "[Bridge] OMA_BRIDGE_URL is no longer used; point the MCP client at the URL itself.",
    );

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

  let mcpUrl: string | undefined;

  if (isUnservableProjectRoot(root)) {
    markSerenaUnavailable(markerRoot, "unservable_project_root");
    throw new Error(
      `Shared Serena needs a project directory, but ${root} is outside any project. ` +
        "Start the session inside a repository (a directory with .git or .serena/project.yml).",
    );
  }
  const agentInterface = context === OMA_SERENA_CONTEXT ? "repl" : undefined;
  const key = daemonKey(root, context, agentInterface);
  const paths = projectPaths(root);
  const prepare = () =>
    agentInterface ? prepareSerenaRuntime(root) : undefined;

  let runtime: ReturnType<typeof prepare>;
  try {
    runtime = prepare();
  } catch (error) {
    // An unusable runtime (e.g. Serena older than v2) never reaches the
    // daemon step, so this path has to record the marker itself.
    markSerenaUnavailable(markerRoot, "runtime_prepare_failed");
    throw error;
  }

  /**
   * Serena ends itself when it is no longer used. The timer covers a daemon
   * that cannot: one that hangs, or whose adapter an upgrade disabled. Called
   * when a daemon runs: without a scheduler a watcher process takes over, which
   * ends at once when there is nothing to watch.
   */
  const scheduleCleanup = async (): Promise<void> => {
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
  };

  /** Attach to the project's daemon, starting one when none is running. */
  const acquire = async (): Promise<string | null> => {
    const daemon = await ensureSerenaDaemon({
      root,
      context,
      agentInterface,
      runtimeRevision: runtime?.runtimeRevision,
    });
    if (!daemon) {
      detachClient(key);
      return null;
    }
    attachedKey = key;
    console.error(
      daemon.recoveredFromPid !== undefined
        ? `[Bridge] Restarted unresponsive shared serena for ${root} (replaced pid ${daemon.recoveredFromPid}) on port ${daemon.port}`
        : `[Bridge] ${daemon.started ? "Started" : "Reusing"} shared serena for ${root} on port ${daemon.port}`,
    );
    await scheduleCleanup();
    return daemon.url;
  };

  const adapterRevision = runtime?.adapter?.revision;
  const readHandshake = () =>
    adapterRevision ? serenaHandshakeCache(root, adapterRevision) : undefined;
  let handshake = readHandshake();
  if (handshake && !handshake.complete && !handshake.failed) {
    // Not part of this process: a session that ends before the answers are
    // there still leaves them for the next one.
    await storeSerenaHandshakeDetached(root);
    handshake = readHandshake();
  }
  if (!handshake?.complete) {
    mcpUrl = (await acquire()) ?? undefined;
    if (!mcpUrl) {
      markSerenaUnavailable(markerRoot, "daemon_unavailable");
      throw new Error(
        `Shared Serena is unavailable for ${root}. Check 'oma doctor' and retry the MCP connection. ` +
          "Automatic stdio fallback is disabled because it duplicates the language-server stack under memory pressure. " +
          "Use serena.mode: stdio only when a dedicated server is intended." +
          daemonFailureDetail(root),
      );
    }
  }
  clearSerenaUnavailable(markerRoot);

  // Serena starts here on the first call that needs it, and again after it
  // stopped: idle, crashed, or killed under memory pressure.
  const recoverTarget = async () => {
    const missing = missingProjectPath(paths);
    if (missing)
      throw new Error(
        `the project folder ${root} was deleted or moved (${missing} no longer exists), so its Serena was stopped. ` +
          "Start a session in an existing folder; if this one comes back, the next call starts Serena again",
      );
    // Hours may have passed: an upgrade or a project setting can have changed.
    runtime = prepare();
    const url = await acquire();
    if (!url)
      console.error(
        `[Bridge] Shared serena could not be started for ${root}.${daemonFailureDetail(root)}`,
      );
    return url;
  };

  await runMcpHttpStdioBridge({
    mcpUrl,
    handshake,
    initializeTimeoutMs: opts.initializeTimeoutMs,
    recoverTarget,
    onRecoveryFailed: () =>
      markSerenaUnavailable(markerRoot, "daemon_recovery_failed"),
    onTargetRecovered: () => clearSerenaUnavailable(markerRoot),
    onCleanup: () => {
      if (attachedKey) detachClient(attachedKey);
    },
  });
}
