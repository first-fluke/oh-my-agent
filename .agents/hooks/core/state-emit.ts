import { observeWithTimeout } from "./agentmemory-client.ts";
import {
  emitEvent as appendEvent,
  type OmaEvent,
  SEMANTIC_EVENT_KINDS,
} from "./state-core.ts";

/** Append an L1 event; a semantic one also goes to the memory provider. */
export async function emitEvent(
  projectDir: string,
  sid: string,
  event: Omit<Partial<OmaEvent>, "sid"> & { kind: string },
): Promise<OmaEvent> {
  const enriched = appendEvent(projectDir, sid, event);
  if (SEMANTIC_EVENT_KINDS.has(enriched.kind)) {
    await observeWithTimeout({
      sessionId: sid,
      content: `${JSON.stringify(enriched)}\n`,
      source: "oma-workflow",
      projectDir,
    });
  }
  return enriched;
}
