import { execFileSync, spawn } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  type MockInstance,
  vi,
} from "vitest";
import { writeTestPlan } from "../../state/__fixtures__/task-contract.js";
import {
  type AgentRun,
  beginAgentRun,
  claimPath,
  finishAgentRun,
  readAgentRun,
  verifyRequiredChecks,
} from "../../state/agent-results.js";
import { sessionPlanPath } from "../../state/task-contract.js";
import { beginResult, finishResult } from "./results.js";

describe("beginResult", () => {
  let root: string;
  let out: MockInstance;
  let err: MockInstance;
  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-begin-result-"));
    mkdirSync(join(root, ".agents"));
    out = vi.spyOn(console, "log").mockImplementation(() => {});
    err = vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  it("says that a run without a plan has no required checks", () => {
    beginResult("backend-engineer", "task-1", "s1", { root });
    expect(err).toHaveBeenCalledExactlyOnceWith(
      expect.stringContaining(
        `No plan at ${sessionPlanPath(root, "s1")}: this run has no required checks`,
      ),
    );
    // The JSON on stdout stays what a coordinator parses.
    expect(JSON.parse(out.mock.calls[0]?.[0])).toMatchObject({
      agentId: "backend-engineer",
      status: "running",
    });
  });

  it("says what a run that repairs evidence has to repair", () => {
    writeTestPlan(root);
    const first = beginAgentRun({
      root,
      workspace: root,
      agentId: "backend-engineer",
      taskId: "T1",
      sessionId: "s1",
      vendor: "native",
    });
    verifyRequiredChecks(root, first.runId);
    finishAgentRun(root, first.runId, 0, { status: "completed" });
    beginResult("backend-engineer", "T1", "s1", { root });
    expect(err).toHaveBeenCalledExactlyOnceWith(
      expect.stringContaining(
        `the checks of run ${first.runId} pass on the files as they are, but its claim does not hold`,
      ),
    );
    expect(JSON.parse(out.mock.calls[0]?.[0])).toMatchObject({
      evidenceRepair: true,
    });
  });

  it("stays silent when the plan is there", () => {
    writeTestPlan(root);
    beginResult("backend-engineer", "T1", "s1", { root });
    expect(err).not.toHaveBeenCalled();
    expect(out).toHaveBeenCalledOnce();
  });
});

describe("finishResult", () => {
  let root: string;
  let run: AgentRun;
  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-finish-result-"));
    mkdirSync(join(root, ".agents/results"), { recursive: true });
    run = begin("T2");
    vi.spyOn(console, "log").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });
  const begin = (taskId: string) =>
    beginAgentRun({
      root,
      workspace: root,
      agentId: "backend-engineer",
      taskId,
      sessionId: "s1",
      vendor: "native",
    });
  /** Write a claim, `seconds` after the run began. */
  const write = (file: string, seconds: number, note = "new") => {
    writeFileSync(
      file,
      JSON.stringify({
        status: "completed",
        changedFiles: [],
        unresolved: [],
        notes: [note],
        artifacts: [],
        verificationSkipped: "Nothing here can run",
      }),
    );
    const time = new Date(Date.parse(run.startedAt) + seconds * 1_000);
    utimesSync(file, time, time);
    return file;
  };
  const finish = (file: string) => finishResult(run.runId, file, { root });
  const recorded = () => readAgentRun(root, run.runId);

  it("refuses what nobody has written since the run began, and takes the same name after that", async () => {
    // An agent may use one name for all of its runs.
    const file = write(join(root, ".agents/results/claim.json"), -60, "old");
    await expect(finish(file)).rejects.toThrow(
      `${file} is not the claim of run ${run.runId} of task T2: it was written at ${new Date(Date.parse(run.startedAt) - 60_000).toISOString()}, and the run began at ${run.startedAt}. The run is still open: write its claim to ${claimPath(root, run.runId)} and finish it with that file.`,
    );
    expect(recorded().status).toBe("running");
    await finish(write(file, 1));
    expect(recorded()).toMatchObject({ status: "completed", notes: ["new"] });
  });

  it("refuses the claim path of another run, also when it is newer", async () => {
    const other = claimPath(root, begin("T1").runId);
    await expect(finish(write(other, 1))).rejects.toThrow(
      `${other} is not the claim of run ${run.runId} of task T2. The run is still open`,
    );
    expect(recorded().status).toBe("running");
  });

  it("allows for file systems that keep times in steps of two seconds", async () => {
    const file = join(root, "claim.json");
    await expect(finish(write(file, -2.1))).rejects.toThrow("was written at");
    await finish(write(file, -1.9));
    expect(recorded().status).toBe("completed");
  });

  it("always takes the claim path of the run itself", async () => {
    await finish(write(claimPath(root, run.runId), -60));
    expect(recorded().status).toBe("completed");
  });

  it("keeps the claim of a finished run, whatever the file is", async () => {
    await finish(write(claimPath(root, run.runId), 1, "first"));
    await finish(write(join(root, "claim.json"), -60, "second"));
    expect(recorded()).toMatchObject({ status: "completed", notes: ["first"] });
  });

  describe.skipIf(process.platform === "win32")("from a pipe", () => {
    it("takes a claim, because a pipe has no time that counts", async () => {
      const claim = write(join(root, "claim.json"), 1, "piped");
      const pipe = join(root, "pipe");
      execFileSync("mkfifo", [pipe]);
      const old = new Date(0);
      utimesSync(pipe, old, old);
      spawn("sh", ["-c", 'cat "$1" > "$2"', "sh", claim, pipe]);
      await finish(pipe);
      expect(recorded()).toMatchObject({ notes: ["piped"] });
    });
  });
});
