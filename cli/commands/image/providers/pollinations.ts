import { randomInt } from "node:crypto";
import { writeFile } from "node:fs/promises";
import path from "node:path";
import type { ImageConfig } from "../config.js";
import { imagePrice } from "../cost.js";
import { buildOutputFilename, shortId } from "../naming.js";
import type {
  GenerateInput,
  GenerateResult,
  HealthResult,
  VendorCapabilities,
  VendorError,
  VendorProvider,
} from "../types.js";

// Endpoint uses the OpenAI-compatible /v1/images/generations surface.
// Legacy image.pollinations.ai/prompt/ ignores the model= parameter entirely —
// we avoid it on purpose. API key is required (sk_ for server, pk_ for client).
const API_URL = "https://gen.pollinations.ai/v1/images/generations";
const DEFAULT_MODEL = "flux";
// The largest `seed` the API takes (https://gen.pollinations.ai/openapi.json).
const MAX_SEED = 2147483647;

const MODELS = [
  "flux",
  "zimage",
  "klein",
  "kontext",
  "qwen-image",
  "wan-image",
  "gptimage",
  "gptimage-large",
  "gpt-image-2",
];
// Models that only bought pollen pays for, from
// https://gen.pollinations.ai/image/models (`paid_only`) on 2026-12-25.
const BOUGHT_POLLEN_ONLY = [
  "qwen-image",
  "wan-image",
  "gptimage",
  "gptimage-large",
  "gpt-image-2",
];

// Every image is paid from the account's pollen balance; none is free.
function cheapest(config: ImageConfig | undefined): string {
  if (!config) return "see oma image doctor";
  const prices = MODELS.map((model) => ({
    model,
    price: imagePrice(config, "pollinations", model, "auto"),
  }))
    .sort((a, b) => a.price - b.price)
    .slice(0, 2)
    .map(({ model, price }) => `${model} ${price}`);
  return `${prices.join(", ")} pollen per image`;
}

export class PollinationsProvider implements VendorProvider {
  readonly name = "pollinations";
  // A reference picture would have to be at a public URL, so none is taken.
  readonly capabilities: VendorCapabilities = {
    maxReferences: 0,
    size: "sent",
    models: MODELS,
  };
  readonly billing =
    `paid from your pollen balance (1 pollen = $1); only bought pollen pays for ${BOUGHT_POLLEN_ONLY.join(", ")}`;

  constructor(private config?: ImageConfig) {}

  async health(): Promise<HealthResult> {
    const apiKey = process.env.POLLINATIONS_API_KEY;
    if (!apiKey) {
      return {
        ok: false,
        reason: "not-authenticated",
        hint: "Set POLLINATIONS_API_KEY",
        setup: {
          url: "https://enter.pollinations.ai/sign-in",
          envVar: "POLLINATIONS_API_KEY",
          steps: [
            "Sign in with Google/GitHub (free).",
            "Open 'API Keys' → 'Create secret key' → copy `sk_...`.",
            'export POLLINATIONS_API_KEY="sk_..."',
            `Images are paid from your pollen balance (1 pollen = $1): ${cheapest(this.config)}.`,
          ],
        },
      };
    }
    return {
      ok: true,
      supportedModels: MODELS,
      estimatedCostPerImage: this.config && {
        auto: imagePrice(
          this.config,
          this.name,
          this.config.vendors.pollinations?.model ?? DEFAULT_MODEL,
          "auto",
        ),
      },
      detail: `paid from your pollen balance: ${cheapest(this.config)}`,
    };
  }

  async generate(input: GenerateInput): Promise<GenerateResult[]> {
    const apiKey = process.env.POLLINATIONS_API_KEY;
    if (!apiKey) {
      throw {
        kind: "auth-required",
        hint: "Set POLLINATIONS_API_KEY",
      } as VendorError;
    }
    const model =
      input.model ?? this.config?.vendors.pollinations?.model ?? DEFAULT_MODEL;
    const timeoutMs = (input.timeoutSec ?? 180) * 1000;

    const results: GenerateResult[] = [];
    const runShortid = input.runShortid ?? shortId();
    // Without a seed of its own, a request that was made before is answered
    // with the same picture.
    const firstSeed = randomInt(0, MAX_SEED - input.n);
    for (let i = 0; i < input.n; i += 1) {
      const started = Date.now();
      const seed = firstSeed + i;
      const bytes = await generateOne({
        apiKey,
        model,
        prompt: input.prompt,
        size: normalizeSize(input.size),
        // "auto" keeps the service's default, "medium", which the prices count.
        quality: input.quality === "auto" ? undefined : input.quality,
        seed,
        signal: input.signal,
        timeoutMs,
        cheapestModels: cheapest(this.config),
      });
      const ext = bytes[0] === 0x89 ? "png" : "jpg";
      const name = buildOutputFilename({
        vendor: this.name,
        model,
        runShortid,
        index: i,
        total: input.n,
        ext,
      });
      const filePath = path.join(input.outDir, name);
      await writeFile(filePath, bytes);
      results.push({
        vendor: this.name,
        model,
        strategy: "pollinations-api",
        strategyAttempts: [
          {
            strategy: "pollinations-api",
            status: "ok",
            duration_ms: Date.now() - started,
          },
        ],
        filePath,
        mime: ext === "png" ? "image/png" : ("image/jpeg" as "image/png"),
        durationMs: Date.now() - started,
        seed,
        costUsd:
          this.config &&
          imagePrice(this.config, this.name, model, input.quality),
      });
    }
    return results;
  }
}

interface GenerateOneArgs {
  apiKey: string;
  model: string;
  prompt: string;
  size: string;
  quality?: string;
  seed: number;
  signal: AbortSignal;
  timeoutMs: number;
  cheapestModels: string;
}

async function generateOne(args: GenerateOneArgs): Promise<Buffer> {
  const timeoutController = new AbortController();
  const timer = setTimeout(() => timeoutController.abort(), args.timeoutMs);
  const signal = anySignal([args.signal, timeoutController.signal]);
  try {
    const res = await fetch(API_URL, {
      method: "POST",
      headers: {
        Authorization: `Bearer ${args.apiKey}`,
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        model: args.model,
        prompt: args.prompt,
        n: 1,
        size: args.size,
        quality: args.quality,
        seed: args.seed,
        response_format: "b64_json",
      }),
      signal,
    });

    if (res.status === 401) {
      throw {
        kind: "auth-required",
        hint: "POLLINATIONS_API_KEY invalid or revoked",
      } as VendorError;
    }
    if (res.status === 429) {
      const retry = Number(res.headers.get("retry-after") ?? "0") || undefined;
      throw { kind: "rate-limit", retry_after_sec: retry } as VendorError;
    }
    if (!res.ok) {
      const body = await res.text().catch(() => "");
      const msg = (() => {
        try {
          return JSON.parse(body).error?.message ?? body;
        } catch {
          return body;
        }
      })();
      if (res.status === 402) {
        throw {
          kind: "invalid-input",
          field: "model",
          reason: `your pollen balance does not pay for ${args.model}: ${msg} Cheapest models: ${args.cheapestModels}.`,
        } as VendorError;
      }
      throw {
        kind: "other",
        cause: new Error(`HTTP ${res.status}: ${String(msg).slice(0, 400)}`),
      } as VendorError;
    }

    const json = (await res.json()) as {
      data?: Array<{ b64_json?: string; url?: string }>;
    };
    const first = json.data?.[0];
    if (first?.b64_json) return Buffer.from(first.b64_json, "base64");
    if (first?.url) {
      const imgRes = await fetch(first.url, { signal });
      if (!imgRes.ok) {
        throw {
          kind: "other",
          cause: new Error(`Failed to fetch image URL: ${imgRes.status}`),
        } as VendorError;
      }
      return Buffer.from(await imgRes.arrayBuffer());
    }
    throw {
      kind: "other",
      cause: new Error("No image data in response"),
    } as VendorError;
  } catch (err) {
    if (err && typeof err === "object" && "kind" in err) throw err;
    if ((err as Error).name === "AbortError") {
      if (timeoutController.signal.aborted) {
        throw { kind: "timeout", after_ms: args.timeoutMs } as VendorError;
      }
      throw { kind: "other", cause: err } as VendorError;
    }
    throw { kind: "network", retryable: true, cause: err } as VendorError;
  } finally {
    clearTimeout(timer);
  }
}

function normalizeSize(size: string): string {
  if (size === "auto" || !/^\d+x\d+$/.test(size)) return "1024x1024";
  return size;
}

function anySignal(signals: AbortSignal[]): AbortSignal {
  const controller = new AbortController();
  for (const s of signals) {
    if (s.aborted) {
      controller.abort();
      break;
    }
    s.addEventListener("abort", () => controller.abort(), { once: true });
  }
  return controller.signal;
}
