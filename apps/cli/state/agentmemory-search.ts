import {
  parseSearchResults,
  RECALL_TIMEOUT_MS,
  recordRecallTelemetry,
  recordRecallTimeout,
  safeRecallQuery,
  withRecallDeadline,
} from "../../../.agents/hooks/core/agentmemory-client.ts";
import { http } from "../io/http.js";
import {
  type AgentMemoryAuthOptions,
  agentMemoryAuthHeaders,
} from "./agentmemory-auth.js";
import {
  type AgentMemoryScope,
  filterAgentMemoryResults,
} from "./agentmemory-scope.js";

interface SearchOptions {
  endpoint: string;
  scope: AgentMemoryScope;
  query: string;
  limit: number;
  timeoutMs?: number;
  signal?: AbortSignal;
  auth?: AgentMemoryAuthOptions;
}

async function search(
  args: SearchOptions,
  signal: AbortSignal,
): Promise<{ results: unknown[] }> {
  const empty = { results: [] };
  if (signal.aborted) {
    recordRecallTimeout(signal);
    return empty;
  }
  if (!args.query || !args.endpoint) {
    recordRecallTelemetry("skipped");
    return empty;
  }
  const endpoint = args.endpoint.replace(/\/+$/, "");
  try {
    const response = await http.post(
      `${endpoint}/agentmemory/search`,
      {
        query: args.query,
        limit: args.limit,
        project: args.scope.project,
        format: "full",
        targetLayer: "memory",
      },
      {
        headers: agentMemoryAuthHeaders(endpoint, args.auth),
        timeout: Math.min(
          args.timeoutMs ?? RECALL_TIMEOUT_MS,
          RECALL_TIMEOUT_MS,
        ),
        signal,
        maxContentLength: 512 * 1024,
        validateStatus: () => true,
      },
    );
    if (signal.aborted) {
      recordRecallTimeout(signal);
      return empty;
    }
    if (response.status < 200 || response.status >= 300) {
      recordRecallTelemetry(
        response.status === 401 || response.status === 403 ? "auth" : "skipped",
      );
      return empty;
    }
    const filtered = filterAgentMemoryResults(response.data, args.scope);
    if (Array.isArray(response.data?.results))
      recordRecallTelemetry(
        "scope",
        response.data.results.length - filtered.results.length,
      );
    return filtered;
  } catch (error) {
    const code = (error as NodeJS.ErrnoException)?.code;
    if (signal.aborted || code === "ECONNABORTED" || code === "ETIMEDOUT")
      recordRecallTimeout(signal);
    else recordRecallTelemetry("skipped");
    return empty;
  }
}

/** Both provider and hook readers use the same request and ownership check. */
export function searchScopedAgentMemory(
  args: SearchOptions,
): Promise<{ results: unknown[] }> {
  const run = (signal: AbortSignal) =>
    search({ ...args, query: safeRecallQuery(args.query) }, signal);
  return args.signal
    ? run(args.signal)
    : withRecallDeadline(run, { results: [] }, args.timeoutMs);
}

export async function recallScopedAgentMemory(args: SearchOptions) {
  const run = async (signal: AbortSignal) => {
    const query = safeRecallQuery(args.query);
    const response = await search({ ...args, query }, signal);
    return parseSearchResults(
      response,
      args.limit,
      Date.now(),
      query,
      args.auth?.env,
    );
  };
  return args.signal
    ? run(args.signal)
    : withRecallDeadline(run, [], args.timeoutMs);
}
