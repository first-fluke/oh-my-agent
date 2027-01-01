/**
 * What the selectors under `providers:` can say; `providers.ts` makes its schema
 * of it. A hook starts at every tool call of an agent, and loading that schema
 * takes longer than all else it does. So a block that has nothing but selectors
 * is read here, without it.
 */
export const PROVIDER_CHOICES = {
  docs: ["context7"],
  code_intelligence: ["oma-code", "gortex", "serena"],
  code_intelligence_guard: ["block", "off"],
  semantic_memory: ["agentmemory", "honcho", "none"],
} as const;

/** `web` can name a provider that an extension brings. */
export const SEARCH_PROVIDER_ID = /^[a-z][a-z0-9_-]{0,63}$/;

const CHOICES = new Map<string, readonly string[]>(
  Object.entries(PROVIDER_CHOICES),
);

export function isChoice([selector, value]: [string, unknown]): boolean {
  if (typeof value !== "string") return false;
  return selector === "web"
    ? SEARCH_PROVIDER_ID.test(value)
    : (CHOICES.get(selector)?.includes(value) ?? false);
}
