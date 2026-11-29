import http, { type ClientRequest, type IncomingMessage } from "node:http";
import https from "node:https";
import { StringDecoder } from "node:string_decoder";
import { urlToHttpOptions } from "node:url";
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
import { isRecord } from "../../utils/type-guards.js";
import { OMA_SERENA_CONTEXT, omaSerenaContext } from "../../vendors/serena.js";
import { parseSSEStream } from "./sse.js";

export { validateSerenaConfigs };

type BridgeRuntimeListeners = {
  stdinData?: (chunk: string | Buffer) => void;
  /** Also registered for stdin `end`/`close` — see cleanup wiring. */
  stdinGone?: () => void;
  sigint?: () => void;
  sigterm?: () => void;
};

let activeBridgeListeners: BridgeRuntimeListeners = {};

function clearBridgeRuntimeListeners(): void {
  if (activeBridgeListeners.stdinData) {
    process.stdin.off("data", activeBridgeListeners.stdinData);
  }
  if (activeBridgeListeners.stdinGone) {
    process.stdin.off("end", activeBridgeListeners.stdinGone);
    process.stdin.off("close", activeBridgeListeners.stdinGone);
  }
  if (activeBridgeListeners.sigint) {
    process.off("SIGINT", activeBridgeListeners.sigint);
  }
  if (activeBridgeListeners.sigterm) {
    process.off("SIGTERM", activeBridgeListeners.sigterm);
  }
  activeBridgeListeners = {};
}

function parseRpcMessage(data: string): Record<string, unknown> | undefined {
  try {
    const message = JSON.parse(data);
    if (
      isRecord(message) &&
      message.jsonrpc === "2.0" &&
      (typeof message.method === "string" ||
        ("id" in message && ("result" in message || "error" in message)))
    )
      return message;
  } catch {
    // Invalid transport input cannot be emitted as a stdio message.
  }
  return undefined;
}

function writeRpcMessage(message: Record<string, unknown>): void {
  process.stdout.write(`${JSON.stringify(message)}\n`);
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
  let MCP_URL: string;

  if (explicitUrl) {
    MCP_URL = explicitUrl;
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
      throw new Error(
        `Shared Serena is unavailable for ${root}. Check 'oma doctor' and retry the MCP connection. ` +
          "Automatic stdio fallback is disabled because it duplicates the language-server stack under memory pressure. " +
          "Use serena.mode: stdio only when a dedicated server is intended.",
      );
    }
    console.error(
      daemon.recoveredFromPid !== undefined
        ? `[Bridge] Restarted unresponsive shared serena for ${root} (replaced pid ${daemon.recoveredFromPid}) on port ${daemon.port}`
        : daemon.started
          ? `[Bridge] Started shared serena for ${root} on port ${daemon.port}`
          : `[Bridge] Reusing shared serena for ${root} on port ${daemon.port}`,
    );
    MCP_URL = daemon.url;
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

  let url = new URL(MCP_URL);
  if (
    (url.protocol !== "http:" && url.protocol !== "https:") ||
    !url.hostname
  ) {
    throw new Error(
      "MCP URL must be HTTP or HTTPS with a non-empty hostname (e.g. http://localhost:12341/mcp)",
    );
  }
  const isHttps = url.protocol === "https:";
  const httpModule = isHttps ? https : http;

  let isShuttingDown = false;
  let sessionId: string | null = null;
  let protocolVersion: string | undefined;
  let generation = 0;
  let serverStream: ClientRequest | undefined;
  let reconnectTimer: ReturnType<typeof setTimeout> | undefined;
  const activePosts = new Set<(error?: Error) => void>();

  async function checkServer(): Promise<boolean> {
    const probeTargets = [url];
    if (url.hostname === "localhost") {
      const fallback = new URL(url);
      fallback.hostname = "127.0.0.1";
      probeTargets.push(fallback);
    }

    for (const target of probeTargets) {
      const isReachable = await new Promise<boolean>((resolve) => {
        let req: ClientRequest | undefined;
        req = httpModule.get(target.href, (_res) => {
          resolve(true);
          req?.destroy();
        });

        req.setTimeout(STARTUP_PROBE_TIMEOUT_MS, () => {
          req?.destroy();
          resolve(false);
        });

        req.on("error", () => {
          resolve(false);
        });
      });

      if (isReachable) {
        url = target;
        return true;
      }
    }

    return false;
  }

  function sessionHeaders(): Record<string, string> {
    return {
      ...(sessionId ? { "Mcp-Session-Id": sessionId } : {}),
      ...(protocolVersion ? { "MCP-Protocol-Version": protocolVersion } : {}),
    };
  }

  function postToServer(
    body: string,
    session: Record<string, string>,
    callback: (res: IncomingMessage) => void,
    onError: (error: Error) => void,
  ): ClientRequest {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
      Accept: "application/json, text/event-stream",
      "Content-Length": String(Buffer.byteLength(body)),
      ...session,
    };

    const options = {
      ...urlToHttpOptions(url),
      method: "POST",
      headers,
    };

    const req = httpModule.request(options, callback);

    req.on("error", onError);

    req.write(body);
    req.end();
    return req;
  }

  function stopServerStream(): void {
    clearTimeout(reconnectTimer);
    reconnectTimer = undefined;
    const stream = serverStream;
    serverStream = undefined;
    stream?.destroy();
  }

  function connectServerStream(): void {
    if (isShuttingDown || !sessionId || serverStream || reconnectTimer) return;
    const streamGeneration = generation;

    const options = {
      ...urlToHttpOptions(url),
      method: "GET",
      headers: {
        Accept: "application/json, text/event-stream",
        "Cache-Control": "no-cache",
        ...sessionHeaders(),
      },
    };

    const req = httpModule.request(options, (res: IncomingMessage) => {
      if (serverStream !== req) {
        res.resume();
        return;
      }
      if (res.statusCode === 404) {
        res.resume();
        expireSession(streamGeneration);
        return;
      }
      if (res.statusCode === 405) {
        res.resume();
        serverStream = undefined;
        return;
      }

      if (res.statusCode === 409) {
        console.error("GET stream already open for this session (409)");
        res.resume();
        serverStream = undefined;
        return;
      }

      if (res.statusCode !== 200) {
        res.resume();
        reconnect(`Server stream connection failed: ${res.statusCode}`);
        return;
      }

      parseSSEStream(res, (data) => {
        if (serverStream !== req) return;
        const message = parseRpcMessage(data);
        if (message) writeRpcMessage(message);
      });

      res.on("end", () => {
        reconnect("Server stream closed, reconnecting...");
      });

      res.on("error", (err: Error) =>
        reconnect(`Server stream error: ${err.message}`),
      );
      res.on("aborted", () =>
        reconnect("Server stream aborted, reconnecting..."),
      );
    });

    function reconnect(message: string): void {
      if (serverStream !== req) return;
      serverStream = undefined;
      console.error(message);
      reconnectTimer = setTimeout(() => {
        reconnectTimer = undefined;
        connectServerStream();
      }, 1000);
    }

    serverStream = req;
    req.on("error", (err: Error) =>
      reconnect(`Server stream connection error: ${err.message}`),
    );
    req.end();
  }

  if (explicitUrl) {
    // A failed caller-managed endpoint must not silently launch a local stack.
    if (!(await checkServer())) {
      throw new Error(
        `No MCP server reachable at ${MCP_URL}. Retry the MCP connection when the server is available.`,
      );
    }
    console.error(`Connected to existing Serena server at ${MCP_URL}`);
  }

  let stdinBuffer = "";
  let initializePending: "host" | "recovery" | undefined;
  let sessionExpired = false;
  let lastInitialize: Record<string, unknown> | undefined;
  let lastInitialized: Record<string, unknown> | undefined;
  let hostProtocolVersion: string | undefined;
  const pendingMessages: Record<string, unknown>[] = [];
  const expiredMessage = "MCP session expired; retry after reconnecting";

  function startRecovery(): void {
    if (!lastInitialize || !lastInitialized) return;
    // Replay only the handshake. The expired server may have run any of the
    // requests it accepted, even when the host never received their replies.
    handleIDEMessage(lastInitialize, "reinitialize");
  }

  function expireSession(expiredGeneration: number): void {
    if (generation !== expiredGeneration) return;
    generation += 1;
    sessionExpired = true;
    sessionId = null;
    protocolVersion = undefined;
    stopServerStream();
    for (const abort of activePosts) abort(new Error(expiredMessage));
    rejectPendingMessages(expiredMessage);
    startRecovery();
  }

  process.stdin.setEncoding("utf8");
  const handleStdinData = (chunk: string | Buffer) => {
    if (isShuttingDown) return;
    stdinBuffer += chunk.toString();

    const lines = stdinBuffer.split("\n");
    stdinBuffer = lines.pop() || "";

    for (const line of lines) {
      if (!line.trim()) continue;
      const message = parseRpcMessage(line);
      if (message) enqueueMessage(message);
      else console.error("Failed to parse IDE message:", "Invalid JSON-RPC");
    }
  };

  function enqueueMessage(message: Record<string, unknown>) {
    if (initializePending === "recovery") {
      if (typeof message.method === "string" && message.id !== undefined) {
        pendingMessages.push(message);
      } else if (
        message.method === "notifications/cancelled" &&
        isRecord(message.params)
      ) {
        const { requestId } = message.params;
        const index = pendingMessages.findIndex(({ id }) => id === requestId);
        if (index >= 0) pendingMessages.splice(index, 1);
      }
    } else if (initializePending) {
      pendingMessages.push(message);
    } else if (sessionExpired && message.method !== "initialize") {
      // A GET can expire before the host sends its first initialized notification.
      if (message.method === "notifications/initialized" && !lastInitialized) {
        lastInitialized = message;
        startRecovery();
      } else if (
        typeof message.method === "string" &&
        message.id !== undefined &&
        lastInitialize &&
        lastInitialized
      ) {
        pendingMessages.push(message);
        startRecovery();
      } else {
        sendRequestError(message, expiredMessage);
      }
    } else {
      handleIDEMessage(message);
    }
  }

  function flushPendingMessages() {
    while (!initializePending && pendingMessages.length > 0) {
      const message = pendingMessages.shift();
      if (message) enqueueMessage(message);
    }
  }

  function sendRequestError(request: Record<string, unknown>, message: string) {
    if (typeof request.method !== "string" || request.id === undefined) return;
    writeRpcMessage({
      jsonrpc: "2.0",
      id: request.id,
      error: { code: -32000, message },
    });
  }

  function rejectPendingMessages(message: string) {
    for (const pending of pendingMessages.splice(0)) {
      sendRequestError(pending, message);
    }
  }

  function handleIDEMessage(
    message: Record<string, unknown>,
    phase: "host" | "reinitialize" | "resume" = "host",
  ) {
    const isInitialize = message.method === "initialize";
    const isHandshake = isInitialize || phase === "resume";
    const expectsReply =
      typeof message.method === "string" && message.id !== undefined;
    const requestGeneration = generation;
    const requestSessionId = isInitialize ? null : sessionId;
    let initializedSessionId: string | null = null;
    let settled = false;
    let failed = false;
    let request: ClientRequest | undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;

    function finishRequest(): void {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      if (!isHandshake) return;
      if (phase === "reinitialize" && lastInitialized) {
        handleIDEMessage(lastInitialized, "resume");
        return;
      }
      if (isInitialize) {
        lastInitialize = message;
        lastInitialized = undefined;
        hostProtocolVersion = protocolVersion;
      }
      initializePending = undefined;
      sessionExpired = false;
      connectServerStream();
      flushPendingMessages();
    }

    function failRequest(error: Error, respond = true): void {
      activePosts.delete(abortRequest);
      if (settled || failed) return;
      settled = true;
      failed = true;
      clearTimeout(timer);
      console.error("POST error:", error.message);
      if (phase === "host" && respond)
        sendRequestError(message, `MCP request failed: ${error.message}`);
      if (isHandshake) {
        initializePending = undefined;
        sessionId = null;
        protocolVersion = undefined;
        stopServerStream();
        rejectPendingMessages(
          "MCP initialization failed; retry initialization",
        );
      }
    }

    function abortRequest(error?: Error): void {
      if (error) failRequest(error);
      failed = true;
      clearTimeout(timer);
      activePosts.delete(abortRequest);
      request?.destroy();
    }

    function forwardResponse(data: string): void {
      if (failed || requestGeneration !== generation) return;
      const response = parseRpcMessage(data);
      if (!response) {
        abortRequest(new Error("Invalid JSON-RPC response"));
        return;
      }
      if (phase === "host") writeRpcMessage(response);
      if (settled || !expectsReply || response.id !== message.id) return;

      if (isInitialize && "error" in response) {
        failRequest(new Error("MCP initialization rejected"), false);
        return;
      }
      if (isInitialize && "result" in response) {
        const result = response.result;
        const nextVersion =
          isRecord(result) && typeof result.protocolVersion === "string"
            ? result.protocolVersion
            : undefined;
        if (phase === "reinitialize" && nextVersion !== hostProtocolVersion) {
          abortRequest(
            new Error("MCP protocol version changed; reconnect the client"),
          );
          return;
        }
        if (sessionId !== initializedSessionId) stopServerStream();
        sessionId = initializedSessionId;
        protocolVersion = nextVersion;
      }
      if ("result" in response || "error" in response) finishRequest();
    }

    if (isHandshake) {
      initializePending = phase === "host" ? "host" : "recovery";
      timer = setTimeout(
        () => abortRequest(new Error("MCP initialization timed out")),
        opts.initializeTimeoutMs ?? 30_000,
      );
      timer.unref();
    }
    if (phase === "host" && message.method === "notifications/initialized")
      lastInitialized = message;

    activePosts.add(abortRequest);
    try {
      request = postToServer(
        JSON.stringify(message),
        isInitialize ? {} : sessionHeaders(),
        (res: IncomingMessage) => {
          if (failed || requestGeneration !== generation) {
            res.resume();
            return;
          }
          res.on("error", (error) => failRequest(error));
          res.on("aborted", () =>
            failRequest(new Error("MCP response aborted")),
          );
          if (res.statusCode === 404 && requestSessionId && phase === "host") {
            res.resume();
            expireSession(requestGeneration);
            return;
          }
          if (res.statusCode && res.statusCode >= 400) {
            failRequest(
              new Error(`MCP server returned HTTP ${res.statusCode}`),
            );
            res.resume();
            return;
          }
          const newSessionId = res.headers["mcp-session-id"];
          if (isInitialize && typeof newSessionId === "string")
            initializedSessionId = newSessionId;

          if (res.statusCode === 202) {
            res.resume();
            activePosts.delete(abortRequest);
            if (expectsReply) {
              failRequest(new Error("MCP request ended without a response"));
            } else {
              finishRequest();
            }
            return;
          }

          function endResponse(): void {
            activePosts.delete(abortRequest);
            if (failed || settled || requestGeneration !== generation) return;
            if (isHandshake || expectsReply) {
              failRequest(new Error("MCP request ended without a response"));
            } else {
              finishRequest();
            }
          }

          const contentType = res.headers["content-type"] || "";
          if (contentType.includes("text/event-stream")) {
            parseSSEStream(res, forwardResponse);
            res.on("end", endResponse);
          } else {
            let responseData = "";
            const decoder = new StringDecoder("utf8");
            res.on("data", (chunk: string | Buffer) => {
              responseData +=
                typeof chunk === "string" ? chunk : decoder.write(chunk);
            });
            res.on("end", () => {
              responseData += decoder.end();
              if (responseData.trim()) forwardResponse(responseData);
              endResponse();
            });
          }
        },
        (error) => failRequest(error),
      );
    } catch (err) {
      failRequest(err instanceof Error ? err : new Error(String(err)));
    }
  }

  const cleanup = () => {
    if (isShuttingDown) return;
    isShuttingDown = true;
    stopServerStream();
    for (const abort of activePosts) abort();
    process.stdin.pause();

    // Close just this transport session. The shared daemon remains available
    // to other bridge clients and its idle cleanup retains its own grace period.
    const finish = () => {
      clearBridgeRuntimeListeners();
      if (attachedKey) detachClient(attachedKey);
      process.exit(0);
    };
    if (!sessionId) {
      finish();
      return;
    }

    let finished = false;
    let timeout: ReturnType<typeof setTimeout> | undefined;
    function done() {
      if (finished) return;
      finished = true;
      clearTimeout(timeout);
      finish();
    }
    try {
      const request = httpModule.request(
        {
          ...urlToHttpOptions(url),
          method: "DELETE",
          headers: sessionHeaders(),
        },
        (response) => {
          response.resume();
          done();
        },
      );
      request.on("error", done);
      timeout = setTimeout(() => {
        request.destroy();
        done();
      }, 1000);
      request.end();
    } catch {
      done();
    }
  };

  activeBridgeListeners = {
    stdinData: handleStdinData,
    stdinGone: cleanup,
    sigint: cleanup,
    sigterm: cleanup,
  };

  // stdin closing is the normal way an MCP client goes away — it usually
  // arrives without a signal, so detaching only on SIGINT/SIGTERM would leak
  // this client into the registry until its pid was reused.
  process.stdin.on("data", handleStdinData);
  process.stdin.on("end", cleanup);
  process.stdin.on("close", cleanup);

  process.on("SIGINT", cleanup);
  process.on("SIGTERM", cleanup);
  process.stdin.resume();
}
