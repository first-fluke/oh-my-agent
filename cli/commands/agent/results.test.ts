import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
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
  beginAgentRun,
  finishAgentRun,
  verifyRequiredChecks,
} from "../../state/agent-results.js";
import { sessionPlanPath } from "../../state/task-contract.js";
import { beginResult } from "./results.js";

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
      expect.stringContaining(`the checks of run ${first.runId} passed`),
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
