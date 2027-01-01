import color from "picocolors";
import { loadConfig } from "./config.js";
import { estimateCost } from "./cost.js";
import { startHeartbeat } from "./heartbeat.js";
import { writeManifest } from "./manifest.js";
import { getMessages } from "./messages.js";
import { makeRunId } from "./naming.js";
import { resolveOutDir } from "./path-guard.js";
import {
  type ValidatedReference,
  validateReferenceImages,
} from "./reference-guard.js";
import { defaultRegistry } from "./registry.js";
import {
  aggregateExitCode,
  checkHealth,
  confirmCost,
  onInterrupt,
  printAuthFailure,
  runVendor,
} from "./run.js";
import { validateSize } from "./size-guard.js";
import type {
  GenerateInput,
  ManifestRun,
  VendorError,
  VendorProvider,
} from "./types.js";

export interface RunGenerateOptions {
  prompt: string;
  opts: Record<string, unknown>;
}

export async function runGenerate({
  prompt,
  opts,
}: RunGenerateOptions): Promise<number> {
  const config = await loadConfig();
  const msgs = getMessages(config.language);

  if (!prompt || prompt.trim().length === 0) {
    console.error(color.red(msgs.promptRequired));
    return 4;
  }

  const vendorFlag = (opts.vendor as string) ?? config.defaultVendor;
  const sizeInput = (opts.size as string) ?? config.defaultSize;
  const sizeCheck = validateSize(sizeInput);
  if (!sizeCheck.ok) {
    console.error(color.red(msgs.invalidSize(sizeCheck.reason)));
    return 4;
  }
  const size = sizeCheck.size;
  const quality = (opts.quality as string) ?? config.defaultQuality;
  const count = opts.count
    ? Number.parseInt(opts.count as string, 10)
    : config.defaultCount;
  const timeoutSec = opts.timeout
    ? Number.parseInt(opts.timeout as string, 10)
    : config.defaultTimeoutSec;
  const dryRun = Boolean(opts.dryRun);
  const formatMode = (opts.format as string) ?? "text";
  const skipConfirm = Boolean(opts.yes) || process.env.OMA_IMAGE_YES === "1";
  const includePromptInManifest =
    (opts.promptInManifest as boolean | undefined) ?? true;

  if (!Number.isFinite(count) || count < 1 || count > 5) {
    console.error(color.red(msgs.countOutOfRange));
    return 4;
  }

  const referenceInput = normalizeReferenceOption(opts.reference);
  let references: ValidatedReference[] = [];
  if (referenceInput.length > 0) {
    try {
      references = await validateReferenceImages(referenceInput);
    } catch (err) {
      if (err && typeof err === "object" && (err as VendorError).kind) {
        const ve = err as VendorError;
        console.error(
          color.red(
            `invalid --reference: ${ve.kind === "invalid-input" ? ve.reason : String(ve.kind)}`,
          ),
        );
      } else {
        console.error(color.red((err as Error).message));
      }
      return 4;
    }
  }

  const providers = defaultRegistry(config).list();
  const requested = resolveRequestedProviders(vendorFlag, providers);
  if (requested.length === 0) {
    console.error(color.red(msgs.unknownVendor(vendorFlag)));
    return 4;
  }

  const takesReferences = (p: VendorProvider): boolean =>
    references.length === 0 ||
    p.capabilities.maxReferences >= references.length;

  // A vendor that cannot take the pictures is refused before anything runs:
  // at once when it was asked for by name or by `all`, and left out by `auto`
  // unless no vendor is left.
  const refused =
    vendorFlag === "auto"
      ? !requested.some(takesReferences)
      : !requested.every(takesReferences);
  if (refused) {
    console.error(
      color.red(
        referenceRefusal(
          requested.filter((p) => !takesReferences(p)),
          providers.filter(takesReferences),
          references.length,
        ),
      ),
    );
    return 4;
  }

  const healthResults = await checkHealth(requested);

  const healthy = healthResults.filter((r) => r.health.ok);
  const unhealthy = healthResults.filter((r) => !r.health.ok);

  if (vendorFlag === "all") {
    if (unhealthy.length > 0) {
      printAuthFailure(unhealthy, msgs);
      return 5;
    }
  } else if (vendorFlag === "auto") {
    if (healthy.length === 0) {
      printAuthFailure(healthResults, msgs);
      return 5;
    }
  } else {
    if (healthy.length === 0) {
      printAuthFailure(healthResults, msgs);
      return 5;
    }
  }

  let runProviders = healthy.map((h) => h.provider);

  // `auto` leaves out a ready vendor that cannot take the pictures. When none
  // of the ready ones can, say what the others need to get ready.
  const unable = runProviders.filter((p) => !takesReferences(p));
  runProviders = runProviders.filter(takesReferences);
  if (runProviders.length === 0) {
    printAuthFailure(
      healthResults.filter((r) => takesReferences(r.provider)),
      msgs,
    );
    console.error(
      color.yellow(
        `(${unable.map((p) => p.name).join(", ")} is ready but cannot take ${references.length} reference picture(s).)`,
      ),
    );
    return 5;
  }
  // `all` runs its vendors together, to compare them. `auto` makes the image
  // with the first one and goes on to the next one only when that fails.
  const rounds =
    vendorFlag === "auto" ? runProviders.map((p) => [p]) : [runProviders];
  let running = (rounds[0] ?? []).map((p) => p.name);
  const runId = makeRunId();
  const compare = running.length > 1;
  const outDir = resolveOutDir({
    outFlag: opts.out as string | undefined,
    allowExternal: Boolean(opts.allowExternalOut),
    defaultBase: config.defaultOutputDir,
    runId,
    compare,
    singleFolderPattern: config.naming.singleFolderPattern,
    compareFolderPattern: config.compare.folderPattern,
  });

  const modelByVendor: Record<string, string | undefined> = {};
  for (const p of runProviders) {
    modelByVendor[p.name] =
      (opts.model as string | undefined) ??
      (config.vendors[p.name]?.model as string | undefined);
  }

  // Any round can be the one that delivers, so the dearest one counts.
  const costEstimate = Math.max(
    ...rounds.map((providers) =>
      estimateCost({
        config,
        providers,
        modelByVendor,
        quality,
        count,
        referenceCount: references.length,
      }),
    ),
  );

  const plan = {
    prompt,
    vendors: running,
    compare,
    size,
    quality,
    count,
    outDir,
    costEstimate,
    timeoutSec,
    referenceImages: references.map((r) => r.absolutePath),
  };

  if (dryRun) {
    console.log(color.cyan(msgs.dryRunHeader));
    console.log(JSON.stringify(plan, null, 2));
    return 0;
  }

  if (!(await confirmCost(costEstimate, config, skipConfirm, msgs))) return 1;

  const interrupt = onInterrupt();

  const startedAt = Date.now();
  const hb = startHeartbeat({
    message: (elapsed) => msgs.heartbeat(running.join("+"), elapsed),
  });

  const referenceImages =
    references.length > 0
      ? references.map((r) => ({ path: r.absolutePath, mime: r.mime }))
      : undefined;
  const referenceImagePaths = referenceImages?.map((r) => r.path);

  const runs: ManifestRun[] = [];
  for (const round of rounds) {
    running = round.map((p) => p.name);
    console.error(color.cyan(msgs.using(running.join(", "))));
    const outcomes = await Promise.all(
      round.map((p) =>
        runVendor(p.name, () =>
          p.generate({
            prompt,
            size,
            quality: quality as GenerateInput["quality"],
            n: count,
            model: modelByVendor[p.name],
            outDir,
            signal: interrupt.signal,
            timeoutSec,
            referenceImages,
            runShortid: runId.shortid,
          }),
        ),
      ),
    );
    runs.push(...outcomes);
    // A prompt that one vendor refuses is not taken to the next one.
    const done = outcomes.some(
      ({ status }) => status === "ok" || status === "safety-refused",
    );
    if (done || interrupt.signal.aborted) break;
  }

  hb.stop();
  interrupt.dispose();

  const manifestPath = await writeManifest({
    outDir,
    runId,
    prompt,
    includePrompt: includePromptInManifest,
    options: { size, quality, count },
    costEstimate,
    runs,
    startedAt,
    referenceImages: referenceImagePaths,
  });

  const successes = runs.filter((r) => r.status === "ok");
  const failures = runs.filter((r) => r.status !== "ok");

  if (formatMode === "json") {
    console.log(
      JSON.stringify({
        exitCode: successes.length > 0 ? 0 : aggregateExitCode(failures),
        manifestPath,
        runs,
      }),
    );
  } else {
    for (const r of runs) {
      if (r.status === "ok") {
        console.error(
          color.green(msgs.runOk(r.vendor, r.duration_ms, r.files[0] ?? "")),
        );
      } else {
        console.error(
          color.yellow(
            msgs.runFailed(
              r.vendor,
              r.error?.kind ?? "other",
              r.error?.message ?? "",
            ),
          ),
        );
      }
    }
    console.error(color.cyan(msgs.manifestWritten(manifestPath)));
  }

  if (successes.length > 0) return 0;
  return aggregateExitCode(failures);
}

function resolveRequestedProviders(
  vendorFlag: string,
  providers: VendorProvider[],
): VendorProvider[] {
  if (vendorFlag === "auto" || vendorFlag === "all") return providers;
  return providers.filter((p) => p.name === vendorFlag);
}

function normalizeReferenceOption(raw: unknown): string[] {
  if (!raw) return [];
  if (Array.isArray(raw)) {
    return raw
      .flatMap((r) => String(r).split(","))
      .map((s) => s.trim())
      .filter(Boolean);
  }
  return String(raw)
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);
}

function referenceRefusal(
  refusing: VendorProvider[],
  able: VendorProvider[],
  count: number,
): string {
  const reasons = refusing.map(({ name, capabilities }) =>
    capabilities.maxReferences === 0
      ? `--reference is not supported by ${name}`
      : `${name} takes at most ${capabilities.maxReferences} reference pictures, not ${count}`,
  );
  const hint =
    able.length > 0
      ? `Use --vendor ${able.map((p) => p.name).join(" or --vendor ")}.`
      : "No enabled vendor takes them.";
  return `${reasons.join("; ")}. ${hint}`;
}
