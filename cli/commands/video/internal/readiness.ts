// Readiness probes shared by `oma video doctor`, list-providers, and the
// provider `available()` implementations. Each probe is side-effect-free and
// returns a uniform shape so the doctor can render a table and the orchestrator
// can gate real-vs-fallback branches off the same source of truth.
import { findChromeExecutable } from "@cli/io/chrome";
import { http } from "@cli/io/http";
import { binaryAvailable, resolveOmaInvocation, runCapture } from "./exec.js";
import {
  describeToolchain,
  findHyperframesSkills,
  HYPERFRAMES_INSTALL_COMMAND,
} from "./hyperframes-workspace.js";
import { getMptProjectStatus } from "./mpt-project.js";
import { omaImageDoctorArgs } from "./sibling-cli.js";
import { getStrudelProjectStatus } from "./strudel-project.js";

export interface ReadinessCheck {
  name: string;
  ok: boolean;
  detail: string;
  remediation?: string;
}

export const VOICEBOX_BASE_URL =
  process.env.OMA_VOICEBOX_URL ?? "http://127.0.0.1:17493";

/** VoiceStudio backend (debpalash/VoiceStudio); upstream's own env var second. */
export const VOICESTUDIO_BASE_URL =
  process.env.OMA_VOICESTUDIO_URL ??
  process.env.VOICESTUDIO_URL ??
  "http://127.0.0.1:3900";

/** One report row; the hint is only shown when the check fails. */
function check(
  name: string,
  ok: boolean,
  detail: string,
  hint: string,
): ReadinessCheck {
  return { name, ok, detail, remediation: ok ? undefined : hint };
}

/** FFmpeg presence — required by Hyperframes/MPT to mux audio + frames. */
export async function checkFfmpeg(): Promise<ReadinessCheck> {
  const probe = await binaryAvailable("ffmpeg", ["-version"]);
  return check(
    "ffmpeg",
    probe.ok,
    probe.ok ? probe.detail : "not found",
    "Install FFmpeg (brew install ffmpeg / apt install ffmpeg).",
  );
}

/** Node runtime — always present when this code runs, reported for completeness. */
export function checkNode(): ReadinessCheck {
  return check(
    "node",
    Number(process.versions.node.split(".")[0]) >= 22,
    process.version,
    "Install Node.js 22 or newer for HyperFrames.",
  );
}

export async function checkFfprobe(): Promise<ReadinessCheck> {
  const probe = await binaryAvailable("ffprobe", ["-version"]);
  return check(
    "ffprobe",
    probe.ok,
    probe.detail,
    "Install FFmpeg including ffprobe.",
  );
}

/** System Chromium — required by Hyperframes render + oma-slide png export. */
export function checkChromium(): ReadinessCheck {
  const chrome = findChromeExecutable();
  return check(
    "chromium",
    Boolean(chrome),
    chrome ?? "not found",
    "Install Google Chrome / Chromium, or set OMA_CHROME_PATH.",
  );
}

/** GET /health; a short timeout keeps the doctor responsive when it is down. */
async function checkHealth(
  name: string,
  baseUrl: string,
  hint: string,
): Promise<ReadinessCheck> {
  try {
    const { status } = await http.get(`${baseUrl}/health`, {
      timeout: 1500,
      validateStatus: () => true,
    });
    const ok = status >= 200 && status < 300;
    return check(
      name,
      ok,
      ok ? `healthy (${baseUrl})` : `status ${status}`,
      hint,
    );
  } catch (err) {
    return check(name, false, (err as Error).message, hint);
  }
}

/** The REST endpoint that backs the oma-voice MCP server. */
export const checkVoicebox = (): Promise<ReadinessCheck> =>
  checkHealth(
    "voicebox",
    VOICEBOX_BASE_URL,
    "Start the Voicebox MCP server (oma-voice) on 127.0.0.1:17493; narration falls back to estimated timing.",
  );

/** The other `voice.backend`; `auto` uses it only when Voicebox is down. */
export const checkVoiceStudio = (): Promise<ReadinessCheck> =>
  checkHealth(
    "voicestudio",
    VOICESTUDIO_BASE_URL,
    "Optional: open the VoiceStudio app (https://github.com/debpalash/VoiceStudio), or set OMA_VOICESTUDIO_URL to its backend.",
  );

/**
 * oma-image vendor availability via the sibling CLI (`oma image doctor`).
 * Boundary-safe: invokes the image slice as a subprocess, never imports it.
 */
export async function checkOmaImage(): Promise<ReadinessCheck> {
  const { bin, prefixArgs } = resolveOmaInvocation();
  const res = await runCapture(bin, [...prefixArgs, ...omaImageDoctorArgs()], {
    timeoutMs: 15000,
  });
  const report = (ok: boolean, detail: string) =>
    check(
      "oma-image",
      ok,
      detail,
      "Run `oma image doctor` and authenticate a vendor (codex / antigravity / pollinations).",
    );
  if (res.code !== 0 && !res.stdout.trim()) {
    return report(false, res.stderr.trim() || `exit ${res.code}`);
  }
  try {
    const parsed = JSON.parse(res.stdout) as {
      vendors?: Array<{ name: string; health: { ok: boolean } }>;
    };
    const names = (parsed.vendors ?? [])
      .filter((vendor) => vendor.health?.ok)
      .map((vendor) => vendor.name);
    return names.length > 0
      ? report(true, `${names.length} vendor(s): ${names.join(", ")}`)
      : report(false, "no healthy vendor");
  } catch {
    return report(false, "unparseable doctor output");
  }
}

/** Pixelle-MCP / RunningHub credentials (community MCP, off by default). */
export function checkPixelle(): ReadinessCheck {
  const enabled = Boolean(process.env.RUNNINGHUB_API_KEY);
  return check(
    "pixelle",
    enabled,
    enabled ? "RUNNINGHUB_API_KEY present" : "off by default",
    "Optional: run `uvx pixelle@latest`, review the community MCP, then set RUNNINGHUB_API_KEY.",
  );
}

/**
 * Always-latest Hyperframes toolchain cache (`~/.cache/oma-video/hyperframes/<ver>/`):
 * deps + Chrome Headless Shell. `oma video compose` refreshes it per run;
 * `oma video doctor --install` warms it.
 */
export function checkHyperframesToolchain(): ReadinessCheck {
  const { version, dir, browserReady } = describeToolchain();
  const detail = !version
    ? "not cached"
    : browserReady
      ? `hyperframes ${version} (${dir})`
      : `hyperframes ${version}, headless shell missing (${dir})`;
  return check(
    "hyperframes-toolchain",
    Boolean(version) && browserReady,
    detail,
    "Run `oma video doctor --install` once online to fetch the latest hyperframes and its Chrome Headless Shell.",
  );
}

/**
 * heygen-com/hyperframes skills — what the agent reads to author compositions.
 * Optional (offline authoring still works) but strongly recommended.
 */
export function checkHyperframesSkills(): ReadinessCheck {
  const { missing, skills, sources } = findHyperframesSkills();
  return check(
    "hyperframes-skills",
    missing.length === 0,
    missing.length > 0
      ? `missing ${missing.join(", ")}`
      : Object.keys(skills)
          .map((name) => `${name} (${sources[name]})`)
          .join(", "),
    `Run \`oma video doctor --install\` (runs \`${HYPERFRAMES_INSTALL_COMMAND}\`).`,
  );
}

/**
 * Embedded Pretendard in the toolchain cache — copied into each run dir so
 * renders are glyph-identical across machines. Optional (system-font fallback).
 */
export function checkPretendardFont(): ReadinessCheck {
  const { version, fontReady } = describeToolchain();
  const detail = !version
    ? "toolchain not cached"
    : fontReady
      ? "embedded (toolchain cache)"
      : "missing — system-font fallback (renders not byte-identical across machines)";
  return check(
    "pretendard-font",
    Boolean(version) && fontReady,
    detail,
    "Run `oma video doctor --install` to fetch Pretendard once (network required).",
  );
}

/**
 * Cloned MoneyPrinterTurbo (MPT) checkout — the alternative shorts compositor
 * (`--compositor mpt`). It lives in a cache dir outside the repo; a real MPT
 * render fails with setup diagnostics without the clone and its venv.
 */
export function checkMptProject(): ReadinessCheck {
  const { dir, installed } = getMptProjectStatus();
  const detail = !dir
    ? "not found"
    : installed
      ? `ready (${dir})`
      : `cloned, venv missing (${dir})`;
  return check(
    "mpt-project",
    Boolean(dir) && installed,
    detail,
    "Run `oma video doctor --install-mpt` (clone + venv + deps, one-time), or set OMA_VIDEO_MPT_DIR.",
  );
}

/**
 * Strudel BGM renderer — optional; a missing install just means no music track.
 * Its deps are AGPL-3.0-or-later, so they are installed only on explicit
 * request (`oma video doctor --install-strudel`) and never bundled with the CLI.
 */
export function checkStrudel(): ReadinessCheck {
  const { dir, installed } = getStrudelProjectStatus();
  if (!dir) {
    return check(
      "strudel",
      false,
      "not found (renders without music)",
      "Install the oma-video skill, or set OMA_VIDEO_STRUDEL_DIR.",
    );
  }
  return check(
    "strudel",
    installed,
    installed
      ? `ready (${dir})`
      : `project found, @strudel/web missing (${dir})`,
    "Run `oma video doctor --install-strudel` (installs AGPL-3.0-or-later packages locally).",
  );
}

/** Cap capture CLI — optional; guided capture is the fallback. */
export async function checkCap(): Promise<ReadinessCheck> {
  const probe = await binaryAvailable("cap", ["--version"]);
  return check(
    "cap",
    probe.ok,
    probe.ok ? probe.detail : "not found (guided capture available)",
    "Optional: install Cap CLI, or pass --capture <path> for guided demo capture.",
  );
}

export async function runReadinessChecks(): Promise<ReadinessCheck[]> {
  const [ffmpeg, ffprobe, voicebox, voicestudio, omaImage, cap] =
    await Promise.all([
      checkFfmpeg(),
      checkFfprobe(),
      checkVoicebox(),
      checkVoiceStudio(),
      checkOmaImage(),
      checkCap(),
    ]);
  return [
    checkNode(),
    checkChromium(),
    ffmpeg,
    ffprobe,
    checkHyperframesToolchain(),
    checkHyperframesSkills(),
    checkPretendardFont(),
    checkMptProject(),
    checkStrudel(),
    voicebox,
    voicestudio,
    omaImage,
    checkPixelle(),
    cap,
  ];
}
