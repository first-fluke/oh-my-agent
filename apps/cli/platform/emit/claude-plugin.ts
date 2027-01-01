import { existsSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { DOMAIN_PRESETS } from "../../../../packages/config/domain-presets.js";
import { parseFrontmatter } from "../../utils/frontmatter.js";
import { bindPackagedAgent } from "../agent-composer.js";
import { buildPluginManifest, PORTABLE_DESCRIPTION } from "./agent-plugin.js";
import { emitAgentSkills, SKILLS_DIR } from "./agent-skills.js";
import { copyIfPresent, writeJson, writePackageFile } from "./files.js";
import {
  AGENTS_DIR,
  descriptionOf,
  listAgentFiles,
  MARKETPLACE_NAME,
  marketplaceEntries,
  pluginIdentity,
} from "./native-manifest.js";
import {
  HOMEPAGE_URL,
  REPOSITORY_URL,
  readPackageMetadata,
  readRootPackage,
} from "./package-metadata.js";
import {
  buildWorkflowCommand,
  writeWorkflowCommands,
} from "./workflow-commands.js";

/** Listing copy of the full `oma` entry. */
const FULL_DESCRIPTION = "All OMA skills and specialist teams";

/** Seconds per hook event; PreToolUse outlives the 20s merge-invariant budget. */
const HOOK_TIMEOUT_S: Record<string, number> = {
  SessionStart: 600,
  PreToolUse: 26,
  Stop: 40,
};

/** Build the catalog; each entry delegates components to its own manifest. */
export function buildMarketplaceManifest(
  repoRoot: string,
): Record<string, unknown> {
  const pkg = readPackageMetadata(repoRoot, PORTABLE_DESCRIPTION);
  const [full, ...domains] = marketplaceEntries(
    readPackageMetadata(repoRoot, FULL_DESCRIPTION),
  );
  return {
    $schema: "https://anthropic.com/claude-code/marketplace.schema.json",
    name: MARKETPLACE_NAME,
    owner: { name: pkg.author.name, url: pkg.homepage },
    metadata: { description: pkg.description, version: pkg.version },
    plugins: [
      { name: full?.name, description: full?.description, source: full?.path },
      ...domains.map(({ name, description, category, path }) => ({
        name,
        description,
        category,
        source: path,
      })),
    ],
  };
}

/**
 * Write one command per workflow into `dir`, so `/oma:work` and its like exist
 * from the first session, before the bootstrap has linked the project's own.
 * The bootstrap runs in the background, hence the wait.
 */
function emitClaudeCommands(
  repoRoot: string,
  dir: string,
  skills?: readonly string[],
): string[] {
  return writeWorkflowCommands(
    repoRoot,
    dir,
    (command) =>
      buildWorkflowCommand(
        command,
        "If that file is missing, the project is not set up yet. The plugin's session-start hook sets it up in the background, so ask the user to run this command again in a minute. When the file is still missing, or `.agents/state/plugin-bootstrap.last-error.log` exists, the user runs `oma install` in the project.",
      ),
    skills,
  );
}

/** One Claude hook registration of a domain package. */
function domainHook(domain: string, event: string, matcher?: string) {
  const bootstrap = event === "SessionStart";
  const script = bootstrap
    ? `plugin-bootstrap.sh" ${domain}`
    : `plugin-hook.sh" ${event}${matcher ? ` ${matcher}` : ""}`;
  return {
    [event]: [
      {
        ...(matcher ? { matcher } : {}),
        hooks: [
          {
            type: "command",
            command: `sh "\${CLAUDE_PLUGIN_ROOT}/scripts/${script}`,
            ...(bootstrap ? { async: true } : {}),
            timeout: HOOK_TIMEOUT_S[event] ?? 15,
          },
        ],
      },
    ],
  };
}

/**
 * Write the agents of a package that carries its own `skills/`, with their
 * paths inside the package. Returns the names that have a definition.
 */
function emitPackagedAgents(
  repoRoot: string,
  root: string,
  names: readonly string[],
): string[] {
  return names.filter((name) => {
    const source = join(repoRoot, AGENTS_DIR, name);
    if (!existsSync(source)) return false;
    writePackageFile(
      join(root, "agents", name),
      // Claude Code replaces the variable in the body of a plugin's agent.
      bindPackagedAgent(
        readFileSync(source, "utf-8"),
        `\${CLAUDE_PLUGIN_ROOT}`,
      ),
    );
    return true;
  });
}

/**
 * Isolated roots prevent Claude from merging the full plugin manifest or
 * discovering every root skill while loading a domain entry.
 */
function emitDomainPlugin(
  repoRoot: string,
  root: string,
  domain: keyof typeof DOMAIN_PRESETS,
): void {
  const preset = DOMAIN_PRESETS[domain];
  const name = `oma-${domain}`;
  rmSync(root, { recursive: true, force: true });
  copyIfPresent(join(repoRoot, "LICENSE"), join(root, "LICENSE"));
  // Installed as one plugin directory, like the directory entry: one
  // `skills/_shared/` tree instead of a bundle inside every skill.
  const skills = emitAgentSkills(repoRoot, join(root, "skills"), {
    skills: preset.skills,
    sharedResources: "package",
  });
  const agents = emitPackagedAgents(
    repoRoot,
    root,
    preset.agents.map((agent) => `${agent}.md`),
  );
  for (const script of ["plugin-bootstrap.sh", "plugin-hook.sh"])
    copyIfPresent(
      join(repoRoot, "scripts", script),
      join(root, "scripts", script),
    );
  writeJson(join(root, "selection.json"), {
    preset: domain,
    skills: preset.skills,
  });
  const commands = emitClaudeCommands(
    repoRoot,
    join(root, "commands"),
    preset.skills,
  );
  const portable = buildPluginManifest(repoRoot, []);
  writeJson(join(root, ".claude-plugin", "plugin.json"), {
    name,
    version: portable.version,
    description: preset.description,
    author: { name: "First Fluke" },
    skills: skills.map((skill) => `./skills/${skill.skill}`),
    agents: agents.map((name) => `./agents/${name}`),
    commands: commands.map((name) => `./commands/${name}.md`),
    hooks: {
      ...domainHook(domain, "SessionStart"),
      ...domainHook(domain, "UserPromptSubmit"),
      ...domainHook(domain, "PreToolUse", "Bash"),
      ...domainHook(domain, "Stop"),
    },
  });
  // Codex resolves a plugin root manifest and hardcodes `./skills`, so the
  // domain roots need the portable manifest too (Claude reads
  // `.claude-plugin/plugin.json`).
  writeJson(join(root, "plugin.json"), {
    ...portable,
    name,
    description: preset.description,
  });
}

/**
 * Emit the marketplace manifest to `outDir/marketplace.json`. The canonical
 * committed copy lives at the repo-root `.claude-plugin/marketplace.json`
 * (the path Claude Code auto-discovers), so `oma emit` targets that directory
 * directly — emit, not a hand-authored file, is the single source of truth.
 * `outDir` is honored verbatim so the drift check can emit into a scratch
 * directory without touching the working tree.
 */
export function emitClaudePlugin(repoRoot: string, outDir: string) {
  const outPath = writeJson(
    join(outDir, "marketplace.json"),
    buildMarketplaceManifest(repoRoot),
  );
  // Not in `commands/` at the root: that is a default folder of plugins, and the
  // repository root is also the package of other hosts.
  rmSync(join(outDir, "commands"), { recursive: true, force: true });
  const commands = emitClaudeCommands(repoRoot, join(outDir, "commands"));
  // No `skills`: Claude Code scans `skills/` of a plugin on its own, and a
  // listed folder is added to that, so every skill would load twice.
  writeJson(join(outDir, "plugin.json"), {
    ...pluginIdentity(readPackageMetadata(repoRoot, FULL_DESCRIPTION)),
    agents: listAgentFiles(repoRoot).map((name) => `./${AGENTS_DIR}/${name}`),
    commands: commands.map((name) => `./.claude-plugin/commands/${name}.md`),
    hooks: "./hooks/hooks.json",
  });
  for (const domain of Object.keys(DOMAIN_PRESETS))
    emitDomainPlugin(
      repoRoot,
      join(outDir, "domains", domain),
      domain as keyof typeof DOMAIN_PRESETS,
    );
  emitDirectoryPlugin(repoRoot, join(outDir, "directory"));
  return { outPath };
}

/**
 * The entry submitted to Anthropic's plugin directory. The directory reads
 * one plugin folder and scans everything it runs, so this entry carries skills
 * and agents only. It has no hooks, scripts, or MCP servers, which means
 * installing it never downloads or executes anything.
 */
function emitDirectoryPlugin(repoRoot: string, root: string): void {
  rmSync(root, { recursive: true, force: true });
  copyIfPresent(join(repoRoot, "LICENSE"), join(root, "LICENSE"));
  // The directory keeps the icon from the first submission, so it must be
  // present before the plugin is ever saved in the developer portal.
  copyIfPresent(
    join(repoRoot, "apps/web/static/icons/ios/512.png"),
    join(root, ".claude-plugin", "icon.png"),
  );
  const skills = emitAgentSkills(repoRoot, join(root, "skills"), {
    sharedResources: "package",
  }).map((result) => result.skill);
  const agentsDir = join(repoRoot, AGENTS_DIR);
  const agents = listAgentFiles(repoRoot);
  emitPackagedAgents(repoRoot, root, agents);

  const pkg = readPackageMetadata(repoRoot);
  writeJson(join(root, ".claude-plugin", "plugin.json"), {
    name: MARKETPLACE_NAME,
    version: pkg.version,
    description: `${skills.length} skills and ${agents.length} specialist agents that plan, build in parallel, review, and debug.`,
    author: { name: "First Fluke" },
    homepage: HOMEPAGE_URL,
    documentationUrl: `${HOMEPAGE_URL}/`,
    supportUrl: `${REPOSITORY_URL}/issues`,
    repository: REPOSITORY_URL,
    license: pkg.license,
    skills: skills.map((skill) => `./skills/${skill}`),
    agents: agents.map((name) => `./agents/${name}`),
  });

  const list = (entries: Array<[name: string, file: string]>) =>
    entries
      .map(
        ([name, file]) =>
          `- **${name}** ${descriptionOf(parseFrontmatter(readFileSync(file, "utf-8")).frontmatter)}`,
      )
      .join("\n");
  writePackageFile(
    join(root, "README.md"),
    `# oh-my-agent

**Ship 600+ contributions a day, safely and maintainably.**

oh-my-agent turns Claude into a team. A planner splits the work, engineers build in parallel, a reviewer checks the result, and a debugger fixes the root cause.

This plugin adds ${skills.length} skills and ${agents.length} specialist agents. Claude loads a skill only when a task needs it, so the rest stay out of your context.

## Agents

${list(agents.map((name) => [name.replace(/\.md$/, ""), join(agentsDir, name)]))}

## Skills

${list(skills.map((name) => [name, join(repoRoot, SKILLS_DIR, name, "SKILL.md")]))}

## What this plugin runs

This plugin has no hooks, no MCP servers, and no install step. It only adds instructions.

Some skills ask Claude to run local tools such as \`git\`, \`gh\`, or the \`oma\` command line tool when they are installed. A few skills can call services you set up yourself, such as a search, image, or video provider. Claude runs those commands under your normal permission settings, and nothing runs on its own.

For workflows, project hooks, and the \`oma\` command line tool, install the full runtime from [first-fluke/oh-my-agent](https://github.com/first-fluke/oh-my-agent).

## License

MIT
`,
  );
}

/**
 * Codex marketplace metadata; source paths resolve from the repository root.
 * The full `oma` entry is the repository root itself (an Agent Plugins 1.0
 * package, like the Claude marketplace's `./` entry): marketplace installs
 * clone the repository without dependencies, so no clean copy needs to be
 * committed for them. `codex-plugin/` is only emitted for local-path installs.
 */
export function emitCodexMarketplace(repoRoot: string, outDir: string): string {
  return writeJson(join(outDir, "marketplace.json"), {
    name: MARKETPLACE_NAME,
    interface: {
      displayName: "oh-my-agent",
      shortDescription:
        readRootPackage(repoRoot).name ??
        "Scoped agent skills and specialist teams",
    },
    plugins: marketplaceEntries(readPackageMetadata(repoRoot)).map(
      ({ name, path }) => ({
        name,
        source: { source: "local", path },
        policy: { installation: "AVAILABLE", authentication: "ON_INSTALL" },
        category: "Productivity",
      }),
    ),
  });
}
