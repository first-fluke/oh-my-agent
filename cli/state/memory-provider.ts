import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { isEventRecord } from "../../.agents/hooks/core/event-contract.ts";
import { http } from "../io/http.js";
import type {
  AgentMemoryProviderOptions,
  MemoryObservePayload,
  MemoryProvider,
  MemoryProviderStatus,
  MemoryRecallResult,
  MemoryRememberPayload,
} from "../types/memory.js";
import { agentMemoryAuthHeaders } from "./agentmemory-auth.js";
import {
  type AgentMemoryScope,
  createAgentMemoryScope,
  handoffAgentMemoryScope,
  scopedAgentMemorySessionId,
} from "./agentmemory-scope.js";
import { searchScopedAgentMemory } from "./agentmemory-search.js";
import { memoryEndpointIdentity } from "./memory-delivery-target.js";

function captureId(payload: MemoryObservePayload): string {
  if (payload.eventId && /^[a-zA-Z0-9_.:-]{8,128}$/.test(payload.eventId))
    return payload.eventId;
  return createHash("sha256")
    .update(
      JSON.stringify([
        payload.source,
        payload.sessionId,
        payload.eventId ?? payload.content,
      ]),
    )
    .digest("hex");
}

/** A 202 or even a 200 duplicate can still refer to a queued or dead event. */
async function completedCapture(
  status: number,
  body: unknown,
  eventId: string,
  payload: MemoryObservePayload,
): Promise<boolean> {
  if (status !== 200 && status !== 201) return false;
  // Pre-capture servers returned plain "ok" or a success flag for legacy writes.
  if (!payload.handoff && body === "ok") return true;
  if (!isEventRecord(body) || body.success === false || body.error)
    return false;
  if (
    !payload.handoff &&
    body.status === undefined &&
    body.state === undefined &&
    body.eventId === undefined &&
    body.durableAfterMs === undefined &&
    body.bootId === undefined
  )
    return body.success === true;
  if (
    body.eventId !== eventId ||
    body.state !== "completed" ||
    body.status !== (status === 200 ? "duplicate" : "accepted")
  )
    return false;
  const { bootId, durableAfterMs } = body;
  if (bootId === undefined && durableAfterMs === undefined) return true;
  if (
    typeof bootId !== "string" ||
    !/^[a-zA-Z0-9]{8,64}$/.test(bootId) ||
    typeof durableAfterMs !== "number" ||
    !Number.isSafeInteger(durableAfterMs) ||
    durableAfterMs < 0
  )
    return false;
  if (durableAfterMs === 0) return true;
  // One-shot imports report completed observations and have no retry journal.
  if (!payload.handoff && !payload.eventId && !payload.onReceipt) return true;
  // Each duplicate gets a fresh acceptedAt. Only the first completed receipt
  // on this boot starts the window. A restarted daemon must prove it again.
  if (status === 200 && payload.receipt?.bootId === bootId)
    return Date.now() >= payload.receipt.durableAt;
  await payload.onReceipt?.({ bootId, durableAt: Date.now() + durableAfterMs });
  return false;
}

function headerValue(value: string | string[] | undefined): string | undefined {
  if (Array.isArray(value)) return value[0];
  return value;
}

// Reachability keys off the /agentmemory/health body, because recent
// AgentMemory releases stopped sending the `x-agentmemory-version` header and
// only expose the version inside the JSON body.
function inspectHealthBody(data: unknown): {
  isAgentMemory: boolean;
  version?: string;
} {
  if (!data || typeof data !== "object") return { isAgentMemory: false };
  const body = data as {
    service?: unknown;
    status?: unknown;
    version?: unknown;
  };
  const isAgentMemory =
    body.service === "agentmemory" ||
    body.status === "healthy" ||
    body.status === "ok";
  const version = typeof body.version === "string" ? body.version : undefined;
  return { isAgentMemory, version };
}

export function parseMemoryRecallResults(
  data: unknown,
  limit: number,
): MemoryRecallResult[] {
  if (!data || typeof data !== "object") return [];
  const raw = (data as { results?: unknown }).results;
  if (!Array.isArray(raw)) return [];

  const results: MemoryRecallResult[] = [];
  for (const item of raw) {
    if (!item || typeof item !== "object") continue;
    const entry = item as {
      score?: unknown;
      observation?: {
        narrative?: unknown;
        facts?: unknown;
        title?: unknown;
        type?: unknown;
      };
    };
    const observation = entry.observation ?? {};
    const narrative =
      typeof observation.narrative === "string"
        ? observation.narrative.trim()
        : "";
    const facts = Array.isArray(observation.facts)
      ? observation.facts
          .filter((fact): fact is string => typeof fact === "string")
          .join("; ")
          .trim()
      : "";
    const title =
      typeof observation.title === "string" ? observation.title.trim() : "";
    const text = narrative || facts || title;
    if (!text) continue;
    results.push({
      text,
      score: typeof entry.score === "number" ? entry.score : 0,
      source:
        typeof observation.type === "string" ? observation.type : undefined,
    });
    if (results.length >= limit) break;
  }
  return results;
}

export function resolveAgentMemoryEndpoint(options: {
  env?: NodeJS.ProcessEnv;
  homeDir?: string;
}): string | null {
  const env = options.env ?? process.env;
  if (env.OMA_NO_AGENTMEMORY === "1") return null;
  if (env.AGENTMEMORY_URL) return env.AGENTMEMORY_URL;

  const endpointPath = join(
    options.homeDir ?? homedir(),
    ".agentmemory",
    "endpoint.json",
  );
  if (!existsSync(endpointPath)) return null;

  try {
    const cfg = JSON.parse(readFileSync(endpointPath, "utf-8")) as {
      port?: number;
      url?: string;
      socket?: string;
    };
    if (typeof cfg.port === "number") return `http://127.0.0.1:${cfg.port}`;
    if (typeof cfg.url === "string" && cfg.url.trim()) return cfg.url;
    return null;
  } catch {
    return null;
  }
}

export function createNoneMemoryProvider(): MemoryProvider {
  return {
    name: "none",
    deliveryIdentity: { identity: "none" },
    enabled: false,
    async status() {
      return {
        provider: "none",
        reachable: false,
        reason: "disabled",
      };
    },
    async observe() {
      return false;
    },
    async remember() {
      return false;
    },
    async recall() {
      return [];
    },
  };
}

export function createAgentMemoryProvider(
  options: AgentMemoryProviderOptions = {},
): MemoryProvider {
  const env = options.env ?? process.env;
  const endpoint = resolveAgentMemoryEndpoint({
    env,
    homeDir: options.homeDir,
  });
  const scopeEnv = {
    OMA_PROFILE: env.OMA_PROFILE ?? process.env.OMA_PROFILE ?? "0",
  };
  let boundScope: AgentMemoryScope | undefined;
  const scope = () =>
    (boundScope ??= createAgentMemoryScope(options.projectDir, scopeEnv));
  function writeScope({
    projectDir,
    profile,
    handoff,
  }: MemoryObservePayload | MemoryRememberPayload) {
    const requested = projectDir
      ? createAgentMemoryScope(projectDir, scopeEnv)
      : scope();
    if (profile !== undefined && profile !== requested.profile) return null;
    if (options.projectDir && requested.project !== scope().project)
      return null;
    return handoff === undefined
      ? requested
      : handoffAgentMemoryScope(requested, handoff);
  }
  let cachedStatus: MemoryProviderStatus | null = null;
  const authOptions = { env, homeDir: options.homeDir };
  const authHeaders = (): Record<string, string> =>
    endpoint ? agentMemoryAuthHeaders(endpoint, authOptions) : {};

  async function status(): Promise<MemoryProviderStatus> {
    if (cachedStatus) return cachedStatus;
    if (env.OMA_NO_AGENTMEMORY === "1") {
      cachedStatus = {
        provider: "agentmemory",
        reachable: false,
        reason: "disabled by OMA_NO_AGENTMEMORY",
      };
      return cachedStatus;
    }

    if (!endpoint) {
      cachedStatus = {
        provider: "agentmemory",
        reachable: false,
        reason: "endpoint not configured",
      };
      return cachedStatus;
    }

    try {
      const response = await http.get(`${endpoint}/agentmemory/health`, {
        headers: authHeaders(),
        timeout: options.healthTimeoutMs ?? 500,
        validateStatus: () => true,
      });
      const health = inspectHealthBody(response.data);
      const version =
        headerValue(response.headers["x-agentmemory-version"]) ??
        health.version;
      if (response.status < 200 || response.status >= 300) {
        cachedStatus = {
          provider: "agentmemory",
          endpoint,
          reachable: false,
          version,
          reason: `health returned ${response.status}`,
        };
        return cachedStatus;
      }
      // Capability-based acceptance: a 2xx health response from the
      // explicitly configured endpoint is treated as reachable. Version
      // pinning proved brittle (AgentMemory's published line already jumped
      // from 0.11/0.12 design targets to 0.9.x service builds), so an
      // unrecognized payload only downgrades to a warning, never a reject.
      cachedStatus = {
        provider: "agentmemory",
        endpoint,
        reachable: true,
        version,
        ...(health.isAgentMemory
          ? {}
          : {
              reason: `unrecognized health payload (version ${version ?? "unknown"}) — proceeding`,
            }),
      };
      return cachedStatus;
    } catch (error) {
      cachedStatus = {
        provider: "agentmemory",
        endpoint,
        reachable: false,
        reason: error instanceof Error ? error.message : String(error),
      };
      return cachedStatus;
    }
  }

  return {
    name: "agentmemory",
    deliveryIdentity: { endpoint: memoryEndpointIdentity(endpoint) },
    get enabled() {
      return env.OMA_NO_AGENTMEMORY !== "1";
    },
    status,
    async observe(payload) {
      const current = await status();
      if (!current.reachable || !current.endpoint) return false;
      try {
        // AgentMemory's /observe expects a hook-event envelope
        // (hookType, sessionId, project, cwd, timestamp) carrying the content.
        const owner = writeScope(payload);
        if (!owner) return false;
        const eventId = captureId(payload);
        const response = await http.post(
          `${current.endpoint}/agentmemory/observe`,
          {
            hookType: payload.source,
            eventId,
            sessionId: scopedAgentMemorySessionId(owner, payload.sessionId),
            project: owner.project,
            // The observe endpoint requires a nonempty cwd even for shared work.
            cwd: payload.handoff ? owner.project : owner.projectDir,
            timestamp: payload.timestamp ?? new Date().toISOString(),
            data: { content: payload.content },
          },
          {
            headers: { "content-type": "application/json", ...authHeaders() },
            timeout: options.observeTimeoutMs ?? 500,
            validateStatus: () => true,
          },
        );
        return await completedCapture(
          response.status,
          response.data,
          eventId,
          payload,
        );
      } catch {
        return false;
      }
    },
    async remember(payload: MemoryRememberPayload) {
      const current = await status();
      if (!current.reachable || !current.endpoint) return false;
      try {
        const owner = writeScope(payload);
        if (!owner) return false;
        // v0.9.39 drops sessionId and importance and maps "decision" to "fact".
        const response = await http.post(
          `${current.endpoint}/agentmemory/remember`,
          {
            content: payload.content,
            ...(payload.handoff
              ? { type: "fact" }
              : {
                  sessionId: scopedAgentMemorySessionId(
                    owner,
                    payload.sessionId,
                  ),
                  importance: payload.importance ?? 5,
                }),
            project: owner.project,
            concepts: [owner.concept],
          },
          {
            headers: { "content-type": "application/json", ...authHeaders() },
            timeout: options.rememberTimeoutMs ?? 500,
            validateStatus: () => true,
          },
        );
        return (
          (response.status === 200 || response.status === 201) &&
          isEventRecord(response.data) &&
          response.data.success === true
        );
      } catch {
        return false;
      }
    },
    async recall(payload) {
      const query = payload.query.trim();
      if (!query) return [];
      const current = await status();
      if (!current.reachable || !current.endpoint) return [];
      const limit = Math.max(1, Math.min(payload.limit ?? 8, 50));
      try {
        const results = await searchScopedAgentMemory({
          endpoint: current.endpoint,
          scope: scope(),
          query,
          limit,
          timeoutMs: options.recallTimeoutMs,
          auth: authOptions,
        });
        return parseMemoryRecallResults(results, limit);
      } catch {
        return [];
      }
    },
  };
}
