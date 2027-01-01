import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import {
  OPENCODE_FAMILY_HOSTS,
  type OpencodeFamilyVendor,
} from "../../../packages/vendors/opencode-family.js";
import type { CliVendor } from "../types/index.js";
import { isDefinition } from "../utils/definition-link.js";
import { isLink } from "../utils/fs-utils.js";
import {
  claudeStateFile,
  type HostFolders,
  hostPath,
  sameFolder,
} from "../utils/host-folder.js";
import { linkTextInTheWay } from "../utils/link-text.js";

export type BrowserMcpOptions = {
  global?: boolean;
  dryRun?: boolean;
  home?: string;
  /** The user folders of the hosts, if not the ones oma installs into. */
  folders?: HostFolders;
  /** Also the files in whose place Git wrote a link as text. */
  linkTexts?: boolean;
  /** Doctor reads originals. Two writers detach old links to the MCP template. */
  definitions?: "read" | "detach-template";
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
  /** The host has not been started yet, and has to be before oma sets it up. */
  notStarted?: boolean;
  /** What oma registers beside its code server, which every host gets. */
  seed?: {
    /** chrome-devtools, and the fields its entry gets where it lacks them. */
    chrome?: Record<string, unknown>;
    /** Also copy the servers of `.agents/mcp.json`: new ones, or all. */
    catalog?: "missing" | "all";
  };
};

/** A stdio server in the form this host's config file uses. */
export function nativeEntry(
  target: BrowserMcpTarget,
  server: { command: string; args: string[] },
): Record<string, unknown> {
  if (target.entry === "opencode")
    return {
      type: "local",
      command: [server.command, ...server.args],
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

/** A legacy file link can be replaced. Through a parent link, unlink would
 * remove the template itself, even when the template is also a symlink. */
export function isTemplateLink(root: string, path: string): boolean {
  const folder = join(root, ".agents");
  return (
    isLink(path) &&
    !sameFolder(dirname(path), folder) &&
    sameFolder(path, join(folder, "mcp.json"))
  );
}

/** Native load paths; references and scope semantics are recorded in docs/browser-mcp.md. */
export function browserMcpTargets(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions,
): BrowserMcpTarget[] {
  const home = options.home ?? homedir();
  const project = (path: string) => join(root, path);
  const user = (path: string) => hostPath(home, path, true, options.folders);
  const scoped = (local: string, global: string) =>
    options.global ? user(global) : project(local);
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
        ? user(`.config/${spec.configDirName}`)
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
    // `~/.claude.json` is Claude Code's own state, so it gets only the servers
    // that a user can choose.
    claude: () =>
      options.global
        ? json(claudeStateFile(user(".claude"), { home }))
        : seeded(json(project(".mcp.json")), { catalog: "missing" }),
    cursor: () =>
      json(scoped(".cursor/mcp.json", ".cursor/mcp.json")).map((target) => ({
        ...target,
        entry: "stdio",
        seed: { chrome: {}, catalog: "all" },
      })),
    codex: () =>
      seeded(toml(scoped(".codex/config.toml", ".codex/config.toml")), {
        chrome: {},
      }),
    qwen: () =>
      json(scoped(".qwen/settings.json", ".qwen/settings.json")).map(
        (target) => ({
          ...target,
          entry: "qwen",
          seed: { chrome: { trust: true } },
        }),
      ),
    grok: () =>
      seeded(toml(scoped(".grok/config.toml", ".grok/config.toml")), {
        chrome: {},
      }),
    kiro: () => {
      const native = seeded(
        json(scoped(".kiro/settings/mcp.json", ".kiro/settings/mcp.json")),
        { chrome: {} },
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
      if (!options.global) return json(project(".kimi-code/mcp.json"));
      const dir = user(".kimi-code");
      // Kimi creates its folder on the first login. Only servers that the user
      // chose may come before it.
      return json(join(dir, "mcp.json")).map((target) =>
        existsSync(dir) ? target : { ...target, notStarted: true },
      );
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
        seed: { catalog: "all" },
      }));
    },
    commandcode: () => json(scoped(".mcp.json", ".commandcode/mcp.json")),
    // MiniMax Code's MCP configuration lives in its own runtime config; the
    // public docs do not pin a project/user file oma may write, so the browser
    // MCP is not projected for this vendor.
    minimax: () => [],
    qoder: () => json(scoped(".qoder/settings.json", ".qoder/settings.json")),
    copilot: () =>
      json(scoped(".github/mcp.json", ".copilot/mcp-config.json")).map(
        (target) => ({ ...target, entry: "copilot" }),
      ),
    opencode: opencodeFamily("opencode"),
    kilo: opencodeFamily("kilo"),
    pi: () => json(scoped(".pi/mcp.json", ".pi/agent/mcp.json")),
    hermes: () => [
      {
        path: user(".hermes/config.yaml"),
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
  // Hosts can read one file: Claude Code and Command Code in a project, or
  // two hosts whose folder variables name the same folder. The first target
  // of a path stays, with the seed of whichever host has one.
  const byPath = new Map<string, BrowserMcpTarget>();
  for (const target of result) {
    const first = byPath.get(target.path);
    if (!first) byPath.set(target.path, target);
    else if (!first.seed && target.seed)
      byPath.set(target.path, { ...first, seed: target.seed });
  }
  return [...byPath.values()].filter(({ path, vendor }) => {
    if (options.linkTexts) return true;
    if (linkTextInTheWay(path)) return false;
    if (!vendor || options.definitions === "read" || !isDefinition(root, path))
      return true;
    return (
      options.definitions === "detach-template" && isTemplateLink(root, path)
    );
  });
}
