import color from "picocolors";
import { type ImageConfig, loadConfig } from "./config.js";
import { imagePrice } from "./cost.js";
import { REFERENCE_RULE } from "./reference-guard.js";
import { defaultRegistry } from "./registry.js";
import { SIZE_RULE } from "./size-guard.js";
import type { VendorProvider } from "./types.js";

interface VendorCost {
  /** Who pays, in words. */
  billing: string;
  /** What the cost guardrail counts for one picture of the default model. */
  usdPerImage: number;
  /** The same for each model that `--model` can pick. */
  usdPerModel?: Record<string, number>;
}

function vendorCost(
  config: ImageConfig,
  { name, billing, capabilities }: VendorProvider,
): VendorCost {
  const price = (model: string) => imagePrice(config, name, model, "auto");
  return {
    billing,
    usdPerImage: price(config.vendors[name]?.model ?? ""),
    ...(capabilities.models.length > 0 && {
      usdPerModel: Object.fromEntries(
        capabilities.models.map((model) => [model, price(model)]),
      ),
    }),
  };
}

/** The two lines under a vendor: what it can do and what a picture costs. */
function describeVendor(
  config: ImageConfig,
  provider: VendorProvider,
): string[] {
  const { maxReferences, size, models } = provider.capabilities;
  const cost = vendorCost(config, provider);
  const can = [
    maxReferences > 0
      ? `reference pictures: up to ${maxReferences}`
      : "no reference pictures",
    size === "sent"
      ? "size: sent to the service"
      : "size: only a hint in the prompt",
    models.length > 0
      ? `model: --model, default ${config.vendors[provider.name]?.model}`
      : "model: the service picks it",
    provider.edit ? "edits pictures" : "cannot edit pictures",
  ].join("; ");
  const prices = cost.usdPerModel
    ? Object.entries(cost.usdPerModel)
        .map(([model, usd]) => `${model} $${usd}`)
        .join(", ")
    : `$${cost.usdPerImage}`;
  return [can, `cost: ${cost.billing}`, `estimate per picture: ${prices}`];
}

export async function runDoctor({
  opts,
}: {
  opts: Record<string, unknown>;
}): Promise<number> {
  const config = await loadConfig();
  const registry = defaultRegistry(config);
  const entries = await registry.listHealthy();
  const formatMode = (opts.format as string) ?? "text";

  if (formatMode === "json") {
    console.log(
      JSON.stringify({
        vendors: entries.map((e) => ({
          name: e.provider.name,
          health: e.health,
          capabilities: {
            ...e.provider.capabilities,
            edit: Boolean(e.provider.edit),
          },
          cost: vendorCost(config, e.provider),
        })),
        limits: { size: SIZE_RULE, reference: REFERENCE_RULE },
      }),
    );
  } else {
    console.log(color.bold("Image vendors:"));
    for (const e of entries) {
      if (e.health.ok) {
        console.log(
          `  ${color.green("✓")} ${e.provider.name}: ${e.health.detail ?? "ok"}`,
        );
      } else {
        console.log(
          `  ${color.yellow("!")} ${e.provider.name}: ${e.health.hint}`,
        );
        const s = e.health.setup;
        if (s?.url) {
          console.log(`    ${color.cyan(s.url)}`);
        }
        for (const step of s?.steps ?? []) {
          console.log(`    ${color.dim("→")} ${step}`);
        }
      }
      // Also for a vendor that is not ready: it helps to choose what to set up.
      for (const line of describeVendor(config, e.provider)) {
        console.log(`      ${line}`);
      }
    }
    console.log(`--size: ${SIZE_RULE}`);
    console.log(`--reference: ${REFERENCE_RULE}`);
  }

  const hasHealthy = entries.some((e) => e.health.ok);
  return hasHealthy ? 0 : 5;
}
