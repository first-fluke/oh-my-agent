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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { getCoordinationStorePath } from "../io/memory.js";
import { PASS_COMMAND } from "./__fixtures__/task-contract.js";
import {
  beginAgentRun,
  finishAgentRun,
  verifyAgentRun,
} from "./agent-results.js";
import {
  deriveCoordinationSnapshot,
  PROJECTED_MARKER,
  renderSessionProjectionMarkdown,
  renderTaskBoardProjectionMarkdown,
  syncCoordinationViews,
} from "./coordination-projection.js";
import { activateWorkflowSession, emitEvent } from "./events.js";

describe("coordination state projection", () => {
  let root: string;
  let stateHome: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-coord-proj-"));
    stateHome = mkdtempSync(join(tmpdir(), "oma-coord-state-"));
    vi.stubEnv("OMA_HOME", stateHome);
    vi.stubEnv("OMA_STATE_HOME", stateHome);
    vi.stubEnv("MEMORIES_DIR", "");
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
    rmSync(stateHome, { recursive: true, force: true });
  });

  it("returns null when no L1 session, plan, or agent runs exist", () => {
    expect(deriveCoordinationSnapshot(root)).toBeNull();
    expect(syncCoordinationViews(root)).toBeNull();
  });

  it("derives session metadata, plan tasks, and agent run receipts", () => {
    const sid = "s-proj-1";
    activateWorkflowSession({
      projectDir: root,
      workflow: "coordinate",
      sid,
      vendor: "claude",
    });
    emitEvent(root, sid, {
      kind: "workflow.phase",
      vendor: "claude",
      payload: { phase: "implementation" },
    });
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    writeFileSync(
      join(root, ".agents/results", `plan-${sid}.json`),
      JSON.stringify({
        tasks: [
          {
            id: "t1",
            agent: "backend-engineer",
            task: "Implement projection engine",
            acceptance_criteria: [{ id: "c1", description: "passes" }],
            required_checks: [
              { id: "k1", criteria: ["c1"], command: PASS_COMMAND, cwd: "." },
            ],
          },
          {
            id: "t2",
            agent: "qa-reviewer",
            task: "Review projection",
          },
        ],
      }),
    );

    const run = beginAgentRun({
      root,
      workspace: root,
      agentId: "backend-engineer",
      sessionId: sid,
      taskId: "t1",
      vendor: "claude",
    });
    verifyAgentRun(root, run.runId, PASS_COMMAND, root);
    finishAgentRun(root, run.runId, 0, {
      status: "completed",
      changedFiles: ["cli/state/coordination-projection.ts"],
      unresolved: [],
      artifacts: [],
    });

    const snapshot = deriveCoordinationSnapshot(root);
    if (!snapshot) throw new Error("expected snapshot");
    expect(snapshot.session).toMatchObject({
      id: sid,
      workflow: "coordinate",
      status: "RUNNING",
      currentPhase: "implementation",
      gatesPassed: 0,
    });
    expect(snapshot.tasks).toEqual([
      {
        taskId: "t1",
        agent: "backend-engineer",
        status: "completed",
        title: "Implement projection engine",
        runId: run.runId,
        changedFiles: ["cli/state/coordination-projection.ts"],
      },
      {
        taskId: "t2",
        agent: "qa-reviewer",
        status: "pending",
        title: "Review projection",
        changedFiles: [],
      },
    ]);
    expect(snapshot.recentEvents.length).toBeGreaterThanOrEqual(2);

    const sessionMd = renderSessionProjectionMarkdown(snapshot);
    expect(sessionMd).toContain(PROJECTED_MARKER);
    expect(sessionMd).toContain(`# Session: ${sid}`);
    expect(sessionMd).toContain(`session-id: ${sid}`);
    expect(sessionMd).toContain("Status: RUNNING");
    expect(sessionMd).toContain("Phase: implementation");

    const boardMd = renderTaskBoardProjectionMarkdown(snapshot);
    expect(boardMd).toContain(PROJECTED_MARKER);
    expect(boardMd).toContain("| Agent | Status | Task |");
    expect(boardMd).toContain(
      "| backend-engineer | completed | t1: Implement projection engine |",
    );
    expect(boardMd).toContain(
      "| qa-reviewer | pending | t2: Review projection |",
    );
  });

  it("writes projected views and updates default task-board.md only when absent or projected", () => {
    const sid = "s-proj-2";
    activateWorkflowSession({
      projectDir: root,
      workflow: "ultrawork",
      sid,
    });

    const synced = syncCoordinationViews(root);
    if (!synced) throw new Error("expected synced views");
    expect(synced.updatedDefaultTaskBoard).toBe(true);
    expect(existsSync(synced.sessionPath)).toBe(true);
    expect(existsSync(synced.taskBoardPath)).toBe(true);

    const memoriesDir = getCoordinationStorePath(root);
    const defaultBoard = join(memoriesDir, "task-board.md");
    expect(readFileSync(defaultBoard, "utf-8")).toContain(PROJECTED_MARKER);

    // Replace default task-board.md with a hand-authored file (no marker).
    const handAuthored =
      "# Hand-authored Task Board\n\n| Agent | Status | Task |\n|---|---|---|\n| custom | running | manual |\n";
    writeFileSync(defaultBoard, handAuthored, "utf-8");

    emitEvent(root, sid, {
      kind: "session.ended",
      payload: { status: "completed" },
    });

    const resynced = syncCoordinationViews(root, sid);
    if (!resynced) throw new Error("expected resynced views");
    expect(resynced.updatedDefaultTaskBoard).toBe(false);
    expect(readFileSync(defaultBoard, "utf-8")).toBe(handAuthored);
    expect(readFileSync(resynced.sessionPath, "utf-8")).toContain(
      "Status: COMPLETED",
    );
  });

  it("never overwrites a hand-authored session-projected or task-board-<sid> file lacking the marker", () => {
    const sid = "s-proj-3";
    activateWorkflowSession({
      projectDir: root,
      workflow: "debug",
      sid,
    });
    const memoriesDir = getCoordinationStorePath(root);
    mkdirSync(memoriesDir, { recursive: true });
    const sessionFile = join(memoriesDir, `session-projected-${sid}.md`);
    const boardFile = join(memoriesDir, `task-board-${sid}.md`);
    writeFileSync(sessionFile, "# Custom Session Notes\n", "utf-8");
    writeFileSync(boardFile, "# Custom Board\n", "utf-8");

    syncCoordinationViews(root, sid);

    expect(readFileSync(sessionFile, "utf-8")).toBe("# Custom Session Notes\n");
    expect(readFileSync(boardFile, "utf-8")).toBe("# Custom Board\n");
  });
});
