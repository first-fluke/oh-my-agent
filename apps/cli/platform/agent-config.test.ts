import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { parse as parseYaml } from "yaml";
import { EXTENSION_VENDORS, VENDORS } from "../constants/vendors.js";
import { OmaConfigSchema } from "./agent-config/schemas.js";
import {
  type AgentSpec,
  loadAgentPersona,
  loadExecutionProtocol,
  type OmaConfig,
  type OmaDocsConfig,
} from "./agent-config.js";

// ---------------------------------------------------------------------------
// agent-config.test.ts
// Tests for OmaConfig schema (model-preset unified config).
// ---------------------------------------------------------------------------

function parseOmaConfig(content: string): OmaConfig | null {
  const result = OmaConfigSchema.safeParse(parseYaml(content));
  return result.success ? (result.data as OmaConfig) : null;
}

describe("OmaConfigSchema — minimal valid config", () => {
  it("parses language + model_preset", () => {
    const yaml = "language: en\nmodel_preset: claude\n";
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.language).toBe("en");
    expect(result?.model_preset).toBe("claude");
  });

  it("defaults language to 'en' when absent", () => {
    const yaml = "model_preset: gemini\n";
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.language).toBe("en");
  });

  it("parses all optional top-level scalar fields", () => {
    const yaml = [
      "language: ko",
      "model_preset: codex",
      "date_format: ISO",
      "timezone: Asia/Seoul",
      "auto_update_cli: true",
    ].join("\n");
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.date_format).toBe("ISO");
    expect(result?.timezone).toBe("Asia/Seoul");
    expect(result?.auto_update_cli).toBe(true);
  });

  it.each(["antigravity", "claude", "codex", "qwen", "cursor", "mixed"])(
    "accepts the built-in preset key %s",
    (preset) => {
      const result = parseOmaConfig(`language: en\nmodel_preset: ${preset}\n`);
      expect(result, `preset=${preset} should parse`).not.toBeNull();
      expect(result?.model_preset).toBe(preset);
    },
  );
});

describe("OmaConfigSchema — missing or invalid required fields", () => {
  it("returns null when model_preset is absent", () => {
    expect(parseOmaConfig("language: en\n")).toBeNull();
  });

  it("returns null for empty YAML string", () => {
    expect(parseOmaConfig("")).toBeNull();
    expect(parseOmaConfig("   ")).toBeNull();
  });

  it("returns null for null YAML value (~)", () => {
    expect(parseOmaConfig("~")).toBeNull();
  });

  it("returns null when model_preset is empty string", () => {
    expect(parseOmaConfig("language: en\nmodel_preset: ''\n")).toBeNull();
  });
});

describe("OmaConfigSchema — removed keys", () => {
  // `oma update` keeps oma-config.yaml byte for byte, so a file can hold keys
  // oma stopped reading. They must not make the whole file unparseable.
  it("still parses a file that kept custom_presets and agents.orchestrator", () => {
    const yaml = [
      "language: en",
      "model_preset: claude",
      "agents:",
      "  orchestrator:",
      "    model: anthropic/claude-sonnet-5-5",
      "  backend:",
      "    model: openai/gpt-6.1-terra",
      "custom_presets:",
      "  my-team:",
      "    extends: claude",
      "    description: Team preset",
    ].join("\n");
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.agents?.backend?.model).toBe("openai/gpt-6.1-terra");
  });
});

describe("OmaConfigSchema — vendors", () => {
  it("accepts the installer's vendor list", () => {
    const result = parseOmaConfig(
      "language: en\nmodel_preset: claude\nvendors:\n  - codex\n  - claude\n",
    );
    expect(result?.vendors).toEqual(["codex", "claude"]);
  });

  it("still parses a legacy vendors map", () => {
    const result = parseOmaConfig(
      "language: en\nmodel_preset: claude\nvendors:\n  pi:\n    command: pi\n",
    );
    expect(result).not.toBeNull();
  });
});

describe("OmaConfigSchema — models passthrough", () => {
  it("passes through inline models definition", () => {
    const yaml = [
      "language: en",
      "model_preset: claude",
      "models:",
      "  custom-fast:",
      "    cli: gemini",
      "    cli_model: gemini-3-flash",
    ].join("\n");
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.models?.["custom-fast"]).toBeDefined();
  });
});

describe("OmaConfig TypeScript interface", () => {
  it("satisfies OmaConfig with required fields only", () => {
    const config: OmaConfig = {
      language: "en",
      model_preset: "claude",
    };
    expect(config.model_preset).toBe("claude");
    expect(config.agents).toBeUndefined();
    expect(config.models).toBeUndefined();
  });

  it("accepts agents override map as partial record (object shape)", () => {
    const config: OmaConfig = {
      language: "en",
      model_preset: "antigravity",
      agents: {
        backend: { model: "openai/gpt-5.4", effort: "high" },
      },
    };
    expect(config.agents?.backend?.model).toBe("openai/gpt-5.4");
    expect(config.agents?.backend?.effort).toBe("high");
  });

  it.each<AgentSpec["effort"]>(["none", "low", "medium", "high", "xhigh"])(
    "AgentSpec supports the effort level %s",
    (effort) => {
      const spec: AgentSpec = { model: "openai/gpt-5.4", effort };
      expect(spec.effort).toBe(effort);
    },
  );

  it.each<AgentSpec["memory"]>(["user", "project", "local"])(
    "AgentSpec supports the memory tier %s",
    (memory) => {
      const spec: AgentSpec = { model: "anthropic/claude-sonnet-4-6", memory };
      expect(spec.memory).toBe(memory);
    },
  );

  it("AgentSpec supports thinking flag", () => {
    const spec: AgentSpec = {
      model: "google/gemini-3-flash",
      thinking: true,
    };
    expect(spec.thinking).toBe(true);
  });
});

describe("OmaConfigSchema — docs.auto_verify field", () => {
  it("parses docs.auto_verify: true", () => {
    const yaml = [
      "language: en",
      "model_preset: claude",
      "docs:",
      "  auto_verify: true",
    ].join("\n");
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.docs?.auto_verify).toBe(true);
  });

  it("parses docs.auto_verify: false", () => {
    const yaml = [
      "language: en",
      "model_preset: claude",
      "docs:",
      "  auto_verify: false",
    ].join("\n");
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.docs?.auto_verify).toBe(false);
  });

  it("docs field is optional — defaults to undefined when absent", () => {
    const yaml = "language: en\nmodel_preset: claude\n";
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.docs).toBeUndefined();
  });

  it("auto_verify is effectively false when docs field is absent", () => {
    const yaml = "language: en\nmodel_preset: claude\n";
    const result = parseOmaConfig(yaml);
    expect(result?.docs?.auto_verify ?? false).toBe(false);
  });

  it("docs field is optional — docs present without auto_verify", () => {
    const yaml = ["language: en", "model_preset: claude", "docs: {}"].join(
      "\n",
    );
    const result = parseOmaConfig(yaml);
    expect(result).not.toBeNull();
    expect(result?.docs?.auto_verify).toBeUndefined();
  });

  it("accepts docs.i18n only with languages and a {lang} in every path", () => {
    const parse = (i18n: string) =>
      parseOmaConfig(
        `language: en\nmodel_preset: claude\ndocs: { i18n: ${i18n} }\n`,
      );
    expect(
      parse('{ locales: [ko], paths: { docs/en: "docs/{lang}" } }')?.docs?.i18n,
    ).toEqual({ locales: ["ko"], paths: { "docs/en": "docs/{lang}" } });
    expect(parse("{ locales: [ko], paths: { docs/en: docs/ko } }")).toBeNull();
    expect(parse('{ locales: [], paths: { a: "{lang}" } }')).toBeNull();
    expect(parse("{ locales: [ko], paths: {} }")).toBeNull();
  });

  it("OmaDocsConfig TypeScript interface accepts auto_verify boolean", () => {
    const docsConfig: OmaDocsConfig = { auto_verify: true };
    expect(docsConfig.auto_verify).toBe(true);
  });
});

// ---------------------------------------------------------------------------
// loadExecutionProtocol — what every spawned run is told
//
// Regression for: antigravity (agy) spawns reported `crashed` despite success.
// agy got no instruction to write its result artifact, the one file
// `agent:status` reads. Every host therefore has to get the result contract.
// ---------------------------------------------------------------------------

describe("loadExecutionProtocol", () => {
  // Repo root, resolved relative to this test file (apps/cli/platform/*.test.ts).
  const repoRoot = fileURLToPath(new URL("../../../", import.meta.url));
  // pi dispatches via `oma agent spawn` too, outside the canonical VENDORS set.
  const HOSTS = [...VENDORS, ...EXTENSION_VENDORS, "does-not-exist"];

  it.each(HOSTS)("gives %s the shared policy and result contract", (vendor) => {
    const protocol = loadExecutionProtocol(vendor, repoRoot);
    expect(protocol).toContain("# Execution Policy");
    expect(protocol).toContain("# Agent Result Contract");
    expect(protocol).toContain("agent verify");
    expect(protocol).toContain(
      "result-{agentId}-{taskId}-{runId}-{sessionId}.md",
    );
    // Coordination files go to the store the readers use, receipts to the
    // runtime state directory outside the repository.
    expect(protocol).toContain(".agents/state/memories");
    expect(protocol).toContain("runtime state directory");
    expect(protocol).not.toContain(".agents/state/agent-runs/");
  });

  it("tells antigravity that stdout of a headless run is not kept", () => {
    expect(loadExecutionProtocol("antigravity", repoRoot)).toContain(
      "## Headless dispatch",
    );
    expect(loadExecutionProtocol("claude", repoRoot)).not.toContain(
      "## Headless dispatch",
    );
  });
});

// ---------------------------------------------------------------------------
// loadAgentPersona — SSOT persona inlining (pi external dispatch)
// ---------------------------------------------------------------------------

describe("loadAgentPersona", () => {
  const roots: string[] = [];

  afterEach(() => {
    for (const root of roots.splice(0)) {
      rmSync(root, { recursive: true, force: true });
    }
  });

  /** Build a temp project with .agents/oma-config.yaml + one agent source file. */
  function tempProject(): string {
    const root = mkdtempSync(join(tmpdir(), "oma-persona-"));
    roots.push(root);
    const agentsDir = join(root, ".agents", "agents");
    mkdirSync(agentsDir, { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: claude\n",
    );
    writeFileSync(
      join(agentsDir, "backend-engineer.md"),
      "---\nname: backend-engineer\nmodel: sonnet\n---\n\nYou are a Backend Specialist.",
    );
    return root;
  }

  it("resolves the persona body by canonical agent id (backend → backend-engineer)", () => {
    const root = tempProject();
    expect(loadAgentPersona("backend", root)).toBe(
      "You are a Backend Specialist.",
    );
  });

  it("resolves by the source file name too (backend-engineer)", () => {
    const root = tempProject();
    expect(loadAgentPersona("backend-engineer", root)).toBe(
      "You are a Backend Specialist.",
    );
  });

  it("strips YAML frontmatter from the returned body", () => {
    const root = tempProject();
    expect(loadAgentPersona("backend", root)).not.toContain("name:");
  });

  it("returns empty string when the agent source is not found", () => {
    const root = tempProject();
    expect(loadAgentPersona("nonexistent", root)).toBe("");
  });

  it("returns empty string when there is no .agents project", () => {
    const root = mkdtempSync(join(tmpdir(), "oma-persona-empty-"));
    roots.push(root);
    expect(loadAgentPersona("backend", root)).toBe("");
  });
});
