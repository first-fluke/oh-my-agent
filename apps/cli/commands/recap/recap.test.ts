import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const tempHome = vi.hoisted(() => {
  // The parsers read these once on import; a developer may have them set.
  vi.stubEnv("CLAUDE_CONFIG_DIR", "");
  vi.stubEnv("CODEX_HOME", "");
  return `/tmp/oma-recap-home-${process.pid}-${Date.now()}`;
});

vi.mock("node:os", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:os")>()),
  homedir: () => tempHome,
}));

import { collectRecap } from "../recap/internal/index.js";

function writeHistory(folder: ".claude" | ".codex", lines: string[]): void {
  mkdirSync(join(tempHome, folder), { recursive: true });
  writeFileSync(join(tempHome, folder, "history.jsonl"), lines.join("\n"));
}

describe("collectRecap", () => {
  const NOW = 1776000000000; // fixed timestamp

  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(NOW);
    vi.clearAllMocks();
  });

  afterEach(() => {
    rmSync(tempHome, { recursive: true, force: true });
    vi.useRealTimers();
  });

  it("returns empty result when no history files exist", async () => {
    const result = await collectRecap({ window: "1d" });

    expect(result.stats.totalPrompts).toBe(0);
    expect(result.entries).toHaveLength(0);
  });

  it("parses claude history entries within window", async () => {
    const start = NOW - 86_400_000;
    const ts1 = start + 1000;
    const ts2 = start + 2000;
    const tsOutOfRange = NOW - 86_400_000 * 5; // 5 days ago

    writeHistory(".claude", [
      JSON.stringify({
        display: "hello",
        timestamp: ts1,
        project: "/home/user/myproject",
        sessionId: "s1",
      }),
      JSON.stringify({
        display: "world",
        timestamp: ts2,
        project: "/home/user/myproject",
        sessionId: "s1",
      }),
      JSON.stringify({
        display: "old",
        timestamp: tsOutOfRange,
        project: "/home/user/old",
        sessionId: "s2",
      }),
      "", // empty line
      "invalid json",
    ]);

    const result = await collectRecap({ window: "1d" });

    expect(result.stats.totalPrompts).toBe(2);
    expect(result.entries[0]?.tool).toBe("claude");
    expect(result.entries[0]?.prompt).toBe("hello");
    expect(result.entries[0]?.project).toBe("myproject");
    expect(result.stats.byTool.claude).toBe(2);
  });

  it("parses codex history with Unix sec to ms conversion", async () => {
    const start = NOW - 86_400_000;
    const tsSec = Math.floor((start + 5000) / 1000);

    writeHistory(".codex", [
      JSON.stringify({
        text: "codex prompt",
        ts: tsSec,
        session_id: "cs1",
      }),
    ]);

    const result = await collectRecap({ window: "1d", tool: "codex" });

    expect(result.stats.totalPrompts).toBe(1);
    expect(result.entries[0]?.tool).toBe("codex");
    expect(result.entries[0]?.prompt).toBe("codex prompt");
    expect(result.entries[0]?.timestamp).toBe(tsSec * 1000);
  });

  it("filters by tool", async () => {
    const result = await collectRecap({ window: "1d", tool: "grok,qwen" });

    expect(result.stats.totalPrompts).toBe(0);
  });

  it("names the supported tools when one is unknown", async () => {
    await expect(
      collectRecap({ window: "1d", tool: "claude,gemini" }),
    ).rejects.toThrow(/invalid recap tool: gemini .*antigravity/);
  });

  it("sorts entries by timestamp", async () => {
    const start = NOW - 86_400_000;

    writeHistory(".claude", [
      JSON.stringify({
        display: "second",
        timestamp: start + 2000,
        project: "/p",
      }),
      JSON.stringify({
        display: "first",
        timestamp: start + 1000,
        project: "/p",
      }),
    ]);

    const result = await collectRecap({ window: "1d", tool: "claude" });

    expect(result.entries[0]?.prompt).toBe("first");
    expect(result.entries[1]?.prompt).toBe("second");
  });

  it("computes top projects with limit", async () => {
    const start = NOW - 86_400_000;

    const lines = [];
    for (let i = 0; i < 10; i++) {
      lines.push(
        JSON.stringify({
          display: `p1-${i}`,
          timestamp: start + i * 1000,
          project: "/proj/alpha",
        }),
      );
    }
    for (let i = 0; i < 5; i++) {
      lines.push(
        JSON.stringify({
          display: `p2-${i}`,
          timestamp: start + (10 + i) * 1000,
          project: "/proj/beta",
        }),
      );
    }

    writeHistory(".claude", lines);

    const result = await collectRecap({
      window: "1d",
      tool: "claude",
      top: 1,
    });

    expect(result.stats.topProjects).toHaveLength(1);
    expect(result.stats.topProjects[0]?.name).toBe("alpha");
    expect(result.stats.topProjects[0]?.count).toBe(10);
  });

  it("supports duration sort", async () => {
    const start = NOW - 86_400_000;

    // alpha: 2 prompts, 1s apart
    // beta: 2 prompts, 1h apart
    writeHistory(".claude", [
      JSON.stringify({
        display: "a1",
        timestamp: start + 1000,
        project: "/proj/alpha",
      }),
      JSON.stringify({
        display: "a2",
        timestamp: start + 2000,
        project: "/proj/alpha",
      }),
      JSON.stringify({
        display: "b1",
        timestamp: start + 1000,
        project: "/proj/beta",
      }),
      JSON.stringify({
        display: "b2",
        timestamp: start + 3_601_000,
        project: "/proj/beta",
      }),
    ]);

    const result = await collectRecap({
      window: "1d",
      tool: "claude",
      sort: "duration",
    });

    expect(result.stats.topProjects[0]?.name).toBe("beta");
  });

  it("reads the days from --since to --until", async () => {
    const day = 86_400_000;
    const at = (offset: number) => NOW + offset * day;
    const iso = (offset: number) =>
      new Date(at(offset)).toISOString().slice(0, 10);
    writeHistory(
      ".claude",
      [-9, -5, -1].map((offset) =>
        JSON.stringify({
          display: `day ${offset}`,
          timestamp: at(offset),
          project: "/proj",
        }),
      ),
    );

    const result = await collectRecap({
      since: iso(-7),
      until: iso(-3),
      tool: "claude",
    });

    expect(result.entries.map((entry) => entry.prompt)).toEqual(["day -5"]);
  });

  it.each([
    [{ since: "2026-04-01", window: "7d" }, "cannot be combined"],
    [{ since: "2026-04-01", date: "2026-04-02" }, "cannot be combined"],
    [{ until: "2026-04-02", window: "7d" }, "cannot be combined"],
    [{ until: "2026-04-02" }, "--until needs --since"],
  ])("refuses the period %o", async (options, message) => {
    await expect(collectRecap(options)).rejects.toThrow(message);
  });

  it("includes window bounds and timezone", async () => {
    const result = await collectRecap({ window: "1d" });

    expect(result.window.end).toBe(NOW);
    expect(result.window.end - result.window.start).toBe(86_400_000);
    expect(result.timezone).toBeTruthy();
  });
});
