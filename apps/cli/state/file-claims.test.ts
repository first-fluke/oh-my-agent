import { mkdirSync, renameSync, rmSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { useStudyProject } from "./__fixtures__/study-project.js";
import {
  type AgentClaim,
  type AgentRun,
  listAgentRuns,
  updateAgentRun,
} from "./agent-results.js";
import { claimedLater } from "./delivered-files.js";
import { changedDeliveries, lastClaim } from "./file-claims.js";
import { FilesNow } from "./run-evidence.js";

const log = "CHANGELOG.md";

describe("who stands for a delivered file that has changed", () => {
  const app = useStudyProject();
  /** Without a plan: OMA accepts such a claim, unless something is open. */
  const claim = (run: AgentRun, extra: Partial<AgentClaim>): AgentRun =>
    app.finish(run, { verificationSkipped: "Nothing to run here", ...extra });
  const by = (
    taskId: string,
    text: string,
    extra: Partial<AgentClaim> = {},
  ) => {
    const run = app.begin(taskId);
    app.write(log, text);
    return claim(run, { artifacts: [log], ...extra });
  };
  const partial = { unresolved: ["the example is missing"] };
  /** The runs that stand for the changed files of a run, by the file. */
  const standing = (run: AgentRun) =>
    Object.fromEntries(
      new FilesNow()
        .deliveries(run)
        .map(({ name, claimedBy }) => [name, claimedBy?.runId]),
    );

  it("is a later run whose accepted claim names it as it is now", () => {
    const first = by("t1", "one\n");
    expect(standing(first)).toEqual({});
    const second = by("t2", "one\ntwo\n");
    expect(standing(first)).toEqual({ [log]: second.runId });
    // To have changed it is enough. Such a claim is bound to nothing.
    const changed = { artifacts: [], changedFiles: [`./${log}`] };
    const third = by("t3", "one\ntwo\nthree\n", changed);
    expect(standing(first)).toEqual({ [log]: third.runId });
    expect(standing(second)).toEqual({ [log]: third.runId });
    app.write(log, "one\ntwo\n");
    expect(standing(first)).toEqual({ [log]: second.runId });
    expect([second, third].map(changedDeliveries)).toEqual([[], []]);
  });

  it("is nobody when somebody else has changed it, or an older claim names it", () => {
    const first = by("t1", "one\n");
    const second = by("t2", "one\ntwo\n");
    app.write(log, "one\ntwo\nby a person\n");
    expect(standing(first)).toEqual({ [log]: undefined });
    expect(lastClaim(first, log, listAgentRuns(app.dir)).run).toEqual(second);
    app.write(log, "one\n");
    expect(standing(second)).toEqual({ [log]: undefined });
    rmSync(join(app.dir, log));
    expect(standing(first)).toEqual({ [log]: undefined });
  });

  it("is a run that OMA has accepted, or a later one of the same task", () => {
    const first = by("t1", "one\n");
    const half = by("t2", "one\ntw", partial);
    expect(half.status).toBe("partial");
    expect(standing(first)).toEqual({ [log]: undefined });
    // The second run goes on with the rest, and says nothing about the file.
    claim(app.begin("t2"), {});
    expect(standing(first)).toEqual({ [log]: half.runId });
  });

  it("is not a run whose version a later one of its task has replaced", () => {
    const first = by("t1", "one\n");
    by("t2", "one\ntw", partial);
    const whole = by("t2", "one\ntwo\n");
    expect(standing(first)).toEqual({ [log]: whole.runId });
    app.write(log, "one\ntw");
    expect(standing(first)).toEqual({ [log]: undefined });
  });

  it("goes by the time of the claim, because two runs can overlap", () => {
    const begun = app.begin("t1");
    const second = by("t2", "two\n");
    app.write(log, "one\ntwo\n");
    const last = claim(begun, { artifacts: [log] });
    expect(last.sequence).toBeLessThan(second.sequence);
    updateAgentRun(app.dir, second.runId, (run) => {
      run.finishedAt = run.startedAt;
    });
    const earlier = listAgentRuns(app.dir).find(
      ({ runId }) => runId === second.runId,
    );
    expect(standing(earlier as AgentRun)).toEqual({ [log]: last.runId });
    expect(standing(last)).toEqual({});
  });

  it("is a run that has moved it away", () => {
    mkdirSync(join(app.dir, "docs"), { recursive: true });
    app.write("docs/a.md", "text\n");
    const first = claim(app.begin("t1"), { artifacts: ["docs/a.md"] });
    const run = app.begin("t2");
    renameSync(join(app.dir, "docs/a.md"), join(app.dir, "docs/b.md"));
    expect(standing(first)).toEqual({ "docs/a.md": undefined });
    const second = claim(run, {
      artifacts: ["docs/b.md"],
      // A folder, or a file elsewhere, has no content that a claim could name.
      changedFiles: ["docs\\a.md", "docs/b.md", "docs", "../elsewhere.md"],
    });
    expect(Object.keys(second.changedHashes ?? {})).toEqual([
      "docs/a.md",
      "docs/b.md",
    ]);
    expect(standing(first)).toEqual({ "docs/a.md": second.runId });
    expect(claimedLater(first, new FilesNow())).toEqual([
      `docs/a.md is gone: run ${second.runId} of task t2 has removed it`,
    ]);
  });

  it("is only its own run for a report", () => {
    const report = ".agents/results/result-t1.md";
    app.write(report, "two findings\n");
    const review = claim(app.begin("t1"), { artifacts: [report] });
    app.write(report, "no findings\n");
    claim(app.begin("t2"), { artifacts: [report], changedFiles: [report] });
    expect(standing(review)).toEqual({ [report]: undefined });
  });

  it("is nobody in a record of an older release that names no hash", () => {
    const first = by("t1", "one\n");
    const second = by("t2", "two\n", { artifacts: [], changedFiles: [log] });
    updateAgentRun(app.dir, second.runId, (run) => {
      delete run.changedHashes;
    });
    expect(standing(first)).toEqual({ [log]: undefined });
  });

  it("comes with the lines that are gone, and the command that shows them", () => {
    const first = by("t1", "# Changes\n- one\n- more\n");
    const second = by("t2", "# Changes\r\n- two\r\n- more\r\n");
    const { runId } = first;
    expect(claimedLater(first, new FilesNow())).toEqual([
      `${log} has changed since this claim, and run ${second.runId} of task t2 has claimed it as it is now`,
      `1 line of the claimed version is not there any more: oma agent restore ${runId} --dry-run shows it`,
    ]);
    const both = by("t3", "# Changes\n- more\n- one\n- three\n");
    expect(claimedLater(first, new FilesNow())).toEqual([
      `${log} has changed since this claim, and run ${both.runId} of task t3 has claimed it as it is now`,
    ]);
  });
});
