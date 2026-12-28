import { withMemoryAdapter } from "../../.agents/hooks/core/memory-adapter.js";
import type { SemanticMemoryProviderName } from "../utils/providers.js";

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
  let opened: ReturnType<typeof open> | undefined;
  const open = async () => {
    const { openHookMemory } = await import("./hook-memory-provider.js");
    return openHookMemory(projectDir, await select?.());
  };
  const memory = () => {
    opened ??= open();
    return opened;
  };
  return withMemoryAdapter(
    {
      async emit(sid, event) {
        const adapter = await memory().catch(() => undefined);
        if (adapter) return adapter.emit(sid, event);
        // Selection failed before append. Preserve L1 and fail closed on export.
        const { emitEvent } = await import(
          "../../.agents/hooks/core/state-core.ts"
        );
        return emitEvent(projectDir, sid, event);
      },
      recall: async (...args) => (await memory()).recall(...args),
      observe: async (payload) => (await memory()).observe(payload),
    },
    run,
  );
}
