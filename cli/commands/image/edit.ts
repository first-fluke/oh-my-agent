import {
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import color from "picocolors";
import { loadConfig } from "./config.js";
import { estimateCost } from "./cost.js";
import { type Dimensions, imageDimensions } from "./dimensions.js";
import { startHeartbeat } from "./heartbeat.js";
import { writeManifest } from "./manifest.js";
import { getMessages } from "./messages.js";
import { makeRunId } from "./naming.js";
import { resolveOutDir } from "./path-guard.js";
import { sniffImageFormat } from "./providers/antigravity.js";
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
import type { ManifestRun, VendorError } from "./types.js";

export interface RunEditOptions {
  picture: string;
  instruction: string;
  opts: Record<string, unknown>;
}

interface PictureFacts {
  size: Dimensions | null;
  mime: string;
}

export async function runEdit({
  picture,
  instruction,
  opts,
}: RunEditOptions): Promise<number> {
  const config = await loadConfig();
  const msgs = getMessages(config.language);
  if (!instruction.trim()) {
    console.error(color.red(msgs.promptRequired));
    return 4;
  }

  // Which vendor can do it is settled before anything is spent. `all` compares
  // new pictures; an edit changes one picture once.
  const configured =
    config.defaultVendor === "all" ? "auto" : config.defaultVendor;
  const vendorFlag = (opts.vendor as string) ?? configured;
  if (vendorFlag === "all") {
    console.error(color.red(msgs.editOneVendor));
    return 4;
  }
  const providers = defaultRegistry(config).list();
  const editors = providers.filter((p) => p.edit).map((p) => p.name);
  const requested = providers.filter((p) =>
    vendorFlag === "auto" ? p.edit : p.name === vendorFlag,
  );
  if (vendorFlag !== "auto" && requested.length === 0) {
    console.error(color.red(msgs.unknownVendor(vendorFlag)));
    return 4;
  }
  if (requested.length === 0 || requested.some((p) => !p.edit)) {
    console.error(color.red(msgs.cannotEdit(vendorFlag, editors)));
    return 4;
  }

  let source: ValidatedReference;
  try {
    [source] = (await validateReferenceImages([picture], {
      field: "picture",
    })) as [ValidatedReference];
  } catch (err) {
    const refusal = err as VendorError;
    console.error(
      color.red(
        refusal.kind === "invalid-input"
          ? refusal.reason
          : (err as Error).message,
      ),
    );
    return 4;
  }

  const health = await checkHealth(requested);
  const ready = health.filter((r) => r.health.ok).map((r) => r.provider);
  if (ready.length === 0) {
    printAuthFailure(health, msgs);
    return 5;
  }

  const runId = makeRunId();
  const outDir = resolveOutDir({
    outFlag: opts.out as string | undefined,
    allowExternal: Boolean(opts.allowExternalOut),
    defaultBase: config.defaultOutputDir,
    runId,
    compare: false,
    singleFolderPattern: config.naming.singleFolderPattern,
    compareFolderPattern: config.compare.folderPattern,
  });
  const timeoutSec = opts.timeout
    ? Number.parseInt(opts.timeout as string, 10)
    : config.defaultTimeoutSec;
  // Any ready vendor can end up doing the work, so the dearest one counts.
  const costEstimate = Math.max(
    ...ready.map((provider) =>
      estimateCost({
        config,
        providers: [provider],
        modelByVendor: {},
        quality: "auto",
        count: 1,
      }),
    ),
  );

  if (opts.dryRun) {
    console.log(color.cyan(msgs.dryRunHeader));
    console.log(
      JSON.stringify(
        {
          picture: source.absolutePath,
          instruction,
          vendors: [ready[0]?.name],
          outDir,
          costEstimate,
          timeoutSec,
        },
        null,
        2,
      ),
    );
    return 0;
  }

  const skipConfirm = Boolean(opts.yes) || process.env.OMA_IMAGE_YES === "1";
  if (!(await confirmCost(costEstimate, config, skipConfirm, msgs))) return 1;

  const interrupt = onInterrupt();
  const startedAt = Date.now();
  let running = "";
  const heartbeat = startHeartbeat({
    message: (elapsed) => msgs.heartbeat(running, elapsed),
  });
  const workRoot = await mkdtemp(path.join(os.tmpdir(), "oma-image-edit-"));
  const runs: ManifestRun[] = [];
  let edited: (PictureFacts & { path: string }) | undefined;
  try {
    for (const provider of ready) {
      const edit = provider.edit?.bind(provider);
      if (!edit) continue;
      running = provider.name;
      console.error(color.cyan(msgs.using(running)));
      const run = await runVendor(provider.name, async () => {
        // The vendor works on a copy, so nothing can write over the original.
        const workDir = path.join(workRoot, provider.name);
        await mkdir(workDir);
        const copy = path.join(
          workDir,
          `source.${source.mime.replace("image/", "")}`,
        );
        await copyFile(source.absolutePath, copy);
        const result = await edit({
          picture: { path: copy, mime: source.mime },
          instruction,
          workDir,
          signal: interrupt.signal,
          timeoutSec,
        });
        const bytes = await readFile(result.filePath);
        const { ext, mime } = sniffImageFormat(bytes);
        const filePath = await writeNew(
          outDir,
          path.parse(source.absolutePath).name,
          ext,
          bytes,
        );
        edited = { path: filePath, size: imageDimensions(bytes), mime };
        return [{ ...result, filePath, mime }];
      });
      runs.push(run);
      // A change that one vendor refuses is not taken to the next one.
      const done = run.status === "ok" || run.status === "safety-refused";
      if (done || interrupt.signal.aborted) break;
    }
  } finally {
    heartbeat.stop();
    interrupt.dispose();
    await rm(workRoot, { recursive: true, force: true }).catch(() => {});
  }

  const manifestPath = await writeManifest({
    outDir,
    runId,
    prompt: instruction,
    includePrompt: (opts.promptInManifest as boolean | undefined) ?? true,
    options: { size: "auto", quality: "auto", count: 1 },
    costEstimate,
    runs,
    startedAt,
    sourceImage: source.absolutePath,
  });

  const original: PictureFacts = {
    size: imageDimensions(await readFile(source.absolutePath)),
    mime: source.mime,
  };
  const exitCode = edited ? 0 : aggregateExitCode(runs);
  if (opts.format === "json") {
    console.log(
      JSON.stringify({
        exitCode,
        manifestPath,
        runs,
        source: { path: source.absolutePath, ...facts(original) },
        ...(edited && {
          result: { path: edited.path, ...facts(edited) },
          differences: differences(original, edited),
        }),
      }),
    );
    return exitCode;
  }
  for (const run of runs) {
    console.error(
      run.status === "ok"
        ? color.green(
            msgs.runOk(run.vendor, run.duration_ms, run.files[0] ?? ""),
          )
        : color.yellow(
            msgs.runFailed(
              run.vendor,
              run.error?.kind ?? "other",
              run.error?.message ?? "",
            ),
          ),
    );
  }
  if (edited) {
    console.error(
      msgs.editResult(label(edited), label(original), source.absolutePath),
    );
    for (const difference of differences(original, edited)) {
      console.error(color.yellow(`[oma image] ${difference}`));
    }
    console.error(color.yellow(msgs.editRedrawn));
  }
  console.error(color.cyan(msgs.manifestWritten(manifestPath)));
  return exitCode;
}

/** Writes `<stem>-edit.<ext>`, or the next free number; nothing is replaced. */
async function writeNew(
  dir: string,
  stem: string,
  ext: string,
  bytes: Buffer,
): Promise<string> {
  for (let n = 1; ; n += 1) {
    const suffix = n > 1 ? `-${n}` : "";
    const file = path.join(dir, `${stem}-edit${suffix}.${ext}`);
    try {
      await writeFile(file, bytes, { flag: "wx" });
      return file;
    } catch (err) {
      if ((err as NodeJS.ErrnoException).code !== "EEXIST") throw err;
    }
  }
}

function facts({ size, mime }: PictureFacts) {
  return { ...size, mime };
}

function format(mime: string): string {
  return mime.replace("image/", "").toUpperCase();
}

function label({ size, mime }: PictureFacts): string {
  return `${size ? `${size.width}x${size.height} ` : ""}${format(mime)}`;
}

/** What the result differs in from the original, apart from the change. */
export function differences(
  original: PictureFacts,
  edited: PictureFacts,
): string[] {
  const out: string[] = [];
  const a = original.size;
  const b = edited.size;
  if (a && b && (a.width !== b.width || a.height !== b.height)) {
    out.push(`size changed: ${a.width}x${a.height} to ${b.width}x${b.height}`);
    // Within 1%, rounding to the vendor's pixel grid explains the difference.
    if (Math.abs((b.width * a.height) / (b.height * a.width) - 1) > 0.01) {
      out.push("aspect ratio changed: parts may be stretched, cut or added");
    }
  }
  if (original.mime !== edited.mime) {
    out.push(
      `format changed: ${format(original.mime)} to ${format(edited.mime)}`,
    );
  }
  return out;
}
