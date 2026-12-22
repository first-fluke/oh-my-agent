import { resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  _resetInstallContext,
  setInstallContext,
} from "../platform/install-context.js";
import {
  omaSerenaContext,
  refreshSerenaEntry,
  serenaDaemonMcpArgs,
  serenaMcpEntry,
  serenaStartMcpArgs,
} from "./serena.js";

afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
});

describe("global Serena storage binding", () => {
  it("pins custom storage before daemon lookup, including command-array vendors", () => {
    vi.stubEnv("OMA_HOME", "/storage/OMA data");
    vi.stubEnv("OMA_STATE_HOME", "/storage/profiles");
    setInstallContext({ mode: "global", installRoot: "/storage/OMA data" });
    const entry = serenaMcpEntry("codex");
    expect(entry.args).toEqual([
      "bridge",
      "--context",
      "oma",
      "--oma-home",
      // omaHome() resolves the root (adds a drive letter on Windows).
      resolve("/storage/OMA data"),
      "--oma-state-home",
      "/storage/profiles",
    ]);
    for (const args of [
      ["bridge", "--context", "oma"],
      ["bridge", "--context", "oma", "--oma-home", "/storage/old"],
      [...entry.args.slice(0, -1), "/old/profiles"],
    ])
      expect(
        refreshSerenaEntry({ command: "oma", args }, { ...entry }),
      ).toEqual({ command: "oma", args: entry.args });
  });
});

describe("serenaStartMcpArgs", () => {
  it("uses --project-from-cwd (not --project .)", () => {
    const args = serenaStartMcpArgs("claude-code");
    expect(args).toContain("--project-from-cwd");
    expect(args).not.toContain("--project");
    expect(args).toEqual([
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
    ]);
  });
});

describe("serenaDaemonMcpArgs", () => {
  it("disables memory tools for shared HTTP daemons", () => {
    expect(serenaDaemonMcpArgs("ide", "/project", 8765)).toEqual([
      "start-mcp-server",
      "--transport",
      "streamable-http",
      "--host",
      "127.0.0.1",
      "--port",
      "8765",
      "--project",
      "/project",
      "--context",
      "oma",
      "--add-mode",
      "no-memories",
      "--open-web-dashboard",
      "false",
    ]);
  });
});

describe("omaSerenaContext", () => {
  it("maps every OMA-managed client to one shared context", () => {
    expect(omaSerenaContext("codex")).toBe("oma");
    expect(omaSerenaContext("ide")).toBe("oma");
    expect(omaSerenaContext("claude-code")).toBe("oma");
    expect(omaSerenaContext("antigravity")).toBe("oma");
  });

  it("migrates legacy OMA contexts and preserves unknown custom contexts", () => {
    expect(omaSerenaContext("oma")).toBe("oma");
    expect(omaSerenaContext("oma-codex")).toBe("oma");
    expect(omaSerenaContext("oma-ide")).toBe("oma");
    expect(omaSerenaContext("my-team-context")).toBe("my-team-context");
  });
});

describe("refreshSerenaEntry", () => {
  const bridge = { command: "oma", args: ["bridge", "--context", "oma"] };
  const old = ["start-mcp-server", "--context", "ide", "--project", "."];

  it("replaces an old launcher and keeps every other key but `required`", () => {
    const rest = { env: { MINE: "1" }, timeout: 5 };
    expect(
      refreshSerenaEntry(
        { command: "serena", args: old, required: true, ...rest },
        bridge,
      ),
    ).toEqual({ ...bridge, ...rest });
  });

  it("replaces an argv kept in `command`", () => {
    expect(
      refreshSerenaEntry(
        { type: "local", command: ["serena", ...old], enabled: false },
        { type: "local", command: ["oma", ...bridge.args], enabled: true },
      ),
    ).toEqual({
      type: "local",
      command: ["oma", ...bridge.args],
      enabled: false,
    });
  });

  it.each([
    ["/opt/node/bin/node", "/opt/oma/cli.js", ...bridge.args],
    ["oma", "bridge", "--context", "oma-codex"],
    ["oma", "bridge", "http://127.0.0.1:12389/mcp", "--context", "oma"],
    ["oma", "bridge", "https://localhost:12389/mcp", "--context", "oma"],
    ["oma", "bridge", "http://[::1]:12389/mcp", "--context", "oma"],
    ["uvx", "serena"],
    [
      "serena",
      "start-mcp-server",
      "--context",
      "oma",
      "--agent-interface=tools",
    ],
  ])("recognizes %s %s %s %s %s", (command, ...args) => {
    expect(refreshSerenaEntry({ command, args }, bridge)).toEqual(bridge);
  });

  it.each([
    { command: "/opt/custom/serena-wrapper", args: ["--listen", "9000"] },
    { command: "my-wrapper", args: ["http://127.0.0.1:12389/mcp"] },
    {
      command: "uvx",
      args: ["--from", "git+https://example.com/me", "serena"],
    },
    { command: "serena", args: [...old, "--log-level", "DEBUG"] },
    { command: "serena", args: ["start-mcp-server", "--context", "my-team"] },
    {
      command: "oma",
      args: ["bridge", "https://serena.example.com/mcp", "--context", "oma"],
    },
    {
      command: "oma",
      args: ["bridge", "http://127.example.com/mcp", "--context", "oma"],
    },
    {
      command: "oma",
      args: ["bridge", "http://127.0.0.1:12389/custom", "--context", "oma"],
    },
    {
      command: "oma",
      args: ["bridge", "http://127.0.0.1:12389/mcp", "--context", "my-team"],
    },
    { url: "https://serena.example.com/mcp" },
    { ...bridge, required: true },
  ])("returns %o itself", (entry) => {
    expect(refreshSerenaEntry(entry, bridge)).toBe(entry);
  });
});

describe("syncDevToolsMcp", () => {
  it("syncs chrome and firefox MCP servers into mcp.json", async () => {
    const { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } =
      await import("node:fs");
    const { join } = await import("node:path");
    const { tmpdir } = await import("node:os");
    const { syncDevToolsMcp, RECOMMENDED_FIREFOX_DEVTOOLS_MCP } = await import(
      "./serena.js"
    );

    const tmp = mkdtempSync(join(tmpdir(), "oma-devtools-test-"));
    try {
      const agentsDir = join(tmp, ".agents");
      mkdirSync(agentsDir, { recursive: true });
      const mcpFile = join(agentsDir, "mcp.json");
      writeFileSync(mcpFile, JSON.stringify({ mcpServers: {} }));

      syncDevToolsMcp(tmp, ["chrome", "firefox"]);

      const parsed = JSON.parse(readFileSync(mcpFile, "utf-8"));
      expect(parsed.mcpServers["chrome-devtools"]).toBeDefined();
      expect(parsed.mcpServers["firefox-devtools"]).toEqual(
        RECOMMENDED_FIREFOX_DEVTOOLS_MCP,
      );
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });
});

describe("serenaMcpEntry — machine portability", () => {
  it("bridge entries invoke the bare oma binary, never an absolute path", () => {
    // Regression for 11.0.0, which baked process.execPath + the script path
    // into the entry. Claude's .mcp.json is a committed file, so that put
    // /Users/<name>/... into version control and broke every other checkout.
    const entry = serenaMcpEntry("claude-code", "bridge");
    expect(entry.command).toBe("oma");
    expect(entry.args).toEqual(["bridge", "--context", "oma"]);
  });

  it("stdio entries keep the bare serena binary", () => {
    const entry = serenaMcpEntry("ide", "stdio");
    expect(entry.command).toBe("serena");
  });
});
