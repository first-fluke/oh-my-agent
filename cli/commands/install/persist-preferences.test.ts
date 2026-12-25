import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parse } from "yaml";

const { log } = vi.hoisted(() => ({
  log: { info: vi.fn(), warn: vi.fn(), success: vi.fn(), error: vi.fn() },
}));
vi.mock("@clack/prompts", () => ({ log }));

const { persistInstallPreferences } = await import("./persist-preferences.js");
const { getExistingInstallPreset } = await import(
  "../../platform/install-preset-store.js"
);
const { readVendorsFromConfig } = await import(
  "../../platform/skills-installer.js"
);

describe("persistInstallPreferences", () => {
  let root: string;
  let agents: string;
  const choices = {
    language: "ko",
    modelPreset: "claude",
    vendors: ["codex" as const, "claude" as const],
    devToolsBrowsers: [],
    providers: {
      providers: {
        web: "native",
        code_intelligence: "gortex" as const,
        semantic_memory: "agentmemory" as const,
      },
    },
  };

  beforeEach(() => {
    vi.clearAllMocks();
    root = mkdtempSync(join(tmpdir(), "oma-persist-prefs-"));
    agents = join(root, ".agents");
    mkdirSync(agents, { recursive: true });
    vi.stubEnv("OMA_HOME", join(root, "global-home"));
    vi.stubEnv("OMA_MODEL_PRESET", undefined);
  });

  afterEach(() => {
    rmSync(root, { recursive: true, force: true });
    vi.unstubAllEnvs();
  });

  it("patches the shared YAML and leaves the private overlay to the user", () => {
    writeFileSync(
      join(agents, "oma-config.yaml"),
      "language: en\nmodel_preset: auto\ntimezone: UTC\n",
    );

    persistInstallPreferences(root, choices);

    const saved = parse(readFileSync(join(agents, "oma-config.yaml"), "utf8"));
    expect(saved).toMatchObject({
      language: "ko",
      model_preset: "claude",
      timezone: "UTC",
    });
    expect(readVendorsFromConfig(root)).toEqual(["codex", "claude"]);
    // Vendors are not a user-owned key the patch must preserve: they were
    // chosen in this run, so they land in the shared file.
    expect(saved.vendors).toEqual(["codex", "claude"]);
    expect(log.warn).not.toHaveBeenCalled();
  });

  it("creates the shared config when the project has none", () => {
    persistInstallPreferences(root, choices);

    const saved = parse(readFileSync(join(agents, "oma-config.yaml"), "utf8"));
    expect(saved).toMatchObject({
      language: "ko",
      model_preset: "claude",
      vendors: ["codex", "claude"],
    });
  });

  it("persists the install preset for a later `oma update` re-apply", () => {
    writeFileSync(
      join(agents, "oma-config.yaml"),
      "language: en\nmodel_preset: auto\ntimezone: UTC\n",
    );

    persistInstallPreferences(root, { ...choices, installPreset: "engineer" });

    const saved = parse(readFileSync(join(agents, "oma-config.yaml"), "utf8"));
    expect(saved).toMatchObject({
      language: "ko",
      model_preset: "claude",
      timezone: "UTC",
      preset: "engineer",
    });
    expect(getExistingInstallPreset(root)).toBe("engineer");
  });

  it("leaves the preset key absent for an install without a bundle", () => {
    writeFileSync(
      join(agents, "oma-config.yaml"),
      "language: en\nmodel_preset: auto\n",
    );

    persistInstallPreferences(root, choices);

    const saved = parse(readFileSync(join(agents, "oma-config.yaml"), "utf8"));
    expect(saved).not.toHaveProperty("preset");
    expect(getExistingInstallPreset(root)).toBeNull();
  });

  it("saves the provider choices from the install", () => {
    writeFileSync(
      join(agents, "oma-config.yaml"),
      "providers:\n  code_intelligence: serena\n",
    );

    persistInstallPreferences(root, {
      ...choices,
      providers: {
        providers: {
          web: "native",
          code_intelligence: "oma-code",
          semantic_memory: "agentmemory",
        },
      },
    });

    const saved = parse(readFileSync(join(agents, "oma-config.yaml"), "utf8"));
    expect(saved.providers).toEqual({
      web: "native",
      code_intelligence: "oma-code",
      semantic_memory: "agentmemory",
    });
  });
});
