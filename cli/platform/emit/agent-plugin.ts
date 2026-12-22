import { existsSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
import { emitAgentSkills, SKILLS_DIR, skillReport } from "./agent-skills.js";
import {
  COPILOT_EXTENSION_NAMESPACE,
  emitCopilotExtension,
} from "./copilot-plugin.js";
import { copyIfPresent, writeJson } from "./files.js";
import {
  buildMcpServers,
  mcpReport,
  pluginIdentity,
} from "./native-manifest.js";
import { readPackageMetadata } from "./package-metadata.js";

/** Canonical schema identifiers for the Agent Plugins 1.0.0 release. */
const PLUGIN_SCHEMA_ID =
  "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json";
const MCP_SCHEMA_ID = "https://agent-plugins.org/schemas/1.0.0/mcp.schema.json";

/** Listing copy of the portable package and the Claude marketplace. */
export const PORTABLE_DESCRIPTION =
  "Portable multi-agent harness for .agents-based skills and workflows";

/**
 * Reverse-domain client-extension namespace (firstfluke.com). Everything the
 * portable spec does not cover — agents, workflows, rules, oma-config.yaml —
 * ships under this directory; conformant clients ignore it, oma-aware
 * installs read it.
 */
export const OMA_EXTENSION_NAMESPACE = "com.firstfluke.oma";

/**
 * SSOT entries projected into the extension namespace dir. Hooks are
 * intentionally absent: they are runtime machinery that only works with the
 * oma CLI installed, so shipping them in a portable package would be inert.
 */
const EXTENSION_ENTRIES = [
  ".agents/agents",
  ".agents/workflows",
  ".agents/rules",
  ".agents/oma-config.yaml",
] as const;

/**
 * Keywords every emitted manifest carries. Beyond being descriptive tags,
 * they are Kiro's activation vocabulary: a Power loads when a prompt mentions
 * one of its `keywords` (kiro.dev/docs/powers/create), so the list spells out
 * the terms users actually say — the product names and the verbs behind the
 * workflows — rather than only taxonomy words.
 */
export const BASE_KEYWORDS = [
  "oma",
  "oh-my-agent",
  "multi-agent",
  "orchestrator",
  "orchestrate",
  "workflow",
  "workflows",
  "skills",
  "agents",
] as const;

export interface PluginManifestOptions {
  /**
   * Register GitHub Copilot CLI's client-extension namespace. Copilot reads
   * its components from the fixed `com.github.copilot/` locations, so the
   * namespace object stays empty: the spec only requires it to be an object,
   * and declaring no component paths keeps the defaults authoritative.
   */
  copilot?: boolean;
  /**
   * Directory prefix used in `extensions["com.firstfluke.oma"].entries`.
   * Defaults to `".agents"` for the repo-root package (where `.agents/` already
   * sits beside `plugin.json`). Standalone clean copies such as `codex-plugin/`
   * bundle the payload under `com.firstfluke.oma/` and pass
   * `OMA_EXTENSION_NAMESPACE`.
   */
  extensionPrefix?: string;
}

/** Build the root plugin.json manifest for the portable package. */
export function buildPluginManifest(
  repoRoot: string,
  extensionEntries: readonly string[],
  { copilot, extensionPrefix = ".agents" }: PluginManifestOptions = {},
): Record<string, unknown> {
  const pkg = readPackageMetadata(repoRoot, PORTABLE_DESCRIPTION);
  const extensions: Record<string, Record<string, unknown>> = {};
  if (extensionEntries.length > 0) {
    extensions[OMA_EXTENSION_NAMESPACE] = {
      entries: extensionEntries.map(
        (entry) => `./${extensionPrefix}/${basename(entry)}`,
      ),
    };
  }
  if (copilot) extensions[COPILOT_EXTENSION_NAMESPACE] = {};
  return {
    $schema: PLUGIN_SCHEMA_ID,
    ...pluginIdentity(pkg),
    author: { name: pkg.author.name },
    keywords: [...new Set([...BASE_KEYWORDS, ...pkg.keywords])],
    ...(Object.keys(extensions).length > 0 ? { extensions } : {}),
  };
}

/**
 * Clean copy of the root package for local-path installs (Copilot, Kiro,
 * Qwen, ...): the repository root also carries the source tree and
 * `node_modules`, which a local-path install would copy. Emitted and
 * gitignored; the release workflow attaches it as `oma-agent-plugin.tar.gz`.
 */
export const CODEX_PLUGIN_DIR = "codex-plugin";

/**
 * Write one package root: skills, mcp.json, the Copilot namespace dir and the
 * plugin.json that registers them. The repo-root package leaves `.agents/` in
 * place and points plugin.json at `./.agents/...` to avoid duplicating it in
 * git; a standalone copy bundles it under `com.firstfluke.oma/`.
 *
 * Hosts install a standalone tree whole, so its shared references live once at
 * `skills/_shared/`. Only the root package bundles them into every skill:
 * `skills use <repo>@<skill>` copies a single skill directory out of it.
 */
function emitPackage(repoRoot: string, root: string, standalone: boolean) {
  const skills = emitAgentSkills(
    repoRoot,
    join(root, "skills"),
    standalone ? { sharedResources: "package" } : {},
  );
  const mcp = buildMcpServers(repoRoot, { portable: true });
  if (mcp) {
    writeJson(join(root, "mcp.json"), {
      $schema: MCP_SCHEMA_ID,
      mcpServers: mcp.mcpServers,
    });
  }
  const extensionEntries = EXTENSION_ENTRIES.filter((entry) =>
    existsSync(join(repoRoot, entry)),
  );
  if (standalone) {
    for (const entry of extensionEntries) {
      copyIfPresent(
        join(repoRoot, entry),
        join(root, OMA_EXTENSION_NAMESPACE, basename(entry)),
      );
    }
  }
  const copilot = emitCopilotExtension(repoRoot, root);
  const manifestPath = writeJson(
    join(root, "plugin.json"),
    buildPluginManifest(repoRoot, extensionEntries, {
      copilot: true,
      extensionPrefix: standalone ? OMA_EXTENSION_NAMESPACE : ".agents",
    }),
  );
  return { skills, mcp, extensionEntries, copilot, manifestPath };
}

/**
 * Emit the portable package and its dedicated Codex install root.
 * Rebuild only package-owned paths; preserve unrelated repository files.
 */
export function emitAgentPlugin(repoRoot: string, outDir: string) {
  for (const artifact of [
    "plugin.json",
    "skills",
    "mcp.json",
    OMA_EXTENSION_NAMESPACE,
    CODEX_PLUGIN_DIR,
  ]) {
    rmSync(join(outDir, artifact), { recursive: true, force: true });
  }
  // The package-level tree serves consumers that reference it directly.
  copyIfPresent(
    join(repoRoot, SKILLS_DIR, "_shared"),
    join(outDir, "skills", "_shared"),
  );
  const root = emitPackage(repoRoot, outDir, false);
  const codexPluginPath = join(outDir, CODEX_PLUGIN_DIR);
  emitPackage(repoRoot, codexPluginPath, true);
  return {
    outDir,
    manifestPath: root.manifestPath,
    codexPluginPath,
    copilot: root.copilot,
    ...skillReport(root.skills),
    mcp: mcpReport(root.mcp),
    extensionEntries: root.extensionEntries,
  };
}
