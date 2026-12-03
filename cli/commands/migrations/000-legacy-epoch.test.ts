import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { migrateLegacyEpoch } from "./000-legacy-epoch.js";

const tempRoots: string[] = [];

function makeRoot(): string {
  const root = mkdtempSync(join(tmpdir(), "oma-migrate-000-"));
  tempRoots.push(root);
  return root;
}

afterEach(() => {
  vi.unstubAllEnvs();
  for (const root of tempRoots.splice(0)) {
    rmSync(root, { recursive: true, force: true });
  }
});

describe("migrateLegacyEpoch (000)", () => {
  it("is a fast no-op on a clean or modern project directory", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);

    expect(migrateLegacyEpoch.up(root)).toEqual([]);

    mkdirSync(join(root, ".agents", "state", "memories"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: auto\n",
      "utf-8",
    );

    expect(migrateLegacyEpoch.up(root)).toEqual([]);
  });

  it("renames .agent/ to .agents/ when .agents/ does not exist", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, ".agent", "skills"), { recursive: true });
    writeFileSync(join(root, ".agent", "oma-config.yaml"), "language: en\n");

    const actions = migrateLegacyEpoch.up(root);

    expect(actions).toContain(".agent/ → .agents/ (renamed)");
    expect(existsSync(join(root, ".agent"))).toBe(false);
    expect(existsSync(join(root, ".agents", "oma-config.yaml"))).toBe(true);
    // Idempotent on second run
    expect(migrateLegacyEpoch.up(root)).toEqual([]);
  });

  it("migrates .agents/config/user-preferences.yaml with the exact action string", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, ".agents", "config"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: claude\n",
    );
    writeFileSync(
      join(root, ".agents", "config", "user-preferences.yaml"),
      "language: ko\n",
    );

    const actions = migrateLegacyEpoch.up(root);

    expect(actions).toContain(
      ".agents/config/user-preferences.yaml → .agents/oma-config.yaml",
    );
    expect(existsSync(join(root, ".agents", "config"))).toBe(false);
    const finalConfig = readFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "utf-8",
    );
    expect(finalConfig).toContain("language: ko");
    expect(finalConfig).toMatch(/model_preset:\s*auto/);
  });

  it("normalizes legacy *-only preset keys while preserving comments", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      "# header\nmodel_preset: claude-only # pinned\nlanguage: en\n",
    );

    const actions = migrateLegacyEpoch.up(root);

    expect(actions).toEqual([
      '.agents/oma-config.yaml: model_preset "claude-only" → "claude"',
    ]);
    expect(
      readFileSync(join(root, ".agents", "oma-config.yaml"), "utf-8"),
    ).toBe("# header\nmodel_preset: claude # pinned\nlanguage: en\n");
    expect(migrateLegacyEpoch.up(root)).toEqual([]);
  });

  it.each([
    ["codex-only", "codex"],
    ["qwen-only", "qwen"],
    ["cursor-only", "cursor"],
    ["gemini-only", "antigravity"],
  ])("normalizes %s to %s", (legacyKey, canonical) => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, ".agents"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "oma-config.yaml"),
      `model_preset: ${legacyKey}\n`,
    );

    const actions = migrateLegacyEpoch.up(root);

    expect(actions).toEqual([
      `.agents/oma-config.yaml: model_preset "${legacyKey}" → "${canonical}"`,
    ]);
    expect(
      readFileSync(join(root, ".agents", "oma-config.yaml"), "utf-8"),
    ).toBe(`model_preset: ${canonical}\n`);
  });

  it("moves .agents/memories/ to .agents/state/memories/", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, ".agents", "memories"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "memories", "session-note.md"),
      "saved note\n",
    );

    const actions = migrateLegacyEpoch.up(root);

    expect(actions).toContain(".agents/memories → .agents/state/memories");
    expect(existsSync(join(root, ".agents", "memories"))).toBe(false);
    expect(
      readFileSync(
        join(root, ".agents", "state", "memories", "session-note.md"),
        "utf-8",
      ),
    ).toBe("saved note\n");
    expect(migrateLegacyEpoch.up(root)).toEqual([]);
  });

  it("removes unintended .agents/eval/ in user projects", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, ".agents", "eval", "oma-docs"), { recursive: true });
    writeFileSync(
      join(root, ".agents", "eval", "oma-docs", "fixture.yaml"),
      "id: fixture\n",
    );

    const actions = migrateLegacyEpoch.up(root);

    expect(actions).toEqual(["removed unintended .agents/eval artifacts"]);
    expect(existsSync(join(root, ".agents", "eval"))).toBe(false);
    expect(migrateLegacyEpoch.up(root)).toEqual([]);
  });

  it("NEVER deletes .agents/eval/ inside the oh-my-agent source repository", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    writeFileSync(
      join(root, "package.json"),
      JSON.stringify({ name: "oh-my-agent-workspace" }),
    );
    const fixture = join(root, ".agents", "eval", "oma-docs", "fixture.yaml");
    mkdirSync(join(root, ".agents", "eval", "oma-docs"), { recursive: true });
    writeFileSync(fixture, "id: fixture\n");

    const actions = migrateLegacyEpoch.up(root);

    expect(actions).toEqual([]);
    expect(existsSync(fixture)).toBe(true);
  });

  it("also protects .agents/eval/ when cli/package.json identifies oh-my-agent", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, "cli"), { recursive: true });
    writeFileSync(
      join(root, "cli", "package.json"),
      JSON.stringify({ name: "oh-my-agent" }),
    );
    const fixture = join(root, ".agents", "eval", "task.yaml");
    mkdirSync(join(root, ".agents", "eval"), { recursive: true });
    writeFileSync(fixture, "id: task\n");

    expect(migrateLegacyEpoch.up(root)).toEqual([]);
    expect(existsSync(fixture)).toBe(true);
  });

  it("strips legacy OMA block from global ~/.claude/CLAUDE.md when claude is allowed", () => {
    const root = makeRoot();
    vi.stubEnv("HOME", root);
    mkdirSync(join(root, ".claude"), { recursive: true });
    writeFileSync(
      join(root, ".claude", "CLAUDE.md"),
      "# Notes\n<!-- OMA:START -->\noma\n<!-- OMA:END -->\n",
    );

    // Skipped when claude is excluded from vendor scope
    expect(migrateLegacyEpoch.up(root, { vendors: ["codex"] })).toEqual([]);
    expect(readFileSync(join(root, ".claude", "CLAUDE.md"), "utf-8")).toContain(
      "OMA:START",
    );

    // Cleaned when unrestricted or claude selected
    const actions = migrateLegacyEpoch.up(root);
    expect(actions.some((a) => a.includes("CLAUDE.md"))).toBe(true);
    const updated = readFileSync(join(root, ".claude", "CLAUDE.md"), "utf-8");
    expect(updated).toContain("# Notes");
    expect(updated).not.toContain("OMA:START");
  });
});
