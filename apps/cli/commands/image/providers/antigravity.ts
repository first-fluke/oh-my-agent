import {
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  stat,
} from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import {
  isSupportedAgyVersion,
  MIN_AGY_ACP_VERSION,
  readAgyAcpReport,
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
import { writeNew } from "../write-new.js";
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
    const { pictures, durationMs } = await runAgy(
      buildEditInstruction(input.picture.path, input.instruction),
      { ...input, count: 1 },
    );
    const filePath = pictures[0] as string;
    const { mime } = await detectImageFormat(filePath);
    return this.result(filePath, mime, durationMs, 1);
  }

  async generate(input: GenerateInput): Promise<GenerateResult[]> {
    const runShortid = input.runShortid ?? shortId();
    // Not the output folder: agy needs nothing from there, and would take up
    // the instructions of a project that it finds there.
    const workDir = await mkdtemp(path.join(os.tmpdir(), "oma-image-agy-"));
    try {
      const refPaths = await copyReferences(
        input.referenceImages ?? [],
        workDir,
      );
      const { pictures, durationMs } = await runAgy(
        buildInstruction({ ...input, refPaths }),
        { ...input, workDir, count: input.n },
      );

      await mkdir(input.outDir, { recursive: true });
      const results: GenerateResult[] = [];
      for (const [index, picture] of pictures.entries()) {
        const bytes = await readFile(picture);
        const { ext, mime } = sniffImageFormat(bytes);
        const { name } = path.parse(
          buildOutputFilename({
            vendor: this.name,
            runShortid,
            index,
            total: input.n,
            ext,
          }),
        );
        const filePath = await writeNew(input.outDir, name, ext, bytes);
        results.push(this.result(filePath, mime, durationMs, input.n));
      }
      return results;
    } finally {
      await rm(workDir, { recursive: true, force: true }).catch(() => {});
    }
  }

  private result(
    filePath: string,
    mime: ImageMime,
    durationMs: number,
    count: number,
  ): GenerateResult {
    return {
      vendor: this.name,
      model: "agy-internal",
      strategy: "agy-acp",
      strategyAttempts: [
        {
          strategy: "agy-acp",
          status: "ok",
          duration_ms: Math.round(durationMs / count),
        },
      ],
      filePath,
      mime,
      durationMs,
    };
  }
}

/**
 * One headless agy turn that gets no permission for anything. agy's image tool
 * needs none: it saves into the folder that agy keeps for the session, and the
 * reply names the files.
 */
async function runAgy(
  instruction: string,
  opts: {
    /** Holds the pictures that agy may read, and nothing else. */
    workDir: string;
    count: number;
    signal: AbortSignal;
    timeoutSec?: number;
  },
): Promise<{ pictures: string[]; durationMs: number }> {
  const timeoutMs = (opts.timeoutSec ?? 180) * 1000;
  // Run over agy's ACP server through the same driver as agy subagents
  // (io/runtime-dispatch/agy-acp.ts). The timeout is enforced here: on
  // expiry the driver gets SIGTERM, cancels the session, and stops agy.
  const invocation = wrapAgyInvocationForAcp({
    command: "agy",
    // Without a mode agy can start in `auto`, which approves edits and commands.
    args: ["--mode", "default", "--add-dir", opts.workDir, "-p", instruction],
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
    { cwd: opts.workDir },
  );
  const durationMs = Date.now() - start;

  const { sessionId, denied } = readAgyAcpReport(res.stderr);
  const pictures = await savedPictures(res.stdout, sessionId);
  if (res.code === 0 && pictures.length >= opts.count)
    return { pictures: pictures.slice(0, opts.count), durationMs };

  // agy ends its turn without a word once a request is denied.
  if (denied.length > 0)
    throw failure(
      `agy asked for a permission that oma image never gives: ${denied.join("; ")}`,
    );
  if (res.timedOut)
    throw { kind: "timeout", after_ms: timeoutMs } as VendorError;
  if (res.code !== 0) throw classifyAgyError(res);
  throw (
    classifyReplyKeyword(res.stdout) ??
    failure(
      `agy named ${pictures.length} of ${opts.count} new pictures. Reply: ${res.stdout.trim().slice(0, 400)}`,
    )
  );
}

const failure = (message: string): VendorError => ({
  kind: "other",
  cause: new Error(message),
});

/**
 * The pictures that the reply names, in its order. Only the folder of this
 * session counts: another agy may be saving pictures at the same moment, and a
 * reply can name any file of the computer.
 */
async function savedPictures(
  reply: string,
  sessionId: string | undefined,
): Promise<string[]> {
  const pictures = new Set<string>();
  if (!sessionId) return [];
  for (const part of reply.split("SAVED:").slice(1)) {
    // A model can put quotes around the path in spite of the instruction.
    const named = /^[\s"'`]*(.+\.(?:png|jpe?g|webp|gif))/i.exec(part)?.[1];
    const file = named && (await realpath(named).catch(() => undefined));
    if (!file || path.basename(path.dirname(file)) !== sessionId) continue;
    if ((await stat(file)).size > 0) pictures.add(file);
  }
  return [...pictures];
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

async function copyReferences(
  refs: readonly ReferenceImage[],
  dir: string,
): Promise<string[]> {
  const refPaths: string[] = [];
  for (const [i, ref] of refs.entries()) {
    const ext = path.extname(ref.path) || extFromMime(ref.mime);
    const copy = path.join(dir, `ref-${i}${ext}`);
    await copyFile(ref.path, copy);
    refPaths.push(copy);
  }
  return refPaths;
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

/** How both instructions end. */
const replyLines = (count: number) => [
  "Leave every picture where the image tool saves it: do not copy, move, rename, or convert it, and do not run commands. Every permission request in this session is refused.",
  `Then reply with ${count === 1 ? "this line" : `${count} lines of this form, one per image,`} and nothing else (no prose, no markdown, no code fences), with the absolute path of the file that the image tool saved:`,
  "SAVED:<absolute path>",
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
  return [
    `Generate ${args.n === 1 ? "one image" : `${args.n} distinct images`} using Antigravity's native image-generation capability.${sizeHint}${qualityHint}`,
    "If a built-in `image-generator` subagent is available, use it; otherwise use the `generate_image` tool. Do not draw images with code or use external services.",
    `Image prompt: ${args.prompt}`,
    ...refLines,
    "Pass the image prompt, references, and size/quality hints to the native image generator. Wait for all image generation to finish before responding.",
    ...replyLines(args.n),
  ].join("\n");
}

export function buildEditInstruction(
  picture: string,
  instruction: string,
): string {
  return [
    "Edit one picture with Antigravity's native image-generation capability.",
    "If a built-in `image-generator` subagent is available, use it; otherwise use the `generate_image` tool. Call generate_image exactly once, with ImagePaths set to the picture below. Do not draw images with code or use external services.",
    `picture: ${picture}`,
    ...editBrief(instruction),
    ...replyLines(1),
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
  if (/rate[- ]?limit|\b429\b|quota.?exceed/.test(blob)) {
    return { kind: "rate-limit" };
  }
  if (/command not found|enoent/.test(blob)) {
    return { kind: "not-installed", hint: "Install Antigravity CLI (agy)" };
  }
  return { kind: "other", cause: new Error(blob.slice(0, 400)) };
}
