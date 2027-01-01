import {
  recordRecallTelemetry,
  recordRecallTimeout,
  withRecallDeadline,
} from "../../../.agents/hooks/core/agentmemory-client.ts";
import type { HandoffScope } from "../../../.agents/hooks/core/event-contract.ts";
import {
  createAgentMemoryScope,
  handoffAgentMemoryScope,
} from "./agentmemory-scope.js";
import { recallScopedAgentMemory } from "./agentmemory-search.js";
import { resolveAgentMemoryEndpoint } from "./memory-provider.js";

/** AgentMemory is an optional second track. Never search a wider scope on error. */
export async function recallAgentMemoryForHook(
  query: string,
  limit: number,
  projectDir: string,
  handoff?: HandoffScope,
  signal?: AbortSignal,
) {
  const run = async (deadline: AbortSignal) => {
    if (deadline.aborted) {
      recordRecallTimeout(deadline);
      return [];
    }
    const endpoint = resolveAgentMemoryEndpoint({});
    if (!endpoint || !query.trim()) {
      recordRecallTelemetry("skipped");
      return [];
    }
    try {
      const owner = createAgentMemoryScope(projectDir);
      return await recallScopedAgentMemory({
        endpoint,
        scope: handoff ? handoffAgentMemoryScope(owner, handoff) : owner,
        query,
        limit,
        signal: deadline,
      });
    } catch {
      recordRecallTelemetry("scope");
      return [];
    }
  };
  return signal ? run(signal) : withRecallDeadline(run, []);
}
