/**
 * Plugin emit targets for the hosts that read a Claude-compatible manifest
 * from a dot-directory at the repo root. Grok and ZCode also read a catalog
 * there, so adding the repository as a marketplace lists the same `oma` and
 * domain entries as the Claude marketplace.
 *
 * - Grok Build: `.grok-plugin/` (docs.x.ai/build/features/skills-plugins-marketplaces,
 *   github.com/xai-org/plugin-marketplace).
 * - ZCode: `.zcode-plugin/` (zcode.z.ai/en/docs/plugin). Domain roots resolve
 *   through their Claude manifests, which ZCode reads as the fallback.
 * - Kimi Code: `.kimi-plugin/` (moonshotai.github.io/kimi-code/en/customization/plugins.html),
 *   installed with `/plugins install <path-or-github-url>`.
 *
 * None of them declares hooks. The Claude hook commands expand
 * `${CLAUDE_PLUGIN_ROOT}` / `CLAUDE_PROJECT_DIR`, which Grok and ZCode do not
 * document, and Kimi runs plugin hooks from a per-user managed copy, which
 * would bootstrap the wrong directory. `oma install` provisions the native
 * hook bridges instead.
 */
import { join } from "node:path";
import { discoverSkillDirs } from "./agent-skills.js";
import { writeJson } from "./files.js";
import {
  AGENTS_DIR,
  buildMcpServers,
  listAgentFiles,
  MARKETPLACE_NAME,
  marketplaceEntries,
  mcpReport,
  PLUGIN_NAME,
  pluginIdentity,
} from "./native-manifest.js";
import { REPOSITORY_URL, readPackageMetadata } from "./package-metadata.js";

type Json = Record<string, unknown>;

/** The SSOT agent files and MCP servers, as every native manifest lists them. */
function components(repoRoot: string) {
  const mcp = buildMcpServers(repoRoot);
  return {
    agents: listAgentFiles(repoRoot).map((file) => `./${AGENTS_DIR}/${file}`),
    ...(mcp ? { mcpServers: mcp.mcpServers } : {}),
  };
}

function buildClaudeStyleManifest(repoRoot: string, host: string): Json {
  const pkg = readPackageMetadata(repoRoot);
  return {
    ...pluginIdentity(pkg),
    keywords: [...pkg.keywords, host],
    // The root `skills/` tree is the Agent Plugins package: every skill
    // bundles its shared resources, so each folder loads in isolation.
    skills: discoverSkillDirs(repoRoot).map((name) => `./skills/${name}`),
    ...components(repoRoot),
  };
}

export const buildGrokManifest = (repoRoot: string) =>
  buildClaudeStyleManifest(repoRoot, "grok");
export const buildZcodeManifest = (repoRoot: string) =>
  buildClaudeStyleManifest(repoRoot, "zcode");

/**
 * `skills` entries are scan directories, so Kimi gets the root `./skills`
 * tree. `.agents/agents/*.md` already use Kimi's agent format (unknown
 * frontmatter keys are ignored), so the SSOT files are referenced directly.
 */
export function buildKimiManifest(repoRoot: string): Json {
  const pkg = readPackageMetadata(repoRoot);
  return {
    name: PLUGIN_NAME,
    version: pkg.version,
    description: pkg.description,
    keywords: [...pkg.keywords, "kimi"],
    author: pkg.author.name,
    homepage: pkg.homepage,
    license: pkg.license,
    interface: {
      displayName: "oh-my-agent",
      shortDescription: "Skills, specialist agents, and MCP servers for oma",
      longDescription: pkg.description,
      developerName: pkg.author.name,
      websiteURL: pkg.homepage,
      defaultLocale: "en-US",
    },
    skills: ["./skills"],
    ...components(repoRoot),
    skillInstructions:
      "Skills from oh-my-agent reference shared resources under their own references/_shared/ folder. Respond in the user's prompt language; keep code, commit messages, and file paths in English.",
  };
}

/**
 * Sources use Grok's local object form, resolved against the marketplace
 * repository root; `url` sources would require a pinned 40-hex commit sha.
 */
export function buildGrokMarketplace(repoRoot: string): Json {
  const pkg = readPackageMetadata(repoRoot);
  return {
    name: MARKETPLACE_NAME,
    description: pkg.description,
    owner: { name: pkg.author.name, url: REPOSITORY_URL },
    plugins: marketplaceEntries(pkg).map(
      ({ path, keywords, tags, ...entry }) => ({
        ...entry,
        source: { type: "local", path },
        keywords,
        tags,
        homepage: pkg.homepage,
        author: pkg.author.name,
      }),
    ),
  };
}

/**
 * Entries carry `version` because ZCode's "Check for updates" compares it
 * against the installed `plugin.json`; release-please bumps every
 * `plugins[*].version` alongside the manifests.
 */
export function buildZcodeMarketplace(repoRoot: string): Json {
  const pkg = readPackageMetadata(repoRoot);
  return {
    name: MARKETPLACE_NAME,
    description: pkg.description,
    plugins: marketplaceEntries(pkg).map((entry) => ({
      name: entry.name,
      source: entry.path,
      description: entry.description,
      version: pkg.version,
      category: entry.category,
      tags: entry.tags,
    })),
  };
}

function emitNativePlugin(repoRoot: string, outDir: string, manifest: Json) {
  return {
    outDir,
    manifestPath: writeJson(join(outDir, "plugin.json"), manifest),
    agents: listAgentFiles(repoRoot).map((file) => file.replace(/\.md$/, "")),
    mcp: mcpReport(buildMcpServers(repoRoot)),
  };
}

/** Emit `.grok-plugin/{plugin.json, marketplace.json}` under `outDir`. */
export function emitGrokPlugin(repoRoot: string, outDir: string) {
  return {
    ...emitNativePlugin(repoRoot, outDir, buildGrokManifest(repoRoot)),
    marketplacePath: writeJson(
      join(outDir, "marketplace.json"),
      buildGrokMarketplace(repoRoot),
    ),
  };
}

/** Emit `.zcode-plugin/{plugin.json, marketplace.json}` under `outDir`. */
export function emitZcodePlugin(repoRoot: string, outDir: string) {
  return {
    ...emitNativePlugin(repoRoot, outDir, buildZcodeManifest(repoRoot)),
    marketplacePath: writeJson(
      join(outDir, "marketplace.json"),
      buildZcodeMarketplace(repoRoot),
    ),
  };
}

/** Emit `.kimi-plugin/plugin.json` under `outDir`. */
export function emitKimiPlugin(repoRoot: string, outDir: string) {
  return emitNativePlugin(repoRoot, outDir, buildKimiManifest(repoRoot));
}
