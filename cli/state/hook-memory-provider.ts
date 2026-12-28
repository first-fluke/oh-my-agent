import { validateEventEnvelope } from "../../.agents/hooks/core/event-contract.js";
import type { HookMemoryAdapter } from "../../.agents/hooks/core/memory-adapter.js";
import type { OmaEvent } from "../../.agents/hooks/core/state-core.js";
import type { MemoryProvider } from "../types/memory.js";
import {
  loadProviders,
  type SemanticMemoryProviderName,
} from "../utils/providers.js";
import { recallAgentMemoryForHook } from "./hook-agentmemory.js";
import { deliverEventMemory } from "./memory-delivery.js";
import { createNoneMemoryProvider } from "./memory-provider.js";
import { createMemoryProvider } from "./semantic-memory.js";

/** The memory of a hook, with the provider that `selected` or the config names. */
export function openHookMemory(
  projectDir: string,
  selected: SemanticMemoryProviderName = loadProviders(
    projectDir,
  ).semantic_memory,
): Required<Omit<HookMemoryAdapter, "local">> {
  let provider: MemoryProvider | undefined;
  try {
    provider =
      selected === "none"
        ? createNoneMemoryProvider()
        : createMemoryProvider({ projectDir });
  } catch (error) {
    console.warn(`[hook] Memory provider unavailable: ${String(error)}`);
  }
  return {
    async emit(sid, event) {
      const { emitEventWithMemory } = await import("./events.js");
      return emitEventWithMemory(projectDir, sid, event, provider, {
        defer: true,
      });
    },
    recall: (query, limit, _projectDir, handoff, signal) =>
      selected === "agentmemory"
        ? recallAgentMemoryForHook(query, limit, projectDir, handoff, signal)
        : (provider?.recall?.({ query, limit }) ?? Promise.resolve([])),
    async observe(payload) {
      if (selected !== "none") {
        let event: unknown;
        try {
          event = JSON.parse(payload.content);
        } catch {
          return true;
        }
        if (validateEventEnvelope(event).length === 0)
          await deliverEventMemory(projectDir, event as OmaEvent, provider);
      }
      return true;
    },
  };
}
