import { existsSync, mkdirSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  isOpencodeFamily,
  OPENCODE_FAMILY_HOSTS,
} from "../constants/opencode-family.js";
import { getVendorCapabilities } from "../constants/vendor-capabilities.js";
import { loadUserConfig } from "../io/runtime-dispatch/config-loader.js";
import { resolveAgentPlanFromConfig } from "../io/runtime-dispatch/resolve-plan.js";
import {
  parseFrontmatter,
  serializeFrontmatter,
} from "../utils/frontmatter.js";
import { loadProviders } from "../utils/providers.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import {
  type CodeIntelligenceGrant,
  getVendorDescriptor,
  VENDOR_ADAPTER_DESCRIPTORS,
} from "../vendors/descriptors.js";
import { normalizeAgentId, type OmaConfig } from "./agent-config.js";
import { bindDefinitionPaths } from "./definition-paths.js";
import { safeGetInstallMode } from "./install-context.js";
import { assertContainedRelPath } from "./path-containment.js";
import { safeLoadVariant } from "./variant-loader.js";

// =============================================================================
// Agent Tool Mapping (Abstract -> Vendor-specific)
// =============================================================================

export const TOOL_MAPPING: Record<
  string,
  Record<string, string>
> = Object.fromEntries(
  Object.entries(VENDOR_ADAPTER_DESCRIPTORS)
    .filter(
      ([, descriptor]) => Object.keys(descriptor.agent.toolMapping).length > 0,
    )
    .map(([vendor, descriptor]) => [vendor, descriptor.agent.toolMapping]),
);

export interface AgentConfig {
  description?: string;
  tools?: string[] | string;
  model?: string;
  maxTurns?: number;
  effort?: string;
  kind?: string;
  temperature?: number;
  timeoutMins?: number;
  mcpServers?: Record<string, unknown>;
  // biome-ignore lint/suspicious/noExplicitAny: Custom vendor-specific fields
  extra?: Record<string, any>;
}

export interface AgentVariant {
  vendor: string;
  destDir: string;
  modelDefault: string;
  effortDefault?: string;
  maxTurnsDefault?: number;
  /** Frontmatter written to every agent; an agent's `extra` overrides it. */
  // biome-ignore lint/suspicious/noExplicitAny: Custom vendor-specific fields
  extraDefault?: Record<string, any>;
  toolsDefault: string[] | string;
  protocolPath: string;
  agents: Record<string, AgentConfig>;
}

interface AbstractAgentDefinition {
  agentKey: string;
  entry: string;
  frontmatter: Record<string, unknown>;
  body: string;
}

const COMMANDCODE_REASONING_LEVELS = ["low", "medium", "high", "xhigh", "max"];

/**
 * Map an oma effort onto the levels Command Code's `reasoningEffort` accepts
 * (commandcode.ai/docs/settings): `none` becomes its lowest level and `ultra`
 * its highest. An unknown value yields nothing, so the model default applies.
 */
export function commandCodeReasoningEffort(
  effort: string | undefined,
): string | undefined {
  if (!effort) return undefined;
  const level = effort.trim().toLowerCase();
  if (level === "none") return "low";
  if (level === "ultra") return "max";
  return COMMANDCODE_REASONING_LEVELS.includes(level) ? level : undefined;
}

function getMaxTurnsField(_vendor: string): string {
  return "maxTurns";
}

function getTimeoutField(_vendor: string): string {
  return "timeoutMins";
}

function supportsSkillsFrontmatter(vendor: string): boolean {
  const descriptor = getVendorDescriptor(vendor);
  return descriptor
    ? descriptor.agent.supportsSkillsFrontmatter
    : !isOpencodeFamily(vendor);
}

function serializeTomlString(value: string): string {
  return JSON.stringify(value);
}

function serializeTomlMultiline(value: string): string {
  const escaped = value.replaceAll('"""', '\\"\\"\\"');
  return `"""\n${escaped.trim()}\n"""`;
}

function _serializeTomlArray(values: string[]): string {
  return `[${values.map((value) => serializeTomlString(value)).join(", ")}]`;
}

function formatAgentBody(body: string, protocolPath: string): string {
  return body.replace(
    "Follow the vendor-specific execution protocol:",
    `Follow \`${protocolPath}\`:`,
  );
}

function readAbstractAgentDefinitions(
  sourceDir: string,
): AbstractAgentDefinition[] {
  const agentsSrcDir = join(sourceDir, ".agents", "agents");
  if (!existsSync(agentsSrcDir)) return [];

  return readdirSync(agentsSrcDir, { withFileTypes: true })
    .filter((dirEntry) => dirEntry.isFile() && dirEntry.name.endsWith(".md"))
    .map((dirEntry) => {
      const entry = dirEntry.name;
      const agentKey = entry.replace(".md", "");
      const content = readFileSync(join(agentsSrcDir, entry), "utf-8");
      const { frontmatter, body } = parseFrontmatter(content);
      return { agentKey, entry, frontmatter, body };
    });
}

function codeIntelligenceGrant(
  vendor: string,
  tools: readonly string[],
  server: string | undefined,
): CodeIntelligenceGrant {
  const host = getVendorDescriptor(vendor)?.agent.codeIntelligenceGrant;
  if (!host || !server || tools.length === 0)
    return { tools: [], frontmatter: {} };
  const grant = host(server);
  return {
    tools: grant.tools.filter((tool) => !tools.includes(tool)),
    frontmatter: grant.frontmatter,
  };
}

function buildMarkdownAgentFile(
  definition: AbstractAgentDefinition,
  variant: AgentVariant,
  config: AgentConfig,
  vendor: string,
  definitionsRoot = ".agents",
  codeIntelligenceServer?: string,
): { fileName: string; content: string } {
  const { agentKey, entry, frontmatter, body } = definition;
  const mapping = TOOL_MAPPING[vendor] || {};
  const rawTools: string | string[] =
    (config.tools as string | string[]) ||
    (vendor === "copilot" ? variant.toolsDefault : undefined) ||
    (frontmatter.tools as string | string[]) ||
    variant.toolsDefault;
  const toolsList = Array.isArray(rawTools)
    ? rawTools
    : String(rawTools || "")
        .split(",")
        .map((tool) => tool.trim())
        .filter(Boolean);

  const nativeTools = toolsList.map(
    (tool: string) => mapping[tool.toLowerCase()] || tool,
  );
  const providerGrant = codeIntelligenceGrant(
    vendor,
    nativeTools,
    codeIntelligenceServer,
  );
  const resolvedTools = [...nativeTools, ...providerGrant.tools];
  const finalTools = Array.isArray(variant.toolsDefault)
    ? resolvedTools
    : resolvedTools.join(", ");

  // Only emit `tools` when at least one tool resolved. opencode's agent schema
  // types `tools` as an object map (`{name: boolean}`), so an empty array
  // (`tools: []`) is the wrong shape and triggers ConfigInvalidError at
  // bootstrap. Omitting it when empty keeps the frontmatter schema-valid for
  // every vendor (an empty tool list carries no meaning anyway).
  const hasTools =
    (vendor === "copilot" && config.tools !== undefined) ||
    (Array.isArray(finalTools)
      ? finalTools.length > 0
      : finalTools.trim().length > 0);
  // opencode's model catalog is login/subscription-gated and varies per install,
  // so oma must not pin a hardcoded opencode slug (see
  // web/docs/guide/per-agent-models.md — "oma does not hardcode opencode model
  // slugs"). The "inherit" sentinel (also used by cursor/kiro/commandcode) means
  // "don't pin a model": for opencode we omit the `model` field so it falls back
  // to the user's configured default. An explicit per-agent override (config.model
  // or a frontmatter model) still wins.
  const resolvedModel =
    config.model || frontmatter.model || variant.modelDefault;
  const fm: Record<string, unknown> = {
    name: (frontmatter.name as string) || agentKey,
    description: config.description || frontmatter.description,
    tools: hasTools ? finalTools : undefined,
    model:
      (isOpencodeFamily(vendor) || ["qwen", "copilot"].includes(vendor)) &&
      resolvedModel === "inherit"
        ? undefined
        : resolvedModel,
  };

  Object.assign(fm, providerGrant.frontmatter);
  if (variant.maxTurnsDefault || config.maxTurns || frontmatter.maxTurns) {
    fm[getMaxTurnsField(vendor)] =
      config.maxTurns || frontmatter.maxTurns || variant.maxTurnsDefault;
  }
  if (vendor === "commandcode") {
    // Command Code reads `reasoningEffort`, not `effort`, and falls back to
    // the model default for a level the session model does not support.
    const level = commandCodeReasoningEffort(
      config.effort || variant.effortDefault,
    );
    if (level) fm.reasoningEffort = level;
  } else if (config.effort) {
    // The opencode family expresses reasoning depth as a model `variant`, not
    // `effort` (#583-2); other markdown vendors keep the abstract `effort` key.
    if (isOpencodeFamily(vendor)) fm.variant = config.effort;
    else fm.effort = config.effort;
  }
  if (config.kind) fm.kind = config.kind;
  if (config.temperature !== undefined) fm.temperature = config.temperature;
  if (config.timeoutMins !== undefined) {
    fm[getTimeoutField(vendor)] = config.timeoutMins;
  }
  if (config.mcpServers) {
    fm[vendor === "copilot" ? "mcp-servers" : "mcpServers"] = config.mcpServers;
  }
  if (frontmatter.skills && supportsSkillsFrontmatter(vendor)) {
    fm.skills = frontmatter.skills;
  }
  if (variant.extraDefault) {
    Object.assign(fm, variant.extraDefault);
  }
  if (config.extra) {
    Object.assign(fm, config.extra);
  }
  if (vendor === "copilot") {
    fm["include-custom-instructions"] ??= true;
  }
  if (isOpencodeFamily(vendor)) {
    fm.mode = "subagent";
  }

  const effectiveBody = bindDefinitionPaths(body, definitionsRoot);
  const protocolPath = variant.protocolPath?.replace(
    /^\.agents\//,
    `${definitionsRoot}/`,
  );
  const finalBody = `<!-- Generated by oh-my-agent CLI. Source: ${definitionsRoot}/agents/${entry} -->\n${formatAgentBody(effectiveBody, protocolPath)}`;
  const vendorFrontmatter = sanitizeFrontmatterForVendor(fm, vendor);

  return {
    fileName: entry,
    content: serializeFrontmatter(vendorFrontmatter, finalBody),
  };
}

function buildCodexAgentFile(
  definition: AbstractAgentDefinition,
  variant: AgentVariant,
  config: AgentConfig,
  definitionsRoot = ".agents",
): { fileName: string; content: string } {
  const { agentKey, entry, frontmatter, body } = definition;
  const name = (frontmatter.name as string) || agentKey;
  const description = String(
    config.description || frontmatter.description || name,
  );
  // "inherit" omits `model`: Codex then runs the agent on the parent
  // session's model, so no release has to bump a pinned slug.
  const model = String(
    config.model || frontmatter.model || variant.modelDefault,
  );
  const reasoningEffort = config.effort || variant.effortDefault || "medium";
  const finalBody = formatAgentBody(
    bindDefinitionPaths(body, definitionsRoot),
    variant.protocolPath?.replace(/^\.agents\//, `${definitionsRoot}/`),
  );
  const skills = Array.isArray(frontmatter.skills)
    ? frontmatter.skills.map((skill) => String(skill)).filter(Boolean)
    : [];

  // A Codex custom agent inherits the parent session's sandbox, approvals,
  // and MCP servers; those keys are ignored in an agent file, so none is
  // written.
  const lines = [
    `# Generated by oh-my-agent CLI. Source: ${definitionsRoot}/agents/${entry}`,
    `name = ${serializeTomlString(name)}`,
    `description = ${serializeTomlString(description)}`,
    ...(model === "inherit" ? [] : [`model = ${serializeTomlString(model)}`]),
    `model_reasoning_effort = ${serializeTomlString(reasoningEffort)}`,
    `developer_instructions = ${serializeTomlMultiline(finalBody)}`,
  ];

  for (const skill of skills) {
    lines.push("");
    lines.push("[[skills.config]]");
    lines.push(
      `path = ${serializeTomlString(`${definitionsRoot}/skills/${skill}/SKILL.md`)}`,
    );
    lines.push("enabled = true");
  }

  return {
    fileName: `${agentKey}.toml`,
    content: `${lines.join("\n")}\n`,
  };
}

/**
 * Return a copy of `frontmatter` with only the fields allowed for `vendor`.
 * Dropped fields are reported via console.warn.
 *
 * R14: When the `claude` vendor drops the `effort` field, the warning message
 * explicitly references R14 so engineers can trace the decision.
 *
 * Pure function — the input object is never mutated.
 */
export function sanitizeFrontmatterForVendor(
  frontmatter: Record<string, unknown>,
  vendor: string,
): Record<string, unknown> {
  const allowedKeys = getVendorDescriptor(vendor)?.agent.allowedFrontmatter;

  // Unknown vendor or vendor without allow-list: pass through unchanged.
  if (!allowedKeys) return { ...frontmatter };

  const allowed = new Set(allowedKeys);
  const result: Record<string, unknown> = {};

  for (const [key, value] of Object.entries(frontmatter)) {
    if (allowed.has(key)) {
      result[key] = value;
    } else {
      if (vendor === "claude" && key === "effort") {
        console.warn(
          `[agent-composer] Dropped 'effort' from claude variant (R14: Claude subagent frontmatter does not support effort — use CLI session --effort instead)`,
        );
      } else {
        console.warn(
          `[agent-composer] Dropped '${key}' from ${vendor} variant (not supported by this runtime)`,
        );
      }
    }
  }

  return result;
}

/**
 * Resolve the OpenCode model slug + variant (effort) for an agent from
 * oma-config (#583-2).
 *
 * OpenCode subagents inherit the invoking primary agent's model when their own
 * frontmatter pins none. That silently discards OMA's per-agent routing during
 * native `task` dispatch. So when oma-config routes this agent to OpenCode, we
 * pin the resolved catalog slug (`cli_model`) and map `effort` → `variant`.
 *
 * This is NOT a hardcoded default: it only pins a model the user explicitly
 * routed to OpenCode. Agents routed elsewhere (or an unreadable/missing config)
 * return `{}`, leaving the generator's "inherit" sentinel intact (#580).
 */
function resolveOpencodeAgentModel(
  sourceDir: string,
  agentKey: string,
  host: string = "opencode",
): { model?: string; effort?: string } {
  try {
    const config = loadUserConfig(sourceDir);
    const plan = resolveAgentPlanFromConfig(agentKey, config);
    if (plan.cli !== host) return {};
    return { model: plan.cliModel, effort: plan.effort };
  } catch {
    // Missing/invalid config or unknown slug → fall back to inherit.
    return {};
  }
}

export interface RenderedAgentFile {
  agentKey: string;
  fileName: string;
  content: string;
}

function getNativeAgentVariantFallback(
  vendor: string,
): AgentVariant | undefined {
  const fallback = getVendorDescriptor(vendor)?.agent.nativeVariantFallback;
  if (!fallback) return undefined;
  return {
    ...fallback,
    agents: { ...fallback.agents },
  };
}

/**
 * Render every `.agents/agents/*.md` definition as `vendor`'s native agent
 * file without touching an install root. Unlike `installVendorAgents`, this
 * ignores the installed project's model preset and overrides: it is the pure
 * SSOT projection that `oma emit` ships inside distributable packages, so the
 * output is identical on every machine. The variant JSON (when present) still
 * supplies per-agent overrides; vendors with a built-in native variant (Qwen,
 * Copilot) render without one.
 */
export function renderVendorAgentFiles(
  sourceDir: string,
  vendor: string,
  definitionsRoot = ".agents",
): RenderedAgentFile[] {
  const variantPath = join(
    sourceDir,
    ".agents",
    "agents",
    "variants",
    `${vendor}.json`,
  );
  const nativeVariant = getNativeAgentVariantFallback(vendor);
  let variant: AgentVariant | undefined = nativeVariant;
  if (existsSync(variantPath)) {
    try {
      variant = JSON.parse(readFileSync(variantPath, "utf-8")) as AgentVariant;
    } catch {
      variant = nativeVariant;
    }
  }
  if (!variant) return [];
  const resolved: AgentVariant = { ...variant, agents: variant.agents ?? {} };
  return readAbstractAgentDefinitions(sourceDir).map((definition) => {
    const config: AgentConfig = {
      ...(resolved.agents[definition.agentKey] || {}),
    };
    const output =
      vendor === "codex"
        ? buildCodexAgentFile(definition, resolved, config, definitionsRoot)
        : buildMarkdownAgentFile(
            definition,
            resolved,
            config,
            vendor,
            definitionsRoot,
          );
    return { agentKey: definition.agentKey, ...output };
  });
}

/**
 * Generate vendor-specific agent files from core definitions and variant config.
 *
 * @returns how many agent files were written. Zero means nothing was generated
 * (no `.agents/agents/` under `sourceDir`, no variant for `vendor`, or no
 * abstract definitions) — callers that print a success line should gate on this
 * so a wrong source dir can't be reported as a successful link.
 */
export function installVendorAgents(
  sourceDir: string,
  targetDir: string,
  vendor: string,
): number {
  const agentsSrcDir = join(sourceDir, ".agents", "agents");
  const variantPath = join(agentsSrcDir, "variants", `${vendor}.json`);
  const rawNativeVariant = getNativeAgentVariantFallback(vendor);
  const nativeVariant = rawNativeVariant
    ? {
        ...rawNativeVariant,
        destDir:
          vendor === "copilot"
            ? (getVendorCapabilities(vendor)?.agents.dir ??
              rawNativeVariant.destDir)
            : rawNativeVariant.destDir,
      }
    : undefined;

  if (!existsSync(agentsSrcDir) || (!existsSync(variantPath) && !nativeVariant))
    return 0;

  // Variant JSON comes from the (untrusted) working project. safeLoadVariant
  // guards the parse so a malformed file doesn't abort install mid-loop, and
  // destDir is validated so a traversing value (e.g. "../../../tmp/evil")
  // can't escape the install root.
  const variant = existsSync(variantPath)
    ? safeLoadVariant<AgentVariant>({
        variantPath,
        kind: "agent",
        validate: (v) => {
          if (!v?.destDir) return; // missing destDir is a silent skip below
          assertContainedRelPath(targetDir, v.destDir, "agent dest dir");
          // protocolPath is embedded verbatim into every generated agent file the
          // AI runtime loads. Require a contained relative path with no markdown/
          // newline breakout characters so a hostile variant can't smuggle
          // instructions.
          if (v.protocolPath) {
            if (/[`\r\n]/.test(v.protocolPath)) {
              throw new Error(
                `protocol path "${v.protocolPath}" contains forbidden characters.`,
              );
            }
            assertContainedRelPath(targetDir, v.protocolPath, "protocol path");
          }
        },
      })
    : nativeVariant;
  if (!variant?.destDir) return 0;

  const vendorDestDir =
    safeGetInstallMode() === "global" &&
    vendor === "copilot" &&
    variant.destDir === ".github/agents"
      ? ".copilot/agents"
      : variant.destDir;
  const destDir =
    safeGetInstallMode() === "global" && isOpencodeFamily(vendor)
      ? join(
          targetDir,
          ".config",
          OPENCODE_FAMILY_HOSTS[vendor].configDirName,
          "agents",
        )
      : join(targetDir, vendorDestDir);
  mkdirSync(destDir, { recursive: true });

  // Installed project preferences take precedence over the distribution's
  // template. Keep variant defaults unless auto has an explicit agent override.
  let userConfig: Partial<OmaConfig> = {};
  try {
    userConfig = loadUserConfig(
      safeGetInstallMode() === "global" ? sourceDir : targetDir,
    );
    if (!userConfig.model_preset) userConfig = loadUserConfig(sourceDir);
  } catch {
    // Invalid config is reported by dispatch/doctor; retain native defaults here.
  }

  // The provider choice lives in the same config root as the model preset.
  // An invalid choice is reported by provider sync and doctor; without one the
  // roles keep their native tool list.
  let codeIntelligenceServer: string | undefined;
  if (getVendorDescriptor(vendor)?.agent.codeIntelligenceGrant) {
    try {
      codeIntelligenceServer = loadProviders(
        safeGetInstallMode() === "global" ? sourceDir : targetDir,
      ).code_intelligence;
    } catch {
      codeIntelligenceServer = undefined;
    }
  }

  let written = 0;
  for (const definition of readAbstractAgentDefinitions(sourceDir)) {
    const config: AgentConfig = {
      ...(variant.agents[definition.agentKey] || {}),
    };

    const agentId = normalizeAgentId(definition.agentKey);
    if (agentId) {
      const hasAutoAgentOverride =
        userConfig.model_preset === "auto" && !!userConfig.agents?.[agentId];
      // A pinned preset routes each role to a model; native files must pin
      // the routed one, or subagents ignore the preset and `agents:`
      // overrides. Codex and Qwen inherit by default but still honor a pinned
      // preset; other inherit-only variants keep inheriting.
      const hasPinnedPreset =
        !!userConfig.model_preset &&
        userConfig.model_preset !== "free" &&
        userConfig.model_preset !== "auto" &&
        (Boolean(getVendorDescriptor(vendor)?.agent.presetPinnedInherit) ||
          variant.modelDefault !== "inherit");
      if (hasAutoAgentOverride || hasPinnedPreset) {
        let plan: ReturnType<typeof resolveAgentPlanFromConfig> | undefined;
        try {
          plan = resolveAgentPlanFromConfig(agentId, userConfig, undefined, {});
        } catch {
          // Invalid config is reported by dispatch/doctor; keep the variant.
        }
        if (plan?.cli === vendor && plan.cliModel) {
          config.model = plan.cliModel;
          if (plan.effort) config.effort = plan.effort;
        }
      }
    }

    // #583-2: pin the OpenCode-routed model/variant so native task-dispatched
    // subagents stop inheriting the primary agent's model. An explicit variant
    // override (config.model / config.effort) still wins.
    if (isOpencodeFamily(vendor) && userConfig.model_preset !== "auto") {
      const resolved = resolveOpencodeAgentModel(
        sourceDir,
        definition.agentKey,
        vendor,
      );
      if (resolved.model && !config.model) config.model = resolved.model;
      if (resolved.effort && !config.effort) config.effort = resolved.effort;
    }

    const definitionsRoot =
      safeGetInstallMode() === "global"
        ? join(sourceDir, ".agents")
        : ".agents";
    const output =
      vendor === "codex"
        ? buildCodexAgentFile(definition, variant, config, definitionsRoot)
        : buildMarkdownAgentFile(
            definition,
            variant,
            config,
            vendor,
            definitionsRoot,
            codeIntelligenceServer,
          );

    atomicWriteFileSync(join(destDir, output.fileName), output.content);
    written += 1;
  }
  return written;
}
