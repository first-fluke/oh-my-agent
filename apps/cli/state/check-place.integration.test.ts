/**
 * What `oma agent finish` and `oma agent resume` do with a check that failed. A
 * sandbox without a network can be the reason, or a service that was down, and
 * then nothing in the files changes any more.
 */
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  type MockInstance,
  vi,
} from "vitest";
import {
  check,
  studyTask,
  useStudyProject,
} from "./__fixtures__/study-project.js";
import {
  type AgentRun,
  readAgentRun,
  updateAgentRun,
  verifyAgentRun,
  verifyRequiredChecks,
} from "./agent-results.js";
import { planSessionResume } from "./agent-resume.js";

// How a check runs in a process group of its own, and how that ends, is in
// execution-lifecycle.integration.test.ts.
vi.mock("../io/owned-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../io/subagent-process.js", async () =>
  (await import("../test/agent-execution-fixture.js")).subagentProcessFixture(),
);

describe("a failed check", () => {
  const app = useStudyProject();
  let stderr: MockInstance;
  const said = () => stderr.mock.calls.flat().join("\n");

  /** The session of an agent, with a sandbox around its commands or without. */
  const enter = (vendor?: "codex" | "claude", sandbox = vendor !== undefined) =>
    Object.entries({
      CODEX_THREAD_ID: vendor === "codex",
      CODEX_SANDBOX_NETWORK_DISABLED: vendor === "codex" && sandbox,
      CLAUDECODE: vendor === "claude",
      SANDBOX_RUNTIME: vendor === "claude" && sandbox,
    }).forEach(([name, set]) => {
      vi.stubEnv(name, set ? "1" : undefined);
    });
  const CODEX = "codex (CODEX_SANDBOX_NETWORK_DISABLED)";
  const CLAUDE = "claude (SANDBOX_RUNTIME)";
  /** A check that needs the network. */
  const net = check(
    "net",
    "-e",
    "const { env } = process; process.exit(env.CODEX_SANDBOX_NETWORK_DISABLED || env.SANDBOX_RUNTIME ? 1 : 0)",
  );
  /** A check that needs a service. */
  const db = check("db", "-e", "process.exit(process.env.DB_IS_UP ? 0 : 1)");
  const plan = (checks: unknown[], extra = {}) =>
    app.plan(studyTask({ required_checks: checks, ...extra }));

  const verified = () => {
    const run = app.begin();
    verifyRequiredChecks(app.dir, run.runId);
    return run;
  };
  const places = ({ runId }: AgentRun) =>
    readAgentRun(app.dir, runId).checks.map(({ place }) => place);
  const notInTheFiles = (name: string) =>
    `If something else than the files is the reason, such as a sandbox, an old login or a service that was down, settle that and run ${name} again: oma agent resume s1 --no-agents --rerun-failed`;

  beforeEach(() => {
    stderr = vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  describe("in the sandbox of an agent", () => {
    beforeEach(() => plan([net]));

    it("runs once more for whoever finishes the run outside of it", async () => {
      enter("codex");
      const run = verified();
      enter();
      expect(await app.settle(run)).toMatchObject({
        checksRun: 1,
        run: {
          status: "completed",
          recheck: {
            because: `net failed with exit code 1 in the session of ${CODEX}`,
            changed: [],
          },
        },
      });
      expect(places(run)).toEqual([CODEX, undefined]);
    });

    it.each([
      ["verify", 0, "", () => verified()],
      ["finish", 1, " in a recheck", () => app.begin()],
    ])(
      "is refused there and runs once more outside (%s)",
      async (_, checksRun, how, work) => {
        enter("codex");
        const failed = `net failed with exit code 1${how} in the session of ${CODEX}`;
        expect(await app.settle(work())).toMatchObject({
          checksRun,
          run: {
            status: "failed",
            unresolved: [
              `Verification failed or evidence became stale: ${failed}`,
            ],
          },
        });
        expect(said()).toContain(notInTheFiles("net"));
        expect(app.resume()).toMatchObject({
          status: "ready",
          due: "agent",
          reason: `The last run is failed: ${failed}. ${notInTheFiles("net")}`,
        });

        enter("claude", false);
        expect(app.resume()).toMatchObject({
          status: "ready",
          due: "recheck",
          reason: `A recheck is due, because ${failed}. OMA runs net once more here`,
        });
        expect(await app.decide()).toMatchObject({
          ok: true,
          checksRun: 1,
          tasks: [{ reason: `Accepted after a recheck, because ${failed}` }],
        });
        // The pass counts everywhere, so nobody takes the claim back.
        enter("codex");
        expect(await app.decide()).toMatchObject({ ok: true, checksRun: 0 });
      },
    );

    it("does not take an accepted claim back for good", async () => {
      expect((await app.settle(verified())).run.status).toBe("completed");
      app.write("README.md", "changed\n");
      enter("codex");
      expect(await app.decide()).toMatchObject({ ok: false, checksRun: 1 });
      enter();
      expect(await app.decide()).toMatchObject({ ok: true, checksRun: 1 });
    });

    it("runs once more for the parent of a spawned agent, also of the same vendor", async () => {
      plan([db]);
      enter("codex", false);
      const run = app.begin();
      updateAgentRun(app.dir, run.runId, (record) => {
        record.vendor = "codex";
        record.runnerPid = process.pid;
      });
      verifyRequiredChecks(app.dir, run.runId);
      vi.stubEnv("DB_IS_UP", "1");
      expect(await app.settle(run)).toMatchObject({
        checksRun: 1,
        run: { status: "completed" },
      });
      expect(places(run)).toEqual(["codex (spawned)", "codex"]);
    });
  });

  it("runs once in each place, and nowhere again after it failed outside", async () => {
    plan([check("bad", "-e", "process.exit(3)")], { retry_policy: "manual" });
    enter("codex");
    const run = verified();
    expect(await app.settle(run)).toMatchObject({ checksRun: 0 });
    const decide = async (vendor?: "codex" | "claude") => {
      enter(vendor);
      const { checksRun, tasks } = await app.decide();
      return [checksRun, tasks[0]?.reason.split(". ")[1]];
    };
    const twice = `The last run is failed: bad failed with exit code 3 in a recheck in the session of ${CLAUDE}, and before that in the session of ${CODEX}`;
    expect(await decide("claude")).toEqual([1, twice]);
    expect(await decide("codex")).toEqual([0, twice]);
    expect(await decide("claude")).toEqual([0, twice]);
    const everywhere = `The last run is failed: bad failed with exit code 3 in a recheck, and before that in the sessions of ${CODEX} and ${CLAUDE}`;
    expect(await decide()).toEqual([1, everywhere]);
    expect(await decide("claude")).toEqual([0, everywhere]);
    expect(await decide()).toEqual([0, everywhere]);
    expect(places(run)).toEqual([CODEX, CLAUDE, undefined]);
  });

  it("is the last word in the record of an older release", async () => {
    // Without inputs, because old receipts do not say what changed around them.
    plan([net], { inputs: undefined });
    enter("codex");
    const run = verified();
    app.finish(run);
    app.age(run);
    enter();
    expect(await app.decide()).toMatchObject({
      ok: false,
      checksRun: 0,
      tasks: [
        { due: "agent", reason: expect.stringContaining(notInTheFiles("net")) },
      ],
    });
  });

  it("is the last word when no check of the plan failed, but another command", async () => {
    plan([net]);
    const command = [...net.command.slice(0, 2), "process.exit(6)"];
    enter("codex", false);
    const run = verified();
    verifyAgentRun(app.dir, run.runId, command);
    await app.settle(run);
    enter();
    for (const rerunFailed of [false, true])
      expect(await app.decide({ rerunFailed })).toMatchObject({
        checksRun: 0,
        tasks: [
          {
            due: "agent",
            reason: `The last run is failed: ${command.join(" ")} failed with exit code 6 in the session of codex`,
          },
        ],
      });
  });

  describe("that somebody wants to run again", () => {
    const planned = () =>
      planSessionResume(app.dir, "s1", { rerunFailed: true });
    beforeEach(async () => {
      plan([db]);
      await app.settle(verified());
    });

    it("runs again, and the record says that somebody has asked", async () => {
      vi.stubEnv("DB_IS_UP", "1");
      const dispatch = vi.fn(async () => 0);
      expect(await app.decide()).toMatchObject({
        checksRun: 0,
        tasks: [
          {
            due: "agent",
            reason: `The last run is failed: db failed with exit code 1. ${notInTheFiles("db")}`,
          },
        ],
      });
      const because =
        "db failed with exit code 1, and somebody has asked to run it again";
      expect(planned().tasks).toMatchObject([
        { due: "recheck", reason: `A recheck is due, because ${because}` },
      ]);
      expect(await app.decide({ rerunFailed: true, dispatch })).toMatchObject({
        ok: true,
        checksRun: 1,
        tasks: [{ reason: `Accepted after a recheck, because ${because}` }],
      });
      expect(dispatch).not.toHaveBeenCalled();
      expect(app.resume()).toMatchObject({
        status: "reused",
        reason: expect.stringContaining(`because ${because}`),
      });
    });

    it("runs again before an agent starts, and fails for this place", async () => {
      enter("codex");
      const dispatch = vi.fn(async () => 1);
      const report = await app.decide({ rerunFailed: true, dispatch });
      expect(dispatch).toHaveBeenCalledOnce();
      expect(report).toMatchObject({ ok: false, checksRun: 1 });
      expect(planned().tasks).toMatchObject([{ due: "recheck" }]);
      expect(await app.decide()).toMatchObject({ ok: false, checksRun: 0 });
    });
  });
});
