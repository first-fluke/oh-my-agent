import { AsyncLocalStorage } from "node:async_hooks";
import type { HandoffScope } from "./event-contract.ts";
import type { OmaEvent } from "./state-core.ts";

/** Display only. Shared evidence can never identify or resume a session. */
export interface SharedEvidence {
  writer: string;
  ts: string;
  kind: string;
  payload: Record<string, unknown>;
}

export interface LocalHandoff {
  scope: HandoffScope;
  read(): {
    events: OmaEvent[];
    shared?: SharedEvidence[];
    closed: boolean;
    staleHead: boolean;
  };
}

/** The CLI injects its memory provider around every handler chain. */
export interface HookMemoryAdapter {
  local?(stream: string): Promise<LocalHandoff>;
  /** CLI-owned intent, append and scheduling transaction. */
  emit?(
    sid: string,
    event: Omit<Partial<OmaEvent>, "sid"> & { kind: string },
  ): Promise<OmaEvent>;
  recall(
    query: string,
    limit: number,
    projectDir?: string,
    handoff?: HandoffScope,
    signal?: AbortSignal,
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
