import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  type Migration,
  REGISTERED_MIGRATIONS,
  runMigrationsWithStatus,
} from "./index.js";

describe("runMigrationsWithStatus — isolation", () => {
  let cwd: string;

  beforeEach(() => {
    cwd = mkdtempSync(join(tmpdir(), "oma-migrations-"));
  });

  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(cwd, { recursive: true, force: true });
  });

  it("runs the remaining migrations after one throws and reports the failure", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const seen: string[] = [];
    const registry: Migration[] = [
      {
        name: "100-throws",
        up() {
          seen.push("100");
          throw new Error("cannot parse settings");
        },
      },
      {
        name: "101-ok",
        up() {
          seen.push("101");
          return ["did 101"];
        },
      },
    ];

    const status = runMigrationsWithStatus(cwd, undefined, registry);

    expect(seen).toEqual(["100", "101"]);
    expect(status.actions).toEqual(["did 101"]);
    expect(status.failures).toEqual([
      { name: "100-throws", error: "cannot parse settings" },
    ]);
    // A failed migration may have written part of its change.
    expect(status.requiresReconcile).toBe(true);
    expect(String(warn.mock.calls[0]?.[0])).toContain("100-throws");
  });

  it("keeps requiresReconcile false for a failing state-only migration", () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const status = runMigrationsWithStatus(cwd, undefined, [
      {
        name: "102-state-only",
        requiresReconcile: false,
        up() {
          throw new Error("boom");
        },
      },
    ]);
    expect(status.requiresReconcile).toBe(false);
    expect(status.failures).toHaveLength(1);
  });

  it("reports deferred work alongside completed migration actions", () => {
    const status = runMigrationsWithStatus(cwd, undefined, [
      {
        name: "103-partial",
        up(_cwd, ctx) {
          ctx?.reportDeferred?.("local file could not be converted");
          return ["converted shared file"];
        },
      },
    ]);

    expect(status.actions).toEqual(["converted shared file"]);
    expect(status.deferred).toEqual([
      { name: "103-partial", error: "local file could not be converted" },
    ]);
    expect(status.failures).toEqual([]);
    expect(status.requiresReconcile).toBe(true);
  });
});

describe("REGISTERED_MIGRATIONS — structural invariants", () => {
  const migrationsDir = dirname(fileURLToPath(import.meta.url));
  const numberedFiles = readdirSync(migrationsDir)
    .filter((file) => /^\d{3}-.*\.ts$/.test(file) && !file.endsWith(".test.ts"))
    .sort();

  it("registers every numbered migration file in strictly ascending order with matching names", () => {
    const fileStems = numberedFiles.map((file) => file.replace(/\.ts$/, ""));
    const registeredNames = REGISTERED_MIGRATIONS.map((m) => m.name);

    expect(registeredNames).toEqual(fileStems);

    let previous = -1;
    for (const name of registeredNames) {
      expect(name).toMatch(/^\d{3}-[a-z0-9-]+$/);
      const numeric = Number(name.slice(0, 3));
      expect(numeric).toBeGreaterThan(previous);
      previous = numeric;
    }
  });

  it("gates vendor-owned path references behind allowsVendor()", () => {
    const vendorPathPattern =
      /["'`][^"'`]*?(?:\.(?:codex|qwen|cursor|claude|kiro|opencode|grok|kimi|zcode|mcp\.json|claude\.json)(?:[/"'`]|$)|\.pi\/)/;

    // Deliberately ungated, each with the reason the gate would be wrong.
    const ungated = new Map([
      [
        "040-remove-alias-workflows.ts",
        "deletes only wrappers oma generated for a workflow that no longer exists; the link step never prunes a deselected vendor, so gating would leave them forever",
      ],
    ]);

    const vendorPathMigrations = numberedFiles
      .filter((file) => !ungated.has(file))
      .map((file) => ({
        file,
        source: readFileSync(join(migrationsDir, file), "utf-8"),
      }))
      .filter(({ source }) => vendorPathPattern.test(source));
    expect(vendorPathMigrations.length).toBeGreaterThan(0);
    const ungatedReferences = vendorPathMigrations
      .filter(({ source }) => !/\ballowsVendor\s*\(/.test(source))
      .map(({ file }) => file);
    expect(
      ungatedReferences,
      "migrations that reference a vendor-owned path without gating via allowsVendor()",
    ).toEqual([]);
  });

  it("is idempotent and error-free on a clean empty directory", () => {
    const emptyDir = mkdtempSync(join(tmpdir(), "oma-migrations-clean-"));
    try {
      const first = runMigrationsWithStatus(emptyDir);
      const second = runMigrationsWithStatus(emptyDir);
      expect(first.failures).toEqual([]);
      expect(second.failures).toEqual([]);
      expect(second.actions).toEqual([]);
    } finally {
      rmSync(emptyDir, { recursive: true, force: true });
    }
  });

  it("never modifies vendor-owned config files when vendors selection is empty", () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-migrations-gate-"));
    try {
      const fixtures: Record<string, string> = {
        ".codex/config.toml":
          '[mcp_servers.serena]\ncommand = "serena"\nargs = ["start-mcp-server"]\n',
        ".qwen/settings.json": JSON.stringify(
          { mcpServers: { serena: { command: "serena" } } },
          null,
          2,
        ),
        ".mcp.json": JSON.stringify(
          { mcpServers: { serena: { command: "serena" } } },
          null,
          2,
        ),
        ".cursor/mcp.json": JSON.stringify(
          { mcpServers: { serena: { command: "serena" } } },
          null,
          2,
        ),
      };
      for (const [rel, content] of Object.entries(fixtures)) {
        const full = join(dir, rel);
        mkdirSync(dirname(full), { recursive: true });
        writeFileSync(full, content, "utf-8");
      }

      const status = runMigrationsWithStatus(dir, { vendors: [] });
      expect(status.failures).toEqual([]);

      for (const [rel, expected] of Object.entries(fixtures)) {
        expect(readFileSync(join(dir, rel), "utf-8")).toBe(expected);
      }
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it("does not fail unhandled when vendor config files contain malformed content", () => {
    const dir = mkdtempSync(join(tmpdir(), "oma-migrations-malformed-"));
    try {
      const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
      const badFiles: Record<string, string> = {
        ".codex/config.toml": "[[[broken toml ===\n",
        ".qwen/settings.json": "{not valid json",
        ".mcp.json": "{not valid json",
      };
      for (const [rel, content] of Object.entries(badFiles)) {
        const full = join(dir, rel);
        mkdirSync(dirname(full), { recursive: true });
        writeFileSync(full, content, "utf-8");
      }

      const status = runMigrationsWithStatus(dir, {
        vendors: ["codex", "qwen", "claude"],
      });
      expect(status.failures).toEqual([]);
      warn.mockRestore();
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
