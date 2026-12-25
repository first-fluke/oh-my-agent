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
import { afterEach, describe, expect, it } from "vitest";
import type { RetroSnapshot } from "./analysis.js";
import { loadPreviousSnapshot, saveSnapshot } from "./persistence.js";

function makeSnapshot(): RetroSnapshot {
  return {
    date: "2026-04-14T10:00:00.000Z",
    window: "7d",
    metrics: {
      commits: 1,
      contributors: 1,
      insertions: 1,
      deletions: 0,
      netLoc: 1,
      testLoc: 0,
      testRatio: 0,
      activeDays: 1,
      sessions: 1,
      deepSessions: 0,
      avgSessionMinutes: 5,
      locPerSessionHour: 10,
      peakHour: 9,
      focusScore: 100,
      focusArea: "cli",
      streakDays: 1,
      aiAssistedCommits: 0,
    },
    authors: {},
    commitTypes: {},
    hotspots: [],
  };
}

describe("retro/persistence.ts", () => {
  const tempRoots: string[] = [];

  afterEach(() => {
    for (const root of tempRoots) {
      rmSync(root, { recursive: true, force: true });
    }
    tempRoots.length = 0;
  });

  function tempRoot(): string {
    const root = mkdtempSync(join(tmpdir(), "oma-retro-"));
    tempRoots.push(root);
    return root;
  }

  it("saves a snapshot with the other records of OMA", () => {
    const root = tempRoot();

    const filepath = saveSnapshot(root, makeSnapshot());

    expect(filepath).toBe(
      join(root, ".agents", "state", "retrospectives", "2026-04-14-1.json"),
    );
    expect(readFileSync(filepath, "utf-8")).toContain('"window": "7d"');
  });

  it("gives a new project no .serena folder", () => {
    const root = tempRoot();

    saveSnapshot(root, makeSnapshot());

    expect(existsSync(join(root, ".serena"))).toBe(false);
  });

  it("loads latest saved snapshot", () => {
    const root = tempRoot();

    saveSnapshot(root, makeSnapshot());

    const loaded = loadPreviousSnapshot(root);
    expect(loaded?.metrics.commits).toBe(1);
    expect(loaded?.window).toBe("7d");
  });

  it("compares with the tenth snapshot of a day, not the ninth", () => {
    const root = tempRoot();
    const dir = join(root, ".agents", "state", "retrospectives");
    mkdirSync(dir, { recursive: true });
    for (const n of [1, 9, 10])
      writeFileSync(
        join(dir, `2026-04-14-${n}.json`),
        JSON.stringify({ metrics: { commits: n } }),
      );
    expect(loadPreviousSnapshot(root)?.metrics.commits).toBe(10);
  });

  it("reads the newest snapshot of the older folder when the new one is empty", () => {
    const root = tempRoot();
    const dir = join(root, ".serena", "retrospectives");
    mkdirSync(dir, { recursive: true });
    writeFileSync(
      join(dir, "2026-04-13-1.json"),
      JSON.stringify({ metrics: { commits: 5 } }),
    );

    expect(loadPreviousSnapshot(root)?.metrics.commits).toBe(5);
  });

  it("prefers the new folder once it has a snapshot", () => {
    const root = tempRoot();
    const legacyDir = join(root, ".serena", "retrospectives");
    mkdirSync(legacyDir, { recursive: true });
    writeFileSync(
      join(legacyDir, "2026-04-13-1.json"),
      JSON.stringify({ metrics: { commits: 5 } }),
    );

    saveSnapshot(root, makeSnapshot());

    expect(loadPreviousSnapshot(root)?.metrics.commits).toBe(1);
    // The older folder stays as it is.
    expect(existsSync(join(legacyDir, "2026-04-13-1.json"))).toBe(true);
  });
});
