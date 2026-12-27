import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { collectProviderCheck } from "./providers.js";

let root: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-doctor-providers-"));
  mkdirSync(join(root, ".agents"));
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    "providers:\n  web: native\n  code_intelligence: oma-code\n  semantic_memory: agentmemory\n",
  );
  vi.stubEnv("OMA_HOME", root);
  vi.stubEnv("PATH", root);
  vi.stubEnv("CONTEXT7_API_KEY", undefined);
});

afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

async function docsStatus() {
  const report = await collectProviderCheck(root, {
    provider: "agentmemory",
    reachable: true,
  });
  return report.docs;
}

it("reports the Bun Context7 launcher and environment authentication", async () => {
  writeFileSync(
    join(root, ".agents", "mcp.json"),
    JSON.stringify({
      mcpServers: { context7: { headers: { Authorization: "fixture" } } },
    }),
  );
  expect(await docsStatus()).toEqual({
    provider: "context7",
    configured: true,
    launcher: "bun x ctx7",
    authentication: "anonymous-or-client-managed",
    reachability: "not-probed",
    fallback: "official documentation via web search",
  });

  vi.stubEnv("CONTEXT7_API_KEY", "fixture");
  expect((await docsStatus()).authentication).toBe("api-key");
});

describe("Serena", () => {
  beforeEach(() => {
    vi.stubEnv("CODEX_HOME", join(root, "codex-home"));
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "vendors: [codex]\nproviders: {code_intelligence: serena}\n",
    );
  });

  const check = () =>
    collectProviderCheck(root, { provider: "agentmemory", reachable: true });

  it("checks the PATH and host MCP entry without running Serena", async () => {
    writeFileSync(join(root, "serena"), "", { mode: 0o755 });
    mkdirSync(join(root, ".codex"));
    writeFileSync(
      join(root, ".codex/config.toml"),
      '[mcp_servers.serena]\ncommand = "serena"\nargs = ["start-mcp-server", "--context", "ide", "--project-from-cwd"]\n',
    );

    const report = await check();
    expect(report.codeIntelligence).toEqual({
      provider: "serena",
      experimental: false,
      binaryAvailable: true,
      mcpConfigured: true,
      fallback: expect.any(String),
    });
    expect(report.issues).toEqual([]);
  });

  it("ignores the template and unrelated servers when reporting missing setup", async () => {
    writeFileSync(
      join(root, ".agents", "mcp.json"),
      '{"mcpServers":{"serena":{"command":"serena"}}}',
    );
    mkdirSync(join(root, ".codex"));
    writeFileSync(
      join(root, ".codex/config.toml"),
      '[mcp_servers.other]\ncommand = "other"\n',
    );

    const report = await check();
    expect(report.codeIntelligence).toMatchObject({
      binaryAvailable: false,
      mcpConfigured: false,
    });
    expect(report.issues).toEqual([
      expect.stringContaining("Serena is missing from PATH"),
      expect.stringMatching(/Serena MCP.*oma link/),
    ]);
  });
});
