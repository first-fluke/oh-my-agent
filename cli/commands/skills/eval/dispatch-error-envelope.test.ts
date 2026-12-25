import { tmpdir } from "node:os";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runEvalDispatch, warnOnErrorEnvelope } from "./dispatch.js";
import { collectLiveRollouts } from "./rollouts.js";
import { skillVersion } from "./skill-version.js";
import type { LiveDispatchFn, TaskFixture } from "./types.js";

describe("warnOnErrorEnvelope", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("warns on a claude error envelope that exited 0 (session limit 429)", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const envelope = JSON.stringify({
      is_error: true,
      api_error_status: 429,
      result: "You've hit your session limit · resets 6:40pm",
      type: "result",
    });

    expect(warnOnErrorEnvelope(envelope)).toBe(true);
    expect(warnSpy).toHaveBeenCalledWith(expect.stringContaining("HTTP 429"));
    expect(warnSpy).toHaveBeenCalledWith(
      expect.stringContaining("session limit"),
    );
  });

  it("stays silent for a successful envelope", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    const envelope = JSON.stringify({
      is_error: false,
      result: "the answer",
      type: "result",
    });

    expect(warnOnErrorEnvelope(envelope)).toBe(false);
    expect(warnSpy).not.toHaveBeenCalled();
  });

  it("stays silent for plain-text and malformed output", async () => {
    const warnSpy = vi.spyOn(console, "warn").mockImplementation(() => {});
    expect(warnOnErrorEnvelope("plain text answer")).toBe(false);
    expect(warnOnErrorEnvelope("{not json")).toBe(false);
    expect(warnSpy).not.toHaveBeenCalled();
  });

  it("reports a CLI that ends before it has read its prompt", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    await expect(
      runEvalDispatch(
        {
          command: process.execPath,
          args: ["-e", "process.exit(3)"],
          env: process.env,
          input: "x".repeat(1_000_000),
        },
        tmpdir(),
        "prompt",
        null,
      ),
    ).rejects.toThrow("exit 3");
  });

  it("returns the answer of a successful vendor envelope and the time that it took", async () => {
    const detailed = await runEvalDispatch(
      {
        command: process.execPath,
        args: [
          "-e",
          "process.stdout.write(JSON.stringify({type:'result',is_error:false,subagent_stats:{failed:0},result:'the answer',total_cost_usd:0.02,duration_ms:0,usage:{input_tokens:5,output_tokens:6}}))",
        ],
        env: process.env,
        outputKind: "vendor-envelope",
      },
      tmpdir(),
      "prompt",
      null,
    );
    expect(detailed).toEqual({
      output: "the answer",
      usage: {
        status: "actual",
        inputTokens: 5,
        outputTokens: 6,
        costUsd: 0.02,
        durationMs: expect.any(Number),
        model: null,
      },
    });
    expect(detailed.usage.durationMs).toBeGreaterThan(0);
  });

  it("rejects an API error envelope even when the process exits successfully", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    await expect(
      runEvalDispatch(
        {
          command: process.execPath,
          args: [
            "-e",
            "process.stdout.write(JSON.stringify({is_error:true,result:'EXPECTED partial output',api_error_status:429}))",
          ],
          env: process.env,
        },
        tmpdir(),
        "prompt",
        null,
      ),
    ).rejects.toThrow("API error envelope");
  });

  it("excludes both arms when an answer or judge dispatch fails", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const task: TaskFixture = {
      id: "dispatch-error",
      skill: "skill-x",
      domain: "test",
      prompt: "Return EXPECTED",
      checker: { type: "assert", expect_contains: ["EXPECTED"] },
      weight: 1,
    };
    const dispatch: LiveDispatchFn = (arm) => {
      if (arm === "treatment") throw new Error("runtime unavailable");
      return "EXPECTED";
    };
    const skill = skillVersion("skill-x", "body");
    const collected = await collectLiveRollouts({
      tasks: [task],
      skill,
      dispatchFn: dispatch,
    });
    try {
      expect(collected.rollouts).toEqual([]);
    } finally {
      collected.cleanupTmp();
    }
    const judged = await collectLiveRollouts({
      tasks: [{ ...task, checker: { type: "judge" } }],
      skill,
      dispatchFn: () => "EXPECTED",
      judgeFn: () => {
        throw new Error("judge unavailable");
      },
    });
    try {
      expect(judged.rollouts).toEqual([]);
    } finally {
      judged.cleanupTmp();
    }
  });
});
