import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { acquireOwnedDirectoryLock } from "../utils/owned-directory-lock.js";
import { migrateGlobalServices } from "./global-home-service-migration.js";

let home: string;
let destination: string;
function file(path: string, content: string) {
  mkdirSync(join(path, ".."), { recursive: true });
  writeFileSync(path, content);
}
function migrate(
  extra: Partial<Parameters<typeof migrateGlobalServices>[0]> = {},
) {
  return migrateGlobalServices({
    homeDir: home,
    destinationHome: destination,
    isProcessAlive: () => false,
    listProcesses: () => "",
    ...extra,
  });
}
beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "oma-service-migrate-"));
  destination = join(home, ".oma");
});
afterEach(() => rmSync(home, { recursive: true, force: true }));

describe("global service migration", () => {
  it("defers a vault merge held by a normal writer and retries without dropping existing keys", async () => {
    file(
      join(home, ".config/oma/vault-index.json"),
      JSON.stringify({
        version: 1,
        entries: [{ name: "old", createdAt: "old" }],
      }),
    );
    const target = join(destination, "state/vault-index.json");
    file(
      target,
      JSON.stringify({
        version: 1,
        entries: [{ name: "current", createdAt: "new" }],
      }),
    );
    const lock = acquireOwnedDirectoryLock(`${target}.lock`);
    expect(lock.ok).toBe(true);
    if (!lock.ok) return;
    try {
      expect((await migrate()).deferred.join(" ")).toContain(
        "Vault index is being updated",
      );
      expect(
        JSON.parse(readFileSync(target, "utf8")).entries.map(
          (entry: { name: string }) => entry.name,
        ),
      ).toEqual(["current"]);
    } finally {
      lock.release();
    }
    expect((await migrate()).conflicts).toEqual([]);
    expect(
      JSON.parse(readFileSync(target, "utf8")).entries.map(
        (entry: { name: string }) => entry.name,
      ),
    ).toEqual(["current", "old"]);
  });

  // File symlinks need elevated privileges on Windows.
  it("does not trust a symlink receipt or copy from a symlink legacy config root", {
    skip: process.platform === "win32",
  }, async () => {
    file(join(home, ".agents/backup/a"), "old");
    const outside = join(home, "receipt.json");
    file(
      outside,
      JSON.stringify({
        version: 1,
        sourceHome: home,
        destinationHome: destination,
        area: "backup",
      }),
    );
    const hash = createHash("sha256").update(home).digest("hex").slice(0, 16);
    const receipt = join(
      destination,
      "state/migrations",
      `services-${hash}-backup.json`,
    );
    mkdirSync(join(receipt, ".."), { recursive: true });
    symlinkSync(outside, receipt);
    expect((await migrate()).copied).toContain(join(destination, "backup/a"));
    expect(readFileSync(outside, "utf8")).not.toContain("completedAt");
    file(join(home, "external/vault-index.json"), '{"version":1,"entries":[]}');
    mkdirSync(join(home, ".config"), { recursive: true });
    symlinkSync(join(home, "external"), join(home, ".config/oma"));
    expect((await migrate()).conflicts.join(" ")).toContain(
      "Unsafe legacy source root",
    );
    expect(existsSync(join(destination, "state/vault-index.json"))).toBe(false);
  });

  it.each([".agents/schedule", ".config/oma", ".agents/backup/nested"])(
    "rejects a destination overlapping legacy %s before writing",
    async (relative) => {
      file(join(home, ".agents/backup/original"), "keep");
      const target = join(home, relative);
      const result = await migrate({ destinationHome: target });
      expect(result.conflicts.join(" ")).toContain("overlap");
      expect(existsSync(join(target, "state/migrations"))).toBe(false);
      expect(readFileSync(join(home, ".agents/backup/original"), "utf8")).toBe(
        "keep",
      );
    },
  );

  async function migrateServiceState() {
    const vault = join(home, ".config/oma/vault-index.json");
    const env = join(home, ".agents/schedule/env/sch_one");
    const backup = join(home, ".agents/backup/safe-write/settings.original");
    file(
      vault,
      JSON.stringify({
        version: 1,
        entries: [{ name: "openai", createdAt: "old" }],
      }),
    );
    file(
      join(home, ".agents/schedule/schedules.json"),
      '{"version":1,"jobs":[]}',
    );
    file(env, '{"TOKEN":"secret"}');
    file(backup, "original");
    const result = await migrate();
    return { vault, env, backup, result };
  }

  it("copies service state and secret env, preserving originals", async () => {
    const { vault, env, backup, result } = await migrateServiceState();
    expect(result.conflicts).toEqual([]);
    expect(result.deferred).toEqual([]);
    expect(result.copied).toHaveLength(4);
    expect(readFileSync(vault, "utf8")).toContain('"name":"openai"');
    expect(readFileSync(backup, "utf8")).toBe("original");
    expect(
      readFileSync(join(destination, "schedule/env/sch_one"), "utf8"),
    ).toBe(readFileSync(env, "utf8"));
  });

  // Windows does not store POSIX mode bits.
  it("copies the secret env and vault index with private permissions", {
    skip: process.platform === "win32",
  }, async () => {
    await migrateServiceState();
    expect(
      statSync(join(destination, "schedule/env/sch_one")).mode & 0o777,
    ).toBe(0o600);
    expect(statSync(join(destination, "schedule/env")).mode & 0o777).toBe(
      0o700,
    );
    expect(
      statSync(join(destination, "state/vault-index.json")).mode & 0o777,
    ).toBe(0o600);
  });

  it("does not overwrite conflicts and can retry after destination reconciliation", async () => {
    file(join(home, ".agents/backup/a"), "old");
    file(join(destination, "backup/a"), "new");
    expect((await migrate()).conflicts).toHaveLength(1);
    expect(readFileSync(join(destination, "backup/a"), "utf8")).toBe("new");
    file(join(destination, "backup/a"), "old");
    expect((await migrate()).conflicts).toEqual([]);
    file(join(destination, "backup/a"), "edited after migration");
    expect(await migrate()).toEqual({
      copied: [],
      conflicts: [],
      deferred: [],
    });
    expect(readFileSync(join(destination, "backup/a"), "utf8")).toBe(
      "edited after migration",
    );
  });

  it("merges vault keys without replacing existing key metadata", async () => {
    file(
      join(home, ".config/oma/vault-index.json"),
      JSON.stringify({
        version: 1,
        entries: [
          { name: "same", createdAt: "old" },
          { name: "added", createdAt: "old" },
        ],
      }),
    );
    const target = join(destination, "state/vault-index.json");
    file(
      target,
      JSON.stringify({
        version: 1,
        entries: [{ name: "same", createdAt: "new" }],
      }),
    );
    expect((await migrate()).conflicts).toEqual([]);
    expect(JSON.parse(readFileSync(target, "utf8")).entries).toEqual([
      { name: "same", createdAt: "new" },
      { name: "added", createdAt: "old" },
    ]);
    expect((await migrate()).copied).toEqual([]);
  });

  it("merges distinct schedule jobs and identical jobs despite JSON formatting, preserving originals", async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    const shared = { id: "sch_same", prompt: "same", lastFiredAt: null };
    const incoming = {
      version: 1,
      jobs: [shared, { id: "sch_old", prompt: "old" }],
    };
    file(source, JSON.stringify(incoming));
    file(
      target,
      JSON.stringify({
        jobs: [
          { lastFiredAt: null, prompt: "same", id: "sch_same" },
          { id: "sch_new", prompt: "new" },
        ],
        version: 1,
      }),
    );
    const result = await migrate();
    expect(result.conflicts).toEqual([]);
    expect(result.deferred).toEqual([]);
    expect(result.copied).toContain(target);
    expect(JSON.parse(readFileSync(target, "utf8")).jobs).toEqual([
      shared,
      { id: "sch_new", prompt: "new" },
      { id: "sch_old", prompt: "old" },
    ]);
    expect(readFileSync(source, "utf8")).toBe(JSON.stringify(incoming));
    expect((await migrate()).copied).toEqual([]);
    file(target, JSON.stringify({ version: 1, jobs: [] }));
    expect((await migrate()).conflicts).toEqual([]);
    expect(JSON.parse(readFileSync(target, "utf8")).jobs).toEqual([]);
  });

  // Windows does not store POSIX mode bits.
  it("writes a merged schedule manifest privately", {
    skip: process.platform === "win32",
  }, async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    file(
      source,
      JSON.stringify({
        version: 1,
        jobs: [{ id: "sch_old", prompt: "old" }],
      }),
    );
    file(target, JSON.stringify({ version: 1, jobs: [] }));
    expect((await migrate()).conflicts).toEqual([]);
    expect(statSync(target).mode & 0o777).toBe(0o600);
  });

  it("does not overwrite different schedule jobs with the same ID and retries after reconciliation", async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    const original = JSON.stringify({
      version: 1,
      jobs: [{ id: "sch_same", prompt: "new" }],
    });
    file(
      source,
      JSON.stringify({
        version: 1,
        jobs: [{ id: "sch_same", prompt: "old" }],
      }),
    );
    file(target, original);
    expect((await migrate()).conflicts.join(" ")).toContain(
      "Differing schedule job sch_same",
    );
    expect(readFileSync(target, "utf8")).toBe(original);
    expect((await migrate()).conflicts.join(" ")).toContain(
      "Differing schedule job sch_same",
    );
    file(source, original);
    expect((await migrate()).conflicts).toEqual([]);
  });

  it("defers a schedule merge while the canonical manifest writer owns its lock", async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    file(source, '{"version":1,"jobs":[{"id":"sch_old"}]}');
    file(target, '{"version":1,"jobs":[{"id":"sch_new"}]}');
    const lock = acquireOwnedDirectoryLock(
      join(destination, "schedule/manifest.lock"),
    );
    expect(lock.ok).toBe(true);
    if (!lock.ok) return;
    try {
      expect((await migrate()).deferred.join(" ")).toContain(
        "Schedule manifest is being updated",
      );
      expect(JSON.parse(readFileSync(target, "utf8")).jobs).toEqual([
        { id: "sch_new" },
      ]);
    } finally {
      lock.release();
    }
    expect((await migrate()).conflicts).toEqual([]);
    expect(JSON.parse(readFileSync(target, "utf8")).jobs).toEqual([
      { id: "sch_new" },
      { id: "sch_old" },
    ]);
  });

  it("previews a schedule merge without changing either manifest", async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    file(source, '{"version":1,"jobs":[{"id":"sch_old"}]}');
    const original = '{"version":1,"jobs":[{"id":"sch_new"}]}';
    file(target, original);
    const result = await migrate({ dryRun: true });
    expect(result.conflicts).toEqual([]);
    expect(result.copied).toContain(target);
    expect(readFileSync(target, "utf8")).toBe(original);
    expect(existsSync(join(destination, "state/migrations"))).toBe(false);
  });

  it("migrates into an already initialized empty schedule manifest", async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    file(source, '{"version":1,"jobs":[{"id":"sch_old"}]}');
    file(target, '{"version":1,"jobs":[]}');
    expect((await migrate()).conflicts).toEqual([]);
    expect(JSON.parse(readFileSync(target, "utf8")).jobs).toEqual([
      { id: "sch_old" },
    ]);
  });

  it.each([
    { version: 2, jobs: [] },
    { version: 1, jobs: [null] },
    { version: 1, jobs: [{ prompt: "no ID" }] },
    { version: 1, jobs: [{ id: "same" }, { id: "same" }] },
  ])(
    "rejects malformed schedule manifests without replacing current jobs: %j",
    async (invalid) => {
      const source = join(home, ".agents/schedule/schedules.json");
      const target = join(destination, "schedule/schedules.json");
      const original = '{"version":1,"jobs":[{"id":"sch_new"}]}';
      file(source, JSON.stringify(invalid));
      file(target, original);
      expect((await migrate()).conflicts.join(" ")).toContain(
        "Invalid schedule manifest",
      );
      expect(readFileSync(target, "utf8")).toBe(original);
    },
  );

  it("preserves additional schedule metadata from both manifests", async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    file(
      source,
      JSON.stringify({ version: 1, jobs: [], sourceMetadata: "keep" }),
    );
    file(
      target,
      JSON.stringify({ version: 1, jobs: [], currentMetadata: "keep" }),
    );
    expect((await migrate()).conflicts).toEqual([]);
    expect(JSON.parse(readFileSync(target, "utf8"))).toEqual({
      version: 1,
      jobs: [],
      sourceMetadata: "keep",
      currentMetadata: "keep",
    });
  });

  it("does not choose between differing schedule metadata", async () => {
    const source = join(home, ".agents/schedule/schedules.json");
    const target = join(destination, "schedule/schedules.json");
    file(source, '{"version":1,"jobs":[],"metadata":"old"}');
    const original = '{"version":1,"jobs":[],"metadata":"new"}';
    file(target, original);
    expect((await migrate()).conflicts.join(" ")).toContain(
      "Differing schedule metadata metadata",
    );
    expect(readFileSync(target, "utf8")).toBe(original);
  });

  // File symlinks need elevated privileges on Windows.
  it("does not follow a legacy schedule manifest symlink outside the source root", {
    skip: process.platform === "win32",
  }, async () => {
    const outside = join(home, "outside-manifest.json");
    file(outside, '{"version":1,"jobs":[{"id":"sch_private"}]}');
    mkdirSync(join(home, ".agents/schedule"), { recursive: true });
    symlinkSync(outside, join(home, ".agents/schedule/schedules.json"));
    expect((await migrate()).conflicts.join(" ")).toContain(
      "Unsafe schedule manifest",
    );
    expect(existsSync(join(destination, "schedule/schedules.json"))).toBe(
      false,
    );
  });

  it("defers schedule files for legacy runners and active manifest owners", async () => {
    file(
      join(home, ".agents/schedule/schedules.json"),
      '{"version":1,"jobs":[]}',
    );
    let result = await migrate({
      listProcesses: () => "112 /usr/bin/bun /app/cli.ts schedule run sch_old",
    });
    expect(result.deferred.join(" ")).toContain("schedule runner");
    expect(existsSync(join(destination, "schedule/schedules.json"))).toBe(
      false,
    );
    file(
      join(home, ".agents/schedule/manifest.lock/owner-112"),
      JSON.stringify({ pid: 112, hostname: hostname() }),
    );
    result = await migrate({ isProcessAlive: (pid) => pid === 112 });
    expect(result.deferred.join(" ")).toContain("manifest lock");
    expect((await migrate()).deferred).toEqual([]);
    expect(existsSync(join(destination, "schedule/manifest.lock"))).toBe(false);
  });

  // File symlinks need elevated privileges on Windows.
  it("excludes source symlinks escaping the legacy root and unsafe destination symlinks", {
    skip: process.platform === "win32",
  }, async () => {
    file(join(home, "outside.txt"), "private");
    mkdirSync(join(home, ".agents/backup"), { recursive: true });
    symlinkSync(join(home, "outside.txt"), join(home, ".agents/backup/escape"));
    file(join(home, ".agents/backup/safe"), "copy");
    let result = await migrate();
    expect(result.conflicts.join(" ")).toContain("Escaping source symlink");
    expect(existsSync(join(destination, "backup/escape"))).toBe(false);
    expect(readFileSync(join(destination, "backup/safe"), "utf8")).toBe("copy");
    rmSync(join(home, ".agents/backup/escape"));
    file(join(home, ".agents/backup/another"), "copy");
    symlinkSync(join(home, "outside.txt"), join(destination, "backup/another"));
    result = await migrate();
    expect(result.conflicts.join(" ")).toContain("Unsafe destination");
    expect(readFileSync(join(home, "outside.txt"), "utf8")).toBe("private");
  });

  it("dry run reports copies without creating the destination or receipts", async () => {
    file(join(home, ".agents/schedule/env/sch_one"), "secret");
    expect((await migrate({ dryRun: true })).copied).toEqual([
      join(destination, "schedule/env/sch_one"),
    ]);
    expect(existsSync(destination)).toBe(false);
  });
});
