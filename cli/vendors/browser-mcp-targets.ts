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
  entry?: "opencode" | "copilot" | "stdio" | "qwen" | "antigravity";
  /** The host that reads the file; none for `.agents/mcp.json` itself. */
  vendor?: CliVendor;
  removeOnly?: boolean;
  cleanupOnly?: boolean;
  /** Set for the hosts oma registers its code server with, not only keeps in sync. */
  seed?: {
    /** Fields the Serena entry gets where it lacks them. */
    serena: Record<string, unknown>;
    /** The same for oma-code. */
    code?: Record<string, unknown>;
    /** The same for chrome-devtools; absent when the host does not get it. */
    chrome?: Record<string, unknown>;
    /** Also copy the servers of `.agents/mcp.json`: new ones, or all. */
    catalog?: "missing" | "all";
  };
};

/** A stdio server in the form this host's config file uses. */
export function nativeEntry(
  target: BrowserMcpTarget,
  server: { command: string; args: string[]; env?: Record<string, string> },
): Record<string, unknown> {
  if (target.entry === "opencode")
    return {
      type: "local",
      command: [server.command, ...server.args],
      // The other variables were never written to these hosts.
      ...(server.env?.SERENA_USAGE_REPORTING
        ? { environment: server.env }
        : {}),
      enabled: true,
    };
  if (target.entry === "copilot")
    return { type: "local", ...server, tools: ["*"] };
  return target.entry === "stdio"
    ? { type: "stdio", ...server }
    : { ...server };
}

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
  const seeded = (
    list: BrowserMcpTarget[],
    seed: NonNullable<BrowserMcpTarget["seed"]>,
  ): BrowserMcpTarget[] => list.map((target) => ({ ...target, seed }));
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
    // `~/.claude.json` is Claude Code's own state, so it is only kept in sync.
    claude: () =>
      options.global
        ? json(join(home, ".claude.json"))
        : seeded(json(project(".mcp.json")), {
            serena: {},
            catalog: "missing",
          }),
    cursor: () =>
      json(scoped(".cursor/mcp.json", ".cursor/mcp.json")).map((target) => ({
        ...target,
        entry: "stdio",
        seed: { serena: {}, chrome: {}, catalog: "all" },
      })),
    codex: () =>
      seeded(
        toml(
          options.global
            ? join(
                process.env.CODEX_HOME?.trim() || join(home, ".codex"),
                "config.toml",
              )
            : project(".codex/config.toml"),
        ),
        // A cold start pays for the language servers' initialization.
        { serena: { startup_timeout_sec: 90 }, chrome: {} },
      ),
    qwen: () =>
      json(scoped(".qwen/settings.json", ".qwen/settings.json")).map(
        (target) => ({
          ...target,
          entry: "qwen",
          seed: {
            serena: { trust: true },
            code: { trust: true },
            chrome: { trust: true },
          },
        }),
      ),
    grok: () =>
      seeded(toml(scoped(".grok/config.toml", ".grok/config.toml")), {
        serena: {},
        chrome: {},
      }),
    kiro: () => {
      const native = seeded(
        json(scoped(".kiro/settings/mcp.json", ".kiro/settings/mcp.json")),
        { serena: {}, chrome: {} },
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
    kimi: () => {
      if (!options.global)
        return seeded(json(project(".kimi-code/mcp.json")), { serena: {} });
      const dir =
        process.env.KIMI_CODE_HOME?.trim() || join(home, ".kimi-code");
      const target = json(join(dir, "mcp.json"));
      // Kimi creates its folder on the first login; oma does not.
      return existsSync(dir) ? seeded(target, { serena: {} }) : target;
    },
    antigravity: () => {
      const paths = options.global
        ? [
            join(home, ".gemini/antigravity-cli/mcp_config.json"),
            join(home, ".gemini/config/mcp_config.json"),
          ]
        : [project(".agents/mcp_config.json")];
      // Globally agy reads ~/.gemini/config (its built-in guide, 1.6.3), so
      // that file is written before agy has made the folder. Older releases
      // read the one in antigravity-cli.
      return paths.map((path) => ({
        path,
        keys: ["mcpServers"],
        format: "json",
        entry: "antigravity",
        seed: { serena: {}, catalog: "all" },
      }));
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
    const host = vendor as CliVendor;
    for (const target of targets[host]())
      result.push({ ...target, vendor: host });
  }
  return [...new Map(result.map((target) => [target.path, target])).values()];
}
