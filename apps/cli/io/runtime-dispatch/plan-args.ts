import { toPiThinking } from "./pi-model-map.js";
import type { AgentPlan } from "./types.js";

/**
 * agy publishes its effort dial as a parenthesised tier on the model name.
 * `xhigh` uses "XHigh" where agy publishes it and "High" elsewhere.
 */
const AGY_TIERS: Record<string, string[]> = {
  low: ["low"],
  medium: ["medium"],
  high: ["high"],
  xhigh: ["xhigh", "high"],
};
const TIER_NAMES: Record<string, string> = {
  low: "Low",
  medium: "Medium",
  high: "High",
  xhigh: "XHigh",
};

/**
 * The model a plan asks for, spelled for its CLI. For agy, an effort swaps the
 * tier suffix, but only for a tier agy publishes: an unknown one is rejected.
 */
export function planModel(plan: AgentPlan): string | undefined {
  const effort = plan.spec?.supports.effort;
  if (plan.cli !== "antigravity" || effort?.type !== "granular")
    return plan.cliModel;
  const tier = AGY_TIERS[plan.effort ?? ""]?.find((level) =>
    (effort.levels as string[]).includes(level),
  );
  return tier
    ? plan.cliModel?.replace(/\s*\([^()]*\)$/, ` (${TIER_NAMES[tier]})`)
    : plan.cliModel;
}

/** Effort and thinking flags that ride beside the model. */
export function planThinkingArgs(plan: AgentPlan): string[] {
  // Never written to .codex/config.toml: the user's own sessions read that file.
  if (plan.cli === "codex" && plan.effort)
    return ["-c", `model_reasoning_effort="${plan.effort}"`];
  // Claude Code's lowest level is `low`. A level that the model lacks runs as
  // the next lower one: https://code.claude.com/docs/en/model-config
  if (plan.cli === "claude" && plan.effort)
    return ["--effort", plan.effort === "none" ? "low" : plan.effort];
  if (plan.cli === "pi" && plan.cliModel) {
    const level = toPiThinking(plan);
    return level ? ["--thinking", level] : [];
  }
  if (
    plan.cli !== "qwen" ||
    plan.spec?.supports.effort?.type !== "binary-thinking"
  )
    return [];
  const thinking =
    plan.thinking ?? (plan.effort && ["high", "xhigh"].includes(plan.effort));
  return thinking === undefined
    ? []
    : [thinking ? "--thinking" : "--no-thinking"];
}
