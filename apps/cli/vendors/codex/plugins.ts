import { readdirSync, readFileSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parse as parseToml } from "smol-toml";
import { hostFolder } from "../../utils/host-folder.js";

type Config = {
  plugins?: Record<string, { enabled?: unknown }>;
  projects?: Record<string, { trust_level?: unknown }>;
};

/** The settings in a `config.toml`; a missing or broken file has none. */
export function readConfig(path: string): Config {
  try {
    return parseToml(readFileSync(path, "utf-8")) as Config;
  } catch {
    return {};
  }
}

/** A project's `.codex/config.toml`: it counts only when the user trusts the project. */
export function readProjectConfig(projectRoot: string, user: Config): Config {
  let real = projectRoot;
  try {
    real = realpathSync(projectRoot);
  } catch {
    // A missing folder has no config of its own.
  }
  return [projectRoot, real].some(
    (path) => user.projects?.[path]?.trust_level === "trusted",
  )
    ? readConfig(join(projectRoot, ".codex", "config.toml"))
    : {};
}

/** The folder of the installed copy: `plugins/cache/<market>/<name>/<version>`. */
function installedCopy(codex: string, id: string): string | undefined {
  const [name = "", marketplace = ""] = id.split("@");
  const versions = join(codex, "plugins", "cache", marketplace, name);
  try {
    const newest = readdirSync(versions)
      .sort((a, b) => a.localeCompare(b, undefined, { numeric: true }))
      .at(-1);
    return newest ? join(versions, newest) : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The plugins Codex loads in a project, with the folder of each. A project's
 * `.codex/config.toml` can switch one on or off, and counts only when the user
 * trusts the project.
 * https://developers.openai.com/plugins/build/plugins
 */
export function enabledCodexPlugins(
  projectRoot: string,
  { env = process.env, home = homedir() } = {},
): Array<{ id: string; path: string }> {
  const codex = hostFolder("codex", { env, home }).read;
  const user = readConfig(join(codex, "config.toml"));
  const project = readProjectConfig(projectRoot, user);
  const on = new Map<string, unknown>();
  for (const config of [user, project])
    for (const [id, plugin] of Object.entries(config.plugins ?? {}))
      if (plugin.enabled !== undefined) on.set(id, plugin.enabled);
  return [...on].flatMap(([id, enabled]) => {
    const path = enabled === true ? installedCopy(codex, id) : undefined;
    return path ? [{ id, path }] : [];
  });
}
