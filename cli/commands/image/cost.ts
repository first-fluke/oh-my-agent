import readline from "node:readline";
import type { ImageConfig } from "./config.js";
import type { VendorProvider } from "./types.js";

export interface EstimateArgs {
  config: ImageConfig;
  providers: VendorProvider[];
  modelByVendor: Record<string, string | undefined>;
  quality: string;
  count: number;
  referenceCount?: number;
}

/**
 * Price of one image in US dollars. A model without a price of its own counts
 * like the dearest one of its vendor. That covers Codex too, which chooses the
 * model itself.
 */
export function imagePrice(
  config: ImageConfig,
  vendor: string,
  model: string,
  quality: string,
): number {
  const models = config.costGuardrail.perImageUsd[vendor] ?? {};
  const own = models[model];
  return Math.max(
    0,
    ...(own ? [own] : Object.values(models)).map(
      (prices) => prices[quality] ?? prices.auto ?? 0,
    ),
  );
}

export function estimateCost({
  config,
  providers,
  modelByVendor,
  quality,
  count,
}: EstimateArgs): number {
  let total = 0;
  for (const { name } of providers) {
    const model = modelByVendor[name] ?? config.vendors[name]?.model ?? "";
    total += imagePrice(config, name, model, quality) * count;
  }
  return total;
}

export function formatCost(cost: number): string {
  return `$${cost.toFixed(2)}`;
}

export type CostGate = "proceed" | "prompt" | "block-non-interactive";

// Decide how the cost guardrail applies before dispatch. Non-interactive
// callers (agents, CI) cannot answer a stdin prompt, so instead of silently
// auto-declining we block with an actionable message telling them to re-run
// with --yes after confirming with the user.
export function costGateDecision(args: {
  estimate: number;
  thresholdUsd: number;
  skipConfirm: boolean;
  isTTY: boolean;
}): CostGate {
  if (args.skipConfirm || args.estimate < args.thresholdUsd) return "proceed";
  return args.isTTY ? "prompt" : "block-non-interactive";
}

export async function promptConfirm(question: string): Promise<boolean> {
  if (!process.stdin.isTTY) return false;
  const rl = readline.createInterface({
    input: process.stdin,
    output: process.stderr,
  });
  try {
    const answer: string = await new Promise((resolve) => {
      rl.question(question, (a) => resolve(a));
    });
    return /^y(es)?$/i.test(answer.trim());
  } finally {
    rl.close();
  }
}
