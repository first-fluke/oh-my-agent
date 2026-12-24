import {
  AGENT_ROLES,
  type AgentRole,
  normalizeAgentId,
} from "../../platform/agent-config/agent-ids.js";

export type AgentType = AgentRole;

export const VALID_AGENTS: readonly AgentType[] = AGENT_ROLES;

/** The role of a name: `db` and `db-engineer` both give `db`. */
export function parseAgent(value: string): AgentType | undefined {
  const id = normalizeAgentId(value.toLowerCase());
  return id === "eval" ? undefined : id;
}
