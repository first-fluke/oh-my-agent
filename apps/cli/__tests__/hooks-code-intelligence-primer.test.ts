import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  afterEach,
  assert,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";
import {
  detectCodeIntelligenceProvider,
  run as runCodeIntelligencePrimer,
} from "../../../.agents/hooks/core/code-intelligence-primer.ts";
import type { HandlerCtx } from "../../../.agents/hooks/core/types.ts";
import { resolveHookConfig } from "../commands/hook/hook-config.js";
import { placeOmaCode } from "./fake-oma-code.js";

describe("code-intelligence-primer", () => {
  let projectDir: string;

  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-code-intel-primer-"));
    mkdirSync(join(projectDir, ".git"), { recursive: true });
    mkdirSync(join(projectDir, ".agents"), { recursive: true });
    vi.stubEnv("OMA_HOME", join(projectDir, "oma-home"));
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(projectDir, { recursive: true, force: true });
  });

  /** The config as the dispatcher hands it to the handler. */
  function config() {
    return resolveHookConfig(projectDir).config;
  }

  function ctx(sid: string): HandlerCtx {
    return { vendor: "claude", cwd: projectDir, sid, config: config() };
  }

  it.each([
    ["oma-code", "oma-code"],
    ["serena", "serena"],
    ["gortex", "gortex"],
  ])("detects for %s in oma-config.yaml: %s", (saved, provider) => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      `providers:\n  code_intelligence: ${saved}\n`,
    );
    expect(detectCodeIntelligenceProvider(config())).toBe(provider);
  });

  it("detects gortex provider overlay from oma-config.local.yaml over oma-config.yaml", () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: oma-code\n",
    );
    writeFileSync(
      join(projectDir, ".agents", "oma-config.local.yaml"),
      "providers:\n  code_intelligence: gortex\n",
    );
    expect(detectCodeIntelligenceProvider(config())).toBe("gortex");
  });

  it("returns null when no code-intelligence provider is configured", () => {
    expect(detectCodeIntelligenceProvider(config())).toBeNull();
  });

  it("introduces Serena tools once when the executable is on PATH", async () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: serena\n",
    );
    vi.stubEnv("PATH", projectDir);
    const prompt = () =>
      runCodeIntelligencePrimer(
        { kind: "prompt", prompt: "find references", cwd: projectDir },
        ctx("sess-serena"),
      );

    expect(await prompt()).toBeNull();
    const program = process.platform === "win32" ? "serena.exe" : "serena";
    writeFileSync(join(projectDir, program), "", { mode: 0o755 });
    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", "1");
    expect(await prompt()).toBeNull();
    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", undefined);

    const result = await prompt();
    assert(result?.type === "context");
    expect(result.additionalContext).toContain("[OMA SERENA PRIMER]");
    expect(result.additionalContext).toContain("Serena MCP tools");
    expect(result.additionalContext).toContain("`search_for_pattern`");
    expect(result.additionalContext).toContain("`find_file`");
    expect(result.additionalContext).toContain("`find_symbol`");
    expect(result.additionalContext).toContain("`git ls-files`");
    expect(await prompt()).toBeNull();
  });

  it("injects OMA GORTEX PRIMER for gortex provider", async () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: gortex\n",
    );

    const result = await runCodeIntelligencePrimer(
      { kind: "prompt", prompt: "implement feature", cwd: projectDir },
      ctx("sess-gortex"),
    );

    expect(result?.type).toBe("context");
    assert(result?.type === "context");
    expect(result.additionalContext).toContain("[OMA GORTEX PRIMER]");
    expect(result.additionalContext).toContain("Gortex MCP tools");
    expect(result.additionalContext).toContain("ignored paths");
    expect(result.additionalContext).toContain("that search is fine");
    expect(result.additionalContext).not.toContain("OMA_CI_ALLOW_NATIVE");
  });

  it("injects OMA CODE PRIMER once oma-code is installed", async () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: oma-code\n",
    );
    const prompt = () =>
      runCodeIntelligencePrimer(
        { kind: "prompt", prompt: "implement feature", cwd: projectDir },
        ctx("sess-oma-code"),
      );

    expect(await prompt()).toBeNull();
    placeOmaCode(join(projectDir, "oma-home"));
    const result = await prompt();

    assert(result?.type === "context");
    expect(result.additionalContext).toContain("[OMA CODE PRIMER]");
    expect(result.additionalContext).toContain("`code_search`");
    expect(result.additionalContext).toContain("ignored paths");
    expect(result.additionalContext).toContain("that search is fine");
    expect(result.additionalContext).toContain("git ls-files");
    expect(result.additionalContext).toContain("grep -n");
  });

  it("deduplicates within the same session", async () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: gortex\n",
    );

    const first = await runCodeIntelligencePrimer(
      { kind: "prompt", prompt: "first prompt", cwd: projectDir },
      ctx("sess-dedup"),
    );
    expect(first?.type).toBe("context");

    const second = await runCodeIntelligencePrimer(
      { kind: "prompt", prompt: "second prompt", cwd: projectDir },
      ctx("sess-dedup"),
    );
    expect(second).toBeNull();
  });

  it("stays silent when the environment says that the provider is unavailable", async () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: gortex\n",
    );
    const prompt = () =>
      runCodeIntelligencePrimer(
        { kind: "prompt", prompt: "implement feature", cwd: projectDir },
        ctx("sess-unavailable"),
      );

    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", "1");
    expect(await prompt()).toBeNull();
    // That has not used up the one primer of the session.
    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", undefined);
    expect((await prompt())?.type).toBe("context");
  });
});
