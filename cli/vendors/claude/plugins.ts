import { homedir } from "node:os";
import { join } from "node:path";
import { hostFolder } from "../../utils/host-folder.js";
import { safeReadJson } from "../../utils/safe-json.js";

type Settings = { enabledPlugins?: Record<string, unknown> };
type Installs = {
  plugins?: Record<
    string,
    Array<{ scope?: string; projectPath?: string; installPath?: string }>
  >;
};

/**
 * The marketplace plugins Claude Code loads in a project, with the folder of
 * each: on in the settings (user, project, local; the last that names a plugin
 * wins) and installed.
 * https://code.claude.com/docs/en/plugins/loading.md
 */
export function enabledClaudePlugins(
  projectRoot: string,
  { env = process.env, home = homedir() } = {},
): Array<{ id: string; path: string }> {
  const config = hostFolder("claude", { env, home }).read;
  const plugins =
    env.CLAUDE_CODE_PLUGIN_CACHE_DIR?.trim() || join(config, "plugins");
  const on: Record<string, unknown> = {};
  for (const file of [
    join(config, "settings.json"),
    join(projectRoot, ".claude", "settings.json"),
    join(projectRoot, ".claude", "settings.local.json"),
  ])
    Object.assign(on, safeReadJson<Settings>(file)?.enabledPlugins);
  const installs = safeReadJson<Installs>(
    join(plugins, "installed_plugins.json"),
  )?.plugins;
  return Object.entries(on).flatMap(([id, value]) => {
    const records = installs?.[id] ?? [];
    const path = (
      records.find((record) => record.projectPath === projectRoot) ??
      records.find((record) => record.scope === "user") ??
      records[0]
    )?.installPath;
    return value === true && path ? [{ id, path }] : [];
  });
}
