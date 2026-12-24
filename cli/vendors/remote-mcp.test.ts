import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { seedHostMcp } from "../platform/host-mcp.js";
import { ALL_CLI_VENDORS } from "../platform/skills-installer.js";
import { browserMcpDocument } from "./browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  browserMcpTargets,
} from "./browser-mcp-targets.js";
import { syncRemoteMcp } from "./remote-mcp.js";

const url = "https://canva.example/mcp";
const headers = { "X-Team": "slides" };
const canva = { type: "http", url };

let temp: string;
let root: string;
let home: string;
beforeEach(() => {
  temp = mkdtempSync(join(tmpdir(), "oma-remote-mcp-"));
  root = join(temp, "project");
  home = join(temp, "home");
  mkdirSync(root);
  mkdirSync(home);
  for (const name of [
    "CODEX_HOME",
    "HERMES_HOME",
    "KIMI_CODE_HOME",
    "PI_CODING_AGENT_DIR",
    "QODER_CONFIG_DIR",
    "XDG_CONFIG_HOME",
  ])
    vi.stubEnv(name, undefined);
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(temp, { recursive: true, force: true });
});

function write(path: string, value: unknown): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, JSON.stringify(value));
}
const template = (mcpServers: Record<string, unknown>) =>
  write(join(root, ".agents", "mcp.json"), { mcpServers });
function targetOf(vendor: string, global = false) {
  const target = browserMcpTargets(root, [vendor], { home, global }).find(
    (candidate) => candidate.vendor === vendor,
  );
  if (!target) throw new Error(`${vendor} has no MCP file`);
  return target;
}
const sync = (vendors: string[], options: BrowserMcpOptions = {}) =>
  syncRemoteMcp(root, vendors, { home, ...options }).written;
const servers = (vendor: string, global = false) => {
  const target = targetOf(vendor, global);
  return browserMcpDocument(target).get(target.keys);
};

/** What each host's documentation shows for HTTP, and for SSE if it differs. */
const FORMS: Record<string, [http: object, sse?: object]> = {
  claude: [
    { type: "http", url, headers },
    { type: "sse", url, headers },
  ],
  cursor: [{ url, headers }],
  codex: [{ url, http_headers: headers }],
  qwen: [
    { httpUrl: url, headers },
    { url, headers },
  ],
  grok: [{ url, headers }],
  kiro: [{ url, headers }],
  kimi: [
    { url, headers },
    { url, headers, transport: "sse" },
  ],
  antigravity: [{ serverUrl: url, headers }],
  commandcode: [
    { type: "http", url, headers },
    { type: "sse", url, headers },
  ],
  qoder: [
    { type: "http", url, headers },
    { type: "sse", url, headers },
  ],
  copilot: [
    { type: "http", url, headers, tools: ["*"] },
    { type: "sse", url, headers, tools: ["*"] },
  ],
  opencode: [{ type: "remote", url, headers, enabled: true }],
  kilo: [{ type: "remote", url, headers, enabled: true }],
  pi: [{ url, headers }],
  hermes: [{ url, headers }],
  zcode: [
    { type: "http", url, headers },
    { type: "sse", url, headers },
  ],
};

it("knows the form of every host with an MCP file", () => {
  expect([...Object.keys(FORMS), "minimax"].sort()).toEqual(
    [...ALL_CLI_VENDORS].sort(),
  );
});

describe.each(Object.entries(FORMS))(
  "a server with an address in %s",
  (vendor, [http, sse = http]) => {
    it.each([
      ["project", false],
      ["user", true],
    ])(
      "is written once to the %s file in the host's form",
      (_scope, global) => {
        template({
          http: { url, headers },
          sse: { type: "sse", url, headers },
        });
        // ZCode reads the shared file until its own one has a server.
        const own = vendor === "zcode" ? { mine: { command: "mine" } } : {};
        if (vendor === "zcode")
          write(targetOf(vendor, global).path, { mcp: { servers: own } });

        // Globally agy has two user files; every other case has one.
        const targets = browserMcpTargets(root, [vendor], {
          home,
          global,
        }).filter((target) => target.vendor === vendor);
        expect(targets).toHaveLength(
          vendor === "antigravity" && global ? 2 : 1,
        );

        expect(sync([vendor], { global })).toEqual(
          targets.map((target) => target.path),
        );

        for (const target of targets)
          expect(browserMcpDocument(target).get(target.keys)).toEqual({
            ...own,
            http,
            sse,
          });
        expect(sync([vendor], { global })).toEqual([]);
      },
    );
  },
);

describe("syncRemoteMcp", () => {
  it("leaves out servers that are started, or switched off", () => {
    template({
      local: { command: "npx", args: ["-y", "local-mcp"] },
      off: { ...canva, disabled: true },
      alsoOff: { ...canva, enabled: false },
    });
    expect(sync(["codex", "kiro"])).toEqual([]);
  });

  it("keeps what the host already has under the same name", () => {
    template({ canva });
    const own = { url: "https://mine.example/mcp", disabled: true };
    write(targetOf("kiro").path, { mcpServers: { canva: own }, theme: "dark" });

    expect(sync(["kiro"])).toEqual([]);
    expect(servers("kiro")).toEqual({ canva: own });
  });

  // Claude Code skips an address without a type; Qwen reads a `url` as SSE.
  it.each([
    ["claude", { url, note: "mine" }, { url, note: "mine", type: "http" }],
    ["qwen", { url }, { url, httpUrl: url }],
    ["commandcode", { transport: "http", url }, { transport: "http", url }],
  ])("completes an entry that %s could not use", (vendor, before, after) => {
    template({ canva });
    write(targetOf(vendor).path, { mcpServers: { canva: before } });

    sync([vendor]);

    expect(servers(vendor)).toEqual({ canva: after });
  });

  it("does not hide the shared file from ZCode", () => {
    template({ canva });
    expect(sync(["zcode"])).toEqual([]);
    expect(existsSync(targetOf("zcode").path)).toBe(false);
  });

  it("adds to Claude Code's user file and keeps the rest", () => {
    template({ canva });
    const path = join(home, ".claude.json");
    write(path, { oauthAccount: { id: "me" }, mcpServers: {} });

    sync(["claude"], { global: true });

    expect(JSON.parse(readFileSync(path, "utf-8"))).toEqual({
      oauthAccount: { id: "me" },
      mcpServers: { canva },
    });
  });

  it("previews without writing, and skips a broken file", () => {
    template({ canva });
    const kiro = targetOf("kiro").path;
    mkdirSync(dirname(kiro), { recursive: true });
    writeFileSync(kiro, "{ broken");
    const grok = targetOf("grok").path;

    expect(sync(["kiro", "grok"], { dryRun: true })).toEqual([grok]);
    expect(existsSync(grok)).toBe(false);
    expect(readFileSync(kiro, "utf-8")).toBe("{ broken");
  });
});

// These three get a copy of the whole file, so the form matters there as well.
it.each([
  ["claude", { type: "http", url, timeout: 9 }],
  ["cursor", { url, timeout: 9 }],
  ["antigravity", { serverUrl: url, headers }],
])("the copy of .agents/mcp.json for %s has its form", (vendor, entry) => {
  template({ canva: { url, headers, timeout: 9 } });
  seedHostMcp(root, [vendor], { home });
  expect(servers(vendor)).toMatchObject({ canva: { headers, ...entry } });
});

describe("what a server's line for the user says", () => {
  const notes = (...vendors: string[]) =>
    syncRemoteMcp(root, vendors, { home }).notes;

  it("where each host's user signs in", () => {
    template({ canva, local: { command: "npx" } });
    expect(notes("codex", "claude", "minimax")).toEqual([
      "canva: if it needs a sign-in, use codex mcp login canva (codex), /mcp (claude)",
    ]);
    expect(notes("minimax")).toEqual([]);
  });

  // Copies of a key end up in files that people commit, and each host has its
  // own way to write a reference.
  it.each([
    ["a key by its name", { headers: { "X-Api-Key": "abc" } }],
    ["a key by its value", { headers: { "X-Id": "Bearer abc" } }],
    ["a key in the address", { url: `${url}?api_key=abc` }],
    // biome-ignore lint/suspicious/noTemplateCurlyInString: a host's reference
    ["a reference", { headers: { "X-Id": "${CANVA_ID}" } }],
    ["a reference in the address", { url: "https://{env:HOST}/mcp" }],
  ])("that %s keeps it from other hosts", (_kind, fields) => {
    template({ canva: { ...canva, ...fields } });
    seedHostMcp(root, ["claude", "antigravity"], { home });

    expect(sync(["claude", "antigravity", "codex", "pi"])).toEqual([]);

    expect(servers("claude")).toMatchObject({ canva: fields });
    expect(servers("antigravity")).not.toHaveProperty("canva.headers");
    const [note, ...others] = notes("claude", "antigravity", "codex", "pi");
    expect(note).toMatch(/^canva: not written for codex, pi, because /);
    expect(note).not.toContain("abc");
    expect(others).toEqual([]);
  });
});
