import { ConfigError } from "./config-error.js";
import type { AgentPlan } from "./types.js";

/**
 * Registry owners whose models pi can actually run. pi proxies real LLM
 * providers; CLI-proprietary owners (cursor, kiro, qwen, antigravity) name
 * models that exist only inside their own CLIs.
 */
const PI_RUNNABLE_PROVIDERS = new Set(["anthropic", "openai", "google"]);

/**
 * pi's `--model` takes the registry slug (`owner/slug`) as it is and matches it
 * against the user's authenticated catalog; an unknown slug fails in pi.
 */
export function toPiModel(slug: string): string {
  const [owner = ""] = slug.split("/");
  if (owner === slug || PI_RUNNABLE_PROVIDERS.has(owner)) return slug;
  throw new ConfigError(
    `Model "${slug}" cannot be dispatched via pi: "${owner}" is a CLI-proprietary ` +
      `owner, not an LLM provider pi proxies to. Use a real-provider preset ` +
      `(claude, codex, or mixed) when dispatching agents through pi.`,
  );
}

/** pi's `--thinking` level: oma's effort, with `none` spelled `off`. */
export function toPiThinking(plan: AgentPlan) {
  if (plan.thinking === false || plan.effort === "none") return "off";
  return plan.effort ?? (plan.thinking ? "high" : null);
}
