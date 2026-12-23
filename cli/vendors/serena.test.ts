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
  serenaUsageEnv,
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

describe("Serena usage reporting", () => {
  const bridge = { command: "oma", args: ["bridge", "--context", "oma"] };

  it("is turned off in stdio entries", () => {
    vi.stubEnv("SERENA_USAGE_REPORTING", undefined);
    expect(serenaUsageEnv()).toEqual({ SERENA_USAGE_REPORTING: "false" });
    expect(serenaMcpEntry("ide", "stdio").env).toEqual({
      SERENA_LOG_LEVEL: "info",
      SERENA_USAGE_REPORTING: "false",
    });
  });

  it("is left to a value the user has set in the environment", () => {
    vi.stubEnv("SERENA_USAGE_REPORTING", "true");
    expect(serenaUsageEnv()).toEqual({});
    expect(serenaMcpEntry("ide", "stdio").env).toEqual({
      SERENA_LOG_LEVEL: "info",
    });
  });

  it("is added to an existing stdio entry without losing its env", () => {
    vi.stubEnv("SERENA_USAGE_REPORTING", undefined);
    const current = { ...serenaMcpEntry("ide", "stdio") };
    const entry = { ...current, env: { MINE: "1" } };
    const updated = refreshSerenaEntry(entry, current);
    expect(updated.env).toEqual({
      MINE: "1",
      SERENA_USAGE_REPORTING: "false",
    });
    expect(refreshSerenaEntry(updated, current)).toBe(updated);
  });

  it("keeps the value an entry already has", () => {
    vi.stubEnv("SERENA_USAGE_REPORTING", undefined);
    const current = { ...serenaMcpEntry("ide", "stdio") };
    const entry = { ...current, env: { SERENA_USAGE_REPORTING: "true" } };
    expect(refreshSerenaEntry(entry, current)).toBe(entry);
  });

  it("is not written to bridge entries, which set it at daemon start", () => {
    vi.stubEnv("SERENA_USAGE_REPORTING", undefined);
    expect(serenaMcpEntry("ide", "bridge").env).toEqual({
      SERENA_LOG_LEVEL: "info",
    });
    expect(refreshSerenaEntry(bridge, bridge)).toBe(bridge);
  });
});
