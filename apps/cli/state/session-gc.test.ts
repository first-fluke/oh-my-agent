import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { useGitProject } from "./__fixtures__/git-project.js";
import {
  type AgentRun,
  beginAgentRun,
  finishAgentRun,
  listAgentRuns,
  verifyAgentRun,
} from "./agent-results.js";
import { readCopy, restoreDelivered } from "./delivered-files.js";
import { profileDir, sessionsDir } from "./events.js";
import { runtimeStateDir } from "./project-runtime.js";
import {
  gcOrphanSessions,
  gcProjectSessions,
  ORPHAN_SESSION_MIN_AGE_MS,
} from "./session-gc.js";
import { loadSnapshot } from "./tree-snapshot.js";

const NOW = Date.now();

describe("gcOrphanSessions", () => {
  let live: string;

  beforeEach(() => {
    // OMA_STATE_HOME is isolated per test by test/setup-session-storage.ts.
    live = mkdtempSync(join(tmpdir(), "oma-gc-live-"));
  });

  afterEach(() => {
    rmSync(live, { recursive: true, force: true });
  });

  function session(
    sid: string,
    projectDir: string,
    projectId: string,
    ageMs: number,
  ): string {
    const dir = join(sessionsDir(), sid);
    mkdirSync(dir, { recursive: true });
    writeFileSync(
      join(dir, "context.json"),
      JSON.stringify({ schemaVersion: 1, projectId, projectDir, profile: "0" }),
    );
    writeFileSync(join(dir, "events.jsonl"), "{}\n");
    const t = (NOW - ageMs) / 1000;
    for (const path of [join(dir, "events.jsonl"), join(dir, "context.json")])
      utimesSync(path, t, t);
    utimesSync(dir, t, t);
    return dir;
  }

  it("prunes only idle sessions of removed projects that are not active", () => {
    const gone = join(live, "deleted-worktree"); // never created
    const old = ORPHAN_SESSION_MIN_AGE_MS + 60_000;
    const orphan = session("2026-01-01_orphan", gone, "gone-id", old);
    const recentOrphan = session("2026-01-02_recent", gone, "gone-id", 60_000);
    const activeOrphan = session("2026-01-03_active", gone, "gone-id", old);
    const alive = session("2026-01-04_alive", live, "live-id", old);
    const indexDir = join(profileDir(), "projects", "gone-id");
    mkdirSync(indexDir, { recursive: true });
    writeFileSync(
      join(indexDir, "_index.json"),
      JSON.stringify({ active: { main: "2026-01-03_active" } }),
    );

    const preview = gcOrphanSessions({ dryRun: true, nowMs: NOW });
    expect(preview.pruned).toEqual([orphan]);
    expect(existsSync(orphan)).toBe(true);

    const result = gcOrphanSessions({ nowMs: NOW });
    expect(result.pruned).toEqual([orphan]);
    expect(existsSync(orphan)).toBe(false);
    for (const kept of [recentOrphan, activeOrphan, alive]) {
      expect(existsSync(kept)).toBe(true);
    }
  });

  it("keeps sessions whose project parent is missing (unmounted volume)", () => {
    const unmounted = join(live, "Volumes", "External", "repo"); // no parent
    const old = ORPHAN_SESSION_MIN_AGE_MS + 60_000;
    const kept = session("2026-01-06_volume", unmounted, "vol-id", old);

    expect(gcOrphanSessions({ nowMs: NOW }).pruned).toEqual([]);
    expect(existsSync(kept)).toBe(true);
  });

  it("ignores sessions without readable ownership", () => {
    const dir = join(sessionsDir(), "2026-01-05_noctx");
    mkdirSync(dir, { recursive: true });
    const t = (NOW - ORPHAN_SESSION_MIN_AGE_MS * 2) / 1000;
    utimesSync(dir, t, t);

    expect(gcOrphanSessions({ nowMs: NOW }).pruned).toEqual([]);
    expect(existsSync(dir)).toBe(true);
  });
});

describe("what the runs of removed sessions left beside their records", () => {
  const app = useGitProject({ "README.md": "# Fixture\n" });
  const report = "report.md";
  /** A run that delivers this text, after one check. Native: no session folder. */
  const deliver = (sessionId: string, text: string): AgentRun => {
    app.write(report, text);
    const { runId } = beginAgentRun({
      root: app.dir,
      workspace: app.dir,
      agentId: "qa-reviewer",
      taskId: "t",
      sessionId,
      vendor: "native",
    });
    verifyAgentRun(app.dir, runId, [process.execPath, "-e", ""]);
    return finishAgentRun(app.dir, runId, 0, {
      status: "completed",
      changedFiles: [],
      unresolved: [],
      artifacts: [report],
    });
  };
  /** Whether a run still has the copy of its report, and its snapshot. */
  const has = ({ artifacts, checks }: AgentRun) => [
    readCopy(app.dir, artifacts[report] ?? "") !== null,
    loadSnapshot(app.dir, checks[0]?.tree?.after) !== null,
  ];
  const folder = (sessionId: string, daysOld: number) => {
    const dir = join(app.dir, ".agents/state/sessions", sessionId);
    mkdirSync(dir, { recursive: true });
    const time = (NOW - daysOld * 86_400_000) / 1000;
    utimesSync(dir, time, time);
  };

  it("goes with the session, unless a run of another one names it too", () => {
    const only = deliver("old", "one");
    const both = deliver("old", "two");
    const kept = deliver("new", "two");
    folder("old", 3);
    folder("new", 1);
    const plan = gcProjectSessions(app.dir, 1, true);
    expect(plan.pruned).toHaveLength(1);
    // The copy and the snapshot of the first run.
    expect(plan.prunedRunFiles).toHaveLength(2);
    expect(has(only)).toEqual([true, true]);

    expect(gcProjectSessions(app.dir, 1, false)).toEqual(plan);
    expect([only, both, kept].map(has)).toEqual([
      [false, false],
      [true, true],
      [true, true],
    ]);
    expect(listAgentRuns(app.dir)).toHaveLength(3);
  });

  it("stays for the most recent sessions that have no folder", () => {
    const runs = ["a", "b", "c"].map((id) => deliver(id, `report of ${id}`));
    expect(gcProjectSessions(app.dir, 3, false).prunedRunFiles).toEqual([]);
    gcProjectSessions(app.dir, 2, false);
    expect(runs.map(has)).toEqual([
      [false, false],
      [true, true],
      [true, true],
    ]);
  });

  it("keeps what no record names, and everything when a record is broken", () => {
    const run = deliver("a", "one");
    app.write(report, "written by a person");
    const [restored] = restoreDelivered(run);
    const records = runtimeStateDir(app.dir, "agent-runs");
    const broken = join(records, "broken.json");
    writeFileSync(broken, "{");
    expect(gcProjectSessions(app.dir, 0, false).prunedRunFiles).toEqual([]);
    rmSync(broken);
    gcProjectSessions(app.dir, 0, false);
    expect(has(run)).toEqual([false, false]);
    expect(existsSync(restored?.replaced ?? "")).toBe(true);
  });

  it("goes when the project was removed and nobody uses it", () => {
    const run = deliver("a", "one");
    const records = runtimeStateDir(app.dir, "agent-runs");
    const idle = (NOW - ORPHAN_SESSION_MIN_AGE_MS - 60_000) / 1000;
    const gc = () => gcOrphanSessions({ nowMs: NOW }).prunedRunFiles;
    utimesSync(records, idle, idle);
    expect(gc()).toEqual([]);
    rmSync(app.dir, { recursive: true, force: true, maxRetries: 5 });
    utimesSync(records, NOW / 1000, NOW / 1000);
    expect(gc()).toEqual([]);
    utimesSync(records, idle, idle);
    expect(gc()).toHaveLength(2);
    expect(has(run)).toEqual([false, false]);
    expect(gc()).toEqual([]);
  });
});
