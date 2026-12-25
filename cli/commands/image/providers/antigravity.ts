import {
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  rename,
  rm,
  stat,
} from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import {
  isSupportedAgyVersion,
  MIN_AGY_ACP_VERSION,
  wrapAgyInvocationForAcp,
} from "../../../io/runtime-dispatch/agy-acp.js";
import { buildOutputFilename, shortId } from "../naming.js";
import type {
  EditInput,
  GenerateInput,
  GenerateResult,
  HealthResult,
  ImageMime,
  ReferenceImage,
  VendorCapabilities,
  VendorError,
  VendorProvider,
} from "../types.js";
import { runCapture } from "./codex.js";
import { editBrief } from "./edit-brief.js";

export class AntigravityProvider implements VendorProvider {
  readonly name = "antigravity";
  // Three is the limit of agy's `generate_image` tool (`ImagePaths`). A size
  // can only be a sentence of the instruction.
  readonly capabilities: VendorCapabilities = {
    maxReferences: 3,
    size: "hint",
    models: [],
  };
  readonly billing =
    "counts against the quota of your Antigravity sign-in; no separate charge per picture";

  async health(): Promise<HealthResult> {
    const versionCheck = await runCapture("agy", ["--version"]);
    if (versionCheck.code !== 0) {
      return {
        ok: false,
        reason: "not-installed",
        hint: "Install Antigravity CLI (agy)",
        setup: {
          url: "https://antigravity.google",
          steps: [
            "Install Antigravity from https://antigravity.google",
            "Run: agy install",
            "Sign in to Antigravity (Gemini Code Assist account).",
            "Verify with: agy --version",
          ],
        },
      };
    }
    const version = versionCheck.stdout.trim();
    if (!isSupportedAgyVersion(version)) {
      return {
        ok: false,
        reason: "other",
        hint: `Antigravity CLI ${version} is too old; oma needs ${MIN_AGY_ACP_VERSION}+ (run: agy update)`,
        setup: { steps: ["Run: agy update", "Verify with: agy --version"] },
      };
    }
    return {
      ok: true,
      supportedModels: [],
      estimatedCostPerImage: { auto: 0 },
      // `agy --version` cannot tell whether anyone is signed in.
      detail: `Antigravity CLI ${versionCheck.stdout.trim() || "unknown"} (model selected by agy; sign-in not checked)`,
    };
  }

  async edit(input: EditInput): Promise<GenerateResult> {
    const target = path.join(input.workDir, "edited.img");
    const { durationMs, reply } = await runAgy(
      buildEditInstruction(input.picture.path, input.instruction, target),
      {
        cwd: input.workDir,
        dirs: [input.workDir],
        signal: input.signal,
        timeoutSec: input.timeoutSec,
      },
    );
    await requireImage(target, "the edited picture", reply);
    return {
      vendor: this.name,
      model: "agy-internal",
      strategy: "agy-acp",
      strategyAttempts: [
        { strategy: "agy-acp", status: "ok", duration_ms: durationMs },
      ],
      filePath: target,
      mime: (await detectImageFormat(target)).mime,
      durationMs,
    };
  }

  async generate(input: GenerateInput): Promise<GenerateResult[]> {
    const runShortid = input.runShortid ?? shortId();

    await mkdir(input.outDir, { recursive: true });

    // Pre-compute target paths. The placeholder ".img" extension is rewritten
    // to .png/.jpg/.webp/.gif after sniffing magic bytes — agy's image tool
    // currently returns JPEG regardless of the requested extension.
    const targets = Array.from({ length: input.n }, (_, i) =>
      path.join(
        input.outDir,
        buildOutputFilename({
          vendor: this.name,
          runShortid,
          index: i,
          total: input.n,
          ext: "img",
        }),
      ),
    );

    const refs = await prepareReferenceDir(input.referenceImages ?? []);
    try {
      const instruction = buildInstruction({
        prompt: input.prompt,
        size: input.size,
        quality: input.quality,
        n: input.n,
        targets,
        refPaths: refs?.refPaths ?? [],
      });

      const { durationMs, reply } = await runAgy(instruction, {
        cwd: input.outDir,
        dirs: refs ? [input.outDir, refs.dir] : [input.outDir],
        signal: input.signal,
        timeoutSec: input.timeoutSec,
      });

      const results: GenerateResult[] = [];
      for (let i = 0; i < targets.length; i += 1) {
        const src = targets[i] as string;
        await requireImage(src, `image[${i}]`, reply);
        const { ext, mime } = await detectImageFormat(src);
        const finalPath = src.replace(/\.img$/, `.${ext}`);
        if (finalPath !== src) await rename(src, finalPath);
        results.push({
          vendor: this.name,
          model: "agy-internal",
          strategy: "agy-acp",
          strategyAttempts: [
            {
              strategy: "agy-acp",
              status: "ok",
              duration_ms: Math.round(durationMs / targets.length),
            },
          ],
          filePath: finalPath,
          mime,
          durationMs,
        });
      }
      return results;
    } finally {
      if (refs) {
        await rm(refs.dir, { recursive: true, force: true }).catch(() => {});
      }
    }
  }
}

/** One headless agy turn. */
async function runAgy(
  instruction: string,
  opts: {
    cwd: string;
    dirs: string[];
    signal: AbortSignal;
    timeoutSec?: number;
  },
): Promise<{ durationMs: number; reply: string }> {
  const timeoutMs = (opts.timeoutSec ?? 180) * 1000;
  const args = [
    "--dangerously-skip-permissions",
    ...opts.dirs.flatMap((dir) => ["--add-dir", dir]),
    "-p",
    instruction,
  ];
  // Run over agy's ACP server through the same driver as agy subagents
  // (io/runtime-dispatch/agy-acp.ts). The timeout is enforced here: on
  // expiry the driver gets SIGTERM, cancels the session, and stops agy.
  const invocation = wrapAgyInvocationForAcp({
    command: "agy",
    args,
    env: process.env,
  });

  const start = Date.now();
  // The cwd is a folder of this run, so agy doesn't pick up a "recently active
  // workspace" (e.g., the project we ran `oma image` from) and confuse its
  // agent loop with that workspace's CLAUDE.md / docs / test commands. The
  // ACP session is opened in this cwd.
  const res = await runCapture(
    invocation.command,
    invocation.args,
    opts.signal,
    timeoutMs,
    { cwd: opts.cwd },
  );
  const durationMs = Date.now() - start;

  if (res.timedOut)
    throw { kind: "timeout", after_ms: timeoutMs } as VendorError;
  if (res.code !== 0) throw classifyAgyError(res);

  const replyKind = classifyReplyKeyword(res.stdout);
  if (replyKind) throw replyKind;
  return { durationMs, reply: res.stdout };
}

async function requireImage(
  file: string,
  label: string,
  reply: string,
): Promise<void> {
  const st = await stat(file).catch(() => null);
  if (!st || st.size === 0) {
    throw {
      kind: "other",
      cause: new Error(
        `agy did not produce ${label} at ${file}. stdout: ${reply.slice(0, 400)}`,
      ),
    } as VendorError;
  }
}

export async function detectImageFormat(
  filePath: string,
): Promise<{ ext: "png" | "jpg" | "webp" | "gif"; mime: ImageMime }> {
  const buf = await readFile(filePath);
  return sniffImageFormat(buf);
}

export function sniffImageFormat(buf: Buffer): {
  ext: "png" | "jpg" | "webp" | "gif";
  mime: ImageMime;
} {
  if (
    buf.length >= 3 &&
    buf[0] === 0xff &&
    buf[1] === 0xd8 &&
    buf[2] === 0xff
  ) {
    return { ext: "jpg", mime: "image/jpeg" };
  }
  if (
    buf.length >= 8 &&
    buf[0] === 0x89 &&
    buf[1] === 0x50 &&
    buf[2] === 0x4e &&
    buf[3] === 0x47 &&
    buf[4] === 0x0d &&
    buf[5] === 0x0a &&
    buf[6] === 0x1a &&
    buf[7] === 0x0a
  ) {
    return { ext: "png", mime: "image/png" };
  }
  if (
    buf.length >= 6 &&
    buf[0] === 0x47 &&
    buf[1] === 0x49 &&
    buf[2] === 0x46 &&
    buf[3] === 0x38 &&
    (buf[4] === 0x37 || buf[4] === 0x39) &&
    buf[5] === 0x61
  ) {
    return { ext: "gif", mime: "image/gif" };
  }
  if (
    buf.length >= 12 &&
    buf[0] === 0x52 &&
    buf[1] === 0x49 &&
    buf[2] === 0x46 &&
    buf[3] === 0x46 &&
    buf[8] === 0x57 &&
    buf[9] === 0x45 &&
    buf[10] === 0x42 &&
    buf[11] === 0x50
  ) {
    return { ext: "webp", mime: "image/webp" };
  }
  // Default: Gemini image surfaces typically emit JPEG. Fall back rather than
  // misclassify, but keep the JPEG bias documented for forensics.
  return { ext: "jpg", mime: "image/jpeg" };
}

async function prepareReferenceDir(
  refs: readonly ReferenceImage[],
): Promise<{ dir: string; refPaths: string[] } | null> {
  if (refs.length === 0) return null;
  const dir = await mkdtemp(path.join(os.tmpdir(), "oma-agy-refs-"));
  const refPaths: string[] = [];
  for (let i = 0; i < refs.length; i += 1) {
    const r = refs[i] as ReferenceImage;
    const ext = path.extname(r.path) || extFromMime(r.mime);
    const dst = path.join(dir, `ref-${i}${ext}`);
    await copyFile(r.path, dst);
    refPaths.push(dst);
  }
  return { dir, refPaths };
}

function extFromMime(mime: ReferenceImage["mime"]): string {
  switch (mime) {
    case "image/png":
      return ".png";
    case "image/jpeg":
      return ".jpg";
    case "image/gif":
      return ".gif";
    case "image/webp":
      return ".webp";
  }
}

const FAILURE_TOKENS = [
  "If neither native image-generation route is available, or generation fails, reply with exactly ONE of these tokens on its own line and nothing else. Use NO_IMAGE_TOOL only when neither route is available:",
  "  NO_IMAGE_TOOL",
  "  CONTENT_POLICY_REFUSAL",
  "  RATE_LIMITED",
  "  AUTH_REQUIRED",
];

export function buildInstruction(args: {
  prompt: string;
  size: string;
  quality: string;
  n: number;
  targets: string[];
  refPaths: string[];
}): string {
  const sizeHint = args.size === "auto" ? "" : ` Size: ${args.size}.`;
  const qualityHint =
    args.quality === "auto" ? "" : ` Quality: ${args.quality}.`;
  const refLines =
    args.refPaths.length > 0
      ? [
          "Reference images (match style, subject identity, or composition):",
          ...args.refPaths.map((p, i) => `  ref[${i}]: ${p}`),
        ]
      : [];
  const targetLines = args.targets.map((p, i) => `  image[${i}] -> ${p}`);
  const replyLines = args.targets.map((p) => `SAVED:${p}`);
  return [
    `Generate ${args.n === 1 ? "one image" : `${args.n} distinct images`} using Antigravity's native image-generation capability.${sizeHint}${qualityHint}`,
    "If a built-in `image-generator` subagent is available, use it; otherwise use the `generate_image` tool. Do not draw images with code or use external services.",
    `Image prompt: ${args.prompt}`,
    ...refLines,
    "Pass the image prompt, references, and size/quality hints to the native image generator. Wait for all image generation to finish before responding.",
    "Save or copy each generated raster image to the EXACT absolute path below — do not change directory, name, or extension. Preserve the original image bytes. Overwrite any existing file.",
    ...targetLines,
    "Once every file is saved, reply with these lines and nothing else (no prose, no markdown, no code fences):",
    ...replyLines,
    ...FAILURE_TOKENS,
  ].join("\n");
}

export function buildEditInstruction(
  picture: string,
  instruction: string,
  target: string,
): string {
  return [
    "Edit one picture with Antigravity's native image-generation capability.",
    "If a built-in `image-generator` subagent is available, use it; otherwise use the `generate_image` tool. Call generate_image exactly once, with ImagePaths set to the picture below. Do not draw images with code or use external services.",
    `picture: ${picture}`,
    ...editBrief(instruction),
    "Save or copy the result to the EXACT absolute path below — do not change directory, name, or extension. Preserve the image bytes.",
    `  ${target}`,
    "Then reply with this line and nothing else:",
    `SAVED:${target}`,
    ...FAILURE_TOKENS,
  ].join("\n");
}

export function classifyReplyKeyword(stdout: string): VendorError | null {
  const text = stdout.trim();
  if (/^NO_IMAGE_TOOL\b/m.test(text)) {
    return {
      kind: "not-installed",
      hint: "Antigravity has no image generation tool available in this session",
    };
  }
  if (/^CONTENT_POLICY_REFUSAL\b/m.test(text)) {
    return { kind: "safety-refused", message: text.slice(0, 400) };
  }
  if (/^RATE_LIMITED\b/m.test(text)) {
    return { kind: "rate-limit" };
  }
  if (/^AUTH_REQUIRED\b/m.test(text)) {
    return {
      kind: "auth-required",
      hint: "Sign in to Antigravity (Gemini Code Assist account)",
    };
  }
  return null;
}

export function classifyAgyError(res: {
  code: number;
  stdout: string;
  stderr: string;
  timedOut?: boolean;
}): VendorError {
  if (res.timedOut) return { kind: "timeout", after_ms: 0 };
  const blob = `${res.stdout}\n${res.stderr}`.toLowerCase();
  if (/auth.?required|not.?logged.?in|sign.?in|login required/.test(blob)) {
    return {
      kind: "auth-required",
      hint: "Sign in to Antigravity (Gemini Code Assist account)",
    };
  }
  if (/content.?policy|policy.?refus|safety|prohibited/.test(blob)) {
    return { kind: "safety-refused", message: blob.slice(0, 400) };
  }
  if (/rate[- ]?limit|429|quota.?exceed/.test(blob)) {
    return { kind: "rate-limit" };
  }
  if (/command not found|enoent/.test(blob)) {
    return { kind: "not-installed", hint: "Install Antigravity CLI (agy)" };
  }
  return { kind: "other", cause: new Error(blob.slice(0, 400)) };
}
