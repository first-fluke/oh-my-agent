/**
 * Monid CLI invocation for `oma monid`.
 *
 * oma wraps the upstream `@monid-ai/cli` (bin `monid`) instead of copying it:
 * every command runs the published package through `bunx`
 * (`bunx @monid-ai/cli@latest …`), so users need no global install — the same
 * on-demand pattern as the skills CLI in `platform/skill-install.ts`.
 *
 * Account state stays upstream-owned: API keys and the active key live in the
 * Monid CLI's own store (`$XDG_CONFIG_HOME/monid/` or `~/.config/monid/`), and
 * the wallet is billed per call by Monid. oma never duplicates key or wallet
 * logic; `monidConfig` only carries the two user-owned wrapper settings.
 *
 * Precedence: built-in defaults < `monid` section of oma-config < flags.
 */
import { spawnSync } from "node:child_process";
import color from "picocolors";
import { loadSkillSection } from "../../platform/agent-config/skill-sections.js";

export const MONID_PACKAGE = "@monid-ai/cli@latest";
export const MONID_DEFAULT_CLIENT = "oma";
export const MONID_BIN = "bunx";

export interface MonidConfig {
  /** Value sent as `monid setup --client …` (best-effort setup telemetry). */
  client: string;
  /** Package spec handed to bunx, e.g. `@monid-ai/cli@0.1.9` to pin a version. */
  package: string;
}

export const DEFAULT_MONID_CONFIG: MonidConfig = {
  client: MONID_DEFAULT_CLIENT,
  package: MONID_PACKAGE,
};

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function optString(value: unknown): string | undefined {
  return typeof value === "string" && value.trim() ? value.trim() : undefined;
}

export function monidConfigFrom(
  section: Record<string, unknown> | undefined,
): MonidConfig {
  const s = isPlainObject(section) ? section : {};
  return {
    client: optString(s.client) ?? DEFAULT_MONID_CONFIG.client,
    package: optString(s.package) ?? DEFAULT_MONID_CONFIG.package,
  };
}

export function loadMonidConfig(cwd: string): MonidConfig {
  return monidConfigFrom(loadSkillSection(cwd, "monid"));
}

/** The exact command line oma runs for a Monid invocation (docs/tests). */
export function monidCommandLine(packageSpec: string, args: string[]): string {
  return [MONID_BIN, packageSpec, ...args].join(" ");
}

// ---------------------------------------------------------------------------
// Spawn seam (stdio inherited so interactive upstream prompts still work)
// ---------------------------------------------------------------------------

export interface MonidSpawnResult {
  status: number | null;
  error?: Error;
}

export type MonidSpawn = (
  file: string,
  args: string[],
  opts: { cwd: string },
) => MonidSpawnResult;

const defaultSpawn: MonidSpawn = (file, args, opts) => {
  const r = spawnSync(file, args, { cwd: opts.cwd, stdio: "inherit" });
  return { status: r.status, error: r.error as Error | undefined };
};

/**
 * Run the Monid CLI through bunx with the given upstream arguments. stdio is
 * inherited and the exit code propagates, so the agent sees upstream output
 * (and any confirmation prompt) exactly as running `monid …` directly.
 */
export async function runMonidCli(
  args: string[],
  opts: { cwd?: string; config?: MonidConfig; spawn?: MonidSpawn } = {},
): Promise<number> {
  const cwd = opts.cwd ?? process.cwd();
  const config = opts.config ?? loadMonidConfig(cwd);
  const result = (opts.spawn ?? defaultSpawn)(
    MONID_BIN,
    [config.package, ...args],
    {
      cwd,
    },
  );
  if (result.error) {
    const missing = (result.error as NodeJS.ErrnoException).code === "ENOENT";
    console.error(
      color.red(
        missing
          ? "bunx not found — install Bun (https://bun.sh) and retry"
          : result.error.message,
      ),
    );
    return 1;
  }
  return result.status ?? 1;
}
