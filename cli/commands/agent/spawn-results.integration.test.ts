import { EventEmitter } from "node:events";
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
import { reviewerLaunch } from "../../io/runtime-dispatch/reviewer-launch.js";
import { loadSessionUsage } from "../../io/session-cost.js";
import { writeTestPlan } from "../../state/__fixtures__/task-contract.js";
import {
  claimPath,
  listAgentRuns,
  verifyAgentRun,
} from "../../state/agent-results.js";
import { checkStatus, spawnAgent } from "./spawn-status.js";

vi.mock("../../io/owned-process.js", async () =>
  (await import("../../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../../io/subagent-process.js", async () =>
  (
    await import("../../test/agent-execution-fixture.js")
  ).subagentProcessFixture(),
);

const fakeSpawn = vi.hoisted(() => vi.fn());
const fakePlanDispatch = vi.hoisted(() =>
  vi.fn(() => ({
    mode: "native",
    runtimeVendor: "codex",
    targetVendor: "codex",
    reason: "test",
    invocation: { command: "unused", args: [] as string[], env: {} },
  })),
);
vi.mock("node:child_process", async (original) => ({
  ...(await original<typeof import("node:child_process")>()),
  spawn: fakeSpawn,
}));
vi.mock("../../platform/agent-config.js", () => ({
  resolveVendor: (_role: string, vendor = "codex") => ({ vendor, config: {} }),
  loadExecutionProtocol: () => "",
  loadAgentPersona: () => "",
  resolvePromptContent: (text: string) => text,
  resolvePromptFlag: () => "-p",
}));
vi.mock("../../io/runtime-dispatch.js", () => ({
  planDispatch: fakePlanDispatch,
}));
// Its own tests say what each CLI gets.
vi.mock("../../io/runtime-dispatch/reviewer-launch.js", async (original) => ({
  ...(await original<
    typeof import("../../io/runtime-dispatch/reviewer-launch.js")
  >()),
  reviewerLaunch: vi.fn(() => ({ args: [], env: {} })),
}));

describe("spawn structured result integration", () => {
  let root: string;
  let child: EventEmitter & { pid: number };
  beforeEach(() => {
    // These result-contract tests do not exercise the user's memory daemon.
    vi.stubEnv("OMA_NO_AGENTMEMORY", "1");
    root = mkdtempSync(join(tmpdir(), "oma-spawn-result-"));
    writeTestPlan(root, ["T1", "qa-reviewer"]);
    child = Object.assign(new EventEmitter(), { pid: 424242 });
    fakeSpawn.mockReset().mockReturnValue(child);
    fakePlanDispatch.mockReset();
    fakePlanDispatch.mockReturnValue({
      mode: "native",
      runtimeVendor: "codex",
      targetVendor: "codex",
      reason: "test",
      invocation: { command: "unused", args: [] as string[], env: {} },
    });
    vi.spyOn(process, "cwd").mockReturnValue(root);
    vi.spyOn(process, "exit").mockImplementation(() => undefined as never);
    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    for (const run of listAgentRuns(root)) {
      for (const suffix of ["log", "stderr.log"]) {
        rmSync(
          join(
            tmpdir(),
            `subagent-${run.sessionId}-${run.agentId}-${run.runId}.${suffix}`,
          ),
          { force: true },
        );
      }
    }
    rmSync(root, { recursive: true, force: true });
    for (const suffix of ["log", "pid", "status"])
      rmSync(join(tmpdir(), `subagent-s1-qa-reviewer.${suffix}`), {
        force: true,
      });
  });
  it("does not label a native exit zero without a claim as completed", async () => {
    vi.mocked(process.exit).mockImplementation(() => undefined as never);
    await spawnAgent("qa-reviewer", "Review", "s1", root);
    child.emit("exit", 0);
    // The exit handler finalizes the run on disk first; under a loaded
    // parallel suite that outlasts waitFor's 1s default.
    await vi.waitFor(() => expect(process.exit).toHaveBeenCalledWith(3), {
      timeout: 10_000,
    });
    const run = listAgentRuns(root)[0];
    if (!run) throw new Error("Run was not registered");
    expect(run.status).toBe("partial");
    expect(process.exit).toHaveBeenCalledWith(3);
    // Exit code 3 alone does not say what is missing.
    const message = vi.mocked(console.error).mock.calls.flat().join("\n");
    expect(message).toContain(
      "The task is partial: Missing or invalid structured result",
    );
    expect(message).toContain(`Result file: ${claimPath(root, run.runId)}`);
  });

  it("names the program that could not be started", async () => {
    fakeSpawn.mockReturnValue(new EventEmitter());
    vi.mocked(process.exit).mockImplementation(() => {
      throw new Error("process.exit");
    });
    await expect(
      spawnAgent("qa-reviewer", "Review", "s1", root),
    ).rejects.toThrow("process.exit");
    expect(vi.mocked(console.error).mock.calls.flat().join("\n")).toContain(
      "Could not start `unused`. Is it installed and on PATH?",
    );
  });

  it("finds a run under the short and the long name of its role", async () => {
    await spawnAgent("qa-reviewer", "Review", "s1", root);
    const log = vi.mocked(console.log).mockClear();
    await checkStatus("s1", ["qa-reviewer", "qa", "mobile"], root);
    expect(log.mock.calls.flat()).toEqual([
      "qa-reviewer:running",
      "qa:running",
      "mobile:not-found",
    ]);
    child.emit("exit", 0);
    await vi.waitFor(() => expect(process.exit).toHaveBeenCalledWith(3), {
      timeout: 10_000,
    });
  });

  it("keeps concurrent same-agent stdout and native usage bound to each launch", async () => {
    const vendorHome = mkdtempSync(join(tmpdir(), "oma-spawn-native-"));
    const first = Object.assign(new EventEmitter(), { pid: 111111 });
    const second = Object.assign(new EventEmitter(), { pid: 222222 });
    fakeSpawn.mockReturnValueOnce(first).mockReturnValueOnce(second);
    fakePlanDispatch.mockReturnValue({
      mode: "native",
      runtimeVendor: "codex",
      targetVendor: "codex",
      reason: "test",
      invocation: {
        command: "unused",
        args: [],
        env: { CODEX_HOME: vendorHome },
      },
    });
    vi.mocked(process.exit).mockImplementation(() => undefined as never);
    const sessionIds = [
      "aaaaaaaa-1111-2222-3333-000000000001",
      "aaaaaaaa-1111-2222-3333-000000000002",
    ];
    try {
      await spawnAgent(
        "qa-reviewer",
        "Review first",
        "s1",
        root,
        undefined,
        undefined,
        undefined,
        true,
        "T1",
      );
      await spawnAgent(
        "qa-reviewer",
        "Review second",
        "s1",
        root,
        undefined,
        undefined,
        undefined,
        true,
        "qa-reviewer",
      );
      const options = fakeSpawn.mock.calls
        .slice(-2)
        .map((call) => call[2] as { stdio: [string, number, number] });
      mkdirSync(join(vendorHome, "sessions"), { recursive: true });
      for (const [index, id] of sessionIds.entries()) {
        const timestamp = new Date().toISOString();
        const rows = [
          { type: "session_meta", payload: { id, timestamp, cwd: root } },
          {
            type: "response_item",
            timestamp,
            payload: {
              type: "message",
              role: "assistant",
              content: [{ type: "output_text", text: "done" }],
            },
          },
          {
            type: "event_msg",
            timestamp,
            payload: {
              type: "token_count",
              info: {
                last_token_usage: {
                  input_tokens: 100 * (index + 1),
                  output_tokens: 10 * (index + 1),
                },
              },
            },
          },
        ];
        writeFileSync(
          join(vendorHome, "sessions", `rollout-${id}.jsonl`),
          `${rows.map((row) => JSON.stringify(row)).join("\n")}\n`,
        );
        const output = options[index];
        if (!output) throw new Error("Missing child output descriptor");
        writeFileSync(
          output.stdio[1],
          `${JSON.stringify({ type: "thread.started", thread_id: id })}\n`,
        );
      }
      first.emit("exit", 0);
      second.emit("exit", 0);
      await vi.waitFor(() =>
        expect(
          loadSessionUsage("s1", root).map((record) => record.tokens),
        ).toEqual([110, 220]),
      );
      const usage = loadSessionUsage("s1", root);
      expect(usage).toHaveLength(2);
      expect(usage.map((record) => record.vendorSid)).toEqual(sessionIds);
      expect(usage.map((record) => record.tokens)).toEqual([110, 220]);
      expect(new Set(usage.map((record) => record.runId)).size).toBe(2);
    } finally {
      rmSync(vendorHome, { recursive: true, force: true });
    }
  });

  describe("with --read-only", () => {
    const review = (vendor?: string) =>
      spawnAgent(
        "qa-reviewer",
        "Review",
        // The reviews of a workflow run in a session without a plan.
        "s1-reviews",
        root,
        vendor,
        undefined,
        undefined,
        true,
        "verify",
      );
    /** Ends the agent after it has written `output` into its log. */
    const end = async (output: string) => {
      const options = fakeSpawn.mock.calls.at(-1)?.[2] as {
        stdio: [string, number, number];
      };
      writeFileSync(options.stdio[1], output);
      child.emit("exit", 0);
      const exit = vi.mocked(process.exit);
      await vi.waitUntil(() => exit.mock.calls.length > 0, { timeout: 10_000 });
      const run = listAgentRuns(root)[0];
      if (!run) throw new Error("Run was not registered");
      return { run, exitCode: exit.mock.calls[0]?.[0] };
    };

    it("saves the last message of the agent as the report of its run", async () => {
      await review("qwen");
      const claim = {
        status: "completed",
        changedFiles: [],
        unresolved: [],
        notes: ["Lighthouse is not installed here"],
        artifacts: [],
        verificationSkipped: "Read the diff; a review runs no checks",
      };
      const answer = `## Review Result: PASS\n\nOMA_RESULT_JSON: ${JSON.stringify(claim)}`;
      const { run, exitCode } = await end(
        JSON.stringify([
          { type: "system" },
          { type: "result", is_error: false, result: answer },
        ]),
      );

      expect(exitCode).toBe(0);
      expect(run.status).toBe("completed");
      const report = join(
        root,
        `.agents/results/result-qa-reviewer-verify-${run.runId}-s1-reviews.md`,
      );
      expect(readFileSync(report, "utf8")).toBe("## Review Result: PASS\n");
      const said = vi.mocked(console.log).mock.calls.flat();
      expect(said.join("\n")).toContain(`Report: ${report}`);
      expect(said).toContain(
        "[qa-reviewer] Note: Lighthouse is not installed here",
      );
      expect(JSON.stringify(fakePlanDispatch.mock.calls.at(-1))).toContain(
        "Your last message is saved as the report of this run",
      );
    });

    it("says why Grok ended the agent early", async () => {
      await review("grok");
      const { run, exitCode } = await end(
        "permission required: Execute `rm b.txt` was not run, as a headless run cannot ask for approval\n",
      );

      expect(exitCode).toBe(3);
      expect(run).toMatchObject({
        status: "partial",
        unresolved: ["Grok stopped at a command that a reviewer may not run."],
      });
    });

    it("starts nothing when the CLI is too old for it", async () => {
      vi.mocked(reviewerLaunch).mockImplementationOnce(() => {
        throw new Error("Update it first.");
      });

      await expect(review("claude")).rejects.toThrow("Update it first.");
      expect(fakeSpawn).not.toHaveBeenCalled();
      expect(listAgentRuns(root)[0]?.status).toBe("failed");
    });
  });

  it("places a single OpenCode wrapper in the requested workspace", async () => {
    const workspace = join(root, "single-workspace");
    mkdirSync(workspace);
    fakePlanDispatch.mockReturnValue({
      mode: "external",
      runtimeVendor: "codex",
      targetVendor: "opencode",
      reason: "test",
      invocation: {
        command: "opencode",
        args: ["run", "--agent", "qa-reviewer", "--dir", workspace, "Review"],
        env: {},
      },
    });
    vi.mocked(process.exit).mockImplementation(() => undefined as never);
    await spawnAgent("qa-reviewer", "Review", "s1", workspace);
    const args = fakeSpawn.mock.calls.at(-1)?.[1] as string[];
    const name = args[args.indexOf("--agent") + 1];
    const wrapperPath = join(workspace, ".opencode", "agents", `${name}.md`);
    expect(existsSync(wrapperPath)).toBe(true);
    expect(existsSync(join(root, ".opencode"))).toBe(false);
    expect(fakeSpawn.mock.calls.at(-1)?.[2]).toMatchObject({ cwd: workspace });
    child.emit("exit", 0);
    await vi.waitFor(() => expect(process.exit).toHaveBeenCalledWith(3));
    expect(existsSync(wrapperPath)).toBe(false);
  });

  it("finalizes a verified claim using the actual child exit code", async () => {
    await spawnAgent(
      "qa-reviewer",
      "Review",
      "s1",
      root,
      undefined,
      undefined,
      undefined,
      false,
      "T1",
    );
    const run = listAgentRuns(root)[0];
    if (!run) throw new Error("Run was not registered");
    verifyAgentRun(root, run.runId, [
      process.execPath,
      "-e",
      "process.exit(0)",
    ]);
    writeFileSync(
      claimPath(root, run.runId),
      JSON.stringify({
        status: "completed",
        changedFiles: [],
        unresolved: [],
        artifacts: [],
      }),
    );
    child.emit("exit", 0);
    await vi.waitFor(() => expect(process.exit).toHaveBeenCalledWith(0));
    expect(listAgentRuns(root)[0]).toMatchObject({
      status: "completed",
      taskId: "T1",
      exitCode: 0,
    });
    expect(process.exit).toHaveBeenCalledWith(0);
  });

  describe("when the agent left out the checks", () => {
    /** The agent claims its work and ends. Its checks have not run. */
    const claimWithoutChecks = async (recheck?: boolean) => {
      await spawnAgent(
        "qa-reviewer",
        "Review",
        "s1",
        root,
        undefined,
        undefined,
        undefined,
        false,
        "T1",
        undefined,
        undefined,
        0,
        undefined,
        [],
        {},
        undefined,
        { recheck },
      );
      const run = listAgentRuns(root)[0];
      if (!run) throw new Error("Run was not registered");
      const claim = {
        status: "completed",
        changedFiles: [],
        unresolved: [],
        artifacts: [],
      };
      writeFileSync(claimPath(root, run.runId), JSON.stringify(claim));
      fakeSpawn.mockClear();
      child.emit("exit", 0);
      const exit = vi.mocked(process.exit);
      await vi.waitUntil(() => exit.mock.calls.length > 0, { timeout: 10_000 });
      return exit.mock.calls[0]?.[0];
    };

    it("runs them, and says that the agent is running until then", async () => {
      const log = vi.mocked(console.log);
      let during: unknown[] = [];
      fakeSpawn.mockReturnValueOnce(child).mockImplementation(() => {
        const check = Object.assign(new EventEmitter(), { pid: 434343 });
        setImmediate(async () => {
          log.mockClear();
          await checkStatus("s1", ["qa-reviewer"], root);
          during = log.mock.calls.flat();
          check.emit("exit", 0);
        });
        return check;
      });
      expect(await claimWithoutChecks()).toBe(0);
      expect(during).toEqual(["qa-reviewer:running"]);
      expect(fakeSpawn).toHaveBeenCalledOnce();
      expect(listAgentRuns(root)[0]).toMatchObject({
        status: "completed",
        unresolved: [],
        checks: [{ checkId: "acceptance", exitCode: 0, recheck: true }],
      });
    });

    it("starts none of them with --no-recheck", async () => {
      expect(await claimWithoutChecks(false)).toBe(3);
      expect(fakeSpawn).not.toHaveBeenCalled();
      expect(listAgentRuns(root)[0]).toMatchObject({
        status: "partial",
        unresolved: ["Missing declared checks: acceptance has not run"],
      });
      expect(vi.mocked(console.error).mock.calls.flat().join("\n")).toContain(
        "Nobody has checked this: acceptance has not run. To run the checks and decide: oma agent resume s1 --no-agents",
      );
    });
  });
});
