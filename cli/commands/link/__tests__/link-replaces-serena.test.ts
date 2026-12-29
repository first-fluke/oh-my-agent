import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import {
  afterAll,
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import { browserMcpDocument } from "../../../vendors/browser-mcp-document.js";
import {
  type BrowserMcpTarget,
  browserMcpTargets,
  nativeEntry,
} from "../../../vendors/browser-mcp-targets.js";
import { link } from "../run.js";

// Some writers resolve HOME paths on import, so HOME is redirected before them.
const { home, temp } = await vi.hoisted(async () => {
  const fs = await import("node:fs");
  const os = await import("node:os");
  const path = await import("node:path");
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), "oma-link-serena-"));
  const home = path.join(temp, "home");
  fs.mkdirSync(home);
  for (const name of [
    "CLAUDE_CONFIG_DIR",
    "CODEX_HOME",
    "COPILOT_HOME",
    "KIMI_CODE_HOME",
    "KIRO_HOME",
    "PI_CODING_AGENT_DIR",
    "XDG_CONFIG_HOME",
  ])
    delete process.env[name];
  return { home, temp };
});
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => home,
}));

/**
 * Every Serena launcher oma has shipped, the oldest first. A project keeps the
 * one from its last update, and link is the only step that replaces it.
 */
const LAUNCHERS: Record<string, string[]> = {
  "uvx with the agent context": [
    "uvx",
    "--from",
    "git+https://github.com/oraios/serena",
    "serena",
    "start-mcp-server",
    "--context",
    "agent",
    "--project",
    ".",
  ],
  "uvx with the ide context": [
    "uvx",
    "--from",
    "git+https://github.com/oraios/serena",
    "serena",
    "start-mcp-server",
    "--context",
    "ide",
    "--project",
    ".",
  ],
  "serena --project .": [
    "serena",
    "start-mcp-server",
    "--context",
    "claude-code",
    "--project",
    ".",
  ],
  "serena --project-from-cwd": [
    "serena",
    "start-mcp-server",
    "--context",
    "codex",
    "--project-from-cwd",
  ],
  "a context per client": [
    "serena",
    "start-mcp-server",
    "--context",
    "oma-ide",
    "--project-from-cwd",
    "--add-mode",
    "no-memories",
  ],
  "the shared context without the REPL": [
    "serena",
    "start-mcp-server",
    "--context",
    "oma",
    "--project-from-cwd",
    "--add-mode",
    "no-memories",
    "--open-web-dashboard",
    "false",
  ],
  "a bridge to a fixed server": [
    "npx",
    "-y",
    "oh-my-agent@latest",
    "bridge",
    "http://localhost:12341/mcp",
  ],
  "a bridge started by absolute path": [
    "/opt/node/bin/node",
    "/opt/oma/cli.js",
    "bridge",
    "--context",
    "ide",
  ],
  "a bridge with a context per client": [
    "oma",
    "bridge",
    "--context",
    "oma-codex",
  ],
  "the bridge": ["oma", "bridge", "--context", "oma"],
  "the bridge's alternative": [
    "serena",
    "start-mcp-server",
    "--context",
    "oma",
    "--project-from-cwd",
    "--agent-interface",
    "repl",
    "--add-mode",
    "no-memories",
    "--open-web-dashboard",
    "false",
  ],
  "the command that opened the dashboard page": [
    "serena",
    "start-mcp-server",
    "--context",
    "ide",
    "--project-from-cwd",
  ],
  "the command that offered only the REPL": [
    "serena",
    "start-mcp-server",
    "--context",
    "ide",
    "--project-from-cwd",
    "--open-web-dashboard",
    "false",
  ],
};
const VENDORS = [
  "antigravity",
  "claude",
  "codex",
  "copilot",
  "cursor",
  "grok",
  "kilo",
  "kimi",
  "kiro",
  "opencode",
  "pi",
  "qwen",
];

let root: string;

function targets(): BrowserMcpTarget[] {
  return browserMcpTargets(root, VENDORS, { home }).filter(
    (target) =>
      !target.removeOnly && target.path !== join(root, ".agents", "mcp.json"),
  );
}

function seed(target: BrowserMcpTarget, argv: string[]): void {
  const doc = browserMcpDocument(target);
  const [command = "", ...args] = argv;
  doc.set([...target.keys, "serena"], nativeEntry(target, { command, args }));
  const change = doc.result();
  if (!change) throw new Error(`nothing seeded in ${target.path}`);
  mkdirSync(dirname(target.path), { recursive: true });
  writeFileSync(target.path, change.content);
}

/** The launcher of each code server as one argv, whichever form the host uses. */
function launchers(target: BrowserMcpTarget): Record<string, string[]> {
  const servers = browserMcpDocument(target).get(target.keys) as Record<
    string,
    { command: string | string[]; args?: string[] }
  >;
  return Object.fromEntries(
    Object.entries(servers)
      .filter(([name]) => name === "serena" || name === "oma-code")
      .map(([name, { command, args = [] }]) => [name, [command, args].flat()]),
  );
}

beforeEach(() => {
  root = mkdtempSync(join(temp, "project-"));
  mkdirSync(join(root, ".agents"));
  setInstallContext({ mode: "project", installRoot: root });
  vi.spyOn(console, "log").mockImplementation(() => {});
  vi.spyOn(console, "warn").mockImplementation(() => {});
});
afterEach(() => {
  vi.restoreAllMocks();
  _resetInstallContext();
});
afterAll(() => {
  rmSync(temp, { recursive: true, force: true });
});

describe("link replaces every Serena launcher oma has shipped", () => {
  it.each(Object.entries(LAUNCHERS))("%s, in every host", (_, launcher) => {
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      `language: en\nmodel_preset: auto\nvendors: [${VENDORS.join(", ")}]\n`,
    );
    writeFileSync(
      join(root, ".agents", "mcp.json"),
      JSON.stringify({ mcpServers: { serena: { command: "serena" } } }),
    );
    // Listed once: link adds files that would become targets of their own.
    const hosts = targets();
    for (const target of hosts) seed(target, launcher);

    link({ quiet: true });

    for (const target of hosts)
      expect(launchers(target), target.path).toEqual({
        "oma-code": ["oma-code", "mcp"],
      });
    // A second link finds nothing left to repair.
    const read = () => hosts.map(({ path }) => readFileSync(path, "utf-8"));
    const before = read();
    link({ quiet: true });
    expect(read()).toEqual(before);
  });

  it("keeps a launcher oma never wrote", () => {
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: auto\nvendors: [copilot, opencode]\n",
    );
    const own = ["/opt/custom/serena-wrapper", "--listen", "9000"];
    const hosts = targets().filter(({ path }) =>
      /\.github|opencode/.test(path),
    );
    expect(hosts).toHaveLength(2);
    for (const target of hosts) seed(target, own);

    link({ quiet: true });

    for (const target of hosts) expect(launchers(target).serena).toEqual(own);
    expect(existsSync(join(root, ".mcp.json"))).toBe(false);
  });
});
