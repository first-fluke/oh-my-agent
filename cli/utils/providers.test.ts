import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ZodError } from "zod";
import { OmaConfigSchema } from "../platform/agent-config/schemas.js";
import { createMemoryProvider } from "../state/semantic-memory.js";
import { PROVIDER_CHOICES, readProviders } from "./provider-choices.js";
import {
  ExaConfigSchema,
  HonchoConfigSchema,
  llmProviderEntries,
  loadBraveConfig,
  loadExaConfig,
  loadHonchoConfig,
  loadProviders,
  ProvidersSchema,
  resolveProviders,
} from "./providers.js";

const roots: string[] = [];
function project(config: string) {
  const root = mkdtempSync(join(tmpdir(), "oma-providers-"));
  roots.push(root);
  mkdirSync(join(root, ".agents"));
  writeFileSync(join(root, ".agents/oma-config.yaml"), config);
  return root;
}
afterEach(() => {
  for (const root of roots.splice(0))
    rmSync(root, { recursive: true, force: true });
});

describe("capability provider selection", () => {
  it("loads Exa selection and credential references without changing defaults", () => {
    const root = project(
      "providers: {web: exa}\nexa: {api_key_env: TEAM_EXA_KEY, api_key_vault: team-exa}\n",
    );
    expect(loadProviders(root).web).toBe("exa");
    expect(loadExaConfig(root)).toEqual({
      api_key_env: "TEAM_EXA_KEY",
      api_key_vault: "team-exa",
    });
    expect(resolveProviders().web).toBe("native");
    expect(
      OmaConfigSchema.safeParse({
        model_preset: "auto",
        providers: { web: "exa" },
        exa: { api_key_env: "TEAM_EXA_KEY", api_key_vault: "team-exa" },
      }).success,
    ).toBe(true);
    expect(
      OmaConfigSchema.safeParse({
        model_preset: "auto",
        exa: { api_key: "plaintext-key" },
      }).success,
    ).toBe(false);
    expect(ExaConfigSchema.safeParse({ api_key_env: "bad-name" }).success).toBe(
      false,
    );
    expect(
      ExaConfigSchema.safeParse({ api_key_vault: "../other" }).success,
    ).toBe(false);
  });
  it("shares defaults with consumers that already loaded the config layers", () => {
    const codeProvider = (providers?: object) =>
      resolveProviders(providers).code_intelligence;
    expect(codeProvider()).toBe("oma-code");
    expect(codeProvider({ web: "native" })).toBe("oma-code");
    // Older releases have saved this in every project.
    expect(codeProvider({ code_intelligence: "serena" })).toBe("oma-code");
    expect(codeProvider({ code_intelligence: "gortex" })).toBe("gortex");
    for (const [value, path] of [
      [null, []],
      [{ code_intelligence: "none" }, ["code_intelligence"]],
      [{ code_intelligence: "typo" }, ["code_intelligence"]],
    ] as const) {
      expect(() => resolveProviders(value)).toThrow(
        expect.objectContaining({
          name: "ZodError",
          issues: [expect.objectContaining({ path })],
        }),
      );
    }
  });
  it("keeps legacy defaults, including from a nested cwd", () => {
    const root = project("language: en\nmodel_preset: codex\n");
    const sub = join(root, "src");
    mkdirSync(sub);
    expect(loadProviders(sub)).toEqual({
      docs: "context7",
      web: "native",
      code_intelligence: "oma-code",
      code_intelligence_guard: "block",
      semantic_memory: "agentmemory",
    });
    expect(createMemoryProvider({ projectDir: sub, env: {} }).name).toBe(
      "agentmemory",
    );
  });
  it("selects Honcho without falling back to an available AgentMemory endpoint", () => {
    const root = project("providers:\n  semantic_memory: honcho\n");
    expect(
      createMemoryProvider({
        projectDir: root,
        env: { AGENTMEMORY_URL: "http://localhost:1234" },
      }).name,
    ).toBe("honcho");
  });
  it("none disables remote observation and recall", async () => {
    const provider = createMemoryProvider({
      projectDir: project("providers:\n  semantic_memory: none\n"),
    });
    expect(provider.observeEvents).toBe(false);
    expect(await provider.recall?.({ query: "secret" })).toEqual([]);
  });
  it("accepts code_intelligence_guard: off", () => {
    expect(
      loadProviders(project("providers:\n  code_intelligence_guard: off\n"))
        .code_intelligence_guard,
    ).toBe("off");
  });
  it.each([
    ["code_intelligence: typo", "code_intelligence"],
    ["code_intelligence_guard: warn", "code_intelligence_guard"],
    ["semantic_memory: typo", "semantic_memory"],
    ["docs: honcho", "docs"],
    ["code-intelligence: gortex", "code-intelligence"],
  ])("rejects invalid explicit selection %s", (selection, field) => {
    expect(() =>
      loadProviders(project(`providers:\n  ${selection}\n`)),
    ).toThrow(
      expect.objectContaining({
        name: "ZodError",
        issues: [expect.objectContaining({ path: [field] })],
      }),
    );
  });
  it("validates workspace IDs and bounded budgets", () => {
    expect(
      HonchoConfigSchema.safeParse({ workspace_id: "../other" }).success,
    ).toBe(false);
    expect(HonchoConfigSchema.safeParse({ max_results: 1000 }).success).toBe(
      false,
    );
    expect(HonchoConfigSchema.safeParse({ timeout_ms: -1 }).success).toBe(
      false,
    );
  });
});

describe("readProviders", () => {
  const choices = Object.entries(PROVIDER_CHOICES).flatMap(
    ([selector, values]) => values.map((value) => ({ [selector]: value })),
  );

  it.each([
    undefined,
    {},
    ...choices,
    Object.assign({ web: "brave" }, ...choices),
    // More than selectors.
    { docs: undefined, semantic_memory: "none" },
    { honcho: { workspace_id: "team" }, semantic_memory: "honcho" },
  ])("says the same as the schema about %j", async (block) => {
    expect(await readProviders(block)).toEqual(resolveProviders(block));
  });

  it.each<{ block: unknown }>([
    { block: null },
    { block: "none" },
    { block: [] },
    { block: { docs: "other" } },
    { block: { web: "No Name" } },
    { block: { semantic_memory: true } },
    { block: { semantic_memori: "none" } },
    { block: { constructor: "none" } },
  ])("rejects $block as the schema does", async ({ block }) => {
    expect(() => resolveProviders(block)).toThrow(ZodError);
    await expect(readProviders(block)).rejects.toThrow(ZodError);
  });
});

describe("LLM provider entries under providers:", () => {
  it("accepts named provider objects beside the capability selectors", () => {
    const providers = {
      code_intelligence: "gortex",
      exaone: {
        base_url: "https://api.exaone.ai/v1",
        api_key_env: "EXAONE_API_KEY",
        transport: "chat_completions",
        default_model: "k-exaone_v2.5",
      },
    };
    expect(ProvidersSchema.safeParse(providers).success).toBe(true);
    expect(resolveProviders(providers).code_intelligence).toBe("gortex");
    expect(Object.keys(llmProviderEntries(providers))).toEqual(["exaone"]);
    expect(
      OmaConfigSchema.safeParse({ model_preset: "exaone", providers }).success,
    ).toBe(true);
  });

  it("rejects a misspelled capability key, a secret in the entry, and an unknown transport", () => {
    expect(
      ProvidersSchema.safeParse({ code_inteligence: "gortex" }).success,
    ).toBe(false);
    expect(
      ProvidersSchema.safeParse({
        exaone: { base_url: "https://x/v1", api_key: "sk-plaintext" },
      }).success,
    ).toBe(false);
    expect(
      ProvidersSchema.safeParse({
        exaone: { base_url: "https://x/v1", transport: "grpc" },
      }).success,
    ).toBe(false);
    expect(
      ProvidersSchema.safeParse({
        exaone: { base_url: "https://x/v1", api_key_env: "bad-name" },
      }).success,
    ).toBe(false);
  });

  it("loads provider entries from the project config without touching capability defaults", () => {
    const root = project(
      [
        "model_preset: auto",
        "providers:",
        "  web: brave",
        "  local:",
        "    base_url: http://127.0.0.1:8080",
        "    api_key_env: LOCAL_KEY",
        "",
      ].join("\n"),
    );
    expect(loadProviders(root)).toMatchObject({
      web: "brave",
      code_intelligence: "oma-code",
    });
    expect(Object.keys(loadProviders(root))).not.toContain("local");
  });
});

describe("credential sections under providers:", () => {
  it("reads providers.brave and providers.honcho, falling back to the legacy top-level blocks", () => {
    const nested = project(
      [
        "model_preset: auto",
        "providers:",
        "  web: brave",
        "  brave: { api_key_env: TEAM_BRAVE_KEY }",
        "  semantic_memory: honcho",
        "  honcho: { base_url: https://honcho.example.com, workspace_id: team }",
        "",
      ].join("\n"),
    );
    expect(loadBraveConfig(nested)).toEqual({ api_key_env: "TEAM_BRAVE_KEY" });
    expect(loadHonchoConfig(nested)).toEqual({
      base_url: "https://honcho.example.com",
      workspace_id: "team",
    });
    expect(
      Object.keys(
        llmProviderEntries({
          web: "brave",
          brave: {},
          honcho: {},
          x: { base_url: "https://x/v1" },
        }),
      ),
    ).toEqual(["x"]);

    const legacy = project(
      [
        "model_preset: auto",
        "brave: { api_key_env: OLD_KEY }",
        "honcho: { workspace_id: old }",
        "",
      ].join("\n"),
    );
    expect(loadBraveConfig(legacy)).toEqual({ api_key_env: "OLD_KEY" });
    expect(loadHonchoConfig(legacy)).toEqual({ workspace_id: "old" });

    const both = project(
      [
        "model_preset: auto",
        "brave: { api_key_env: OLD_KEY }",
        "providers:",
        "  brave: { api_key_env: NEW_KEY }",
        "",
      ].join("\n"),
    );
    expect(loadBraveConfig(both)).toEqual({ api_key_env: "NEW_KEY" });
    expect(
      ProvidersSchema.safeParse({ brave: { api_key: "plaintext" } }).success,
    ).toBe(false);
  });
});
