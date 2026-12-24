/** The canonical agent roles, in display order. */
export const AGENT_ROLES = [
  "architecture",
  "design",
  "qa",
  "judge",
  "pm",
  "engineer",
  "backend",
  "frontend",
  "mobile",
  "db",
  "debug",
  "refactor",
  "docs",
  "tf-infra",
  "explore",
] as const;

export type AgentRole = (typeof AGENT_ROLES)[number];
/** A role, or `eval`, which has no entry in the built-in presets. */
export type AgentId = AgentRole | "eval";

export const AGENT_IDS: ReadonlySet<AgentId> = new Set(AGENT_ROLES);

/**
 * Normalize a free-form agent identifier (e.g. "backend-engineer", "qa-agent",
 * "architecture") to its canonical AgentId. Returns undefined when no mapping
 * is found.
 */
export function normalizeAgentId(input: string): AgentId | undefined {
  if (AGENT_IDS.has(input as AgentId)) return input as AgentId;
  const stripped = input.replace(/-agent$/i, "");
  if (AGENT_IDS.has(stripped as AgentId)) return stripped as AgentId;
  const alias = AGENT_CONFIG_ALIASES[input] ?? AGENT_CONFIG_ALIASES[stripped];
  if (alias) {
    const match = alias.find((a) => AGENT_IDS.has(a as AgentId));
    if (match) return match as AgentId;
  }
  return undefined;
}

export const AGENT_CONFIG_ALIASES: Record<string, string[]> = {
  "backend-engineer": ["backend"],
  "frontend-engineer": ["frontend"],
  "db-engineer": ["db"],
  "mobile-engineer": ["mobile"],
  "pm-planner": ["pm"],
  "design-reviewer": ["design"],
  "qa-reviewer": ["qa"],
  "debug-investigator": ["debug"],
  "refactor-engineer": ["refactor"],
  "architecture-reviewer": ["architecture", "architect"],
  "tf-infra-engineer": ["tf-infra", "infra", "terraform"],
  "docs-curator": ["docs", "documentation"],
  "research-explorer": ["explore"],
  explorer: ["explore"],
};
