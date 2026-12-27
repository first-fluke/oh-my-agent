import {
  type HookMemoryAdapter,
  withMemoryAdapter,
} from "../../.agents/hooks/core/memory-adapter.js";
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
  let opened: Promise<HookMemoryAdapter> | undefined;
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
      recall: async (...args) => (await memory()).recall(...args),
      observe: async (payload) => (await memory()).observe(payload),
    },
    run,
  );
}
