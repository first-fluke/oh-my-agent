import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { parse } from "yaml";
import { migrateRemoveCueConfig } from "./039-remove-cue-config.js";

const { spawnSync } = vi.hoisted(() => ({ spawnSync: vi.fn() }));
vi.mock("node:child_process", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:child_process")>()),
  spawnSync,
}));

let root: string;
let agents: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-migrate-039-"));
  agents = join(root, ".agents");
  mkdirSync(agents);
  vi.stubEnv("OMA_HOME", join(root, "global"));
  spawnSync.mockReset();
});

afterEach(() => {
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(root, { force: true, recursive: true });
});

it("backs up an installer-patched template and keeps its preferences without cue", () => {
  const template = readFileSync(
    new URL("./__fixtures__/oma-config.b5a5598a.cue", import.meta.url),
    "utf-8",
  ).replace(/^(\tlanguage:\s*)"en"$/m, '$1"ko"');
  const legacy = join(agents, "oma-config.cue");
  writeFileSync(legacy, template);

  expect(migrateRemoveCueConfig.up(root)).toHaveLength(1);
  expect(spawnSync).not.toHaveBeenCalled();
  expect(existsSync(legacy)).toBe(false);
  const backups = join(agents, "backup", "remove-cue-config");
  const [backup] = readdirSync(backups);
  expect(
    readFileSync(join(backups, backup ?? "", "oma-config.cue"), "utf-8"),
  ).toBe(template);
  expect(
    parse(readFileSync(join(agents, "oma-config.yaml"), "utf-8")),
  ).toMatchObject({ language: "ko" });
  expect(migrateRemoveCueConfig.up(root)).toEqual([]);
});

it("merges an edited local file while retaining unrelated YAML and comments", () => {
  const legacy = join(agents, "oma-config.local.cue");
  const yaml = join(agents, "oma-config.local.yaml");
  writeFileSync(legacy, 'providers: free: default_model: "new"\n');
  writeFileSync(
    yaml,
    "# private override\nproviders:\n  free:\n    base_url: https://example.test\n    default_model: old\n",
  );
  spawnSync.mockReturnValue({
    status: 0,
    stdout: JSON.stringify({ providers: { free: { default_model: "new" } } }),
  });

  expect(migrateRemoveCueConfig.up(root)).toHaveLength(1);
  const merged = readFileSync(yaml, "utf-8");
  expect(merged).toContain("# private override");
  expect(parse(merged)).toEqual({
    providers: {
      free: { base_url: "https://example.test", default_model: "new" },
    },
  });
  expect(existsSync(legacy)).toBe(false);
});

it("keeps unchanged alias values when CUE changes the anchored mapping", () => {
  const legacy = join(agents, "oma-config.cue");
  const yaml = join(agents, "oma-config.yaml");
  writeFileSync(legacy, 'agents: default: cli: "claude"\n');
  writeFileSync(
    yaml,
    [
      "# Agent defaults",
      "agents:",
      "  default: &default",
      "    cli: codex",
      "  backend-engineer: *default",
      "  frontend-engineer: &frontend",
      "    cli: qwen",
      "  qa-reviewer: *frontend",
      "",
    ].join("\n"),
  );
  spawnSync.mockReturnValue({
    status: 0,
    stdout: JSON.stringify({ agents: { default: { cli: "claude" } } }),
  });

  expect(migrateRemoveCueConfig.up(root)).toHaveLength(1);
  const merged = readFileSync(yaml, "utf-8");
  expect(parse(merged)).toEqual({
    agents: {
      default: { cli: "claude" },
      "backend-engineer": { cli: "codex" },
      "frontend-engineer": { cli: "qwen" },
      "qa-reviewer": { cli: "qwen" },
    },
  });
  expect(merged).toContain("# Agent defaults");
  expect(merged).toContain("qa-reviewer: *frontend");
  expect(existsSync(legacy)).toBe(false);
});

it("preserves both inputs when CUE evaluation fails or the YAML is invalid", () => {
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
  const legacy = join(agents, "oma-config.cue");
  const yaml = join(agents, "oma-config.yaml");
  writeFileSync(legacy, 'language: "ko"\n');
  writeFileSync(yaml, "language: en\n");
  spawnSync.mockReturnValue({
    status: null,
    error: Object.assign(new Error("missing"), { code: "ENOENT" }),
  });

  expect(migrateRemoveCueConfig.up(root)).toEqual([]);
  expect(warn).toHaveBeenCalledWith(
    expect.stringContaining("cue is unavailable"),
  );
  expect(readFileSync(yaml, "utf-8")).toBe("language: en\n");
  expect(readFileSync(legacy, "utf-8")).toBe('language: "ko"\n');

  writeFileSync(yaml, "language: [\n");
  spawnSync.mockClear();
  expect(migrateRemoveCueConfig.up(root)).toEqual([]);
  expect(spawnSync).not.toHaveBeenCalled();
  expect(readFileSync(yaml, "utf-8")).toBe("language: [\n");
  expect(readFileSync(legacy, "utf-8")).toBe('language: "ko"\n');
});

it("reports pending local conversion while completing the shared conversion", () => {
  const shared = join(agents, "oma-config.cue");
  const local = join(agents, "oma-config.local.cue");
  writeFileSync(shared, 'language: "ko"\n');
  writeFileSync(local, 'model_preset: "auto"\n');
  spawnSync
    .mockReturnValueOnce({
      status: 0,
      stdout: JSON.stringify({ language: "ko" }),
    })
    .mockReturnValueOnce({
      status: null,
      error: Object.assign(new Error("missing"), { code: "ENOENT" }),
    });
  const reportDeferred = vi.fn();
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});

  const actions = migrateRemoveCueConfig.up(root, {
    vendors: [],
    reportDeferred,
  });

  expect(actions).toHaveLength(1);
  expect(reportDeferred).toHaveBeenCalledExactlyOnceWith(
    expect.stringContaining(`Kept ${local}. cue is unavailable.`),
  );
  expect(warn).not.toHaveBeenCalled();
  expect(existsSync(shared)).toBe(false);
  expect(readFileSync(local, "utf-8")).toBe('model_preset: "auto"\n');
});
