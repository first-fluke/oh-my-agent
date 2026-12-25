import { exitCodeForStatus } from "../../utils/exit-codes.js";
export type Size = `${number}x${number}` | "auto";
export type Quality = "low" | "medium" | "high" | "auto";

export interface GenerateInput {
  prompt: string;
  size: Size;
  quality: Quality;
  n: number;
  model?: string;
  outDir: string;
  signal: AbortSignal;
  timeoutSec?: number;
  referenceImages?: ReferenceImage[];
  runShortid?: string;
}

export interface EditInput {
  /** A copy of the picture to change, in `workDir`. */
  picture: ReferenceImage;
  instruction: string;
  /** Folder of this attempt; nothing else is in it. */
  workDir: string;
  signal: AbortSignal;
  timeoutSec?: number;
}

export interface ReferenceImage {
  path: string;
  mime: "image/png" | "image/jpeg" | "image/gif" | "image/webp";
}

export interface StrategyAttempt {
  strategy: string;
  status: "ok" | "skipped" | "failed";
  reason?: string;
  duration_ms?: number;
}

export type ImageMime = "image/png" | "image/jpeg" | "image/webp" | "image/gif";

export interface GenerateResult {
  vendor: string;
  model: string;
  strategy: string;
  strategyAttempts: StrategyAttempt[];
  filePath: string;
  mime: ImageMime;
  durationMs: number;
  costUsd?: number;
  /** The `seed` the picture was asked with; only Pollinations takes one. */
  seed?: number;
}

export type HealthResult =
  | {
      ok: true;
      supportedModels: string[];
      estimatedCostPerImage?: Partial<Record<Quality, number>>;
      detail?: string;
    }
  | {
      ok: false;
      reason: "not-installed" | "not-authenticated" | "other";
      hint: string;
      setup?: {
        url?: string;
        envVar?: string;
        steps?: string[];
      };
    };

/** What a vendor can do with a request. `generate` and the doctor go by it. */
export interface VendorCapabilities {
  /** Reference pictures that one run can take; 0 for none. */
  maxReferences: number;
  /** "sent": the service gets WxH as a setting. "hint": only words in the prompt. */
  size: "sent" | "hint";
  /** Models that `--model` can pick; empty when the service picks. */
  models: readonly string[];
}

export interface VendorProvider {
  name: string;
  capabilities: VendorCapabilities;
  /** Who pays for a picture, in words. The prices come from the config. */
  billing: string;
  health(): Promise<HealthResult>;
  generate(input: GenerateInput): Promise<GenerateResult[]>;
  /** Changes an existing picture. Missing when the vendor cannot. */
  edit?(input: EditInput): Promise<GenerateResult>;
}

export type VendorError =
  | { kind: "not-installed"; hint: string }
  | { kind: "auth-required"; hint: string }
  | { kind: "invalid-input"; field: string; reason: string }
  | { kind: "safety-refused"; message: string }
  | { kind: "rate-limit"; retry_after_sec?: number }
  | { kind: "timeout"; after_ms: number }
  | { kind: "network"; retryable: boolean; cause: unknown }
  | { kind: "other"; cause?: unknown };

export interface ManifestRun {
  vendor: string;
  model: string;
  strategy: string;
  strategy_attempts: StrategyAttempt[];
  files: string[];
  /** One for each file, where the vendor takes a seed. */
  seeds?: number[];
  duration_ms: number;
  cost_usd?: number;
  status: "ok" | "failed" | "timeout" | "auth-required" | "safety-refused";
  error?: { kind: VendorError["kind"]; message: string };
}

export interface Manifest {
  schema_version: 1;
  timestamp: string;
  prompt?: string;
  prompt_sha256?: string;
  options: { size: string; quality: string; count: number };
  cost_estimate_usd: number;
  runs: ManifestRun[];
  reference_images?: string[];
  /** The picture that `oma image edit` changed. */
  source_image?: string;
}

export function exitForError(kind: VendorError["kind"] | undefined): number {
  // "ok" is not an error kind, so this only ever yields failure codes.
  return exitCodeForStatus(kind);
}
