import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parse as parseToml, stringify as stringifyToml } from "smol-toml";
import { normalizeAgentId } from "../../platform/agent-config/agent-ids.js";
import { parseFrontmatter } from "../../utils/frontmatter.js";
import { findFileUpwards, isFolder } from "../../utils/fs-utils.js";
import type { DispatchPlan } from "./types.js";

const text = (value: unknown) =>
  typeof value === "string" ? value : undefined;

function stringList(value: unknown): string[] | undefined {
  if (typeof value === "string")
    return value
      .split(",")
      .map((tool) => tool.trim())
      .filter(Boolean);
  return Array.isArray(value) && value.every((tool) => typeof tool === "string")
    ? value
    : undefined;
}

function findDefinitionFile(
  agentId: string,
  directory: string,
  extension: string,
  roots: string[],
): string | undefined {
  const canonical = (id: string) => normalizeAgentId(id) ?? id;
  for (const root of roots) {
    const dir = findFileUpwards(root, directory);
    if (!dir || !isFolder(dir)) continue;
    const ids = readdirSync(dir)
      .filter((file) => file.endsWith(extension))
      .map((file) => file.slice(0, -extension.length));
    const id =
      ids.find((name) => name === agentId) ??
      ids.find((name) => canonical(name) === canonical(agentId));
    if (id) return join(dir, `${id}${extension}`);
  }
  return undefined;
}

function loadDefinition(agentId: string, vendor: string, roots: string[]) {
  const find = (directory: string, extension: string) =>
    findDefinitionFile(agentId, directory, extension, roots);
  const native = find(
    `.${vendor}/agents`,
    vendor === "codex" ? ".toml" : ".md",
  );
  if (native && vendor === "codex") {
    const definition = parseToml(readFileSync(native, "utf8"));
    return {
      prompt: text(definition.developer_instructions),
      model: text(definition.model),
      effort: text(definition.model_reasoning_effort),
    };
  }
  const file = native ?? find(".agents/agents", ".md");
  if (!file) return undefined;
  const { frontmatter, body } = parseFrontmatter(readFileSync(file, "utf8"));
  return {
    prompt: body.trim(),
    description: text(frontmatter.description),
    // Source definitions use OMA model selection; only a vendor projection's
    // model is a CLI model identifier. A spawned process has no parent session
    // to inherit from, so `inherit` leaves the CLI on its own default.
    model:
      native && frontmatter.model !== "inherit"
        ? text(frontmatter.model)
        : undefined,
    tools: stringList(frontmatter.tools),
    disallowedTools: stringList(frontmatter.disallowedTools),
  };
}

/** Keys already set with `-c key=value` or `--config key=value`. */
function configuredKeys(args: string[]) {
  const values = args.map((arg, index) =>
    ["-c", "--config"].includes(args[index - 1] ?? "")
      ? arg
      : /^(?:-c|--config=)(.+)/s.exec(arg)?.[1],
  );
  return new Set(values.map((value) => value?.split("=")[0]?.trim()));
}

/** Apply role definitions to the CLI session itself, including cross-vendor launches. */
export function applyAgentDefinition(
  dispatch: DispatchPlan,
  agentId: string,
  workspace: string,
  sourceCwd: string = process.cwd(),
): void {
  const vendor = dispatch.targetVendor;
  if (vendor !== "claude" && vendor !== "codex") return;
  const definition = loadDefinition(agentId, vendor, [workspace, sourceCwd]);
  if (!definition?.prompt) return;
  const { args } = dispatch.invocation;
  const model = args.some((arg) => /^(?:-m|--model|--model=.*)$/.test(arg))
    ? undefined
    : definition.model || undefined;
  if (vendor === "codex") {
    // `codex exec` does not select a custom agent with an @mention. Deliver its
    // instructions via the supported per-invocation config override instead.
    const set = configuredKeys(args);
    const config = {
      developer_instructions: definition.prompt,
      model,
      model_reasoning_effort: definition.effort,
    };
    for (const [key, value] of Object.entries(config))
      if (value && !set.has(key))
        args.unshift("-c", stringifyToml({ [key]: value }).trim());
    return;
  }
  const { prompt, tools, disallowedTools } = definition;
  const description = definition.description ?? agentId;
  const role = { description, prompt, tools, disallowedTools, model };
  const agentsIndex = args.indexOf("--agents");
  if (agentsIndex === -1) {
    args.unshift("--agents", JSON.stringify({ [agentId]: role }));
  } else {
    const raw = args[agentsIndex + 1] ?? "";
    const definitions = JSON.parse(
      raw.trim().startsWith("{")
        ? raw
        : readFileSync(resolve(workspace, raw), "utf8"),
    );
    // Explicit invocation definitions take precedence over generated roles.
    args[agentsIndex + 1] = JSON.stringify({ [agentId]: role, ...definitions });
  }
  if (!args.includes("--agent")) args.unshift("--agent", agentId);
}
