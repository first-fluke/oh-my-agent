import { EventEmitter } from "node:events";
import {
  appendFileSync,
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
import { run as runPromptHook } from "../../../.agents/hooks/core/keyword-detector.ts";
import {
  recordSubagentStart,
  recordSubagentStop,
} from "../../../.agents/hooks/core/open-subagents.ts";
import { run } from "../../../.agents/hooks/core/persistent-mode.ts";
import {
  activateWorkflowSession,
  createEventId,
  deriveMeta,
  emitEvent,
  metaPath,
  projectStateDir,
  readEvents,
  readIndex,
  setActiveSession,
} from "../../../.agents/hooks/core/state-core.ts";
import type { ModeState } from "../../../.agents/hooks/core/types.ts";

vi.mock("node:child_process", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:child_process")>();
  return { ...actual, spawn: vi.fn(), spawnSync: vi.fn() };
});
vi.mock("node:fs", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:fs")>();
  return { ...actual, appendFileSync: vi.fn(actual.appendFileSync) };
});
const { spawn } = await import("node:child_process");

/** A stop-gate child that prints `stdout` and exits with `code`. */
function gateChild(code: number, stdout = "") {
  const child = Object.assign(new EventEmitter(), {
    pid: undefined,
    stdout: new EventEmitter(),
    stderr: new EventEmitter(),
  });
  setImmediate(() => {
    if (stdout) child.stdout.emit("data", Buffer.from(stdout));
    child.emit("exit", code, null);
    child.emit("close", code, null);
  });
  return child as unknown as ReturnType<typeof spawn>;
}

describe("persistent stop event lifecycle", () => {
  let projectDir: string;
  const vendorSid = "vendor-current";
  const omaSid = "oma-current";

  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-event-lifecycle-"));
    mkdirSync(join(projectDir, ".agents", "state"), { recursive: true });
    writeFileSync(
      join(projectDir, "package.json"),
      JSON.stringify({ scripts: { test: "vitest" } }),
    );
    vi.mocked(spawn).mockImplementation(() => gateChild(0));
    activateWorkflowSession({ projectDir, sid: omaSid, workflow: "ultrawork" });
    setActiveSession(projectDir, "also-current", omaSid);
    setActiveSession(projectDir, "other", "oma-other");
  });

  afterEach(() => {
    rmSync(projectDir, { recursive: true, force: true });
    vi.clearAllMocks();
    vi.unstubAllEnvs();
  });

  function mode(overrides: Partial<ModeState> = {}): string {
    const state: ModeState = {
      workflow: "ultrawork",
      sessionId: vendorSid,
      omaSid,
      activatedAt: new Date().toISOString(),
      reinforcementCount: 0,
      goal: { completion: { gate: "test" } },
      ...overrides,
    };
    const path = join(
      projectDir,
      ".agents",
      "state",
      `${state.workflow}-state-${vendorSid}.json`,
    );
    writeFileSync(path, JSON.stringify(state));
    return path;
  }

  const context = () => ({
    vendor: "claude" as const,
    cwd: projectDir,
    sid: vendorSid,
  });

  it("ends a successful gate stop and clears only this session's active pointers", async () => {
    mode({ decisionsAsked: true });
    expect(await run({ kind: "stop", cwd: projectDir }, context())).toBeNull();
    expect(readEvents(projectDir, omaSid)).toEqual(
      expect.arrayContaining([
        expect.objectContaining({
          kind: "gate.passed",
          payload: expect.objectContaining({ gate: "test" }),
        }),
        expect.objectContaining({
          kind: "session.ended",
          payload: expect.objectContaining({
            status: "completed",
            reason: "completion_gate_passed",
          }),
        }),
      ]),
    );
    expect(readIndex(projectDir).active).toEqual({ other: "oma-other" });
    expect(
      JSON.parse(readFileSync(metaPath(projectDir, omaSid), "utf-8")),
    ).toMatchObject({
      status: "completed",
      gatesPassedBy: [expect.objectContaining({ gate: "test" })],
    });
  });

  it("records explicit workflow completion before deleting all matching mode files", async () => {
    const stateFile = mode();
    expect(
      await run(
        { kind: "stop", cwd: projectDir, responseText: "workflow done" },
        context(),
      ),
    ).toBeNull();
    expect(existsSync(stateFile)).toBe(false);
    expect(readEvents(projectDir, omaSid)).toEqual(
      expect.arrayContaining([
        expect.objectContaining({
          kind: "session.ended",
          payload: expect.objectContaining({
            status: "completed",
            reason: "workflow_done",
          }),
        }),
      ]),
    );
    expect(readIndex(projectDir).active).toEqual({ other: "oma-other" });
    expect(spawn).not.toHaveBeenCalled();
  });

  it("writes the session summary when the workflow is done", async () => {
    mode();
    const memories = join(projectDir, ".agents", "state", "memories");
    mkdirSync(memories, { recursive: true });
    const notes = join(memories, `session-ultrawork-${omaSid}.md`);
    writeFileSync(notes, "notes of the run");
    await run(
      { kind: "stop", cwd: projectDir, responseText: "workflow done" },
      context(),
    );
    expect(readFileSync(notes, "utf-8")).toBe("notes of the run");
    expect(
      readEvents(projectDir, omaSid).find(
        (event) => event.kind === "session.ended",
      )?.payload,
    ).toMatchObject({ status: "completed", reason: "workflow_done" });
    expect(readIndex(projectDir).active).toEqual({ other: "oma-other" });
    const summary = join(memories, `session-summary-ultrawork-${omaSid}.md`);
    expect(existsSync(summary)).toBe(true);
    expect(readFileSync(summary, "utf-8")).toContain("workflow_done");
  });

  it("lets the stop through when the end of the session cannot be recorded", async () => {
    const stateFile = mode({ goal: undefined });
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    vi.mocked(appendFileSync).mockImplementationOnce(() => {
      throw new Error("terminal append unavailable");
    });
    expect(
      await run(
        { kind: "stop", cwd: projectDir, responseText: "workflow done" },
        context(),
      ),
    ).toBeNull();
    expect(existsSync(stateFile)).toBe(false);
    expect(stderr).toHaveBeenCalledWith(
      expect.stringContaining("terminal append unavailable"),
    );
    expect(spawn).not.toHaveBeenCalled();
    stderr.mockRestore();
  });

  it("records budget exhaustion as failed with a reason and never executes a gate", async () => {
    mode({
      activatedAt: new Date(Date.now() - 30 * 60_000).toISOString(),
      goal: { budget: { wallClockMinutes: 10 }, completion: { gate: "test" } },
    });
    expect(await run({ kind: "stop", cwd: projectDir }, context())).toBeNull();
    expect(readEvents(projectDir, omaSid)).toEqual(
      expect.arrayContaining([
        expect.objectContaining({
          kind: "session.ended",
          payload: expect.objectContaining({
            status: "failed",
            reason: "budget_exhausted",
          }),
        }),
      ]),
    );
    expect(readIndex(projectDir).active).toEqual({ other: "oma-other" });
    expect(spawn).not.toHaveBeenCalled();
    const summary = readFileSync(
      join(
        projectDir,
        ".agents",
        "state",
        "memories",
        "session-summary-ultrawork-oma-current.md",
      ),
      "utf-8",
    );
    expect(summary).toContain("status: failed");
    expect(summary).toContain("budget_exhausted");
    expect(summary).toContain("## Gates");
  });

  it("keeps terminal persistence intact when optional summary export fails", async () => {
    mode({ decisionsAsked: true });
    writeFileSync(
      join(projectDir, ".agents", "state", "memories"),
      "blocked summary directory",
    );
    expect(await run({ kind: "stop", cwd: projectDir }, context())).toBeNull();
    expect(readIndex(projectDir).active).toEqual({ other: "oma-other" });
    const events = readEvents(projectDir, omaSid);
    expect(
      events.find((event) => event.kind === "session.ended")?.payload?.status,
    ).toBe("completed");
    expect(events.some((event) => event.kind === "mirror.warning")).toBe(true);
  });

  it("keeps a retrying gate active without a session.ended event", async () => {
    mode();
    vi.mocked(spawn).mockImplementation(() => gateChild(1, "failure"));
    expect(
      (await run({ kind: "stop", cwd: projectDir }, context()))?.type,
    ).toBe("block");
    expect(readEvents(projectDir, omaSid).map((event) => event.kind)).toEqual([
      "session.created",
      "gate.failed",
    ]);
    expect(readIndex(projectDir).active.main).toBe(omaSid);
  });

  it("records a failed end when the reinforcements are used up", async () => {
    mode({ reinforcementCount: 5 });
    expect(await run({ kind: "stop", cwd: projectDir }, context())).toBeNull();
    expect(
      readEvents(projectDir, omaSid).find(
        (event) => event.kind === "session.ended",
      )?.payload,
    ).toMatchObject({ status: "failed", reason: "reinforcement_exhausted" });
    expect(spawn).not.toHaveBeenCalled();
  });

  const readMode = (path: string) =>
    JSON.parse(readFileSync(path, "utf-8")) as ModeState;
  const hoursAgo = (hours: number) =>
    new Date(Date.now() - hours * 3_600_000).toISOString();
  const minutesSince = (iso?: string) =>
    (Date.now() - Date.parse(iso ?? "")) / 60_000;

  it("keeps a workflow that started hours ago", async () => {
    const stateFile = mode({ goal: undefined, activatedAt: hoursAgo(9) });
    expect(
      (await run({ kind: "stop", cwd: projectDir }, context()))?.type,
    ).toBe("block");
    expect(readEvents(projectDir, omaSid).map((event) => event.kind)).toEqual([
      "session.created",
    ]);
    // The Stop itself is the newest sign of life.
    expect(minutesSince(readMode(stateFile).lastActiveAt)).toBeLessThan(1);
  });

  describe("while the session waits for work it started", () => {
    /** One stop at the limit of five blocks, and what it leaves behind. */
    async function stop(
      stateFile: string,
      input: { backgroundWork?: boolean } = {},
    ) {
      const result = await run(
        { kind: "stop", cwd: projectDir, ...input },
        context(),
      );
      const state = existsSync(stateFile) ? readMode(stateFile) : null;
      return {
        result,
        count: state?.reinforcementCount,
        seenNow: minutesSince(state?.lastActiveAt) < 1,
        gateRuns: vi.mocked(spawn).mock.calls.length,
        events: readEvents(projectDir, omaSid).map((event) => event.kind),
        active: readIndex(projectDir).active.main,
      };
    }
    const letThrough = {
      result: null,
      count: 5,
      seenNow: true,
      gateRuns: 0,
      events: ["session.created"],
      active: omaSid,
    };

    it.each(["backend-engineer", "Explore"])(
      "neither blocks nor counts while a subagent runs: %s",
      async (agentType) => {
        const stateFile = mode({ reinforcementCount: 5 });
        recordSubagentStart(projectDir, {
          agentId: "a1",
          agentType,
          vendorSid,
        });
        expect(await stop(stateFile)).toEqual(letThrough);

        recordSubagentStop(projectDir, "a1");
        expect((await stop(stateFile)).events).toContain("session.ended");
      },
    );

    it("does not wait for a subagent of another session", async () => {
      const stateFile = mode({ goal: undefined });
      recordSubagentStart(projectDir, {
        agentId: "a1",
        agentType: "backend-engineer",
        vendorSid: "vendor-other",
      });
      expect((await stop(stateFile)).result?.type).toBe("block");
    });

    it("believes the host when it says whether background work runs", async () => {
      expect(
        await stop(mode({ reinforcementCount: 5 }), { backgroundWork: true }),
      ).toEqual(letThrough);

      // A start whose stop never arrived must not switch the hook off.
      recordSubagentStart(projectDir, {
        agentId: "lost",
        agentType: "backend-engineer",
        vendorSid,
      });
      expect(
        (await stop(mode({ goal: undefined }), { backgroundWork: false }))
          .result?.type,
      ).toBe("block");
    });

    it.each(["ORCA_TERMINAL_HANDLE", "ORCA_CLI_COMMAND"])(
      "stands back inside Orca, whose workers it cannot see: %s",
      async (name) => {
        vi.stubEnv(name, "orca");
        expect(await stop(mode({ reinforcementCount: 5 }))).toEqual(letThrough);
      },
    );

    it("still ends a workflow whose time budget is used up", async () => {
      const stateFile = mode({
        activatedAt: new Date(Date.now() - 30 * 60_000).toISOString(),
        goal: { budget: { wallClockMinutes: 10 } },
      });
      expect(
        (await stop(stateFile, { backgroundWork: true })).events,
      ).toContain("session.ended");
    });
  });

  it("counts the blocks anew after a message from the user, and only then", async () => {
    const old = { reinforcementCount: 4, lastActiveAt: hoursAgo(5) };
    const send = async (prompt: string) => {
      const stateFile = mode(old);
      await runPromptHook(
        { kind: "prompt", prompt, cwd: projectDir },
        context(),
      );
      return readMode(stateFile);
    };

    for (const prompt of ["how far are you?", "/review the last change"]) {
      const state = await send(prompt);
      expect(state.reinforcementCount, prompt).toBe(0);
      expect(minutesSince(state.lastActiveAt), prompt).toBeLessThan(1);
      expect(state.goal, prompt).toEqual({ completion: { gate: "test" } });
    }
    for (const prompt of [
      "<task-notification><task-id>1</task-id></task-notification>",
      "[OMA PERSISTENT MODE: ULTRAWORK]\nThe /ultrawork workflow is still active",
    ]) {
      expect(await send(prompt), prompt).toMatchObject(old);
    }
  });

  describe("when the user stops the agent", () => {
    const say = (prompt: string) =>
      runPromptHook({ kind: "prompt", prompt, cwd: projectDir }, context());
    const stop = () => run({ kind: "stop", cwd: projectDir }, context());

    it("lets it wait until the next message", async () => {
      const stateFile = mode({ goal: undefined, reinforcementCount: 2 });
      await say("잠깐만");
      expect(await stop()).toBeNull();
      expect(await stop()).toBeNull();
      expect(readMode(stateFile).reinforcementCount).toBe(0);
      expect(readEvents(projectDir, omaSid).map((event) => event.kind)).toEqual(
        ["session.created"],
      );

      await say("use the second approach");
      expect((await stop())?.type).toBe("block");
    });

    it("ends the workflow, also when a last step is asked for", async () => {
      for (const prompt of ["그만", "stop and commit"]) {
        const stateFile = mode({ goal: undefined });
        await say(prompt);
        expect(existsSync(stateFile), prompt).toBe(false);
        expect(await stop(), prompt).toBeNull();
      }
    });

    it("starts the workflow that the rest of the message calls", async () => {
      const stateFile = mode({ goal: undefined });
      const result = await say("ultrawork 그만하고 oma 모드로 이거 고쳐줘");
      expect(existsSync(stateFile)).toBe(false);
      expect(result).toMatchObject({
        additionalContext: expect.stringContaining("[OMA WORKFLOW: OMA-MODE]"),
      });
    });
  });

  describe("when the session has ended", () => {
    const say = (prompt: string) =>
      runPromptHook({ kind: "prompt", prompt, cwd: projectDir }, context());
    const stop = () => run({ kind: "stop", cwd: projectDir }, context());
    const endings = () =>
      readEvents(projectDir, omaSid)
        .filter((event) => event.kind === "session.ended")
        .map((event) => event.payload);

    it.each([
      ["workflow done", "completed", "workflow_done"],
      ["워크플로우 완료", "completed", "workflow_done"],
      ["workflow done, thanks", "completed", "workflow_done"],
      ["stop", "failed", "stopped_by_user"],
      ["cancel", "failed", "stopped_by_user"],
      ["그만", "failed", "stopped_by_user"],
      ["stop and commit", "failed", "stopped_by_user"],
    ])(
      "closes the record when the user ends the workflow with %j",
      async (prompt, status, reason) => {
        const stateFile = mode();
        await say(prompt);
        expect(existsSync(stateFile)).toBe(false);
        expect(endings()).toEqual([{ workflow: "ultrawork", status, reason }]);
        expect(readIndex(projectDir).active).toEqual({ other: "oma-other" });
        expect(
          existsSync(
            join(
              projectDir,
              ".agents",
              "state",
              "memories",
              `session-summary-ultrawork-${omaSid}.md`,
            ),
          ),
        ).toBe(true);
      },
    );

    it("leaves the record open for a message that ends nothing", async () => {
      const stateFile = mode();
      for (const prompt of ["is the workflow done?", "잠깐만"]) {
        await say(prompt);
        expect(existsSync(stateFile), prompt).toBe(true);
        expect(endings(), prompt).toEqual([]);
      }
    });

    it("lets the agent go that ended the session itself", async () => {
      const stateFile = mode({ goal: undefined });
      await emitEvent(projectDir, omaSid, {
        kind: "session.ended",
        payload: { status: "completed" },
      });
      expect(await stop()).toBeNull();
      expect(existsSync(stateFile)).toBe(false);
      expect(endings()).toEqual([{ status: "completed" }]);
    });

    it("records no second end", async () => {
      mode();
      await emitEvent(projectDir, omaSid, {
        kind: "session.ended",
        payload: { status: "failed" },
      });
      await say("workflow done");
      expect(endings()).toEqual([{ status: "failed" }]);
    });
  });

  describe("when the run has not recorded its decisions", () => {
    const stop = () => run({ kind: "stop", cwd: projectDir }, context());
    const recorded = (kind: string) =>
      readEvents(projectDir, omaSid)
        .filter((event) => event.kind === kind)
        .map((event) => event.payload);
    const decide = (subject: string) =>
      emitEvent(projectDir, omaSid, {
        kind: "decision.made",
        payload: { subject, instanceId: "1", decision: "a", rationale: "b" },
      });

    it("asks once when the gate has passed, then records what stays missing", async () => {
      const stateFile = mode();
      const question = await stop();
      expect(question?.type).toBe("block");
      const { reason } = question as { reason: string };
      expect(reason).toContain("ultrawork.plan-approved: the approved plan");
      expect(reason).toContain("ultrawork.refine-outcome: the REFINE phase");
      expect(reason).toContain(".agents/skills/ultrawork/SKILL.md");
      expect(readMode(stateFile).reinforcementCount).toBe(0);
      expect(recorded("session.ended")).toEqual([]);

      decide("ultrawork.plan-approved");
      expect(await stop()).toBeNull();
      expect(existsSync(stateFile)).toBe(false);
      expect(recorded("decision.missing")).toEqual([
        expect.objectContaining({
          workflow: "ultrawork",
          checkpoint: "refine-outcome",
          instanceId: "the REFINE phase",
        }),
      ]);
      expect(recorded("session.ended")).toEqual([
        expect.objectContaining({ status: "completed" }),
      ]);
    });

    it("asks nothing when they are all there", async () => {
      mode();
      decide("ultrawork.plan-approved");
      decide("ultrawork.refine-outcome");
      expect(await stop()).toBeNull();
      expect(recorded("decision.missing")).toEqual([]);
    });

    it("does not ask while the gate fails", async () => {
      vi.mocked(spawn).mockImplementation(() => gateChild(1));
      mode();
      const reason = ((await stop()) as { reason: string }).reason;
      expect(reason).toContain("FAILED");
      expect(reason).not.toContain("ultrawork.plan-approved");
    });

    it("names them where no check of the project proves the end", async () => {
      mode({ goal: undefined });
      const reason = ((await stop()) as { reason: string }).reason;
      expect(reason).toContain(
        "ultrawork.plan-approved (the approved plan), ultrawork.refine-outcome (the REFINE phase). Then delete the state file",
      );
    });
  });

  describe("when the agent ends the run before it is complete", () => {
    const stop = () => run({ kind: "stop", cwd: projectDir }, context());
    const ended = () =>
      readEvents(projectDir, omaSid).find(
        (event) => event.kind === "session.ended",
      )?.payload;
    const end = (status: "partial" | "failed") => ({
      completion: { gate: "test" },
      end: { status, reason: "no review round is left" },
    });

    it.each(["partial", "failed"] as const)(
      "ends the workflow at the next stop: %s",
      async (status) => {
        const stateFile = mode({ goal: end(status) });
        expect(await stop()).toBeNull();
        expect(existsSync(stateFile)).toBe(false);
        expect(ended()).toMatchObject({
          status: "failed",
          reason: `ended_${status}`,
          summary: "no review round is left",
        });
        // A run that is not complete has nothing to prove.
        expect(spawn).not.toHaveBeenCalled();
      },
    );

    it("does so inside Orca too, and with open subagents", async () => {
      vi.stubEnv("ORCA_TERMINAL_HANDLE", "orca");
      const stateFile = mode({ goal: end("partial") });
      expect(
        await run(
          { kind: "stop", cwd: projectDir, backgroundWork: true },
          context(),
        ),
      ).toBeNull();
      expect(existsSync(stateFile)).toBe(false);
    });

    it("asks once for the decisions made until then", async () => {
      const at = (seconds: number) =>
        new Date(Date.now() + seconds * 1_000).toISOString();
      const runs = join(projectStateDir(projectDir), "agent-runs");
      mkdirSync(runs, { recursive: true });
      writeFileSync(
        join(runs, "review-1.json"),
        JSON.stringify({
          sessionId: omaSid,
          taskId: "review",
          agentId: "qa-reviewer",
          status: "completed",
          startedAt: at(1),
          finishedAt: at(2),
        }),
      );
      const results = join(projectDir, ".agents", "results");
      mkdirSync(results, { recursive: true });
      writeFileSync(
        join(results, `plan-${omaSid}.json`),
        JSON.stringify({ tasks: [{ id: "review" }] }),
      );

      const stateFile = mode({ workflow: "work", goal: end("partial") });
      const reason = ((await stop()) as { reason: string }).reason;
      expect(reason).toContain("work.qa-verdict: review round 1");
      expect(existsSync(stateFile)).toBe(true);
      expect(await stop()).toBeNull();
      expect(ended()).toMatchObject({ reason: "ended_partial" });
    });

    it("tells a stopped agent of this way", async () => {
      const way = `oma goal set --workflow ultrawork --session-id ${vendorSid} --end partial --reason`;
      mode({ goal: undefined });
      expect(((await stop()) as { reason: string }).reason).toContain(way);

      vi.mocked(spawn).mockImplementation(() => gateChild(1));
      mode();
      expect(((await stop()) as { reason: string }).reason).toContain(way);
    });
  });

  it("does not end a shared session while another workflow still needs a retry", async () => {
    mode({ decisionsAsked: true });
    mode({ workflow: "work", goal: undefined });
    expect(
      (await run({ kind: "stop", cwd: projectDir }, context()))?.type,
    ).toBe("block");
    expect(
      readEvents(projectDir, omaSid).some(
        (event) => event.kind === "session.ended",
      ),
    ).toBe(false);
    expect(readIndex(projectDir).active.main).toBe(omaSid);
  });

  it("preserves a budget failure when a shared sibling completes on a later stop", async () => {
    mode({
      activatedAt: new Date(Date.now() - 30 * 60_000).toISOString(),
      goal: { budget: { wallClockMinutes: 10 } },
    });
    mode({ workflow: "work", goal: undefined });
    expect(
      (await run({ kind: "stop", cwd: projectDir }, context()))?.type,
    ).toBe("block");
    mode({ workflow: "work" });
    expect(await run({ kind: "stop", cwd: projectDir }, context())).toBeNull();
    expect(
      readEvents(projectDir, omaSid).find(
        (event) => event.kind === "session.ended",
      )?.payload,
    ).toMatchObject({ status: "failed", reason: "budget_exhausted" });
  });
});

describe("event projection lifecycle", () => {
  let projectDir: string;
  beforeEach(() => {
    projectDir = mkdtempSync(join(tmpdir(), "oma-event-meta-"));
  });
  afterEach(() => {
    rmSync(projectDir, { recursive: true, force: true });
  });

  it("ignores malformed legacy terminal statuses when deriving completion", () => {
    const event = {
      eventId: "legacy",
      ts: "2026-10-02T00:00:00Z",
      sid: "oma-legacy",
      kind: "session.ended",
      writerPid: 1,
      payload: { status: "cancelled" },
    };
    expect(deriveMeta("oma-legacy", [event]).status).toBe("active");
    expect(
      deriveMeta("oma-legacy", [
        {
          ...event,
          eventId: "failed",
          ts: "2026-10-01T00:00:00Z",
          payload: { status: "failed" },
        },
        event,
      ]).status,
    ).toBe("failed");
  });

  it("refreshes the metadata cache immediately after gate events", () => {
    const sid = "oma-gate-cache";
    activateWorkflowSession({ projectDir, sid, workflow: "work" });
    emitEvent(projectDir, sid, {
      kind: "gate.passed",
      payload: { gate: "test", summary: "tests passed" },
    });
    emitEvent(projectDir, sid, {
      kind: "gate.failed",
      payload: { gate: "lint", summary: "lint failed" },
    });
    expect(
      JSON.parse(readFileSync(metaPath(projectDir, sid), "utf-8"))
        .gatesPassedBy,
    ).toEqual([expect.objectContaining({ gate: "test" })]);
  });

  it("clears only matching active markers for an emitted terminal event", () => {
    activateWorkflowSession({ projectDir, sid: "oma-ended", workflow: "work" });
    setActiveSession(projectDir, "tool", "oma-ended");
    setActiveSession(projectDir, "sibling", "oma-sibling");
    emitEvent(projectDir, "oma-ended", {
      kind: "session.ended",
      payload: { status: "completed", reason: "workflow_done" },
    });
    expect(readIndex(projectDir).active).toEqual({ sibling: "oma-sibling" });
  });

  it("makes ids that only grow within one process", () => {
    const ids = Array.from({ length: 5000 }, () => createEventId());

    expect(ids.every((id) => /^[0-9a-z]{18}$/.test(id))).toBe(true);
    expect(
      ids.every((id, index) => {
        const before = ids[index - 1];
        return before === undefined || before.localeCompare(id) < 0;
      }),
    ).toBe(true);
    // A caller that brings its own time gets that time.
    expect(createEventId(0).startsWith("0".repeat(10))).toBe(true);
  });

  it("rejects malformed terminal payloads before appending or clearing active markers", () => {
    const sid = "oma-invalid-terminal";
    activateWorkflowSession({ projectDir, sid, workflow: "work" });
    expect(() =>
      emitEvent(projectDir, sid, {
        kind: "session.ended",
        payload: { status: "active" },
      }),
    ).toThrow("Invalid session.ended event payload");
    expect(readEvents(projectDir, sid).map((event) => event.kind)).toEqual([
      "session.created",
    ]);
    expect(readIndex(projectDir).active.main).toBe(sid);
  });
});
