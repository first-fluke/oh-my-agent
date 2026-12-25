import { resolveDefaultCli } from "../../platform/agent-config/default-cli.js";
import {
  type AgentSpec,
  type BuiltInPresetKey,
  normalizeAgentId,
  type OmaConfig,
} from "../../platform/agent-config.js";
import {
  BUILT_IN_PRESET_ALIASES,
  BUILT_IN_PRESETS,
} from "../../platform/built-in-presets.js";
import {
  buildUnknownSlugError,
  type EffortLevel,
  getModelSpec,
  type ModelSpec,
  ownerToVendor,
  type RuntimeId,
  unlistedModelSpec,
} from "../../platform/model-registry.js";
import {
  isLlmProviderName,
  resolveLlmProvider,
  resolveProviderVendor,
} from "../../utils/free-provider.js";
import { installCommand, settingsFile } from "../../utils/install-mode-text.js";
import { isRecord } from "../../utils/type-guards.js";
import { ConfigError, UnknownModelError } from "./config-error.js";
import { loadUserConfig } from "./config-loader.js";
import { resolveAutoVendor } from "./detect.js";
import { toPiModel } from "./pi-model-map.js";
import type { AgentPlan } from "./types.js";

/** Effort, thinking and memory: the role's value, else the one in `agents.default`. */
function tuning(
  config: Partial<OmaConfig>,
  spec: Partial<AgentSpec> = {},
): Pick<AgentPlan, "effort" | "thinking" | "memory"> {
  const { default: entry } = (config.agents ?? {}) as Record<string, unknown>;
  const defaults: Partial<AgentSpec> = isRecord(entry) ? entry : {};
  const values = {
    effort: (spec.effort ?? defaults.effort) as EffortLevel | undefined,
    thinking: spec.thinking ?? defaults.thinking,
    memory: spec.memory ?? defaults.memory,
  };
  return Object.fromEntries(
    Object.entries(values).filter(([, value]) => value !== undefined),
  );
}

/** The built-in preset a `model_preset` names, by key or legacy alias. */
function builtInPreset(name: string) {
  const key = BUILT_IN_PRESET_ALIASES[name] ?? name;
  const preset = BUILT_IN_PRESETS[key as BuiltInPresetKey];
  if (!preset)
    throw new ConfigError(
      `Unknown model_preset "${name}". Built-in presets: ${["auto", "free", ...Object.keys(BUILT_IN_PRESETS)].join(", ")}. ` +
        "`custom_presets` is no longer read: use a built-in preset and put the differences in `agents.<id>`.",
    );
  if (key !== name)
    console.warn(
      `[resolve-agent-plan] Preset alias "${name}" redirected to "${key}". Update your config to use the canonical key.`,
    );
  return preset;
}

/** The spec of a role's model. A Claude or Codex model that OMA does not list is used as written. */
function modelSpecOf(
  slug: string,
  agentId: string,
  config: Partial<OmaConfig>,
): ModelSpec {
  const listed = getModelSpec(
    slug,
    config.models as Record<string, unknown> | undefined,
  );
  if (listed) return listed;
  const spec = unlistedModelSpec(slug);
  if (!spec)
    throw new UnknownModelError(
      buildUnknownSlugError(slug, agentId),
      ownerToVendor(slug.split("/")[0] ?? ""),
    );
  console.warn(
    `[resolve-agent-plan] ${agentId}: "${slug}" is not in OMA's model list and is passed on as written.`,
  );
  return spec;
}

/**
 * Pure implementation — separated from file I/O so tests can inject config.
 *
 * `agents.<id>` is merged over the built-in preset's entry for the role; a role
 * neither one lists follows the runtime. A `providers.<name>` preset routes
 * every role to that provider, a `<provider>/<model>` slug routes one role.
 */
export function resolveAgentPlanFromConfig(
  agentId: string,
  config: Partial<OmaConfig>,
  vendorOverride?: string,
  env: NodeJS.ProcessEnv = process.env,
): AgentPlan {
  const { model_preset: presetName } = config;
  if (!presetName)
    throw new ConfigError(
      `'model_preset' is missing from ${settingsFile()}. Run '${installCommand("oma install --preset <name>")}' to set one.`,
    );
  // Callers may use subagent file names ("backend-engineer") or dispatch ids
  // ("eval-agent") for a role configured under its short key.
  const agents = (config.agents ?? {}) as Record<string, AgentSpec | undefined>;
  const bareId = agentId.replace(/-agent$/i, "");
  const role = normalizeAgentId(agentId) ?? (agents[bareId] ? bareId : agentId);
  const override = agents[role];

  const throughProvider = (
    name: string,
    cliModel: string | undefined,
    spec: Partial<AgentSpec> | undefined,
  ): AgentPlan => {
    const provider = resolveLlmProvider(name, config, env);
    const model = cliModel ?? provider.model;
    if (!model)
      throw new ConfigError(
        `model_preset "${name}" needs providers.${name}.default_model, or pin roles with agents.<id>.model: ${name}/<model-id>.`,
      );
    return {
      cli: resolveProviderVendor(provider, config, vendorOverride, env),
      cliModel: model,
      provider,
      providerFromPreset: cliModel === undefined,
      ...tuning(config, spec),
    };
  };
  // Per-role model pins would escape a provider preset; their tuning applies.
  if (isLlmProviderName(presetName, config))
    return throughProvider(presetName, undefined, override);

  const entries = (
    presetName === "auto" ? {} : builtInPreset(presetName).agent_defaults
  ) as Record<string, AgentSpec | undefined>;
  const spec = { ...entries[role], ...override };
  if (!spec.model)
    return {
      cli: resolveAutoVendor(resolveDefaultCli(config), vendorOverride, env),
      ...tuning(config, spec),
    };

  const [, owner, modelId] = /^([^/]+)\/(.+)$/.exec(spec.model) ?? [];
  if (isLlmProviderName(owner, config))
    return throughProvider(owner, modelId, spec);

  const modelSpec = modelSpecOf(spec.model, agentId, config);
  if (modelSpec.supports.api_only)
    throw new ConfigError(
      `Model "${spec.model}" has api_only: true. CLI dispatch is not supported. Use a supported model.`,
    );

  const requested = (vendorOverride ??
    env.OMA_RUNTIME_VENDOR?.trim().toLowerCase()) as RuntimeId | undefined;
  // pi proxies every real provider, so it is not in native_dispatch_from.
  if (requested === "pi")
    return {
      cli: "pi",
      cliModel: toPiModel(spec.model),
      spec: modelSpec,
      ...tuning(config, spec),
    };
  const { native_dispatch_from: natives } = modelSpec.supports;
  const native = !!requested && natives.includes(requested);
  if (requested && !native)
    console.warn(
      `[resolve-agent-plan] ${agentId} agent: "${requested}" is not in native_dispatch_from [${natives.join(", ")}]. Falling back to external subprocess.`,
    );
  return {
    cli: native ? requested : modelSpec.cli,
    cliModel: modelSpec.cli_model,
    spec: modelSpec,
    ...tuning(config, spec),
  };
}

/** Resolve the per-agent dispatch plan from the oma-config.yaml layers. */
export const resolveAgentPlan = (
  agentId: string,
  vendorOverride?: string,
  env: NodeJS.ProcessEnv = process.env,
): AgentPlan =>
  resolveAgentPlanFromConfig(
    agentId,
    loadUserConfig(process.cwd(), env),
    vendorOverride,
    env,
  );
