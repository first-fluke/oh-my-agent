// What `generate` and `edit` share: the health check, the cost confirmation,
// cancellation, and turning a vendor's result or failure into a manifest run.
import color from "picocolors";
import type { ImageConfig } from "./config.js";
import { costGateDecision, formatCost, promptConfirm } from "./cost.js";
import type { Messages } from "./messages.js";
import {
  exitForError,
  type GenerateResult,
  type HealthResult,
  type ManifestRun,
  type VendorError,
  type VendorProvider,
} from "./types.js";

export interface ProviderHealth {
  provider: VendorProvider;
  health: HealthResult;
}

export function checkHealth(
  providers: VendorProvider[],
): Promise<ProviderHealth[]> {
  return Promise.all(
    providers.map(async (provider) => ({
      provider,
      health: await provider.health().catch((err) => ({
        ok: false as const,
        reason: "other" as const,
        hint: (err as Error).message,
      })),
    })),
  );
}

export function printAuthFailure(
  results: ProviderHealth[],
  msgs: Messages,
): void {
  console.error(color.red(msgs.authFailureHeader));
  for (const { provider, health } of results) {
    if (!health.ok) console.error(`  ${provider.name}: ${health.hint}`);
  }
  console.error(color.cyan(msgs.runDoctor));
}

/** False when the run must not start: declined, or nobody could be asked. */
export async function confirmCost(
  estimate: number,
  config: ImageConfig,
  skipConfirm: boolean,
  msgs: Messages,
): Promise<boolean> {
  const gate = costGateDecision({
    estimate,
    thresholdUsd: config.costGuardrail.estimateThresholdUsd,
    skipConfirm,
    isTTY: Boolean(process.stdin.isTTY),
  });
  if (gate === "block-non-interactive") {
    console.error(
      color.red(msgs.costConfirmNonInteractive(formatCost(estimate))),
    );
    return false;
  }
  if (gate === "prompt") {
    const proceed = await promptConfirm(msgs.costConfirm(formatCost(estimate)));
    if (!proceed) console.error(color.yellow(msgs.costDeclined));
    return proceed;
  }
  return true;
}

/** A signal that SIGINT and SIGTERM abort, until `dispose`. */
export function onInterrupt(): { signal: AbortSignal; dispose(): void } {
  const controller = new AbortController();
  const abort = () => controller.abort();
  process.on("SIGINT", abort);
  process.on("SIGTERM", abort);
  return {
    signal: controller.signal,
    dispose() {
      process.off("SIGINT", abort);
      process.off("SIGTERM", abort);
    },
  };
}

/** One vendor's turn as a manifest run; its failure is a run, not a throw. */
export async function runVendor(
  vendor: string,
  work: () => Promise<GenerateResult[]>,
): Promise<ManifestRun> {
  const started = Date.now();
  try {
    const results = await work();
    return {
      vendor,
      model: results[0]?.model ?? "unknown",
      strategy: results[0]?.strategy ?? vendor,
      // Every result of one call shares the same attempts chain.
      strategy_attempts: results[0]?.strategyAttempts ?? [],
      files: results.map((r) => r.filePath),
      seeds: results.every((r) => r.seed === undefined)
        ? undefined
        : results.flatMap((r) => r.seed ?? []),
      duration_ms: Date.now() - started,
      cost_usd:
        results.reduce((acc, r) => acc + (r.costUsd ?? 0), 0) || undefined,
      status: "ok",
    };
  } catch (err) {
    const ve = classifyError(err);
    return {
      vendor,
      model: "unknown",
      strategy: "unknown",
      strategy_attempts: [],
      files: [],
      duration_ms: Date.now() - started,
      status: statusFromError(ve),
      error: { kind: ve.kind, message: errorMessage(ve) },
    };
  }
}

export function aggregateExitCode(failures: ManifestRun[]): number {
  for (const f of failures) {
    const code = exitForError(f.error?.kind);
    if (code !== 1) return code;
  }
  return 1;
}

function classifyError(err: unknown): VendorError {
  if (err && typeof err === "object" && "kind" in err) {
    return err as VendorError;
  }
  if (err instanceof Error && err.name === "AbortError") {
    return { kind: "timeout", after_ms: 0 };
  }
  return { kind: "other", cause: err };
}

function errorMessage(err: VendorError): string {
  switch (err.kind) {
    case "not-installed":
    case "auth-required":
      return err.hint;
    case "invalid-input":
      return `${err.field}: ${err.reason}`;
    case "safety-refused":
      return err.message;
    case "rate-limit":
      return `rate-limited${err.retry_after_sec ? ` (retry after ${err.retry_after_sec}s)` : ""}`;
    case "timeout":
      return `timed out after ${err.after_ms}ms`;
    case "network":
      return `network error${err.retryable ? " (retryable)" : ""}`;
    default:
      return (err.cause as Error | undefined)?.message ?? "unknown error";
  }
}

function statusFromError(err: VendorError): ManifestRun["status"] {
  switch (err.kind) {
    case "safety-refused":
      return "safety-refused";
    case "auth-required":
      return "auth-required";
    case "timeout":
      return "timeout";
    default:
      return "failed";
  }
}
