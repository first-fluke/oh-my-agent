import { resolveDefaultCli } from "../../platform/agent-config/default-cli.js";
import {
  type AgentId,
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
  type RuntimeId,
} from "../../platform/model-registry.js";
import {
  isLlmProviderName,
  resolveLlmProvider,
  resolveProviderVendor,
} from "../../utils/free-provider.js";
import { ConfigError } from "./config-error.js";
import { loadUserConfig } from "./config-loader.js";
import { resolveAutoVendor } from "./detect.js";
import { toPiModel } from "./pi-model-map.js";
import type { AgentPlan } from "./types.js";

type AgentDefaults = Pick<AgentSpec, "effort" | "thinking" | "memory">;

/** `agents.default`: effort / thinking / memory used when a role sets none. */
function agentDefaults(config: Partial<OmaConfig>): AgentDefaults {
  const entry = (config.agents as Record<string, unknown> | undefined)?.default;
  return entry && typeof entry === "object" && !Array.isArray(entry)
    ? (entry as AgentDefaults)
    : {};
}

/** Fill effort / thinking / memory from `agents.default` where the plan has none. */
function withAgentDefaults(
  plan: AgentPlan,
  config: Partial<OmaConfig>,
): AgentPlan {
  const defaults = agentDefaults(config);
  if (plan.effort === undefined && defaults.effort !== undefined)
    plan.effort = defaults.effort as EffortLevel;
  if (plan.thinking === undefined && defaults.thinking !== undefined)
    plan.thinking = defaults.thinking;
  if (plan.memory === undefined && defaults.memory !== undefined)
    plan.memory = defaults.memory;
  return plan;
}

/** The per-role fields (`agents.<id>`) that apply to a provider-routed plan. */
function roleTuning(
  agentId: string,
  config: Partial<OmaConfig>,
): AgentDefaults {
  const bare = agentId.replace(/-agent$/i, "");
  const agents = (config.agents ?? {}) as Record<string, AgentSpec | undefined>;
  const spec =
    agents[normalizeAgentId(agentId) ?? bare] ??
    agents[bare] ??
    agents[agentId];
  return spec
    ? { effort: spec.effort, thinking: spec.thinking, memory: spec.memory }
    : {};
}

function providerPlan(
  providerName: string,
  cliModel: string,
  tuning: AgentDefaults,
  fromPreset: boolean,
  config: Partial<OmaConfig>,
  vendorOverride: string | undefined,
  env: NodeJS.ProcessEnv,
): AgentPlan {
  const provider = resolveLlmProvider(providerName, config, env);
  const plan: AgentPlan = {
    cli: resolveProviderVendor(provider, config, vendorOverride, env),
    cliModel,
    provider,
    providerFromPreset: fromPreset,
  };
  if (tuning.effort !== undefined) plan.effort = tuning.effort as EffortLevel;
  if (tuning.thinking !== undefined) plan.thinking = tuning.thinking;
  if (tuning.memory !== undefined) plan.memory = tuning.memory;
  return withAgentDefaults(plan, config);
}

/**
 * Pure implementation — separated from file I/O so tests can inject config.
 *
 * Two resolution steps decide the model for a role:
 * 1. `agents.<id>` — the explicit per-agent override, shallow-merged over the
 *    built-in preset's entry for that role when the preset has one.
 * 2. Otherwise the runtime (`model_preset: auto`, or a role the preset does
 *    not list) or the chosen built-in preset's entry.
 *
 * A `providers.<name>` preset (or `free`) routes every role to that provider
 * instead, and a `<provider>/<model>` slug routes one role. The resolved spec
 * then goes through the model registry (built-in models + user inline models)
 * and the feature filter: drop effort for cli-session models, apply
 * vendorOverride, and fill effort / thinking / memory from `agents.default`.
 */
export function resolveAgentPlanFromConfig(
  agentId: string,
  config: Partial<OmaConfig>,
  vendorOverride?: string,
  env: NodeJS.ProcessEnv = process.env,
): AgentPlan {
  const modelPreset = config.model_preset;
  if (isLlmProviderName(modelPreset, config)) {
    // Every role goes to the provider's default model; per-role model pins are
    // ignored (they would escape the route), per-role tuning still applies.
    const provider = resolveLlmProvider(modelPreset, config, env);
    if (!provider.model) {
      throw new ConfigError(
        `model_preset "${modelPreset}" needs providers.${modelPreset}.default_model, or pin roles with agents.<id>.model: ${modelPreset}/<model-id>.`,
      );
    }
    return providerPlan(
      modelPreset,
      provider.model,
      roleTuning(agentId, config),
      true,
      config,
      vendorOverride,
      env,
    );
  }
  if (!modelPreset) {
    throw new ConfigError(
      `'model_preset' is missing from .agents/oma-config.yaml. Run 'oma install --preset <name>' to set one.`,
    );
  }

  // The preset: `auto` (no entries) or a built-in one, reached by its key or
  // a legacy alias.
  const resolvedKey = BUILT_IN_PRESET_ALIASES[modelPreset] ?? modelPreset;
  const builtIn =
    modelPreset === "auto"
      ? undefined
      : BUILT_IN_PRESETS[resolvedKey as BuiltInPresetKey];
  if (modelPreset !== "auto" && !builtIn) {
    const validBuiltIns = [
      "auto",
      "free",
      ...Object.keys(BUILT_IN_PRESETS),
    ].join(", ");
    throw new ConfigError(
      `Unknown model_preset "${modelPreset}". Built-in presets: ${validBuiltIns}. ` +
        "`custom_presets` is no longer read: use a built-in preset and put the differences in `agents.<id>`.",
    );
  }
  if (builtIn && resolvedKey !== modelPreset) {
    console.warn(
      `[resolve-agent-plan] Preset alias "${modelPreset}" redirected to "${resolvedKey}". Update your config to use the canonical key.`,
    );
  }

  // Spec selection: the override, shallow-merged over the preset entry.
  // Normalize semantic aliases ("backend-engineer" → "backend") so callers
  // using subagent file names still resolve to the correct preset entry.
  // Dispatch ids such as "eval-agent" / "opt-agent" are configured under their
  // bare key ("eval", "opt"), matching resolveVendor's lookup.
  const bareAgentId = agentId.replace(/-agent$/i, "");
  const typedAgentId = (normalizeAgentId(agentId) ??
    (config.agents?.[bareAgentId as AgentId]
      ? bareAgentId
      : agentId)) as AgentId;
  const presetSpec = builtIn?.agent_defaults[typedAgentId];
  const override = config.agents?.[typedAgentId];

  const spec = override ? { ...presetSpec, ...override } : presetSpec;
  if (!spec) {
    // `auto`, or a role the built-in preset does not list (a custom agent
    // id): the runtime decides. `agents.default.cli` names the vendor when
    // the runtime is unknown.
    return withAgentDefaults(
      {
        cli: resolveAutoVendor(resolveDefaultCli(config), vendorOverride, env),
      },
      config,
    );
  }

  if (override && JSON.stringify(override) === JSON.stringify(presetSpec)) {
    console.debug(
      `[resolve-agent-plan] ${agentId}: override is identical to preset entry (no-op).`,
    );
  }

  // A `<provider>/<model-id>` slug routes this role through that
  // `providers.<name>` endpoint; the model id is passed to the CLI as-is.
  const slashIdx = spec.model.indexOf("/");
  const owner = slashIdx === -1 ? undefined : spec.model.slice(0, slashIdx);
  if (isLlmProviderName(owner, config)) {
    return providerPlan(
      owner,
      spec.model.slice(slashIdx + 1),
      { effort: spec.effort, thinking: spec.thinking, memory: spec.memory },
      false,
      config,
      vendorOverride,
      env,
    );
  }

  // Registry lookup (built-in models + user inline models)
  const modelSpec = getModelSpec(
    spec.model,
    config.models as Record<string, unknown> | undefined,
  );
  if (!modelSpec) {
    throw new ConfigError(buildUnknownSlugError(spec.model, agentId));
  }

  // Defensive: api_only guard
  if (modelSpec.supports.api_only) {
    throw new ConfigError(
      `Model "${spec.model}" has api_only: true. CLI dispatch is not supported. Use a supported model.`,
    );
  }

  // Feature filter + vendorOverride
  const effectiveOverride =
    vendorOverride ?? env.OMA_RUNTIME_VENDOR?.trim().toLowerCase();

  let cli: RuntimeId = modelSpec.cli;
  // pi-specific cli_model override: pi addresses models by their `provider/id`
  // slug (the registry key), not the native CLI's bare `cli_model` form.
  let piCliModel: string | undefined;
  if (effectiveOverride === "pi") {
    // pi is a universal multi-provider proxy: it can dispatch any real-provider
    // model regardless of which native CLI owns it, so bypass the
    // native_dispatch_from gate. toPiModel throws ConfigError for
    // CLI-proprietary owners that pi cannot run.
    cli = "pi";
    piCliModel = toPiModel(spec.model);
  } else if (effectiveOverride) {
    if (
      modelSpec.supports.native_dispatch_from.includes(
        effectiveOverride as RuntimeId,
      )
    ) {
      cli = effectiveOverride as RuntimeId;
    } else {
      console.warn(
        `[resolve-agent-plan] ${agentId} agent: "${effectiveOverride}" is not in native_dispatch_from [${modelSpec.supports.native_dispatch_from.join(", ")}]. Falling back to external subprocess.`,
      );
    }
  }

  let finalEffort: EffortLevel | undefined = spec.effort as
    | EffortLevel
    | undefined;
  // Drop cli-session effort only for the native CLI (e.g. Claude Code, which
  // has no CLI effort flag). When dispatching via pi, effort is preserved and
  // translated to pi's `--thinking` level by plan-args, so keep it.
  if (
    cli !== "pi" &&
    modelSpec.supports.effort?.type === "cli-session" &&
    finalEffort !== undefined
  ) {
    console.warn(
      `[resolve-agent-plan] effort field is ignored for Claude CLI (cli-session model). Remove 'effort' from agents.${agentId} in .agents/oma-config.yaml.`,
    );
    finalEffort = undefined;
  }

  const plan: AgentPlan = {
    cli,
    cliModel: piCliModel ?? modelSpec.cli_model,
    spec: modelSpec,
  };

  if (finalEffort !== undefined) plan.effort = finalEffort;
  if (spec.thinking !== undefined) plan.thinking = spec.thinking;
  withAgentDefaults(plan, config);
  // A cli-session model (Claude Code) has no effort flag: a default is dropped
  // silently here, since the role never asked for one.
  if (
    cli !== "pi" &&
    modelSpec.supports.effort?.type === "cli-session" &&
    spec.effort === undefined
  )
    delete plan.effort;
  if (spec.memory !== undefined) plan.memory = spec.memory;

  return plan;
}

/**
 * Resolve the per-agent dispatch plan from oma-config.yaml.
 *
 * Loads the config layers, then resolves as `resolveAgentPlanFromConfig`
 * describes: the `agents.<id>` override first, otherwise the runtime
 * (`model_preset: auto`) or the chosen built-in preset.
 *
 * Throws ConfigError on a missing or unknown preset and on an unknown slug.
 */
export function resolveAgentPlan(
  agentId: string,
  vendorOverride?: string,
  env: NodeJS.ProcessEnv = process.env,
): AgentPlan {
  const cwd = process.cwd();
  const config = loadUserConfig(cwd, env);
  return resolveAgentPlanFromConfig(agentId, config, vendorOverride, env);
}
