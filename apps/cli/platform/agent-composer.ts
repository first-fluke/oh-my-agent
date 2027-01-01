import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  isOpencodeFamily,
  OPENCODE_FAMILY_HOSTS,
} from "../../../packages/vendors/opencode-family.js";
import { loadUserConfig } from "../io/runtime-dispatch/config-loader.js";
import { resolveAgentPlanFromConfig } from "../io/runtime-dispatch/resolve-plan.js";
import { isDefinition } from "../utils/definition-link.js";
import {
  parseFrontmatter,
  serializeFrontmatter,
} from "../utils/frontmatter.js";
import { isFolder } from "../utils/fs-utils.js";
import { hostPath } from "../utils/host-folder.js";
import { loadProviders } from "../utils/providers.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { vendorDescriptor } from "../vendors/descriptors.js";
import { normalizeAgentId, type OmaConfig } from "./agent-config.js";
import { bindDefinitionPaths } from "./definition-paths.js";
import { safeGetInstallMode } from "./install-context.js";
import { assertContainedRelPath } from "./path-containment.js";
import { safeLoadVariant } from "./variant-loader.js";

export interface AgentConfig {
  tools?: string[] | string;
  model?: string;
  maxTurns?: number;
  effort?: string;
  /** Vendor-specific frontmatter. */
  extra?: Record<string, unknown>;
}

export interface AgentVariant {
  vendor: string;
  destDir: string;
  modelDefault: string;
  effortDefault?: string;
  maxTurnsDefault?: number;
  /** Frontmatter written to every agent; an agent's `extra` overrides it. */
  extraDefault?: Record<string, unknown>;
  toolsDefault: string[] | string;
  agents: Record<string, AgentConfig>;
}

interface AgentDefinition {
  agentKey: string;
  entry: string;
  frontmatter: Record<string, unknown>;
  body: string;
}

export interface RenderedAgentFile {
  agentKey: string;
  fileName: string;
  content: string;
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

function readAgentDefinitions(sourceDir: string): AgentDefinition[] {
  const dir = join(sourceDir, ".agents", "agents");
  if (!isFolder(dir)) return [];
  return readdirSync(dir, { withFileTypes: true })
    .filter((file) => file.isFile() && file.name.endsWith(".md"))
    .map(({ name: entry }) => ({
      agentKey: entry.replace(".md", ""),
      entry,
      ...parseFrontmatter(readFileSync(join(dir, entry), "utf-8")),
    }));
}

function toolList(tools: unknown): string[] {
  if (Array.isArray(tools)) return tools;
  return String(tools || "")
    .split(",")
    .map((tool) => tool.trim())
    .filter(Boolean);
}

/** What the renderer needs to know about one vendor's output. */
interface RenderTarget {
  vendor: string;
  variant: AgentVariant;
  /** `.agents`, or its absolute path in a global install. */
  definitionsRoot: string;
  /** Code-intelligence server the roles are granted, when one is selected. */
  server?: string;
}

function renderMarkdownAgent(
  { agentKey, entry, frontmatter, body }: AgentDefinition,
  config: AgentConfig,
  { vendor, variant, definitionsRoot, server }: RenderTarget,
): RenderedAgentFile {
  const host = vendorDescriptor(vendor);
  const opencode = isOpencodeFamily(vendor);
  const copilot = vendor === "copilot";

  // A copy: the grant below must not end up in the variant's own list.
  const tools = [
    ...toolList(
      config.tools ||
        // Copilot inherits every tool unless its own variant lists some.
        (!copilot && frontmatter.tools) ||
        variant.toolsDefault,
    ),
  ];
  const grant =
    server && tools.length > 0
      ? host.codeIntelligenceGrant?.(server)
      : undefined;
  tools.push(...(grant?.tools ?? []).filter((tool) => !tools.includes(tool)));

  // "inherit" means "don't pin a model". Claude Code reads the word as "the
  // model of the main conversation". These hosts have no such value, so the
  // field is left out: an opencode slug in particular depends on the user's
  // login (apps/web/docs/guide/per-agent-models.md).
  const model = config.model || frontmatter.model || variant.modelDefault;
  const omitsInherit = opencode || copilot || ["grok", "qwen"].includes(vendor);
  const fm: Record<string, unknown> = {
    name: frontmatter.name || agentKey,
    description: frontmatter.description,
    // An empty list is left out: opencode rejects `tools: []` at startup. Only
    // a Copilot variant may state it, to take every tool away.
    tools:
      tools.length > 0 || (copilot && config.tools !== undefined)
        ? Array.isArray(variant.toolsDefault)
          ? tools
          : tools.join(", ")
        : undefined,
    model: omitsInherit && model === "inherit" ? undefined : model,
    ...grant?.frontmatter,
  };

  const maxTurns =
    config.maxTurns || frontmatter.maxTurns || variant.maxTurnsDefault;
  if (maxTurns) fm.maxTurns = maxTurns;
  if (vendor === "commandcode") {
    // Command Code reads `reasoningEffort`, not `effort`, and falls back to
    // the model default for a level the session model does not support.
    const level = commandCodeReasoningEffort(
      config.effort || variant.effortDefault,
    );
    if (level) fm.reasoningEffort = level;
  } else if (config.effort) {
    // The opencode family expresses reasoning depth as a model `variant` (#583-2).
    fm[opencode ? "variant" : "effort"] = config.effort;
  }
  if (
    frontmatter.skills &&
    (!host.frontmatter || host.frontmatter.includes("skills"))
  )
    fm.skills = frontmatter.skills;
  Object.assign(fm, variant.extraDefault, config.extra);
  if (copilot) fm["include-custom-instructions"] ??= true;
  if (opencode) fm.mode = "subagent";

  return {
    agentKey,
    fileName: entry,
    content: serializeFrontmatter(
      sanitizeFrontmatterForVendor(fm, vendor),
      `<!-- Generated by oh-my-agent CLI. Source: ${definitionsRoot}/agents/${entry} -->\n${renderBody(body, vendor, definitionsRoot, fm.readonly === true)}`,
    ),
  };
}

/**
 * The line that ends every role, so that no definition repeats what it reads
 * first. Only a run that oma starts has a result contract.
 */
const SHARED_RULES = {
  installed:
    "Read `.agents/skills/_shared/core/execution-policy.md` and `.agents/skills/_shared/runtime/result-contract.md` before you start, unless your prompt already contains them.",
  packaged:
    "Read `.agents/skills/_shared/core/execution-policy.md` before you start, unless your prompt already contains it.",
};

/**
 * A definition for a plugin package that carries its own `skills/`: the
 * project that uses it may have no `.agents/` folder.
 */
export function bindPackagedAgent(
  definition: string,
  packageRoot: string,
): string {
  return bindDefinitionPaths(
    `${definition.trimEnd()}\n\n${SHARED_RULES.packaged}\n`,
    packageRoot,
  );
}

function renderBody(
  body: string,
  vendor: string,
  definitionsRoot: string,
  readonly = false,
): string {
  const { protocolNote, readonlyNote } = vendorDescriptor(vendor);
  const parts = [
    body.trimEnd(),
    SHARED_RULES.installed,
    protocolNote,
    readonly && readonlyNote,
  ];
  return bindDefinitionPaths(
    `${parts.filter(Boolean).join("\n\n")}\n`,
    definitionsRoot,
  );
}

function renderCodexAgent(
  { agentKey, entry, frontmatter, body }: AgentDefinition,
  config: AgentConfig,
  { vendor, variant, definitionsRoot }: RenderTarget,
): RenderedAgentFile {
  const toml = (value: unknown) => JSON.stringify(String(value));
  const name = frontmatter.name || agentKey;
  // "inherit" omits `model`: Codex then runs the agent on the parent
  // session's model, so no release has to bump a pinned slug.
  const model = config.model || frontmatter.model || variant.modelDefault;
  const instructions = renderBody(body, vendor, definitionsRoot)
    .replaceAll('"""', '\\"\\"\\"')
    .trim();
  const skills = Array.isArray(frontmatter.skills)
    ? frontmatter.skills.filter(Boolean)
    : [];

  // A Codex custom agent inherits the parent session's sandbox, approvals,
  // and MCP servers; those keys are ignored in an agent file, so none is
  // written.
  const lines = [
    `# Generated by oh-my-agent CLI. Source: ${definitionsRoot}/agents/${entry}`,
    `name = ${toml(name)}`,
    `description = ${toml(frontmatter.description || name)}`,
    ...(model === "inherit" ? [] : [`model = ${toml(model)}`]),
    `model_reasoning_effort = ${toml(config.effort || variant.effortDefault || "medium")}`,
    `developer_instructions = """\n${instructions}\n"""`,
    ...skills.flatMap((skill) => [
      "",
      "[[skills.config]]",
      `path = ${toml(`${definitionsRoot}/skills/${skill}/SKILL.md`)}`,
      "enabled = true",
    ]),
  ];
  return {
    agentKey,
    fileName: `${agentKey}.toml`,
    content: `${lines.join("\n")}\n`,
  };
}

/** Render every definition; `route` may pin a model per agent. */
function renderAgents(
  sourceDir: string,
  target: RenderTarget,
  route: (agentKey: string, config: AgentConfig) => void = () => {},
): RenderedAgentFile[] {
  const render =
    target.vendor === "codex" ? renderCodexAgent : renderMarkdownAgent;
  return readAgentDefinitions(sourceDir).map((definition) => {
    const config = { ...target.variant.agents?.[definition.agentKey] };
    route(definition.agentKey, config);
    return render(definition, config, target);
  });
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
  const allowedKeys = vendorDescriptor(vendor).frontmatter;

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
 * The variant JSON of `vendor`, or the built-in one of hosts that have none on
 * disk (Qwen, and Copilot in projects older than its variant file).
 */
function loadAgentVariant(
  sourceDir: string,
  vendor: string,
  validate: (variant: AgentVariant) => void = () => {},
): { variant?: AgentVariant; rejected: boolean } {
  const variantPath = join(
    sourceDir,
    ".agents",
    "agents",
    "variants",
    `${vendor}.json`,
  );
  const builtIn = vendorDescriptor(vendor).builtInVariant;
  if (!existsSync(variantPath)) return { variant: builtIn, rejected: false };
  const variant = safeLoadVariant<AgentVariant>({
    variantPath,
    kind: "agent",
    validate,
  });
  return { variant: variant ?? builtIn, rejected: variant === null };
}

/**
 * Render every `.agents/agents/*.md` definition as `vendor`'s native agent
 * file without touching an install root. Unlike `installVendorAgents`, this
 * ignores the installed project's model preset and overrides: it is the pure
 * SSOT projection that `oma emit` ships inside distributable packages, so the
 * output is identical on every machine.
 */
export function renderVendorAgentFiles(
  sourceDir: string,
  vendor: string,
  definitionsRoot = ".agents",
): RenderedAgentFile[] {
  const { variant } = loadAgentVariant(sourceDir, vendor);
  return variant
    ? renderAgents(sourceDir, { vendor, variant, definitionsRoot })
    : [];
}

/**
 * Pin the model the project's config routes each role to. A native file that
 * pins none runs on the parent session's model, so without this subagents
 * would ignore the preset and the `agents:` overrides.
 */
function modelRouter(
  sourceDir: string,
  configRoot: string,
  vendor: string,
  variant: AgentVariant,
): (agentKey: string, config: AgentConfig) => void {
  let userConfig: Partial<OmaConfig> = {};
  try {
    userConfig = loadUserConfig(configRoot);
    if (!userConfig.model_preset) userConfig = loadUserConfig(sourceDir);
  } catch {
    // Invalid config is reported by dispatch/doctor; retain native defaults here.
  }
  const preset = userConfig.model_preset;
  // Claude, Codex and Qwen inherit by default but still honor a pinned preset;
  // other inherit-only variants keep inheriting.
  const honorsPreset =
    !!preset &&
    preset !== "free" &&
    preset !== "auto" &&
    (vendorDescriptor(vendor).presetPinnedInherit ||
      variant.modelDefault !== "inherit");

  return (agentKey, config) => {
    const agentId = normalizeAgentId(agentKey);
    const overridden =
      preset === "auto" && !!agentId && !!userConfig.agents?.[agentId];
    try {
      if (agentId && (overridden || honorsPreset)) {
        const plan = resolveAgentPlanFromConfig(
          agentId,
          userConfig,
          undefined,
          {},
        );
        if (plan.cli === vendor && plan.cliModel) {
          config.model = plan.cliModel;
          if (plan.effort && vendor !== "claude") config.effort = plan.effort;
          if (vendor === "claude" && userConfig.agents?.[agentId]?.effort)
            console.warn(
              `[agent-composer] ${agentKey}: \`effort\` is not written to .claude/agents/; \`oma agent spawn\` passes it to Claude Code.`,
            );
        }
      }
    } catch {
      // Invalid config is reported by dispatch/doctor; keep the variant.
    }
    if (!isOpencodeFamily(vendor) || preset === "auto") return;
    // #583-2: an opencode-family subagent inherits the primary agent's model
    // unless its file pins one. Pin only what the user routed to this host; a
    // model or effort in the variant wins.
    try {
      const plan = resolveAgentPlanFromConfig(
        agentKey,
        loadUserConfig(sourceDir),
      );
      if (plan.cli !== vendor) return;
      config.model ||= plan.cliModel;
      config.effort ||= plan.effort;
    } catch {
      // Missing or invalid config, or an unknown slug: keep inheriting.
    }
  };
}

/** Where `vendor`'s role files go, and the variant that decides it. */
export interface VendorAgentsTarget {
  /** Folder of the role files. A global one can lie outside `targetDir`. */
  dir: string;
  variant: AgentVariant;
}

/**
 * The folder of `vendor`'s role files for `targetDir` with its variant, or
 * undefined when the host has no variant or no folder in it.
 */
export function vendorAgentsTarget(
  sourceDir: string,
  targetDir: string,
  vendor: string,
): VendorAgentsTarget | undefined {
  // Variant JSON comes from the (untrusted) working project: a malformed file
  // must not abort the install, and `destDir` must stay inside the install root.
  const { variant, rejected } = loadAgentVariant(sourceDir, vendor, (v) => {
    if (!v?.destDir) return; // missing destDir is a silent skip below
    assertContainedRelPath(targetDir, v.destDir, "agent dest dir");
  });
  if (rejected || !variant?.destDir) return undefined;

  const global = safeGetInstallMode() === "global";
  let destDir = variant.destDir;
  if (global && vendor === "copilot" && destDir === ".github/agents")
    destDir = ".copilot/agents";
  if (global && isOpencodeFamily(vendor))
    destDir = `.config/${OPENCODE_FAMILY_HOSTS[vendor].configDirName}/agents`;
  return { dir: hostPath(targetDir, destDir, global), variant };
}

/**
 * Generate vendor-specific agent files from core definitions and variant config.
 *
 * @returns how many agent files were written. Originals shared with the host
 * do not count. Only report success for files actually generated.
 */
export function installVendorAgents(
  sourceDir: string,
  targetDir: string,
  vendor: string,
): number {
  if (!existsSync(join(sourceDir, ".agents", "agents"))) return 0;
  const target = vendorAgentsTarget(sourceDir, targetDir, vendor);
  if (!target) return 0;
  const { dir, variant } = target;

  const global = safeGetInstallMode() === "global";
  const configRoot = global ? sourceDir : targetDir;
  let server: string | undefined;
  try {
    server = loadProviders(configRoot).code_intelligence;
  } catch {
    // Provider sync and doctor report an invalid choice; without one the roles
    // keep their native tool list.
  }
  const files = renderAgents(
    sourceDir,
    {
      vendor,
      variant,
      definitionsRoot: global ? join(sourceDir, ".agents") : ".agents",
      server,
    },
    modelRouter(sourceDir, configRoot, vendor, variant),
  );
  let written = 0;
  for (const { fileName, content } of files) {
    const path = join(dir, fileName);
    if (isDefinition(sourceDir, path)) continue;
    atomicWriteFileSync(path, content);
    written++;
  }
  return written;
}
