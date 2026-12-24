/**
 * What follows `DEFAULT_CODE_PROVIDER` when it becomes `oma-code`. Migration 046
 * and what it takes away have tests of their own.
 */
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  detectCodeIntelligenceProvider,
  primerContext,
} from "../../.agents/hooks/core/code-intelligence-primer.js";
import { bridge } from "../commands/bridge/run.js";
import { registerSerenaCommands } from "../commands/serena/command.js";
import { runOmaCode } from "../io/oma-code-command.js";
import { installOmaCode } from "../io/oma-code-install.js";
import {
  reclaimIdleDaemons,
  runSerenaDaemonGcWatch,
} from "../io/serena-daemon.js";
import { syncProviderMcp } from "../platform/provider-mcp.js";
import { HANDSHAKE_COMMAND } from "../platform/serena-handshake.js";
import { retireSerena } from "../platform/serena-retirement.js";
import { resolveProviders } from "../utils/providers.js";
import { serenaMcpEntry } from "../vendors/serena.js";

vi.mock("../../.agents/hooks/core/code-provider.js", () => ({
  DEFAULT_CODE_PROVIDER: "oma-code",
}));
vi.mock("../io/oma-code-command.js", () => ({ runOmaCode: vi.fn() }));
vi.mock("../io/oma-code-install.js", () => ({ installOmaCode: vi.fn() }));
vi.mock("../platform/serena-retirement.js", () => ({ retireSerena: vi.fn() }));
vi.mock("../io/serena-daemon.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../io/serena-daemon.js")>()),
  reclaimIdleDaemons: vi.fn(() => []),
  runSerenaDaemonGcWatch: vi.fn(),
}));

let root: string;

function write(path: string, content: string): string {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
  return file;
}
async function oma(...args: string[]): Promise<void> {
  const program = new Command();
  registerSerenaCommands(program);
  await program.parseAsync(["node", "oma", "serena", ...args]);
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-default-code-provider-"));
  vi.stubEnv("SERENA_USAGE_REPORTING", undefined);
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.clearAllMocks();
  rmSync(root, { recursive: true, force: true });
});

describe("oma-code as the default", () => {
  it("answers where a project has saved Serena, or nothing", () => {
    const provider = (code_intelligence?: string) =>
      resolveProviders({ code_intelligence }).code_intelligence;

    expect(provider()).toBe("oma-code");
    expect(provider("serena")).toBe("oma-code");
    expect(provider("gortex")).toBe("gortex");
  });

  it("is what the hooks speak of", () => {
    const provider = (code_intelligence?: string) =>
      detectCodeIntelligenceProvider(root, {
        providers: { code_intelligence },
      });

    expect(provider("serena")).toBe("oma-code");
    expect(provider("gortex")).toBe("gortex");
    expect(provider()).toBeNull();
    write(".serena/project.yml", "project_name: shop\n");
    expect(provider()).toBe("oma-code");
    expect(primerContext()).toBe(primerContext("oma-code"));
  });

  it("starts for a project that still names `oma bridge`", async () => {
    await bridge({ context: "ide" });

    expect(runOmaCode).toHaveBeenCalledWith(["mcp"]);
  });

  it("lets the timer take Serena away after it has ended servers", async () => {
    await oma("daemon:gc", "--quiet");

    expect(retireSerena).toHaveBeenCalledAfter(vi.mocked(reclaimIdleDaemons));
  });

  it("does the same without a timer", async () => {
    await oma("daemon:gc", "--quiet", "--watch");

    expect(retireSerena).toHaveBeenCalledAfter(
      vi.mocked(runSerenaDaemonGcWatch),
    );
  });

  it("is fetched when an older OMA has updated itself", async () => {
    await oma(HANDSHAKE_COMMAND);

    expect(installOmaCode).toHaveBeenCalledOnce();
  });

  it("replaces OMA's Serena also in the files that serve all projects", () => {
    const home = join(root, "home");
    write(".agents/oma-config.yaml", "language: en\n");
    const servers = (path: string) =>
      JSON.parse(readFileSync(path, "utf8")).mcpServers;
    const other = { command: "other" };
    const cursor = write(
      "home/.cursor/mcp.json",
      JSON.stringify({
        mcpServers: { serena: serenaMcpEntry("ide", "bridge"), other },
      }),
    );
    const serena = { command: "my-serena" };
    const kiro = write(
      "home/.kiro/settings/mcp.json",
      JSON.stringify({ mcpServers: { serena } }),
    );

    syncProviderMcp(root, ["cursor", "kiro"], { home });

    expect(servers(cursor)).toEqual({
      other,
      "oma-code": { type: "stdio", command: "oma-code", args: ["mcp"] },
    });
    expect(servers(kiro)).toEqual({ serena });
  });
});
