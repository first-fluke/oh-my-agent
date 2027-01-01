import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  check,
  studyTask,
  useStudyProject,
} from "../../state/__fixtures__/study-project.js";
import { verifyRequiredChecks } from "../../state/agent-results.js";
import { resumeAgents } from "./resume.js";

describe("agent resume --rerun-failed", () => {
  const app = useStudyProject();
  const resume = (options: Parameters<typeof resumeAgents>[1]) =>
    resumeAgents("s1", { root: app.dir, dryRun: true, ...options });
  beforeEach(() => {
    vi.spyOn(console, "log").mockImplementation(() => {});
    const required_checks = [check("db", "-e", "process.exit(1)")];
    app.plan(studyTask({ required_checks }));
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    app.finish(run);
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("takes a failed check as due, although nothing has changed", async () => {
    await resume({});
    await resume({ rerunFailed: true });
    const reports = vi.mocked(console.log).mock.calls.map(([text]) => text);
    expect(reports.map((text) => JSON.parse(text).tasks[0].due)).toEqual([
      "agent",
      "recheck",
    ]);
  });

  it("does not go together with --no-recheck", async () => {
    await expect(resume({ rerunFailed: true, recheck: false })).rejects.toThrow(
      "choose one of them",
    );
  });
});
