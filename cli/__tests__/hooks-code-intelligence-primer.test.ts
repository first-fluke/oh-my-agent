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
} from "../../.agents/hooks/core/code-intelligence-primer.ts";
import {
  clearCodeIntelligenceUnavailable,
  isCodeIntelligenceUnavailable,
  recordCodeIntelligenceUnavailable,
  UNAVAILABLE_TTL_MS,
} from "../../.agents/hooks/core/code-intelligence-unavailable.ts";
import type { HandlerCtx } from "../../.agents/hooks/core/types.ts";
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

  it("detects serena provider from .serena/project.yml fallback", () => {
    mkdirSync(join(projectDir, ".serena"), { recursive: true });
    writeFileSync(join(projectDir, ".serena", "project.yml"), "name: test\n");
    expect(detectCodeIntelligenceProvider(projectDir, config())).toBe("serena");
  });

  it("detects gortex provider from oma-config.yaml", () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: gortex\n",
    );
    expect(detectCodeIntelligenceProvider(projectDir, config())).toBe("gortex");
  });

  it("detects gortex provider overlay from oma-config.local.yaml over oma-config.yaml", () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: serena\n",
    );
    writeFileSync(
      join(projectDir, ".agents", "oma-config.local.yaml"),
      "providers:\n  code_intelligence: gortex\n",
    );
    expect(detectCodeIntelligenceProvider(projectDir, config())).toBe("gortex");
  });

  it("returns null when no code-intelligence provider is configured", () => {
    expect(detectCodeIntelligenceProvider(projectDir, config())).toBeNull();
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
    expect(result.additionalContext).not.toContain("OMA_CI_ALLOW_NATIVE");
  });

  it("injects OMA SERENA PRIMER for serena provider", async () => {
    mkdirSync(join(projectDir, ".serena"), { recursive: true });
    writeFileSync(join(projectDir, ".serena", "project.yml"), "name: test\n");

    const result = await runCodeIntelligencePrimer(
      { kind: "prompt", prompt: "implement feature", cwd: projectDir },
      ctx("sess-serena"),
    );

    expect(result?.type).toBe("context");
    assert(result?.type === "context");
    expect(result.additionalContext).toContain("[OMA SERENA PRIMER]");
    expect(result.additionalContext).toContain("initial_instructions");
    expect(result.additionalContext).toContain("ignored paths");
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
    expect(result.additionalContext).toContain("git ls-files");
    expect(result.additionalContext).not.toContain("Serena");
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

  it("includes deadlock-free git ls-files and single-file grep fallback in primer text", async () => {
    mkdirSync(join(projectDir, ".serena"), { recursive: true });
    writeFileSync(join(projectDir, ".serena", "project.yml"), "name: test\n");

    const result = await runCodeIntelligencePrimer(
      { kind: "prompt", prompt: "inspect repo", cwd: projectDir },
      ctx("sess-fallback-text"),
    );

    expect(result?.type).toBe("context");
    assert(result?.type === "context");
    expect(result.additionalContext).toContain("git ls-files");
    expect(result.additionalContext).toContain("grep -n");
    expect(result.additionalContext).not.toContain("OMA_CI_ALLOW_NATIVE");
  });

  it("tracks unavailability markers with TTL expiry and clears cleanly", () => {
    const t0 = Date.now();
    expect(isCodeIntelligenceUnavailable(projectDir, "serena", t0)).toBe(false);

    recordCodeIntelligenceUnavailable(projectDir, "serena", "bridge down", t0);
    expect(isCodeIntelligenceUnavailable(projectDir, "serena", t0)).toBe(true);
    expect(
      isCodeIntelligenceUnavailable(
        projectDir,
        "serena",
        t0 + UNAVAILABLE_TTL_MS,
      ),
    ).toBe(true);
    expect(
      isCodeIntelligenceUnavailable(
        projectDir,
        "serena",
        t0 + UNAVAILABLE_TTL_MS + 1,
      ),
    ).toBe(false);
    expect(isCodeIntelligenceUnavailable(projectDir, "gortex", t0)).toBe(false);

    recordCodeIntelligenceUnavailable(projectDir, "gortex", "timeout", t0);
    clearCodeIntelligenceUnavailable(projectDir, "serena");
    expect(isCodeIntelligenceUnavailable(projectDir, "serena", t0)).toBe(false);
    expect(isCodeIntelligenceUnavailable(projectDir, "gortex", t0)).toBe(true);

    clearCodeIntelligenceUnavailable(projectDir, "gortex");
    expect(isCodeIntelligenceUnavailable(projectDir, "gortex", t0)).toBe(false);
  });

  it("skips primer injection when provider is marked unavailable or env override is set", async () => {
    writeFileSync(
      join(projectDir, ".agents", "oma-config.yaml"),
      "providers:\n  code_intelligence: serena\n",
    );

    recordCodeIntelligenceUnavailable(projectDir, "serena", "daemon failed");
    expect(
      await runCodeIntelligencePrimer(
        { kind: "prompt", prompt: "first prompt", cwd: projectDir },
        ctx("sess-unavail"),
      ),
    ).toBeNull();

    // Clearing restores primer injection without having burned the session claim.
    clearCodeIntelligenceUnavailable(projectDir, "serena");
    const recovered = await runCodeIntelligencePrimer(
      { kind: "prompt", prompt: "second prompt", cwd: projectDir },
      ctx("sess-unavail"),
    );
    expect(recovered?.type).toBe("context");

    vi.stubEnv("OMA_CODE_INTELLIGENCE_UNAVAILABLE", "1");
    expect(isCodeIntelligenceUnavailable(projectDir, "serena")).toBe(true);
    expect(
      await runCodeIntelligencePrimer(
        { kind: "prompt", prompt: "env prompt", cwd: projectDir },
        ctx("sess-env-unavail"),
      ),
    ).toBeNull();
  });
});
