import { DEFAULT_CODE_PROVIDER } from "../../../.agents/hooks/core/code-provider.js";
import { isChoice } from "../../../packages/providers/choices.js";
import type { CapabilityProviders, ProviderSelectors } from "./providers.js";
import { isRecord } from "./type-guards.js";

export function withProviderDefaults(
  selected: ProviderSelectors,
): CapabilityProviders {
  return {
    docs: selected.docs ?? "context7",
    web: selected.web ?? "native",
    code_intelligence: selected.code_intelligence ?? DEFAULT_CODE_PROVIDER,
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
