import { recordRecallTelemetry } from "../../../.agents/hooks/core/agentmemory-client.js";
import { withMemoryAdapter } from "../../../.agents/hooks/core/memory-adapter.js";
import type { SemanticMemoryProviderName } from "../utils/providers.js";
import { openHub } from "./hub-hooks.js";

/**
 * Async-local injection isolates concurrent hook invocations without changing
 * process.env. `select` lets the hook dispatcher reuse the config it has
 * already loaded. The provider is loaded at the first use, because few events
 * recall or store something.
 */
export function withSelectedHookMemory<T>(
  projectDir: string,
  run: () => T,
  select?: () => Promise<SemanticMemoryProviderName>,
): T {
  let selection: Promise<SemanticMemoryProviderName> | undefined;
  const selected = () =>
    (selection ??=
      select?.() ??
      import("../utils/providers.js").then(
        ({ loadProviders }) => loadProviders(projectDir).semantic_memory,
      ));
  let opened: ReturnType<typeof open> | undefined;
  const open = async () => {
    const { openHookMemory } = await import("./hook-memory-provider.js");
    return openHookMemory(projectDir, await selected());
  };
  const memory = () => {
    opened ??= open();
    return opened;
  };
  return withMemoryAdapter(
    {
      // Local evidence is available even when provider selection fails or
      // semantic memory is disabled. Defer reading the index until after dedup.
      async local(stream) {
        const { resolveHandoffScope } = await import("./handoff-scope.js");
        const scope = resolveHandoffScope(projectDir, stream);
        const { lookupLocalHandoff } = await import("./handoff-recall.js");
        const hub = await openHub(projectDir, scope);
        hub?.schedule();
        return {
          scope,
          read: () => {
            const view = lookupLocalHandoff(projectDir, scope);
            return !hub || view.closed ? view : { ...view, shared: hub.read() };
          },
        };
      },
      async emit(sid, event) {
        const adapter = await memory().catch(() => undefined);
        if (adapter) return adapter.emit(sid, event);
        // Selection failed before append. Preserve L1 and fail closed on export.
        const { emitEvent } = await import(
          "../../../.agents/hooks/core/state-core.ts"
        );
        return emitEvent(projectDir, sid, event);
      },
      async recall(query, limit, _dir, scope, signal) {
        // Prompt recall should not pay for the delivery queue or other
        // providers. Selection is shared with emit and observe in this chain.
        const provider = await selected();
        if (provider === "none" || signal?.aborted) {
          if (!signal?.aborted) recordRecallTelemetry("skipped");
          return [];
        }
        if (provider === "agentmemory") {
          const { recallAgentMemoryForHook } = await import(
            "./hook-agentmemory.js"
          );
          return recallAgentMemoryForHook(
            query,
            limit,
            projectDir,
            scope,
            signal,
          );
        }
        return (await memory()).recall(query, limit, projectDir);
      },
      observe: async (payload) => (await memory()).observe(payload),
    },
    run,
  );
}
