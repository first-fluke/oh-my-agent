import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import {
  OPENCODE_FAMILY_HOSTS,
  type OpencodeFamilyVendor,
} from "../constants/opencode-family.js";
import type { CliVendor } from "../types/index.js";

export type BrowserMcpOptions = {
  global?: boolean;
  dryRun?: boolean;
  home?: string;
};
export type BrowserMcpTarget = {
  path: string;
  keys: string[];
  format: "json" | "jsonc" | "toml" | "yaml";
  entry?: "opencode" | "copilot" | "stdio" | "qwen";
  removeOnly?: boolean;
  cleanupOnly?: boolean;
};

/** Project selections also remove conflicting servers inherited from existing user configs. */
export function reconciliationMcpTargets(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions,
): BrowserMcpTarget[] {
  const targets = browserMcpTargets(root, vendors, options);
  if (options.global) return targets;
  const paths = new Set(targets.map((target) => target.path));
  for (const target of browserMcpTargets(root, vendors, {
    ...options,
    global: true,
  })) {
    if (!paths.has(target.path) && existsSync(target.path)) {
      targets.push({ ...target, cleanupOnly: true });
      paths.add(target.path);
    }
  }
  return targets;
}

export function piAgentDir(home: string): string {
  return process.env.PI_CODING_AGENT_DIR?.trim() || join(home, ".pi", "agent");
}

/** Native load paths; references and scope semantics are recorded in docs/browser-mcp.md. */
export function browserMcpTargets(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions,
): BrowserMcpTarget[] {
  const home = options.home ?? homedir();
  const project = (path: string) => join(root, path);
  const scoped = (local: string, global: string) =>
    options.global ? join(home, global) : project(local);
  const json = (path: string, keys = ["mcpServers"]): BrowserMcpTarget[] => [
    { path, keys, format: "json" },
  ];
  const toml = (path: string): BrowserMcpTarget[] => [
    { path, keys: ["mcp_servers"], format: "toml" },
  ];
  // opencode-family hosts (opencode, kilo) share the `mcp` key and entry
  // format (`entry: "opencode"`) under their own config dir and basename.
  const opencodeFamily =
    (host: OpencodeFamilyVendor) => (): BrowserMcpTarget[] => {
      const spec = OPENCODE_FAMILY_HOSTS[host];
      const name = spec.configBasename;
      const base = options.global
        ? join(
            process.env.XDG_CONFIG_HOME?.trim() || join(home, ".config"),
            spec.configDirName,
          )
        : root;
      const candidates = [
        join(base, `${name}.json`),
        join(base, `${name}.jsonc`),
      ];
      if (!options.global)
        candidates.push(
          project(`${spec.projectDir}/${name}.json`),
          project(`${spec.projectDir}/${name}.jsonc`),
        );
      const existing = candidates.filter(existsSync);
      return (existing.length ? existing : [join(base, `${name}.jsonc`)]).map(
        (path) => ({ path, keys: ["mcp"], format: "jsonc", entry: "opencode" }),
      );
    };
  // Exhaustive by design: a new OMA vendor must declare its MCP path here.
  const targets: Record<CliVendor, () => BrowserMcpTarget[]> = {
    claude: () => json(scoped(".mcp.json", ".claude.json")),
    cursor: () =>
      json(scoped(".cursor/mcp.json", ".cursor/mcp.json")).map((target) => ({
        ...target,
        entry: "stdio",
      })),
    codex: () =>
      toml(
        options.global
          ? join(
              process.env.CODEX_HOME?.trim() || join(home, ".codex"),
              "config.toml",
            )
          : project(".codex/config.toml"),
      ),
    qwen: () =>
      json(scoped(".qwen/settings.json", ".qwen/settings.json")).map(
        (target) => ({
          ...target,
          entry: "qwen",
        }),
      ),
    grok: () => toml(scoped(".grok/config.toml", ".grok/config.toml")),
    kiro: () => {
      const native = json(
        scoped(".kiro/settings/mcp.json", ".kiro/settings/mcp.json"),
      );
      const legacy = scoped(
        ".kiro/settings/cli.json",
        ".kiro/settings/cli.json",
      );
      if (existsSync(legacy))
        native.push(
          ...json(legacy).map((target) => ({ ...target, removeOnly: true })),
        );
      return native;
    },
    kimi: () =>
      json(
        options.global
          ? join(
              process.env.KIMI_CODE_HOME?.trim() || join(home, ".kimi-code"),
              "mcp.json",
            )
          : project(".kimi-code/mcp.json"),
      ),
    antigravity: () => {
      if (!options.global) return json(project(".agents/mcp_config.json"));
      const primary = json(
        join(home, ".gemini/antigravity-cli/mcp_config.json"),
      );
      const shared = join(home, ".gemini/config/mcp_config.json");
      if (existsSync(shared)) primary.push(...json(shared));
      return primary;
    },
    commandcode: () => json(scoped(".mcp.json", ".commandcode/mcp.json")),
    // MiniMax Code's MCP configuration lives in its own runtime config; the
    // public docs do not pin a project/user file oma may write, so the browser
    // MCP is not projected for this vendor.
    minimax: () => [],
    qoder: () =>
      json(
        options.global
          ? join(
              process.env.QODER_CONFIG_DIR || join(home, ".qoder"),
              "settings.json",
            )
          : project(".qoder/settings.json"),
      ),
    copilot: () =>
      json(scoped(".github/mcp.json", ".copilot/mcp-config.json")).map(
        (target) => ({ ...target, entry: "copilot" }),
      ),
    opencode: opencodeFamily("opencode"),
    kilo: opencodeFamily("kilo"),
    pi: () =>
      json(
        options.global
          ? join(piAgentDir(home), "mcp.json")
          : project(".pi/mcp.json"),
      ),
    hermes: () => [
      {
        path: join(
          process.env.HERMES_HOME?.trim() || join(home, ".hermes"),
          "config.yaml",
        ),
        keys: ["mcp_servers"],
        format: "yaml",
      },
    ],
    zcode: () =>
      json(scoped(".zcode/config.json", ".zcode/cli/config.json"), [
        "mcp",
        "servers",
      ]),
  };
  const result = json(project(".agents/mcp.json"));
  for (const vendor of new Set(vendors)) {
    if (!Object.hasOwn(targets, vendor))
      throw new Error(`Unsupported browser MCP vendor: ${vendor}`);
    result.push(...targets[vendor as CliVendor]());
  }
  return [...new Map(result.map((target) => [target.path, target])).values()];
}
