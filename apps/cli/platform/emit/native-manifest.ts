/**
 * Shared helpers for the Claude-compatible native-manifest host family
 * (Antigravity, Grok Build, ZCode, Kimi Code). Each host reads a plugin
 * manifest whose shape descends from Claude Code's `.claude-plugin/plugin.json`
 * (name / version / description / author / skills / agents / mcpServers), so
 * the package metadata, agent listing, rule parsing, and MCP conversion are
 * collected here once and each emitter only decides the host-specific shape.
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { DOMAIN_PRESETS } from "../../../../packages/config/domain-presets.js";
import { parseFrontmatter } from "../../utils/frontmatter.js";
import { safeReadJson } from "../../utils/safe-json.js";
import { isRecord } from "../../utils/type-guards.js";
import { listMarkdownFiles } from "./files.js";
import {
  REPOSITORY_URL,
  type readPackageMetadata,
} from "./package-metadata.js";
import type { McpConversion } from "./types.js";

/** Stable public identity shared by the marketplaces and the Agent Plugins package. */
export const PLUGIN_NAME = "oma";
export const MARKETPLACE_NAME = "oh-my-agent";

// Agent and rule definitions come from the tracked `.agents/` SSOT, never
// from the gitignored per-machine `.claude/` projection: sourcing the latter
// made the emitted manifest differ between a dev machine and a CI checkout.
export const AGENTS_DIR = ".agents/agents";
export const RULES_DIR = ".agents/rules";

type Metadata = ReturnType<typeof readPackageMetadata>;

/** Leading manifest fields every Claude-compatible plugin.json shares. */
export function pluginIdentity(pkg: Metadata) {
  return {
    name: PLUGIN_NAME,
    version: pkg.version,
    description: pkg.description,
    author: pkg.author,
    homepage: pkg.homepage,
    repository: REPOSITORY_URL,
    license: pkg.license,
  };
}

/** Catalog entries: the repository root as `oma`, then one per domain package. */
export function marketplaceEntries(pkg: Metadata) {
  return [
    {
      name: PLUGIN_NAME,
      description: pkg.description,
      category: "development",
      path: "./",
      keywords: pkg.keywords,
      tags: ["skills", "agents", "workflows"],
    },
    ...Object.entries(DOMAIN_PRESETS).map(([domain, preset]) => ({
      name: `${PLUGIN_NAME}-${domain}`,
      description: preset.description,
      category: domain,
      path: `./.claude-plugin/domains/${domain}`,
      keywords: [domain, ...preset.skills],
      tags: ["skills", "agents", domain],
    })),
  ];
}

/** Sorted `<name>.md` agent files directly under `.agents/agents/` (variants/ excluded). */
export function listAgentFiles(repoRoot: string): string[] {
  return listMarkdownFiles(join(repoRoot, AGENTS_DIR));
}

/** Whitespace-collapsed `description:` of a definition, or "". */
export function descriptionOf(frontmatter: Record<string, unknown>): string {
  return typeof frontmatter.description === "string"
    ? frontmatter.description.replace(/\s+/g, " ").trim()
    : "";
}

export interface ParsedAgent {
  /** File name without `.md`. */
  id: string;
  name: string;
  description: string;
  /** Skill names the SSOT agent declares (`skills:` frontmatter). */
  skills: string[];
  body: string;
}

/** Parse every SSOT agent definition. */
export function readAgents(repoRoot: string): ParsedAgent[] {
  return listAgentFiles(repoRoot).map((file) => {
    const { frontmatter, body } = parseFrontmatter(
      readFileSync(join(repoRoot, AGENTS_DIR, file), "utf-8"),
    );
    const id = file.replace(/\.md$/, "");
    const skills = Array.isArray(frontmatter.skills)
      ? frontmatter.skills.filter((s): s is string => typeof s === "string")
      : [];
    return {
      id,
      name: typeof frontmatter.name === "string" ? frontmatter.name : id,
      description: descriptionOf(frontmatter),
      skills,
      body: body.trim(),
    };
  });
}

export interface ParsedRule {
  /** File name without `.md`. */
  id: string;
  description: string;
  /** Glob patterns with brace sets expanded (`**\/*.{a,b}` -> two globs). */
  globs: string[];
  alwaysApply: boolean;
  body: string;
}

/**
 * Expand a single brace set (`**\/*.{tsx,jsx}`) into plain globs. Hosts that
 * take a comma-separated glob string (Antigravity) do not document brace
 * expansion, so the emitters hand them one pattern per extension.
 */
export function expandGlobBraces(pattern: string): string[] {
  const match = /^(.*)\{([^{}]*)\}(.*)$/.exec(pattern);
  if (!match) return [pattern];
  const [, head = "", alternatives = "", tail = ""] = match;
  return alternatives
    .split(",")
    .map((alt) => alt.trim())
    .filter(Boolean)
    .flatMap((alt) => expandGlobBraces(`${head}${alt}${tail}`));
}

/** Split a comma-separated glob list, keeping commas inside `{...}` sets intact. */
export function splitGlobList(value: string): string[] {
  const globs: string[] = [];
  let depth = 0;
  let current = "";
  for (const char of value) {
    if (char === "{") depth++;
    if (char === "}") depth = Math.max(0, depth - 1);
    if (char === "," && depth === 0) {
      globs.push(current);
      current = "";
      continue;
    }
    current += char;
  }
  globs.push(current);
  return globs.map((g) => g.trim()).filter(Boolean);
}

/** Parse every SSOT rule (`.agents/rules/*.md`). */
export function readRules(repoRoot: string): ParsedRule[] {
  const dir = join(repoRoot, RULES_DIR);
  return listMarkdownFiles(dir).map((file) => {
    const { frontmatter, body } = parseFrontmatter(
      readFileSync(join(dir, file), "utf-8"),
    );
    const rawGlobs = frontmatter.globs;
    const globList = Array.isArray(rawGlobs)
      ? rawGlobs.filter((g): g is string => typeof g === "string")
      : typeof rawGlobs === "string"
        ? splitGlobList(rawGlobs)
        : [];
    return {
      id: file.replace(/\.md$/, ""),
      description: descriptionOf(frontmatter),
      globs: globList
        .map((g) => g.trim())
        .filter(Boolean)
        .flatMap(expandGlobBraces),
      alwaysApply: frontmatter.alwaysApply === true,
      body: body.trim(),
    };
  });
}

const LOOPBACK_HOSTS = ["localhost", "127.0.0.1", "[::1]"];

/** One SSOT server in the host's shape, or the reason it is skipped. */
function convertMcpServer(
  entry: unknown,
  portable: boolean,
): Record<string, unknown> | string {
  if (!isRecord(entry)) return "entry is not an object";
  if (typeof entry.command === "string") {
    if (/\s/.test(entry.command))
      return "stdio command must be a single executable token";
    return {
      ...(portable ? { type: "stdio" } : {}),
      command: entry.command,
      ...(Array.isArray(entry.args) ? { args: entry.args } : {}),
      ...(isRecord(entry.env) ? { env: entry.env } : {}),
      ...(typeof entry.cwd === "string" ? { cwd: entry.cwd } : {}),
    };
  }
  if (typeof entry.url !== "string")
    return "entry has neither a stdio command nor a remote url";
  if (!URL.canParse(entry.url)) return `invalid url "${entry.url}"`;
  const { protocol, hostname } = new URL(entry.url);
  if (protocol !== "https:" && protocol !== "http:")
    return `unsupported url scheme "${protocol}"`;
  if (portable && protocol === "http:" && !LOOPBACK_HOSTS.includes(hostname))
    return "plain http is only allowed for loopback hosts";
  const http = portable ? "streamable-http" : "http";
  return {
    type: entry.type === "sse" ? "sse" : http,
    url: entry.url,
    ...(isRecord(entry.headers) ? { headers: entry.headers } : {}),
  };
}

/**
 * Convert the SSOT `.agents/mcp.json` (superset format) into the plain
 * Claude-style `mcpServers` object, or with `portable` into the closed Agent
 * Plugins 1.0 variant (explicit transport types, plain http only on loopback).
 * Fields are copied allowlist-style, so oma-only keys (`available_tools`,
 * `memoryConfig`, `toolGroups`) never leak. Invalid entries are skipped, not
 * fatal. Returns undefined when the SSOT has no mcp.json.
 */
export function buildMcpServers(
  repoRoot: string,
  { portable = false } = {},
): McpConversion | undefined {
  const sourcePath = join(repoRoot, ".agents/mcp.json");
  if (!existsSync(sourcePath)) return undefined;
  const conversion: McpConversion = {
    mcpServers: {},
    servers: [],
    skipped: [],
  };
  const source = safeReadJson<{ mcpServers?: unknown }>(sourcePath);
  if (!isRecord(source?.mcpServers)) return conversion;
  for (const [name, entry] of Object.entries(source.mcpServers)) {
    const server = convertMcpServer(entry, portable);
    if (typeof server === "string") {
      conversion.skipped.push({ server: name, reason: server });
    } else {
      conversion.mcpServers[name] = server;
      conversion.servers.push(name);
    }
  }
  return conversion;
}

/** Conversion outcome for the emit report; `emitted` is false without an mcp.json. */
export function mcpReport(mcp: McpConversion | undefined) {
  return {
    emitted: mcp !== undefined,
    servers: mcp?.servers ?? [],
    skipped: mcp?.skipped ?? [],
  };
}
