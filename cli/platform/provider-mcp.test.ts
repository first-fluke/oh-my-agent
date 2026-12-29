import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpTarget,
  browserMcpTargets,
  nativeEntry,
} from "../vendors/browser-mcp-targets.js";
import { omaCodeMcpEntry } from "../vendors/oma-code.js";
import { syncProviderMcp } from "./provider-mcp.js";
import { mergeRulesIndexForVendor } from "./rules.js";

/** All that have a file which oma may write. */
const VENDORS = [
  "claude",
  "cursor",
  "codex",
  "qwen",
  "grok",
  "kiro",
  "kimi",
  "antigravity",
  "commandcode",
  "copilot",
  "opencode",
  "kilo",
  "pi",
  "hermes",
  "zcode",
  "qoder",
];
const GORTEX = { command: "gortex", args: ["mcp", "--tools", "compact"] };
/** What came from v29.17.0 and from v29.21.2, and what comes in their place. */
const OPEN_PAGE = {
  command: "serena",
  args: ["start-mcp-server", "--context", "ide", "--project-from-cwd"],
};
const ONLY_REPL = {
  command: "serena",
  args: [...OPEN_PAGE.args, "--open-web-dashboard", "false"],
};
const SERENA = {
  command: "serena",
  args: [...ONLY_REPL.args, "--agent-interface", "tools"],
};
/** What an older release wrote, and what a user did. */
const OMA_SERENA = {
  command: "oma",
  args: ["bridge", "--context", "oma"],
  env: { SERENA_LOG_LEVEL: "info" },
};
const MY_SERENA = { command: "my-serena", args: ["--port", "1"] };
const OTHER = { command: "other" };

let root: string;
let home: string;

function select(provider: string) {
  writeFileSync(
    join(root, ".agents/oma-config.yaml"),
    `providers:\n  code_intelligence: ${provider}\n`,
  );
}
function write(path: string, value: unknown): string {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, JSON.stringify(value));
  return file;
}
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
/** Put a Serena into the file of a host, in the form of that host. */
function putSerena(
  target: BrowserMcpTarget,
  { command, args }: { command: string; args: string[] },
  others: Record<string, unknown> = {},
) {
  const doc = browserMcpDocument(target);
  const serena = nativeEntry(target, { command, args });
  for (const [name, entry] of Object.entries({ ...others, serena }))
    doc.set([...target.keys, name], entry);
  mkdirSync(dirname(target.path), { recursive: true });
  writeFileSync(target.path, doc.result()?.content ?? "");
}
const sync = (vendors: string[], options = {}) =>
  syncProviderMcp(root, vendors, { home, ...options });

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-provider-mcp-"));
  home = join(root, "home");
  mkdirSync(home);
  mkdirSync(join(root, ".agents"));
  vi.stubEnv("HERMES_HOME", join(home, ".hermes"));
  vi.stubEnv("XDG_CONFIG_HOME", join(home, ".config"));
  vi.stubEnv("CODEX_HOME", join(home, ".codex"));
  vi.stubEnv("KIMI_CODE_HOME", join(home, ".kimi-code"));
  vi.stubEnv("QODER_CONFIG_DIR", join(home, ".qoder"));
  vi.stubEnv("PI_CODING_AGENT_DIR", join(home, ".pi/agent"));
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

describe.each([false, true])("the file of every host (global=%s)", (global) => {
  const template = () => join(root, ".agents/mcp.json");
  let targets: BrowserMcpTarget[];
  /** The servers of each file, by its path. */
  const servers = () =>
    Object.fromEntries(
      targets.map((target) => [
        target.path,
        browserMcpDocument(target).get(target.keys),
      ]),
    );
  /** The same servers for each file, each entry in the form of its host. */
  const everywhere = (
    entries: (target: BrowserMcpTarget) => Record<string, unknown>,
  ) =>
    Object.fromEntries(targets.map((target) => [target.path, entries(target)]));
  const omaCode = (target: BrowserMcpTarget) => ({
    "oma-code": {
      ...nativeEntry(target, omaCodeMcpEntry()),
      ...(target.entry === "qwen" ? { trust: true } : {}),
    },
  });
  const gortex = (target: BrowserMcpTarget) => ({
    gortex: nativeEntry(target, GORTEX),
  });

  beforeEach(() => {
    mkdirSync(join(home, ".kimi-code"));
    write(".agents/mcp.json", { mcpServers: { serena: OMA_SERENA } });
    targets = browserMcpTargets(root, VENDORS, { home, global }).filter(
      ({ path, removeOnly }) => path !== template() && !removeOnly,
    );
  });

  it("gets oma-code in the place of oma's Serena", () => {
    for (const target of targets)
      putSerena(target, OMA_SERENA, { other: OTHER });

    expect(sync(VENDORS, { global })).toEqual(
      expect.arrayContaining(targets.map(({ path }) => path)),
    );

    expect(servers()).toEqual(
      everywhere((target) => ({ other: OTHER, ...omaCode(target) })),
    );
    expect(sync(VENDORS, { global })).toEqual([]);
  });

  it("holds the selected server, and no other one, after every change", () => {
    const before = readFileSync(template(), "utf8");
    const expected = {
      "oma-code": omaCode,
      gortex,
      serena: (target: BrowserMcpTarget) => ({
        serena: nativeEntry(target, SERENA),
      }),
    };
    for (const [provider, found] of [
      ["oma-code"],
      ["gortex"],
      ["serena"],
      ["oma-code"],
      ["serena"],
      ["gortex"],
      ["oma-code"],
      // The files are older than the installed release.
      ["serena", OPEN_PAGE],
      ["serena", OPEN_PAGE],
      ["gortex", OPEN_PAGE],
      ["serena"],
      ["oma-code", OPEN_PAGE],
      ["serena", ONLY_REPL],
      ["serena", ONLY_REPL],
      ["gortex", ONLY_REPL],
      ["serena"],
      ["oma-code", ONLY_REPL],
    ] as const) {
      if (found) for (const target of targets) putSerena(target, found);
      select(provider);
      sync(VENDORS, { global });
      expect(servers()).toEqual(everywhere(expected[provider]));
      expect(sync(VENDORS, { global })).toEqual([]);
    }
    expect(readFileSync(template(), "utf8")).toBe(before);
  });

  it("lets Pi load MCP servers", () => {
    sync(["pi"], { global });

    const path = global
      ? join(home, ".pi/agent/settings.json")
      : join(root, ".pi/settings.json");
    expect(read(path).packages).toEqual(["npm:pi-mcp-adapter"]);
  });
});

describe("what the user has set up", () => {
  it.each([
    ["today's", SERENA],
    ["v29.21.2's", ONLY_REPL],
    ["v29.17.0's", OPEN_PAGE],
  ])(
    "replaces a bridge with direct stdio and preserves a shared user-level Serena (%s)",
    (_, serena) => {
      const path = write(".mcp.json", { mcpServers: { serena: OMA_SERENA } });
      const shared = write("home/.claude.json", { mcpServers: { serena } });
      select("serena");
      sync(["claude"]);
      expect(read(path).mcpServers).toEqual({ serena: SERENA });
      select("oma-code");
      sync(["claude"]);
      expect(read(shared).mcpServers).toEqual({ serena });
    },
  );

  it.each([
    ["serena", SERENA],
    ["serena", ONLY_REPL],
    ["serena", OPEN_PAGE],
    ["gortex", GORTEX],
    ["oma-code", omaCodeMcpEntry()],
  ])("preserves user edits made after selecting %s (%j)", (provider, entry) => {
    select(provider);
    sync(["claude"]);
    const path = join(root, ".mcp.json");
    const custom = { ...entry, env: { CUSTOM: "yes" } };
    write(".mcp.json", { mcpServers: { [provider]: custom } });
    for (const next of ["serena", "gortex", "oma-code"]) {
      select(next);
      sync(["claude"]);
      expect(read(path).mcpServers[provider]).toEqual(custom);
    }
  });

  it.each(["oma-code", "gortex"])("a Serena stays beside %s", (provider) => {
    const path = write(".mcp.json", { mcpServers: { serena: MY_SERENA } });
    select(provider);

    sync(["claude"]);

    const { serena, ...others } = read(path).mcpServers;
    expect(serena).toEqual(MY_SERENA);
    expect(Object.keys(others)).toEqual([provider]);
  });

  it("a Gortex stays when oma-code is selected again", () => {
    const gortex = { command: "my-gortex" };
    const path = write(".mcp.json", { mcpServers: { gortex } });
    for (const provider of ["gortex", "oma-code"]) {
      select(provider);
      sync(["claude"]);
      expect(read(path).mcpServers.gortex).toEqual(gortex);
    }
    expect(read(path).mcpServers).toHaveProperty("oma-code");
  });

  it("a server that is switched off stays so under its new name", () => {
    const path = write(".opencode/opencode.jsonc", {
      mcp: {
        serena: {
          type: "local",
          command: ["oma", "bridge", "--context", "oma"],
          enabled: false,
        },
      },
    });

    sync(["opencode"]);

    expect(read(path)).toEqual({
      mcp: {
        "oma-code": {
          type: "local",
          command: ["oma-code", "mcp"],
          enabled: false,
        },
      },
    });
  });

  it("files that serve all projects get oma-code only for oma's Serena", () => {
    const cursor = write("home/.cursor/mcp.json", {
      mcpServers: { serena: OMA_SERENA, other: OTHER },
    });
    const mine = { mcpServers: { serena: MY_SERENA } };
    const kiro = write("home/.kiro/settings/mcp.json", mine);
    // Only Antigravity Desktop reads this one.
    const desktop = write("home/.gemini/antigravity/mcp_config.json", {
      mcpServers: { serena: OMA_SERENA },
    });

    sync(["cursor", "kiro", "antigravity"]);

    expect(read(cursor)).toEqual({
      mcpServers: {
        other: OTHER,
        "oma-code": { type: "stdio", ...omaCodeMcpEntry() },
      },
    });
    expect(read(kiro)).toEqual(mine);
    expect(read(desktop)).toEqual({
      mcpServers: { "oma-code": omaCodeMcpEntry() },
    });
  });

  it.each([
    ["the user's own comes back", MY_SERENA, ["serena", "oma-code"]],
    ["oma's own does not", OMA_SERENA, ["oma-code"]],
  ])(
    "a Serena that older releases put aside for Gortex: %s",
    (_, serena, names) => {
      const path = write(".mcp.json", { mcpServers: { gortex: GORTEX } });
      const state = write(".agents/state/provider-mcp.json", {
        [path]: { serena },
      });

      sync(["claude"]);

      expect(Object.keys(read(path).mcpServers)).toEqual(names);
      expect(read(state)).toEqual({});
    },
  );

  it("~/.claude.json keeps everything else, and nothing copies it", () => {
    const path = write("home/.claude.json", { oauthAccount: { id: "me" } });

    sync(["claude"], { global: true });

    expect(read(path)).toEqual({
      oauthAccount: { id: "me" },
      mcpServers: { "oma-code": omaCodeMcpEntry() },
    });
    expect(readdirSync(home)).toEqual([".claude.json"]);
  });

  it("Kimi's folder is Kimi's to create", () => {
    expect(sync(["kimi"], { global: true })).toEqual([]);
    mkdirSync(join(home, ".kimi-code"));
    expect(sync(["kimi"], { global: true })).toEqual([
      join(home, ".kimi-code", "mcp.json"),
    ]);
  });

  it("the file agy reads does not wait for agy to make its folder", () => {
    expect(sync(["antigravity"], { global: true })).toEqual([
      join(home, ".gemini", "antigravity-cli", "mcp_config.json"),
      join(home, ".gemini", "config", "mcp_config.json"),
    ]);
  });

  // File symlinks need admin or Developer Mode on Windows.
  it("a link stays, unless it leads to the template", {
    skip: process.platform === "win32",
  }, () => {
    const template = write(".agents/mcp.json", { mcpServers: {} });
    const dotfile = write("home/dotfiles/mcp.json", { mcpServers: {} });
    mkdirSync(join(root, ".cursor"));
    symlinkSync(template, join(root, ".mcp.json"));
    symlinkSync(dotfile, join(root, ".cursor/mcp.json"));

    sync(["claude", "cursor"]);

    expect(read(template)).toEqual({ mcpServers: {} });
    expect(read(join(root, ".mcp.json")).mcpServers).toHaveProperty("oma-code");
    expect(lstatSync(join(root, ".cursor/mcp.json")).isSymbolicLink()).toBe(
      true,
    );
    expect(read(dotfile).mcpServers).toHaveProperty("oma-code");
  });
});

describe("the project's files of hosts that are not selected", () => {
  /** MiniMax has no file of its own. */
  const SELECTED = ["minimax"];
  let others: BrowserMcpTarget[];
  beforeEach(() => {
    others = [
      ...browserMcpTargets(root, VENDORS, { home }).filter(
        ({ path, vendor }) =>
          vendor !== "hermes" && path !== join(root, ".agents/mcp.json"),
      ),
      {
        path: join(root, ".gemini/settings.json"),
        keys: ["mcpServers"],
        format: "json",
      },
    ];
  });
  const fill = (serena: { command: string; args: string[] }) => {
    for (const target of others) putSerena(target, serena, { other: OTHER });
  };
  const names = () =>
    others.map((target) =>
      Object.keys(browserMcpDocument(target).get(target.keys) ?? {}).sort(),
    );

  // As in the files that serve all projects, whichever one is selected.
  it.each(["oma-code", "gortex"])(
    "hold oma-code where OMA's Serena was (%s)",
    (provider) => {
      fill(OMA_SERENA);
      select(provider);

      // A selection of no host at all lets nothing be written.
      expect(sync([])).toEqual([]);
      expect(sync(SELECTED).sort()).toEqual(others.map((o) => o.path).sort());

      expect(names()).toEqual(others.map(() => ["oma-code", "other"]));
      expect(sync(SELECTED)).toEqual([]);
    },
  );

  it("get nothing in place of a Serena that a user chose, or of none", () => {
    expect(sync(SELECTED)).toEqual([]);
    expect(readdirSync(root).sort()).toEqual([".agents", "home"]);

    for (const serena of [MY_SERENA, OPEN_PAGE, ONLY_REPL, SERENA]) {
      fill(serena);
      expect(sync(SELECTED)).toEqual([]);
    }
  });

  it("keep Gortex, and OMA still knows it when the host comes back", () => {
    const path = write(".cursor/mcp.json", {
      mcpServers: { serena: OMA_SERENA },
    });
    select("gortex");
    sync(["cursor"]);
    select("oma-code");

    sync(["claude"]);
    expect(Object.keys(read(path).mcpServers)).toEqual(["gortex"]);

    sync(["claude", "cursor"]);
    expect(Object.keys(read(path).mcpServers)).toEqual(["oma-code"]);
  });

  it.each(["oma-code", "gortex"])("hold up nothing if broken (%s)", (name) => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    mkdirSync(join(root, ".cursor"));
    writeFileSync(join(root, ".cursor/mcp.json"), "{ broken");
    select(name);

    expect(sync(["claude"])).toContain(join(root, ".mcp.json"));

    expect(warn).not.toHaveBeenCalled();
    warn.mockRestore();
  });

  it("stay as they are in an installation for all projects", () => {
    fill(OMA_SERENA);

    sync(["claude"], { global: true });

    expect(names()).toEqual(others.map(() => ["other", "serena"]));
  });
});

it("writes nothing in a dry run", () => {
  select("gortex");
  expect(sync(["codex"], { dryRun: true }).length).toBeGreaterThan(0);
  expect(existsSync(join(root, ".codex/config.toml"))).toBe(false);
  expect(existsSync(join(root, ".agents/state"))).toBe(false);
});

describe("a file that is broken", () => {
  let healthy: string;
  beforeEach(() => {
    healthy = write(".mcp.json", { mcpServers: {} });
    mkdirSync(join(root, ".codex"));
    writeFileSync(join(root, ".codex/config.toml"), "[invalid");
  });

  it("does not keep oma-code from the other hosts", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});

    expect(sync(["claude", "codex"])).toEqual([healthy]);

    expect(warn.mock.calls.flat().join("\n")).toContain("config.toml");
    warn.mockRestore();
    expect(readFileSync(join(root, ".codex/config.toml"), "utf8")).toBe(
      "[invalid",
    );
  });

  it.each(["gortex", "serena"])(
    "holds up %s before anything is written",
    (provider) => {
      select(provider);

      expect(() => sync(["claude", "codex"])).toThrow(/Invalid TOML document/);

      expect(read(healthy)).toEqual({ mcpServers: {} });
      expect(existsSync(join(root, ".agents/state"))).toBe(false);
    },
  );
});

it("names the selected server in the generated instructions", () => {
  const instructions = (provider: string) => {
    select(provider);
    mergeRulesIndexForVendor(root, "codex");
    return readFileSync(join(root, "AGENTS.md"), "utf8");
  };

  expect(instructions("gortex")).toContain("Gortex is the selected");
  expect(instructions("gortex")).not.toContain("`code_search`");
  expect(instructions("serena")).toContain("`search_for_pattern`");
  expect(instructions("serena")).not.toMatch(
    /Gortex is the selected|`code_search`/,
  );
});
