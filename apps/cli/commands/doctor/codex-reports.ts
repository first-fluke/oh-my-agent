import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { AGENT_OUTPUT_DIRS } from "../../io/agent-output.js";
import { covers } from "../../io/runtime-dispatch/codex-flags.js";
import { loadOmaConfig } from "../../utils/config.js";
import { hostFolder } from "../../utils/host-folder.js";
import { readConfig, readProjectConfig } from "../../vendors/codex/plugins.js";

export interface CodexReportsHint {
  message: string;
  url: string;
}

/** What decides in a `config.toml` where an agent may write. */
interface Settings {
  sandbox_mode?: unknown;
  sandbox_workspace_write?: { writable_roots?: unknown };
  default_permissions?: unknown;
  permissions?: Record<
    string,
    { extends?: unknown; filesystem?: Record<string, Record<string, unknown>> }
  >;
}

const PAGE = "https://firstfluke.com/oh-my-agent/docs/guide/codex-permissions/";

/** What a permission profile, or one that it extends, says about a folder. */
function access(
  files: Settings[],
  name: unknown,
  dir: string,
  seen: readonly string[] = [],
): unknown {
  if (typeof name !== "string" || seen.includes(name)) return undefined;
  if (name === ":danger-full-access") return "write";
  const parts = files.map((file) => file.permissions?.[name]);
  const rules = parts.map((part) => part?.filesystem?.[":workspace_roots"]);
  const parent = parts.find((part) => part?.extends !== undefined)?.extends;
  return (
    [dir, ".agents"]
      .flatMap((path) => rules.map((rule) => rule?.[path]))
      .find((rule) => rule !== undefined) ??
    access(files, parent, dir, [...seen, name])
  );
}

/**
 * The older list of folders in the `config.toml` of `folder`. Codex replaces
 * `~`, and a relative path starts at that folder.
 */
function writableRoots(
  settings: Settings,
  folder: string,
  home: string,
): string[] | undefined {
  const roots = settings.sandbox_workspace_write?.writable_roots;
  return Array.isArray(roots)
    ? roots.map((root) =>
        resolve(
          folder,
          String(root).replace(/^~(?=[\\/]|$)/, () => home),
        ),
      )
    : undefined;
}

/**
 * Whether an agent may write to a folder of the project in a session that the
 * user starts. The strongest file that selects a sandbox decides, and in one
 * file a profile beats `sandbox_mode` (Codex 0.180.0, `permission_config.rs`).
 */
function isOpen(
  projectRoot: string,
  files: Settings[],
  roots: string[],
  dir: string,
): boolean {
  const file = files.find(
    (file) =>
      file.default_permissions !== undefined || file.sandbox_mode !== undefined,
  );
  if (file?.default_permissions !== undefined)
    return access(files, file.default_permissions, dir) === "write";
  if (file?.sandbox_mode === "danger-full-access") return true;
  if (file?.sandbox_mode === "read-only") return false;
  return roots.some((root) => covers(root, join(projectRoot, dir)));
}

/**
 * Codex keeps `.agents` read-only. OMA opens the two output folders for the
 * agents it starts itself, but for a session of the user only the user can.
 * Returns null when the project does not use Codex or the folders are open.
 */
export function collectCodexReports(
  projectRoot: string,
  { env = process.env, home = homedir() } = {},
): CodexReportsHint | null {
  const vendors: unknown = loadOmaConfig(projectRoot)?.vendors;
  const used = Array.isArray(vendors)
    ? vendors.includes("codex")
    : existsSync(join(projectRoot, ".codex", "hooks.json"));
  const codex = hostFolder("codex", { env, home }).read;
  if (!used || !existsSync(codex)) return null;
  const config = readConfig(join(codex, "config.toml"));
  const user = config as Settings;
  const project = readProjectConfig(projectRoot, config) as Settings;
  const files = [project, user];
  const roots =
    writableRoots(project, join(projectRoot, ".codex"), home) ??
    writableRoots(user, codex, home) ??
    [];
  if (AGENT_OUTPUT_DIRS.every((dir) => isOpen(projectRoot, files, roots, dir)))
    return null;
  return {
    message: `Codex keeps ${AGENT_OUTPUT_DIRS.join(" and ")} read-only, so agents cannot save their reports in a Codex session that you start yourself. The setting that allows it: ${PAGE}`,
    url: PAGE,
  };
}
