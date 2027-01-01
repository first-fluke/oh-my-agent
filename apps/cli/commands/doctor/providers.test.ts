import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { checkCLI } from "./environment-checks.js";
import { collectProviderCheck } from "./providers.js";

vi.mock("./environment-checks.js", async (original) => ({
  ...(await original<typeof import("./environment-checks.js")>()),
  checkCLI: vi.fn(),
}));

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

  const tooOld = "OMA's MCP entry needs Serena 2.0.0 or later, but";
  it.each([
    ["Serena 2.1.0", []],
    ["Serena 1.7.0", [`${tooOld} \`serena --version\` says "Serena 1.7.0".`]],
    // Serena before 1.2.0 has no `--version`.
    [undefined, [`${tooOld} \`serena --version\` gives no answer.`]],
  ])(
    "checks the PATH, the version (%s) and the host MCP entry",
    async (version, issues) => {
      vi.mocked(checkCLI).mockResolvedValue({
        name: "serena",
        installed: version !== undefined,
        version,
        installCmd: "",
      });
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
      expect(report.issues).toEqual(issues);
    },
  );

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
