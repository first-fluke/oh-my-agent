import { isOpencodeFamily } from "../../../packages/vendors/opencode-family.js";
import type { VendorConfig } from "../platform/agent-config.js";
import { wrapAgyInvocationForAcp } from "./runtime-dispatch/agy-acp.js";
import {
  ConfigError,
  UnknownModelError,
} from "./runtime-dispatch/config-error.js";
import {
  detectRuntimeVendor,
  resolveAutoVendor,
} from "./runtime-dispatch/detect.js";
import { applyLlmProvider } from "./runtime-dispatch/free-invocation.js";
import {
  buildExternalInvocation,
  buildNativeInvocation,
  type InvocationOptions,
  NATIVE_DISPATCH,
} from "./runtime-dispatch/invocations.js";
import { planModel, planThinkingArgs } from "./runtime-dispatch/plan-args.js";
import { resolveAgentPlan } from "./runtime-dispatch/resolve-plan.js";
import { resolveRestrictionArgs } from "./runtime-dispatch/restrictions.js";
import type {
  AgentPlan,
  DispatchPlan,
  Invocation,
} from "./runtime-dispatch/types.js";

export { ConfigError } from "./runtime-dispatch/config-error.js";
export { detectRuntimeVendor } from "./runtime-dispatch/detect.js";
export { resolveAgentPlan } from "./runtime-dispatch/resolve-plan.js";
export type { Invocation } from "./runtime-dispatch/types.js";

/** Model flag of each dispatch target, used when the vendor config names none. */
const MODEL_FLAG: Record<string, string> = {
  antigravity: "--model",
  claude: "--model",
  codex: "-m",
  cursor: "--model",
  grok: "-m",
  kilo: "-m",
  kimi: "-m",
  kiro: "--model",
  opencode: "-m",
  pi: "--model",
  qoder: "--model",
  qwen: "-m",
};

/**
 * The per-agent plan from oma-config and the built-in presets, or null when it
 * is missing or names another CLI: the vendor config's own defaults apply then.
 * An unknown model of this very CLI is an error: another model would do the
 * work and nobody would notice.
 */
function resolveConfiguredPlan(
  agentId: string,
  targetVendor: string,
  runtimeVendor: string,
  env: NodeJS.ProcessEnv,
): AgentPlan | null {
  try {
    // Only pi overrides the plan's CLI: it proxies every provider's models.
    let plan = resolveAgentPlan(
      agentId,
      [targetVendor, runtimeVendor].includes("pi") ? "pi" : undefined,
      env,
    );
    // A provider route follows the dispatch target, not the runtime.
    if (plan.provider) plan = resolveAgentPlan(agentId, targetVendor, env);
    // An inherited plan follows the target too and never injects a model.
    const cli = plan.cliModel
      ? plan.cli
      : resolveAutoVendor(undefined, targetVendor, env);
    if (cli === targetVendor) return { ...plan, cli };
    console.warn(
      `[runtime-dispatch] ${agentId}: resolved model targets ${cli}, but dispatch target is ${targetVendor}; using ${targetVendor} vendor defaults.`,
    );
  } catch (err) {
    if (!(err instanceof ConfigError)) throw err;
    if (err instanceof UnknownModelError && err.vendor === targetVendor)
      throw err;
    console.warn(
      `[runtime-dispatch] ${agentId}: ${err.message} — falling back to vendor config defaults`,
    );
  }
  return null;
}

/**
 * The model that `planDispatch` passes to the CLI for an agent, or undefined
 * when the CLI picks its own.
 */
export function plannedModel(
  agentId: string,
  targetVendor: string,
  vendorConfig: VendorConfig,
  env: NodeJS.ProcessEnv = process.env,
): string | undefined {
  const plan = resolveConfiguredPlan(
    agentId,
    targetVendor,
    detectRuntimeVendor(env),
    env,
  );
  return plan ? planModel(plan) : vendorConfig.default_model;
}

export interface PlanDispatchOptions extends InvocationOptions {
  /** Launch with this model, spelled as the target CLI expects it. Replaces the
   * configured per-agent plan, so its effort and provider route do not apply. */
  model?: string;
}

export function planDispatch(
  agentId: string,
  targetVendor: string,
  vendorConfig: VendorConfig,
  promptFlag: string | null,
  promptContent: string,
  env: NodeJS.ProcessEnv = process.env,
  options: PlanDispatchOptions = {},
): DispatchPlan {
  const { readOnly = false, editOnly = false, restricted, workspace } = options;
  const restrictions = { readOnly, editOnly, restricted, workspace };
  if (options.model !== undefined && !options.model.trim())
    throw new ConfigError("explicit model must not be empty.");
  // Before the config-fallback catch below and any vendor capability probe.
  resolveRestrictionArgs(targetVendor, vendorConfig, restrictions);

  const runtimeVendor = detectRuntimeVendor(env);
  const plan = options.model
    ? null
    : resolveConfiguredPlan(agentId, targetVendor, runtimeVendor, env);
  const model = options.model?.trim() ?? (plan ? planModel(plan) : undefined);
  const modelFlag = vendorConfig.model_flag ?? MODEL_FLAG[targetVendor];
  if (model && !modelFlag)
    throw new ConfigError(
      `explicit model for vendor '${targetVendor}': no model flag is known; set vendors.${targetVendor}.model_flag.`,
    );
  const config: VendorConfig =
    model || plan
      ? { ...vendorConfig, model_flag: modelFlag, default_model: model }
      : vendorConfig;

  if (runtimeVendor === "qwen")
    console.warn(
      "[runtime-dispatch] qwen runtime: all agents dispatched as external subprocess",
    );
  const native =
    runtimeVendor === targetVendor ? NATIVE_DISPATCH[targetVendor] : undefined;
  const invocation: Invocation = native
    ? buildNativeInvocation(
        targetVendor,
        agentId,
        promptContent,
        config,
        restrictions,
      )
    : buildExternalInvocation(
        targetVendor,
        config,
        promptFlag,
        promptContent,
        // Only the opencode family resolves a persona file through --agent.
        isOpencodeFamily(targetVendor) ? agentId : undefined,
        restrictions,
      );
  if (plan) invocation.args.push(...planThinkingArgs(plan));
  if (plan?.provider)
    applyLlmProvider({
      invocation,
      vendor: targetVendor,
      provider: plan.provider,
      env,
      workspace,
      fromPreset: plan.providerFromPreset === true,
    });
  return {
    mode: native ? "native" : "external",
    runtimeVendor,
    targetVendor,
    reason:
      native?.reason ??
      (runtimeVendor === "qwen"
        ? "qwen runtime has no native parallel dispatch"
        : runtimeVendor === "unknown"
          ? "runtime vendor not detected"
          : "cross-vendor or unsupported native path"),
    // agy subagents run over ACP, never in print mode (see agy-acp.ts).
    invocation:
      targetVendor === "antigravity"
        ? wrapAgyInvocationForAcp(invocation)
        : invocation,
  };
}
