import { recallMaxAgeMs } from "../../../.agents/hooks/core/agentmemory-client.js";
import type { OmaEvent } from "../../../.agents/hooks/core/state-core.js";
import { getHeadCommit } from "../io/git.js";
import { readHandoffs } from "./handoff-projection.js";
import type { HandoffScope } from "./handoff-scope.js";

/** Track B must not reintroduce context excluded by closure or a HEAD mismatch. */
export interface LocalHandoff {
  events: OmaEvent[];
  closed: boolean;
  staleHead: boolean;
}

function stream(event: OmaEvent): string {
  return `${event.handoff?.branch}:${event.handoff?.writer}`;
}

/**
 * Resolve the work recorded in owned L1 sessions, without a prompt or an
 * active workflow. readHandoffs returns newest first within each scope tier.
 */
export function lookupLocalHandoff(
  projectDir: string,
  scope: HandoffScope,
): LocalHandoff {
  const now = Date.now();
  const ttl = recallMaxAgeMs();
  const ranked = readHandoffs(scope);
  const heads = new Map<string, OmaEvent>();
  let closed = false;
  for (const event of ranked) {
    if (Date.parse(event.ts) > now) continue;
    if (event.handoff?.work !== scope.work || event.kind !== "work.checkpoint")
      continue;
    // Closing work is explicit and permanent, unlike ending a host session.
    // Check before TTL filtering so delayed events cannot revive old work.
    if (event.payload?.closed === true) closed = true;
    const key = stream(event);
    if (!heads.has(key)) heads.set(key, event);
  }

  const head = !closed && ranked.length ? getHeadCommit(projectDir) : null;
  const fresh = (event: OmaEvent) => {
    const age = now - Date.parse(event.ts);
    return age >= 0 && (ttl === null || age <= ttl);
  };
  // AgentMemory's project is branch-specific. A sibling branch's stale
  // checkpoint only disqualifies its own L1 stream.
  const staleHead =
    !closed &&
    [...heads.values()].some(
      (event) =>
        event.handoff?.branch === scope.branch &&
        fresh(event) &&
        (!head || event.payload?.base !== head),
    );
  const events = ranked.filter((event) => {
    if (!fresh(event)) return false;
    if (event.kind === "decision.made" && event.payload?.promoted === true)
      return true;
    if (closed || event.handoff?.work !== scope.work) return false;
    const checkpoint = heads.get(stream(event));
    // Select the newest head first. Looking for the newest *matching* one
    // would bring back a superseded checkpoint after a checkout or rewind.
    if (
      checkpoint &&
      (!fresh(checkpoint) || !head || checkpoint.payload?.base !== head)
    )
      return false;
    if (event.handoff.branch !== scope.branch && !checkpoint) return false;
    if (event.kind === "work.checkpoint") return event === checkpoint;
    if (event.kind === "attempt.failed" && event.payload?.base !== undefined)
      return !!head && event.payload.base === head;
    return true;
  });
  // Reserve the first space in a bounded card for exact work heads. A
  // stable sort preserves the L1 ranking of the remaining evidence.
  const exactHead = (event: OmaEvent) =>
    event.kind === "work.checkpoint" && event.handoff?.branch === scope.branch;
  events.sort((a, b) => Number(exactHead(b)) - Number(exactHead(a)));
  return { events, closed, staleHead };
}
