import http, { type ClientRequest, type IncomingMessage } from "node:http";
import https from "node:https";
import { StringDecoder } from "node:string_decoder";
import { urlToHttpOptions } from "node:url";
import { isRecord } from "../utils/type-guards.js";

export function parseSSEStream(
  res: IncomingMessage,
  onMessage: (data: string) => void,
): void {
  let buffer = "";
  const decoder = new StringDecoder("utf8");

  res.on("data", (chunk: string | Buffer) => {
    buffer += typeof chunk === "string" ? chunk : decoder.write(chunk);
    buffer = buffer.replace(/\r\n/g, "\n");

    const parts = buffer.split("\n\n");
    buffer = parts.pop() || "";

    for (const part of parts) {
      const lines = part.split("\n");
      const eventData: string[] = [];

      for (const line of lines) {
        if (line.startsWith("data:")) {
          eventData.push(line.slice(5).replace(/^ /, ""));
        }
      }

      const data = eventData.join("\n");
      if (data.trim()) onMessage(data);
    }
  });
}

type BridgeRuntimeListeners = {
  stdinData?: (chunk: string | Buffer) => void;
  /** Also registered for stdin `end`/`close` — see cleanup wiring. */
  stdinGone?: () => void;
  sigint?: () => void;
  sigterm?: () => void;
};

let activeBridgeListeners: BridgeRuntimeListeners = {};

export function clearBridgeRuntimeListeners(): void {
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

const TRANSPORT_LOSS_CODES = new Set([
  "ECONNREFUSED",
  "ECONNRESET",
  "ECONNABORTED",
  "EPIPE",
  "EHOSTUNREACH",
  "ENETUNREACH",
]);

/**
 * True when an error means the server stopped answering rather than rejected
 * the request: connection refused, socket reset, or a response cut mid-flight.
 * Only these may trigger endpoint recovery — an HTTP error or a JSON-RPC error
 * means the server is alive and the session is still usable.
 */
function isTransportLoss(error: unknown): boolean {
  const code = (error as NodeJS.ErrnoException | null | undefined)?.code;
  if (typeof code === "string" && TRANSPORT_LOSS_CODES.has(code)) return true;
  const message = error instanceof Error ? error.message : String(error ?? "");
  return /socket hang up|ECONNREFUSED|ECONNRESET|EPIPE|response aborted/i.test(
    message,
  );
}

/** Answers to a host's connection calls, kept from an earlier session. */
export interface HandshakeCache {
  /** True when a host can connect without the server. */
  complete: boolean;
  get: (request: string) => unknown;
  set: (request: string, result: unknown) => void;
}

const CACHED_LISTS = new Set([
  "tools/list",
  "prompts/list",
  "resources/list",
  "resources/templates/list",
]);

/** Cache key of a call whose answer does not change between sessions. */
function handshakeKey(message: Record<string, unknown>): string | undefined {
  const params = isRecord(message.params) ? message.params : {};
  // The server answers with a version derived from the requested one.
  if (message.method === "initialize")
    return `initialize@${params.protocolVersion}`;
  if (typeof message.method !== "string" || params.cursor !== undefined)
    return undefined;
  return CACHED_LISTS.has(message.method) ? message.method : undefined;
}

export interface McpHttpStdioBridgeOptions {
  /**
   * Target MCP HTTP(S) endpoint URL. Without one the bridge starts suspended:
   * `handshake` answers the host's connection calls, and `recoverTarget`
   * brings the server up when the host first needs it.
   */
  mcpUrl?: string;
  handshake?: HandshakeCache;
  /** Verify the server is reachable before attaching stdio. */
  probeReachability?: boolean;
  /** Timeout for the reachability probe in milliseconds. */
  probeTimeoutMs?: number;
  /** Deadline for an MCP initialize response. */
  initializeTimeoutMs?: number;
  /** Log message printed to stderr when a probed server is reachable. */
  connectedMessage?: string;
  /** Error message thrown when a probed server is unreachable. */
  unreachableMessage?: string;
  /** Hook invoked right before process.exit(0) during graceful cleanup. */
  onCleanup?: () => void;
  /**
   * Re-resolve the endpoint when the current one stops answering (connection
   * refused, socket reset, a response cut mid-flight). Returning a URL moves
   * the transport to it and re-initialises the MCP session, so the host's next
   * call works without a manual reconnect; returning null means the target
   * could not be brought back. Omitted for caller-managed endpoints, which the
   * caller owns.
   */
  recoverTarget?: (error: Error) => Promise<string | null>;
  /** Called when a recovery attempt could not bring a target back. */
  onRecoveryFailed?: (error: Error) => void;
  /** Called after the transport switched to a recovered endpoint. */
  onTargetRecovered?: (url: string) => void;
}

/**
 * Generic HTTP/SSE <-> stdio JSON-RPC 2.0 proxy transport with MCP session
 * tracking and automatic handshake recovery on session expiry (HTTP 404).
 */
export async function runMcpHttpStdioBridge(
  options: McpHttpStdioBridgeOptions,
): Promise<void> {
  clearBridgeRuntimeListeners();

  let url = new URL(options.mcpUrl ?? "http://127.0.0.1/mcp");
  if (
    (url.protocol !== "http:" && url.protocol !== "https:") ||
    !url.hostname
  ) {
    throw new Error(
      "MCP URL must be HTTP or HTTPS with a non-empty hostname (e.g. http://localhost:12341/mcp)",
    );
  }
  // Reassigned when recovery moves the transport to a new endpoint.
  let httpModule = url.protocol === "https:" ? https : http;
  const probeTimeoutMs = options.probeTimeoutMs ?? 2000;

  let isShuttingDown = false;
  /** True while an endpoint is being re-resolved; host messages queue. */
  let recovering = false;
  let recoveryInFlight: Promise<void> | undefined;
  /**
   * True while there is no server and nothing is waiting for one: before the
   * first call, after an idle server ended itself, or after a failed restart.
   * The next host message that needs the server brings it back.
   */
  let suspended = options.mcpUrl === undefined;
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

        req.setTimeout(probeTimeoutMs, () => {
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

    const reqOptions = {
      ...urlToHttpOptions(url),
      method: "POST",
      headers,
    };

    const req = httpModule.request(reqOptions, callback);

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

    const reqOptions = {
      ...urlToHttpOptions(url),
      method: "GET",
      headers: {
        Accept: "application/json, text/event-stream",
        "Cache-Control": "no-cache",
        ...sessionHeaders(),
      },
    };

    const req = httpModule.request(reqOptions, (res: IncomingMessage) => {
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
        reconnect(`Server stream error: ${err.message}`, err),
      );
      res.on("aborted", () =>
        reconnect("Server stream aborted, reconnecting..."),
      );
    });

    function reconnect(message: string, error?: Error): void {
      if (serverStream !== req) return;
      serverStream = undefined;
      if (options.recoverTarget && activePosts.size === 0) {
        // Nothing is running, so a server that ended while idle stays off.
        resetSessionForRecovery();
        suspended = true;
        return;
      }
      console.error(message);
      // A dead endpoint is not fixed by retrying the same URL: hand it to
      // recovery, which re-resolves the target before reconnecting.
      if (error && isTransportLoss(error)) {
        recoverFromTransportLoss(error);
        return;
      }
      reconnectTimer = setTimeout(() => {
        reconnectTimer = undefined;
        connectServerStream();
      }, 1000);
    }

    serverStream = req;
    req.on("error", (err: Error) =>
      reconnect(`Server stream connection error: ${err.message}`, err),
    );
    req.end();
  }

  if (options.probeReachability) {
    // A failed caller-managed endpoint must not silently launch a local stack.
    if (!(await checkServer())) {
      throw new Error(
        options.unreachableMessage ??
          `No MCP server reachable at ${options.mcpUrl}. Retry the MCP connection when the server is available.`,
      );
    }
    if (options.connectedMessage) {
      console.error(options.connectedMessage);
    }
  }

  let stdinBuffer = "";
  let initializePending: "host" | "recovery" | undefined;
  let sessionExpired = suspended;
  let lastInitialize: Record<string, unknown> | undefined;
  let lastInitialized: Record<string, unknown> | undefined;
  let hostProtocolVersion: string | undefined;
  const pendingMessages: Record<string, unknown>[] = [];
  const expiredMessage = "MCP session expired; retry after reconnecting";

  function startRecovery(): void {
    if (suspended) {
      recoverFromTransportLoss(new Error("MCP server is not running"));
      return;
    }
    if (recovering || !lastInitialize || !lastInitialized) return;
    // Replay only the handshake. The expired server may have run any of the
    // requests it accepted, even when the host never received their replies.
    handleIDEMessage(lastInitialize, "reinitialize");
  }

  /**
   * Drop the session without answering anything queued: the endpoint is gone,
   * and the messages the host sends while it is being replaced must survive
   * until the new session's handshake completes.
   */
  function resetSessionForRecovery(): void {
    generation += 1;
    sessionExpired = true;
    sessionId = null;
    protocolVersion = undefined;
    stopServerStream();
    for (const abort of activePosts) abort(new Error(expiredMessage));
  }

  /**
   * Bring a dead endpoint back: ask the caller for a replacement URL, switch
   * to it and replay the handshake. One attempt at a time, and after a failed
   * one only the host can start another, so a broken server cannot spin.
   */
  function recoverFromTransportLoss(error: Error): void {
    if (isShuttingDown || !options.recoverTarget) return;
    if (recovering || recoveryInFlight) return;
    recovering = true;

    const attempt = (async () => {
      let nextUrl: string | null = null;
      let failure = error;
      try {
        nextUrl = (await options.recoverTarget?.(error)) ?? null;
      } catch (err) {
        failure = err instanceof Error ? err : new Error(String(err));
      }

      let target: URL | null = null;
      if (nextUrl) {
        try {
          const parsed = new URL(nextUrl);
          if (
            (parsed.protocol === "http:" || parsed.protocol === "https:") &&
            parsed.hostname
          ) {
            target = parsed;
          } else {
            failure = new Error(`Unusable MCP endpoint: ${nextUrl}`);
          }
        } catch {
          failure = new Error(`Unusable MCP endpoint: ${nextUrl}`);
        }
      }

      // Cleared before the handshake starts so queued messages flow through the
      // normal recovery path instead of piling up behind this attempt.
      recovering = false;

      if (!target) {
        // The next host message tries again; nothing retries on its own.
        resetSessionForRecovery();
        suspended = true;
        options.onRecoveryFailed?.(failure);
        rejectPendingMessages(
          "MCP server is unavailable; reconnect the MCP server",
        );
        return;
      }

      url = target;
      httpModule = target.protocol === "https:" ? https : http;
      resetSessionForRecovery();
      suspended = false;
      options.onTargetRecovered?.(target.href);
      if (lastInitialize && lastInitialized) startRecovery();
      else if (pendingMessages[0]?.method === "initialize") {
        sessionExpired = false;
        flushPendingMessages();
      } else rejectPendingMessages(expiredMessage);
    })();

    recoveryInFlight = attempt.finally(() => {
      recoveryInFlight = undefined;
    });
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

  /** Handle what needs no server. Returns false when the message needs one. */
  function answerWhileSuspended(message: Record<string, unknown>): boolean {
    if (typeof message.method !== "string" || message.id === undefined) {
      if (message.method === "notifications/initialized")
        lastInitialized = message;
      return true;
    }
    const key = handshakeKey(message);
    const result =
      message.method === "ping" ? {} : key && options.handshake?.get(key);
    if (!isRecord(result)) return false;
    if (message.method === "initialize") {
      lastInitialize = message;
      lastInitialized = {
        jsonrpc: "2.0",
        method: "notifications/initialized",
      };
      hostProtocolVersion =
        typeof result.protocolVersion === "string"
          ? result.protocolVersion
          : undefined;
    }
    writeRpcMessage({ jsonrpc: "2.0", id: message.id, result });
    return true;
  }

  function enqueueMessage(message: Record<string, unknown>) {
    if (suspended && !recovering) {
      if (answerWhileSuspended(message)) return;
      if (message.method === "initialize") lastInitialize = undefined;
      pendingMessages.push(message);
      startRecovery();
    } else if (recovering || initializePending === "recovery") {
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
      if (isTransportLoss(error)) recoverFromTransportLoss(error);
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
      if (phase === "host" && response.id === message.id) {
        const key = handshakeKey(message);
        if (key && isRecord(response.result))
          options.handshake?.set(key, response.result);
      }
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
        options.initializeTimeoutMs ?? 30_000,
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
      options.onCleanup?.();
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
