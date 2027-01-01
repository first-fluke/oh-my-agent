// The plugin and `oma install` in one project give a host every skill twice:
// it keeps a plugin's skills beside the project's and the user's own.

import { existsSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { DOMAIN_PRESETS } from "../../../../packages/config/domain-presets.js";
import { hostFolder } from "../../utils/host-folder.js";
import { enabledClaudePlugins } from "../../vendors/claude/plugins.js";
import { enabledCodexPlugins } from "../../vendors/codex/plugins.js";

/** The names oh-my-agent publishes its plugins under. */
const OMA_PLUGINS = new Set([
  "oma",
  "oh-my-agent",
  ...Object.keys(DOMAIN_PRESETS).map((domain) => `oma-${domain}`),
]);

export interface PluginDuplicate {
  host: "Claude Code" | "Codex";
  /** `<name>@<marketplace>`. */
  plugin: string;
  skills: string[];
  /** How to turn the plugin off for this project. */
  turnOff: string;
}

function skillNames(folder: string): string[] {
  try {
    return readdirSync(folder).filter((name) =>
      existsSync(join(folder, name, "SKILL.md")),
    );
  } catch {
    return [];
  }
}

export function collectPluginDuplicates(
  projectRoot: string,
  { env = process.env, home = homedir() } = {},
): PluginDuplicate[] {
  const options = { env, home };
  const claude = hostFolder("claude", options).read;
  const codex = hostFolder("codex", options).read;
  const hosts = [
    {
      host: "Claude Code" as const,
      plugins: enabledClaudePlugins(projectRoot, options),
      folders: [join(projectRoot, ".claude", "skills"), join(claude, "skills")],
      turnOff: (id: string) => `claude plugin disable ${id} --scope local`,
    },
    {
      host: "Codex" as const,
      plugins: enabledCodexPlugins(projectRoot, options),
      folders: [
        join(projectRoot, ".agents", "skills"),
        join(projectRoot, ".codex", "skills"),
        join(codex, "skills"),
        join(home, ".agents", "skills"),
      ],
      turnOff: (id: string) =>
        `add to .codex/config.toml, which Codex reads in a trusted project:\n[plugins."${id}"]\nenabled = false`,
    },
  ];
  return hosts.flatMap(({ host, plugins, folders, turnOff }) => {
    const own = new Set(folders.flatMap(skillNames));
    return plugins.flatMap(({ id, path }) => {
      if (!OMA_PLUGINS.has(id.split("@")[0] ?? "")) return [];
      const skills = skillNames(join(path, "skills"))
        .filter((name) => own.has(name))
        .sort();
      return skills.length > 0
        ? [{ host, plugin: id, skills, turnOff: turnOff(id) }]
        : [];
    });
  });
}

/** The text of the doctor note; empty when no skill is listed twice. */
export function formatPluginDuplicates(duplicates: PluginDuplicate[]): string {
  if (duplicates.length === 0) return "";
  return [
    ...duplicates.map(
      ({ host, plugin, skills, turnOff }) =>
        `${host} lists ${skills.length} ${skills.length === 1 ? "skill" : "skills"} twice, from the plugin ${plugin} and from oma install:\n${skills.join(", ")}\nTo turn the plugin off for this project, ${host === "Codex" ? "" : "run: "}${turnOff}`,
    ),
    "A plugin that is off also brings no hooks, commands or agents here; oma install has its own. Nothing was changed.",
  ].join("\n\n");
}
