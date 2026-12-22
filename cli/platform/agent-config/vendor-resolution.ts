import { resolveAutoVendor } from "../../io/runtime-dispatch/detect.js";
import { loadOmaConfig } from "../../utils/config.js";
import {
  isLlmProviderName,
  resolveLlmProvider,
  resolveProviderVendor,
} from "../../utils/free-provider.js";
import {
  BUILT_IN_PRESET_ALIASES,
  BUILT_IN_PRESETS,
} from "../built-in-presets.js";
import { getModelSpec, ownerToVendor } from "../model-registry.js";
import { AGENT_CONFIG_ALIASES, AGENT_IDS } from "./agent-ids.js";
import { readCliConfig } from "./config-io.js";
import { resolveDefaultCli } from "./default-cli.js";
import type { AgentSpec } from "./schemas.js";
import type {
  AgentId,
  BuiltInPresetKey,
  CliConfig,
  ModelPreset,
  OmaConfig,
} from "./types.js";

/**
 * Resolves the CLI vendor for an AgentSpec's model.
 *
 * Registry-aware: when the slug (a custom `models:` key or a built-in registry
 * entry) resolves to a ModelSpec, the spec's `cli` field is authoritative —
 * this is the same source `resolve-plan.ts` uses, so a custom slug such as
 * `deepseek-flash-opencode` (with `cli: opencode`) maps to the `opencode`
 * vendor rather than to the literal slug. Falls back to the OpenRouter-style
 * owner-prefix heuristic for slugs absent from the registry.
 */
function resolveVendorFromModelSlug(
  modelSlug: string,
  userModels?: Record<string, unknown>,
): string {
  const spec = getModelSpec(modelSlug, userModels);
  if (spec?.cli) return spec.cli;

  const owner = modelSlug.split("/")[0] ?? modelSlug;
  return ownerToVendor(owner) ?? owner;
}

export function splitArgs(value: string): string[] {
  const args: string[] = [];
  const regex = /[^\s"']+|"([^"]*)"|'([^']*)'/g;
  let match: RegExpExecArray | null = regex.exec(value);
  while (match !== null) {
    if (match[1] !== undefined) args.push(match[1]);
    else if (match[2] !== undefined) args.push(match[2]);
    else if (match[0]) args.push(match[0]);
    match = regex.exec(value);
  }
  return args;
}

function resolvePresetAgentSpec(
  config: OmaConfig,
  agentId: AgentId,
): AgentSpec | undefined {
  if (config.model_preset === "auto") return undefined;
  return builtInPreset(config)?.agent_defaults[agentId];
}

function builtInPreset(config: OmaConfig): ModelPreset | undefined {
  const presetKey =
    BUILT_IN_PRESET_ALIASES[config.model_preset] ?? config.model_preset;
  return BUILT_IN_PRESETS[presetKey as BuiltInPresetKey];
}

export function resolveVendor(
  agentId: string,
  vendorOverride?: string,
): { vendor: string; config: CliConfig | null } {
  const cwd = process.cwd();
  const cliConfig = readCliConfig(cwd);

  const parsedConfig = loadOmaConfig(cwd);
  const agentsOverride = parsedConfig?.agents;
  const defaultCli = resolveDefaultCli(parsedConfig);
  if (
    parsedConfig &&
    isLlmProviderName(parsedConfig.model_preset, parsedConfig)
  ) {
    // A provider preset (`free` or any `providers.<name>`) routes every role
    // through the transport its endpoint supports.
    const provider = resolveLlmProvider(
      parsedConfig.model_preset,
      parsedConfig,
    );
    return {
      vendor: resolveProviderVendor(provider, parsedConfig, vendorOverride),
      config: cliConfig,
    };
  }

  const normalizedAgentId = agentId.replace(/-agent$/i, "");
  const configKeys = [
    agentId,
    normalizedAgentId,
    ...(AGENT_CONFIG_ALIASES[agentId] ?? []),
    ...(AGENT_CONFIG_ALIASES[normalizedAgentId] ?? []),
  ];

  const matchedKey = configKeys.find(
    (key) => key && agentsOverride?.[key as AgentId],
  ) as AgentId | undefined;
  let agentSpec: AgentSpec | undefined = matchedKey
    ? agentsOverride?.[matchedKey]
    : undefined;

  // Fallback: resolve via model_preset when no per-agent override names a model.
  if (!agentSpec?.model && parsedConfig) {
    const presetAgentId = (configKeys.find((k) =>
      AGENT_IDS.has(k as AgentId),
    ) ?? normalizedAgentId) as AgentId;
    agentSpec = resolvePresetAgentSpec(parsedConfig, presetAgentId);
  }

  const mappedVendor = agentSpec?.model
    ? resolveVendorFromModelSlug(
        agentSpec.model,
        parsedConfig?.models as Record<string, unknown> | undefined,
      )
    : undefined;

  // cli-config.yaml's `active_vendor` is no longer a tier (design 024 §4.6):
  // it lived in a file `oma update` overwrites, and migration 022 maps it to
  // oma-config's `default_cli`. The `vendors:` half of that file still loads.
  // An agent with no override and no entry in the built-in preset follows the
  // runtime, as `auto` does for every agent.
  const followsRuntime =
    parsedConfig?.model_preset === "auto" ||
    (parsedConfig !== null && builtInPreset(parsedConfig) !== undefined);
  const vendor =
    vendorOverride ||
    mappedVendor ||
    (followsRuntime ? resolveAutoVendor(defaultCli) : defaultCli || "claude");

  return { vendor: vendor.toLowerCase(), config: cliConfig };
}

export function resolvePromptFlag(
  vendor: string,
  promptFlag?: string | null,
): string | null {
  if (promptFlag !== undefined) {
    return promptFlag;
  }

  const defaults: Record<string, string | null> = {
    claude: "-p",
    qwen: "-p",
    codex: null,
    cursor: null,
    // opencode's prompt is a trailing positional arg; `-p` means --password.
    // The opencode branch in buildExternalInvocation ignores promptFlag, but
    // null keeps the generic path from ever pairing a prompt with -p.
    opencode: null,
    // kilo is an opencode fork with the same `run [message..]` / `-p` contract.
    kilo: null,
  };

  if (Object.hasOwn(defaults, vendor)) return defaults[vendor] as string | null;
  return "-p";
}
