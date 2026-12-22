import { resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  _resetInstallContext,
  setInstallContext,
} from "../platform/install-context.js";
import {
  hasStaleSerenaTransport,
  omaSerenaContext,
  refreshSerenaEntry,
  serenaDaemonMcpArgs,
  serenaMcpEntry,
  serenaStartMcpArgs,
  withSerenaContext,
  withSerenaProjectFromCwd,
  withSerenaRepl,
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
    expect(hasStaleSerenaTransport(entry, "bridge")).toBe(false);
    expect(
      hasStaleSerenaTransport(
        { command: "oma", args: ["bridge", "--context", "oma"] },
        "bridge",
      ),
    ).toBe(true);
  });
  it("rewrites an old pinned root and removes stale profile-root overrides", () => {
    vi.stubEnv("OMA_HOME", "/storage/new");
    vi.stubEnv("OMA_STATE_HOME", undefined);
    setInstallContext({ mode: "global", installRoot: "/storage/new" });
    expect(
      hasStaleSerenaTransport(
        {
          command: "oma",
          args: ["bridge", "--context", "oma", "--oma-home", "/storage/old"],
        },
        "bridge",
      ),
    ).toBe(true);
    expect(
      hasStaleSerenaTransport(
        {
          command: "oma",
          args: [
            "bridge",
            "--context",
            "oma",
            "--oma-home",
            "/storage/new",
            "--oma-state-home",
            "/old/profiles",
          ],
        },
        "bridge",
      ),
    ).toBe(true);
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

  it("replaces an old launcher and keeps every other key", () => {
    const rest = { env: { MINE: "1" }, timeout: 5 };
    expect(
      refreshSerenaEntry(
        { command: "serena", args: old, ...rest },
        bridge,
        "bridge",
      ),
    ).toEqual({ ...bridge, ...rest });
  });

  it("replaces an argv kept in `command`", () => {
    expect(
      refreshSerenaEntry(
        { type: "local", command: ["serena", ...old], enabled: false },
        { type: "local", command: ["oma", ...bridge.args], enabled: true },
        "bridge",
      ),
    ).toEqual({
      type: "local",
      command: ["oma", ...bridge.args],
      enabled: false,
    });
  });

  it.each([
    { command: "/opt/custom/serena-wrapper", args: ["--listen", "9000"] },
    { url: "https://serena.example.com/mcp" },
    bridge,
  ])("returns %o itself", (entry) => {
    expect(refreshSerenaEntry(entry, bridge, "bridge")).toBe(entry);
  });
});

describe("Serena REPL transport reconciliation", () => {
  it("updates the shared context while preserving custom contexts", () => {
    const entry = {
      command: "serena",
      args: [
        "start-mcp-server",
        "--context",
        "oma",
        "--add-mode",
        "no-memories",
        "--agent-interface=tools",
      ],
    };
    const custom = withSerenaContext(entry, "my-team-context");
    const updated = withSerenaRepl(entry);

    expect(hasStaleSerenaTransport(entry, "stdio")).toBe(true);
    expect(updated.args.slice(-2)).toEqual(["--agent-interface", "repl"]);
    expect(withSerenaRepl(updated)).toBe(updated);
    expect(hasStaleSerenaTransport(updated, "stdio")).toBe(false);
    expect(withSerenaRepl(custom)).toBe(custom);
    expect(hasStaleSerenaTransport(custom, "stdio")).toBe(false);
  });
});

describe("withSerenaProjectFromCwd", () => {
  it("replaces --project <value> with --project-from-cwd (mutually exclusive)", () => {
    const out = withSerenaProjectFromCwd({
      command: "serena",
      args: ["start-mcp-server", "--context", "ide", "--project", "."],
    });
    expect(out.args).toEqual([
      "start-mcp-server",
      "--context",
      "ide",
      "--project-from-cwd",
    ]);
    // Never leaves both flags — serena raises UsageError if both are present.
    expect(out.args).not.toContain("--project");
  });

  it("appends --project-from-cwd when no project flag is present", () => {
    const out = withSerenaProjectFromCwd({
      command: "serena",
      args: ["start-mcp-server", "--context", "codex"],
    });
    expect(out.args).toEqual([
      "start-mcp-server",
      "--context",
      "codex",
      "--project-from-cwd",
    ]);
  });

  it("is idempotent when --project-from-cwd is already set", () => {
    const server = {
      command: "serena",
      args: ["start-mcp-server", "--project-from-cwd"],
    };
    expect(withSerenaProjectFromCwd(server)).toBe(server);
  });

  it("does not drop a following flag when --project has no value", () => {
    const out = withSerenaProjectFromCwd({
      command: "serena",
      args: ["start-mcp-server", "--project", "--open-web-dashboard", "false"],
    });
    expect(out.args).toEqual([
      "start-mcp-server",
      "--project-from-cwd",
      "--open-web-dashboard",
      "false",
    ]);
  });

  it("leaves non-serena entries untouched", () => {
    const server = { command: "uvx", args: ["--project", "."] };
    expect(withSerenaProjectFromCwd(server)).toBe(server);
  });
});

describe("withSerenaContext", () => {
  it("rewrites an existing --context value", () => {
    const out = withSerenaContext(
      {
        command: "serena",
        args: ["start-mcp-server", "--context", "claude-code"],
      },
      "antigravity",
    );
    expect(out.args).toEqual(["start-mcp-server", "--context", "oma"]);
  });

  it("appends --context when absent", () => {
    const out = withSerenaContext(
      { command: "serena", args: ["start-mcp-server"] },
      "antigravity",
    );
    expect(out.args).toEqual(["start-mcp-server", "--context", "oma"]);
  });

  it("is idempotent when the context already matches", () => {
    const server = {
      command: "serena",
      args: ["start-mcp-server", "--context", "oma"],
    };
    const out = withSerenaContext(server, "antigravity");
    expect(out).toBe(server);
  });

  it("leaves non-serena entries untouched", () => {
    const server = { command: "uvx", args: ["--context", "claude-code"] };
    const out = withSerenaContext(server, "antigravity");
    expect(out).toBe(server);
    expect(out.args).toEqual(["--context", "claude-code"]);
  });

  it("no-ops when args is not an array", () => {
    const server = { command: "serena" };
    expect(withSerenaContext(server, "antigravity")).toBe(server);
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

describe("hasStaleSerenaTransport — absolute-path bridge repair", () => {
  it("flags a 11.0.0 absolute-path bridge entry for rewrite", () => {
    const contaminated = {
      command:
        "/Users/someone/.local/share/mise/installs/node/24.17.0/bin/node",
      args: ["/Users/someone/.local/bin/oma", "bridge", "--context", "ide"],
    };
    expect(hasStaleSerenaTransport(contaminated, "bridge")).toBe(true);
  });

  it("accepts a bare-oma bridge entry in bridge mode", () => {
    expect(
      hasStaleSerenaTransport(serenaMcpEntry("ide", "bridge"), "bridge"),
    ).toBe(false);
  });

  it("flags a legacy built-in context even when no-memories is present", () => {
    expect(
      hasStaleSerenaTransport(
        {
          command: "serena",
          args: [
            "start-mcp-server",
            "--context",
            "codex",
            "--add-mode",
            "no-memories",
          ],
        },
        "stdio",
      ),
    ).toBe(true);
  });

  it("flags the superseded vendor-specific OMA contexts", () => {
    expect(
      hasStaleSerenaTransport(
        { command: "oma", args: ["bridge", "--context", "oma-codex"] },
        "bridge",
      ),
    ).toBe(true);
  });
});

describe("hasStaleSerenaTransport — pinned local bridge repair", () => {
  it.each([
    "http://127.0.0.1:12389/mcp",
    "https://localhost:12389/mcp",
    "http://[::1]:12389/mcp",
  ])("flags an OMA bridge pinned to %s", (url) => {
    expect(
      hasStaleSerenaTransport(
        { command: "oma", args: ["bridge", url, "--context", "oma"] },
        "bridge",
      ),
    ).toBe(true);
  });

  it.each([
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
      args: ["bridge", "http://127.0.0.1:12389/mcp", "--context", "my-team"],
    },
    {
      command: "oma",
      args: ["bridge", "http://127.0.0.1:12389/custom", "--context", "oma"],
    },
    {
      command: "my-serena-wrapper",
      args: ["--endpoint", "http://127.0.0.1:12389/mcp"],
    },
  ])("preserves an explicit custom transport: $command $args", (server) => {
    expect(hasStaleSerenaTransport(server, "bridge")).toBe(false);
  });
});
