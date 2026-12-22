import { AsyncLocalStorage } from "node:async_hooks";

/** The CLI injects its memory provider around every handler chain. */
export interface HookMemoryAdapter {
  recall(
    query: string,
    limit: number,
    projectDir?: string,
  ): Promise<Array<{ text: string; score: number; source?: string }>>;
  observe(payload: {
    sessionId: string;
    content: string;
    source: string;
    projectDir?: string;
  }): Promise<boolean>;
}

const adapters = new AsyncLocalStorage<HookMemoryAdapter>();

export function currentMemoryAdapter(): HookMemoryAdapter | undefined {
  return adapters.getStore();
}

export function withMemoryAdapter<T>(
  adapter: HookMemoryAdapter,
  run: () => T,
): T {
  return adapters.run(adapter, run);
}
