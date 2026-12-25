import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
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
