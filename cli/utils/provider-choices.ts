import { DEFAULT_CODE_PROVIDER } from "../../.agents/hooks/core/code-provider.js";
import type { CapabilityProviders, ProviderSelectors } from "./providers.js";
import { isRecord } from "./type-guards.js";

/**
 * What the selectors under `providers:` can say; `providers.ts` makes its schema
 * of it. A hook starts at every tool call of an agent, and loading that schema
 * takes longer than all else it does. So a block that has nothing but selectors
 * is read here, without it.
 */
export const PROVIDER_CHOICES = {
  docs: ["context7"],
  // `serena` is what older releases wrote into every project.
  code_intelligence: ["serena", "gortex", "oma-code"],
  code_intelligence_guard: ["block", "off"],
  semantic_memory: ["agentmemory", "honcho", "none"],
} as const;

/** `web` can name a provider that an extension brings. */
export const SEARCH_PROVIDER_ID = /^[a-z][a-z0-9_-]{0,63}$/;

const CHOICES = new Map<string, readonly string[]>(
  Object.entries(PROVIDER_CHOICES),
);

function isChoice([selector, value]: [string, unknown]): boolean {
  if (typeof value !== "string") return false;
  return selector === "web"
    ? SEARCH_PROVIDER_ID.test(value)
    : (CHOICES.get(selector)?.includes(value) ?? false);
}

export function withProviderDefaults(
  selected: ProviderSelectors,
): CapabilityProviders {
  const code = selected.code_intelligence;
  return {
    docs: selected.docs ?? "context7",
    web: selected.web ?? "native",
    code_intelligence:
      code === undefined || code === "serena" ? DEFAULT_CODE_PROVIDER : code,
    code_intelligence_guard: selected.code_intelligence_guard ?? "block",
    semantic_memory: selected.semantic_memory ?? "agentmemory",
  };
}

/**
 * What `resolveProviders` says about a block, which also rejects an invalid
 * one. The schema is loaded only for a block that is more than selectors.
 */
export async function readProviders(
  value: unknown = {},
): Promise<CapabilityProviders> {
  if (isRecord(value) && Object.entries(value).every(isChoice))
    return withProviderDefaults(value);
  const { resolveProviders } = await import("./providers.js");
  return resolveProviders(value);
}
