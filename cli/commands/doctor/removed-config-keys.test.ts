import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { resolveAgentPlanFromConfig } from "../../io/runtime-dispatch/resolve-plan.js";
import { loadConfigLayers } from "../../utils/config-layers.js";
import { collectRemovedConfigKeys } from "./removed-config-keys.js";

const roots: string[] = [];

afterEach(() => {
  for (const root of roots.splice(0))
    rmSync(root, { recursive: true, force: true });
});

/** A project plus an isolated OMA home so the developer's global config never leaks in. */
function setup(
  files: Record<string, string>,
  globalFiles: Record<string, string> = {},
): { root: string; env: NodeJS.ProcessEnv } {
  const base = mkdtempSync(join(tmpdir(), "oma-removed-keys-"));
  roots.push(base);
  const root = join(base, "project");
  const home = join(base, "oma-home");
  mkdirSync(join(root, ".agents"), { recursive: true });
  mkdirSync(join(home, ".agents"), { recursive: true });
  for (const [name, content] of Object.entries(files))
    writeFileSync(join(root, ".agents", name), content);
  for (const [name, content] of Object.entries(globalFiles))
    writeFileSync(join(home, ".agents", name), content);
  return { root, env: { OMA_HOME: home } };
}

const LEFTOVER_YAML = [
  "language: en",
  "model_preset: claude",
  "agents:",
  "  orchestrator:",
  "    model: openai/gpt-6.1-terra",
  "  backend:",
  "    model: openai/gpt-6.1-terra",
  "custom_presets:",
  "  my-team:",
  "    extends: claude",
  "    description: Team preset",
  "",
].join("\n");

describe("collectRemovedConfigKeys", () => {
  it("names each removed key still in the shared config and what to use instead", () => {
    const { root, env } = setup({ "oma-config.yaml": LEFTOVER_YAML });

    const notices = collectRemovedConfigKeys(root, { env });

    expect(notices.map((notice) => notice.key)).toEqual([
      "custom_presets",
      "agents.orchestrator",
    ]);
    for (const notice of notices) {
      expect(notice.file).toBe(join(root, ".agents", "oma-config.yaml"));
      expect(notice.message).toContain(`${notice.key} in oma-config.yaml`);
      expect(notice.message).toContain("no longer read");
      expect(notice.message).toContain("agents.<id>");
    }
  });

  it("reports the file that holds the key: local and global layers too", () => {
    const { root, env } = setup(
      {
        "oma-config.yaml": "language: en\nmodel_preset: auto\n",
        "oma-config.local.yaml":
          "agents:\n  orchestrator:\n    model: openai/gpt-6.1-terra\n",
      },
      { "oma-config.yaml": "custom_presets:\n  mine:\n    extends: codex\n" },
    );

    const notices = collectRemovedConfigKeys(root, { env });

    expect(
      notices.map((notice) => [notice.key, notice.file.replace(root, "")]),
    ).toEqual([
      ["custom_presets", expect.stringContaining("oma-home")],
      ["agents.orchestrator", join("/.agents", "oma-config.local.yaml")],
    ]);
  });

  it("warns that dispatch fails when model_preset still names a custom preset", () => {
    const { root, env } = setup({
      "oma-config.yaml": [
        "language: en",
        "model_preset: my-team",
        "custom_presets:",
        "  my-team:",
        "    extends: claude",
        "",
      ].join("\n"),
    });

    const [notice] = collectRemovedConfigKeys(root, { env });

    expect(notice?.key).toBe("custom_presets");
    expect(notice?.message).toContain("model_preset: my-team");
    expect(notice?.message).toContain("dispatch fails");
  });

  it("names the settings for Serena, also one with nothing under it", () => {
    const { root, env } = setup({
      "oma-config.yaml":
        "language: en\nserena:\n  mode: stdio\nserena_reaper:\n",
    });

    const notices = collectRemovedConfigKeys(root, { env });

    expect(notices.map((notice) => notice.message)).toEqual([
      expect.stringContaining("serena in oma-config.yaml is no longer read."),
      expect.stringContaining(
        "serena_reaper in oma-config.yaml is no longer read.",
      ),
    ]);
  });

  it("stays quiet for a config with no removed keys", () => {
    const { root, env } = setup({
      "oma-config.yaml":
        "language: en\nmodel_preset: codex\nagents:\n  backend:\n    model: openai/gpt-6.1-terra\n",
    });

    expect(collectRemovedConfigKeys(root, { env })).toEqual([]);
  });
});

describe("loadConfigLayers with removed keys", () => {
  // `oma update` never rewrites the user's file, so the loader is what keeps
  // a removed key from having any effect.
  it("drops the removed keys from the loaded config and keeps the rest", () => {
    const { root, env } = setup({ "oma-config.yaml": LEFTOVER_YAML });

    const { config } = loadConfigLayers(root, env);

    expect(config).not.toHaveProperty("custom_presets");
    expect(config.agents).toEqual({
      backend: { model: "openai/gpt-6.1-terra" },
    });
    expect(config.model_preset).toBe("claude");
  });

  it("resolves an agent named orchestrator like any unlisted role", () => {
    const { root, env } = setup({ "oma-config.yaml": LEFTOVER_YAML });
    const { config } = loadConfigLayers(root, env);

    // The leftover agents.orchestrator pin (a Codex model) is not applied.
    const plan = resolveAgentPlanFromConfig(
      "orchestrator",
      config,
      undefined,
      {},
    );

    expect(plan.cli).toBe("claude");
    expect(plan.cliModel).toBeUndefined();
  });
});
