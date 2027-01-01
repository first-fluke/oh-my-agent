import {
  type HandoffScope,
  isHandoffScope,
} from "../../../.agents/hooks/core/event-contract.ts";
import { projectIdentity } from "../../../.agents/hooks/core/session-storage.ts";
import { resolveProjectRoot } from "../utils/fs-utils.js";

export interface AgentMemoryScope {
  project: string;
  projectDir: string;
  profile: string;
  projectId: string;
  concept: string;
}

/** Vendor and session changes share a scope; project paths and profiles do not. */
export function createAgentMemoryScope(
  projectDir?: string,
  env: NodeJS.ProcessEnv = process.env,
): AgentMemoryScope {
  // Explicit contexts may belong to a removed worktree. Never resolve them
  // through an ancestor project and silently change a queued delivery's owner.
  const identity = projectIdentity(projectDir ?? resolveProjectRoot());
  const profile = env.OMA_PROFILE ?? identity.profile;
  if (!/^(0|[1-9][0-9]{0,9})$/.test(profile))
    throw new Error("OMA_PROFILE must be a non-negative profile number");
  return {
    project: `oma:${profile}:${identity.projectId}`,
    projectDir: identity.projectDir,
    profile,
    projectId: identity.projectId,
    concept: `oma-project:${profile}:${identity.projectId}`,
  };
}

/** Use the scope frozen at L1 commit, even after a checkout or worktree removal.
 * AgentMemory compares similar memories within a project, ignoring concepts. */
export function handoffAgentMemoryScope(
  owner: AgentMemoryScope,
  handoff: HandoffScope,
): AgentMemoryScope {
  if (!isHandoffScope(handoff) || handoff.profile !== owner.profile)
    throw new Error("Invalid handoff ownership");
  const key = `v1:${handoff.profile}:${handoff.repo}:${handoff.work}:${handoff.branch}`;
  return { ...owner, project: `oma:${key}`, concept: `oma-project:${key}` };
}

export function scopedAgentMemorySessionId(
  scope: AgentMemoryScope,
  sessionId: string,
): string {
  return `${scope.project}:${sessionId}`;
}

function record(value: unknown): Record<string, unknown> | undefined {
  return value && typeof value === "object" && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : undefined;
}

/** Unknown ownership is excluded even when the server ignores its query filter. */
export function filterAgentMemoryResults(
  data: unknown,
  scope: AgentMemoryScope,
): { results: unknown[] } {
  const raw = record(data)?.results;
  if (!Array.isArray(raw)) return { results: [] };
  const prefix = `${scope.project}:`;
  return {
    results: raw.filter((value) => {
      const entry = record(value);
      const observation = record(entry?.observation);
      if (!entry || !observation) return false;
      let owned = false;
      for (const marker of [entry, observation]) {
        const { concepts, sessionId, project } = marker;
        if (project != null && project !== scope.project) return false;
        if (sessionId != null && sessionId !== "memory") {
          if (
            typeof sessionId !== "string" ||
            !sessionId.startsWith(prefix) ||
            !sessionId.slice(prefix.length).trim()
          )
            return false;
          owned = true;
        }
        if (concepts == null) continue;
        if (!Array.isArray(concepts)) return false;
        for (const concept of concepts) {
          if (typeof concept !== "string") return false;
          if (!concept.startsWith("oma-project:")) continue;
          if (concept !== scope.concept) return false;
          if (marker === observation) owned = true;
        }
      }
      return owned;
    }),
  };
}
