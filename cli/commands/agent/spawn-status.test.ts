import * as child_process from "node:child_process";
import type * as fs from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as orca from "../../io/orca-subagent.js";
import { stopOwnedProcess } from "../../io/owned-process.js";
import { forgetSubagentProcess } from "../../io/subagent-process.js";
import * as agentConfig from "../../platform/agent-config.js";
import { beginAgentRun } from "../../state/agent-results.js";
import * as events from "../../state/events.js";
import { spawnAgent } from "./spawn-status.js";

vi.mock("../../io/session-execution.js", async (original) => ({
  ...(await original<typeof import("../../io/session-execution.js")>()),
  SessionExecution: (await import("../../test/agent-execution-fixture.js"))
    .FixtureSessionExecution,
}));
vi.mock("../../io/owned-process.js", async () =>
  (await import("../../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../../io/subagent-process.js", async () =>
  (
    await import("../../test/agent-execution-fixture.js")
  ).subagentProcessFixture(),
);

// Dispatch tests isolate the evidence store; real filesystem behavior is covered
// in state/agent-results.test.ts and agent/results.integration.test.ts.
vi.mock("../../state/agent-results.js", () => ({
  beginAgentRun: vi.fn(() => ({
    runId: "test-run",
    taskId: "task",
    sessionId: "session1",
  })),
  agentResultInstructions: vi.fn(() => ""),
  finishAgentRun: vi.fn(),
  listAgentRuns: vi.fn(() => []),
  resultEvidenceValid: vi.fn(() => true),
}));
vi.mock("../../state/recheck.js", () => ({
  finishAndDecide: vi.fn(async (_root, _id, code) => ({
    run: { status: code === 0 ? "completed" : "failed", unresolved: [] },
  })),
}));
vi.mock("../../state/events.js", () => ({
  emitEvent: vi.fn(),
  emitEventWithMemory: vi.fn(),
}));

vi.mock("../../platform/context-loader.js", async (original) => ({
  ...(await original<typeof import("../../platform/context-loader.js")>()),
  loadGraphContext: () => "",
}));

// Normalize Windows backslashes for cross-platform path string checks.
const n = (s: string) => s.replace(/\\/g, "/");

const mockFsFunctions = vi.hoisted(() => ({
  existsSync: vi.fn(),
  readFileSync: vi.fn(),
  writeFileSync: vi.fn(),
  unlinkSync: vi.fn(),
  openSync: vi.fn(),
  closeSync: vi.fn(),
  statSync: vi.fn(),
  lstatSync: vi.fn(),
  mkdirSync: vi.fn(),
  readdirSync: vi.fn(),
  appendFileSync: vi.fn(),
  copyFileSync: vi.fn(),
}));

vi.mock("node:fs", async () => ({
  default: mockFsFunctions,
  ...mockFsFunctions,
}));

vi.mock("../../io/worktree.js", () => ({
  createWorktree: vi.fn(() => ({
    path: "/tmp/oma-worktree",
    branch: "oma/session1/agent1",
    base: "main",
  })),
  formatWorktreeSummary: vi.fn(() => ""),
}));

vi.mock("node:child_process", () => ({
  spawn: vi.fn(),
  execSync: vi.fn(),
}));

describe("agent/spawn-status.ts", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(events.emitEventWithMemory).mockResolvedValue({
      eventId: "memory-1",
      writerPid: process.pid,
      sid: "session1",
      ts: "2026-10-02T00:00:00.000Z",
      kind: "blocker.raised",
    });
    vi.stubEnv("OMA_RUNTIME_VENDOR", "");
    vi.stubEnv("CODEX_CI", "");
    vi.stubEnv("CODEX_THREAD_ID", "");
    vi.stubEnv("CLAUDECODE", "");
    vi.stubEnv("OMA_ORCA_SUBAGENTS", "0");
    vi.spyOn(process, "kill").mockImplementation(() => true);
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
  });

  it("preserves verified product success while reporting unverified process cleanup", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.readFileSync.mockReturnValue("");
    mockFsFunctions.openSync.mockReturnValue(123);
    let exitHandler: ((code: number | null) => void) | undefined;
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 12345,
      on: vi.fn((event, handler) => {
        if (event === "exit") exitHandler = handler;
      }),
    } as unknown as child_process.ChildProcess);
    vi.mocked(stopOwnedProcess).mockResolvedValueOnce({
      stopped: false,
      survivingPids: [],
      survivingResources: ["process-tree:12345"],
      limitations: ["Tree inspection unavailable"],
    });
    const warning = vi.spyOn(console, "error").mockImplementation(() => {});
    const exit = vi
      .spyOn(process, "exit")
      .mockImplementation(() => undefined as never);
    await spawnAgent("agent1", "work", "session1", "/tmp");
    exitHandler?.(0);
    await vi.waitFor(() => expect(exit).toHaveBeenCalledWith(0));
    expect(warning).toHaveBeenCalledWith(
      expect.stringContaining("Process termination unconfirmed"),
    );
    expect(forgetSubagentProcess).not.toHaveBeenCalled();
    expect(mockFsFunctions.unlinkSync).not.toHaveBeenCalled();
  });

  it("persists an incomplete-result summary and waits for memory before exit", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.readFileSync.mockReturnValue("");
    mockFsFunctions.openSync.mockReturnValue(123);
    let exitHandler: ((code: number | null) => void) | undefined;
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 12345,
      on: vi.fn((event, handler) => {
        if (event === "exit") exitHandler = handler;
      }),
    } as unknown as child_process.ChildProcess);
    let finishMemory!: (event: events.OmaEvent) => void;
    const pending = new Promise<events.OmaEvent>((resolve) => {
      finishMemory = resolve;
    });
    vi.mocked(events.emitEventWithMemory).mockReturnValue(pending);
    const exitSpy = vi
      .spyOn(process, "exit")
      .mockImplementation(() => undefined as never);
    await spawnAgent("agent1", "work", "session1", "/tmp");
    exitHandler?.(1);
    await vi.waitFor(() =>
      expect(events.emitEventWithMemory).toHaveBeenCalled(),
    );
    expect(events.emitEventWithMemory).toHaveBeenCalledWith(
      expect.any(String),
      "session1",
      expect.objectContaining({
        kind: "blocker.raised",
        payload: expect.objectContaining({
          code: "spawn.incomplete-result",
          summary: expect.stringContaining("agent1"),
        }),
      }),
    );
    expect(exitSpy).not.toHaveBeenCalled();
    finishMemory({
      eventId: "memory-1",
      writerPid: process.pid,
      sid: "session1",
      ts: "2026-10-02T00:00:00.000Z",
      kind: "blocker.raised",
    });
    await vi.waitFor(() => expect(exitSpy).toHaveBeenCalledWith(1));
  });

  it("copies the git-ignored plan into an isolated worktree before the run begins", async () => {
    const plan = ".agents/results/plan-session1.json";
    mockFsFunctions.existsSync.mockImplementation((file: string) =>
      n(String(file)).endsWith(plan),
    );
    mockFsFunctions.readFileSync.mockReturnValue("");
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(beginAgentRun).mockImplementationOnce(() => {
      const [from, to] = mockFsFunctions.copyFileSync.mock.calls[0] ?? [];
      expect(n(String(from))).toBe(n(join(process.cwd(), plan)));
      expect(n(String(to))).toContain(`/tmp/oma-worktree/${plan}`);
      return { runId: "test-run" } as ReturnType<typeof beginAgentRun>;
    });
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 12345,
      on: vi.fn(),
    } as unknown as child_process.ChildProcess);

    await spawnAgent(
      "agent1",
      "work",
      "session1",
      ".",
      undefined,
      undefined,
      "worktree",
    );

    expect(mockFsFunctions.copyFileSync).toHaveBeenCalledOnce();
  });

  it.each([
    [1, ["src/a.ts"], "Simple"],
    [1, undefined, "Medium"],
    [3, ["src/a.ts"], "Medium"],
    [5, ["src/a.ts"], "Complex"],
  ])(
    "sizes a task with %i criteria and inputs %j as %s",
    async (criteria, inputs, difficulty) => {
      mockFsFunctions.existsSync.mockReturnValue(false);
      mockFsFunctions.readFileSync.mockReturnValue("");
      mockFsFunctions.openSync.mockReturnValue(123);
      vi.mocked(beginAgentRun).mockReturnValueOnce({
        runId: "test-run",
        contract: {
          acceptance_criteria: Array.from({ length: criteria }, (_, i) => ({
            id: `AC-${i}`,
            description: "done",
          })),
          inputs,
        },
      } as ReturnType<typeof beginAgentRun>);
      vi.mocked(child_process.spawn).mockReturnValue({
        pid: 12345,
        on: vi.fn(),
      } as unknown as child_process.ChildProcess);
      const log = vi.spyOn(console, "log").mockImplementation(() => {});

      await spawnAgent("agent1", "work", "session1", "/tmp");

      expect(log).toHaveBeenCalledWith(
        expect.stringContaining(`Difficulty: ${difficulty}`),
      );
    },
  );

  it("starts Orca tracking after spawn and drains Stop before runner exit", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.readFileSync.mockReturnValue("");
    mockFsFunctions.openSync.mockReturnValue(123);
    const start = vi.fn();
    let completeStop!: () => void;
    const pendingStop = new Promise<void>((resolve) => {
      completeStop = resolve;
    });
    const stop = vi.fn(() => pendingStop);
    vi.spyOn(orca, "createOrcaSubagent").mockReturnValue({
      childEnv: { PATH: "/isolated/bin" },
      start,
      stop,
    });
    let exitHandler: ((code: number | null) => void) | undefined;
    vi.mocked(child_process.spawn).mockImplementation(() => {
      expect(start).not.toHaveBeenCalled();
      return {
        pid: 12345,
        on: vi.fn((event, handler) => {
          if (event === "exit") exitHandler = handler;
        }),
      } as unknown as child_process.ChildProcess;
    });
    const exitSpy = vi
      .spyOn(process, "exit")
      .mockImplementation(() => undefined as never);
    await spawnAgent("agent1", "work", "session1", "/tmp");
    expect(start).toHaveBeenCalledOnce();
    expect(child_process.spawn).toHaveBeenCalledWith(
      expect.any(String),
      expect.any(Array),
      expect.objectContaining({ env: { PATH: "/isolated/bin" } }),
    );
    exitHandler?.(0);
    await vi.waitFor(() => expect(stop).toHaveBeenCalled());
    expect(exitSpy).not.toHaveBeenCalled();
    completeStop();
    await pendingStop;
    await vi.waitFor(() => expect(exitSpy).toHaveBeenCalledWith(0));
  });

  it("exits if spawn returns no pid", async () => {
    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      return n(target).endsWith("/tmp");
    });
    mockFsFunctions.statSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).endsWith("/tmp")) {
        return { isDirectory: () => true, isFile: () => false };
      }
      return { isDirectory: () => false, isFile: () => false };
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: undefined, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    const exitSpy = vi
      .spyOn(process, "exit")
      .mockImplementation(
        (_code?: string | number | null | undefined): never => {
          throw new Error("exit");
        },
      );

    await expect(
      spawnAgent("agent1", "prompt.md", "session1", "/tmp"),
    ).rejects.toThrow("exit");
    expect(exitSpy).toHaveBeenCalledWith(1);
  });

  it("spawns process and writes PID", async () => {
    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("user-preferences.yaml")) return false;
      if (n(target).includes("cli-config.yaml")) return false;
      if (
        n(target).includes(".agents/skills/_shared/runtime/result-contract.md")
      ) {
        return true;
      }
      if (n(target).includes("prompt.md")) return true;
      if (n(target).endsWith("/tmp")) return true;
      return false;
    });
    mockFsFunctions.statSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("prompt.md")) {
        return { isDirectory: () => false, isFile: () => true };
      }
      if (n(target).endsWith("/tmp")) {
        return { isDirectory: () => true, isFile: () => false };
      }
      return { isDirectory: () => false, isFile: () => false };
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("prompt.md")) return "prompt content";
      if (
        n(target).includes(".agents/skills/_shared/runtime/result-contract.md")
      ) {
        return "execution protocol";
      }
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 12345, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent("agent1", "prompt.md", "session1", "/tmp");

    expect(child_process.spawn).toHaveBeenCalledWith(
      "claude",
      expect.arrayContaining([
        "-p",
        expect.stringContaining("prompt content\n\nexecution protocol"),
      ]),
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]tmp(?:[\\/]|$)/),
      }),
    );
    expect(mockFsFunctions.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining(".pid"),
      "12345",
    );
    const spawnOptions = vi.mocked(child_process.spawn).mock.calls[0]?.[2];
    expect(spawnOptions?.stdio?.[1]).toBe(spawnOptions?.stdio?.[2]);
  });

  it("resolves vendor from oma-config.yaml found in parent directory", async () => {
    // codex preset: backend uses openai/gpt-5.3-codex → cli=codex
    const OMA_CONFIG_YAML = ["language: en", "model_preset: codex"].join("\n");

    const cwdSpy = vi
      .spyOn(process, "cwd")
      .mockReturnValue("/project/apps/api");

    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).endsWith("/project/.agents")) return true;
      if (n(target).endsWith("/project/.agents/oma-config.yaml")) return true;
      if (
        n(target).includes("apps/api/.agents") &&
        n(target).includes("oma-config")
      ) {
        return false;
      }
      if (n(target).includes("user-preferences.yaml")) return false;
      if (n(target).includes("cli-config.yaml")) return false;
      if (n(target).endsWith("/project/apps/api")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return OMA_CONFIG_YAML;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 99999, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent(
      "backend",
      "implement feature",
      "session1",
      "/project/apps/api",
    );

    expect(child_process.spawn).toHaveBeenCalledWith(
      "codex",
      expect.arrayContaining([expect.stringContaining("implement feature")]),
      expect.objectContaining({
        cwd: expect.stringMatching(/project[\\/]apps[\\/]api/),
      }),
    );
    expect(vi.mocked(child_process.spawn).mock.calls.at(-1)?.[1]).not.toContain(
      "-p",
    );

    cwdSpy.mockRestore();
  });

  it("routes a per-agent opencode custom model slug to the opencode vendor", async () => {
    // Regression for #544: a custom `models:` entry whose `cli` is opencode must
    // resolve to the opencode vendor via the registry (getModelSpec), NOT to the
    // slug's owner prefix. The slug is keyed `owner/model` (the AgentSpec.model
    // schema requires that form). The prompt must be a trailing positional arg,
    // never paired with -p (which means --password in opencode).
    const OMA_CONFIG_YAML = [
      "language: en",
      "model_preset: antigravity",
      "models:",
      "  opencode-go/deepseek-v4-flash:",
      "    cli: opencode",
      "    cli_model: opencode-go/deepseek-v4-flash",
      '    auth_hint: "OpenCode Go subscription"',
      "    supports:",
      "      effort: null",
      "      apply_patch: false",
      "      task_budget: false",
      "      prompt_cache: false",
      "      computer_use: false",
      "      native_dispatch_from: [opencode]",
      "      api_only: false",
      "agents:",
      "  backend:",
      "    model: opencode-go/deepseek-v4-flash",
    ].join("\n");

    const cwdSpy = vi
      .spyOn(process, "cwd")
      .mockReturnValue("/project/apps/api");

    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).endsWith("/project/.agents")) return true;
      if (n(target).endsWith("/project/.agents/oma-config.yaml")) return true;
      if (n(target).includes("oma-config.yaml")) return false;
      if (n(target).includes("user-preferences.yaml")) return false;
      if (n(target).includes("cli-config.yaml")) return false;
      if (n(target).endsWith("/project/apps/api")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return OMA_CONFIG_YAML;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 77777, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent(
      "backend",
      "implement feature",
      "session1",
      "/project/apps/api",
    );

    const lastCall = vi.mocked(child_process.spawn).mock.calls.at(-1);
    expect(lastCall?.[0]).toBe("opencode");
    const args = lastCall?.[1] as string[];
    // Per-agent model flows from the resolved plan. #583: `--agent` no longer
    // points at the `mode: subagent` persona directly (OpenCode rejects that and
    // falls back to the default agent); it points at a generated primary wrapper.
    expect(args).toEqual(
      expect.arrayContaining([
        "run",
        "-m",
        "opencode-go/deepseek-v4-flash",
        "--agent",
        "oma-spawn-backend-session1",
      ]),
    );
    expect(args).not.toContain("backend");
    // Prompt is the last positional arg and never preceded by -p (=password).
    expect(args).not.toContain("-p");
    expect(args.at(-1)).toContain("implement feature");
    // -m must come before the trailing prompt (not swallowed by the variadic
    // positional).
    expect(args.slice(0, 3)).toEqual([
      "run",
      "-m",
      "opencode-go/deepseek-v4-flash",
    ]);

    // A throwaway primary wrapper was written under .opencode/agents/.
    const wrapperWrite = mockFsFunctions.writeFileSync.mock.calls.find((call) =>
      n(String(call[0])).endsWith(
        "/.opencode/agents/oma-spawn-backend-session1.md",
      ),
    );
    expect(wrapperWrite).toBeDefined();
    expect(String(wrapperWrite?.[1])).toContain("mode: primary");
    expect(String(wrapperWrite?.[1])).toContain('subagent_type: "backend"');

    cwdSpy.mockRestore();
  });

  it("model_preset agent_defaults take precedence over default_cli", async () => {
    // model_preset=claude; default_cli=codex; backend has no agents override.
    // resolveVendor must resolve through the preset (claude), not fall back to
    // default_cli (codex). default_cli is now a non-agent-context global hint only.
    const OMA_CONFIG_YAML = [
      "language: en",
      "model_preset: claude",
      "default_cli: codex",
    ].join("\n");

    const cwdSpy = vi
      .spyOn(process, "cwd")
      .mockReturnValue("/project/apps/api");

    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).endsWith("/project/.agents")) return true;
      if (n(target).endsWith("/project/.agents/oma-config.yaml")) return true;
      if (n(target).includes("oma-config.yaml")) return false;
      if (n(target).includes("user-preferences.yaml")) return false;
      if (n(target).includes("cli-config.yaml")) return false;
      if (n(target).endsWith("/project/apps/api")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return OMA_CONFIG_YAML;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 88888, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent(
      "backend",
      "implement feature",
      "session1",
      "/project/apps/api",
    );

    expect(child_process.spawn).toHaveBeenCalledWith(
      "claude",
      expect.arrayContaining([
        "-p",
        expect.stringContaining("implement feature"),
      ]),
      expect.objectContaining({
        cwd: expect.stringMatching(/project[\\/]apps[\\/]api/),
      }),
    );

    cwdSpy.mockRestore();
  });

  it("resolves vendor using semantic agent aliases from oma-config.yaml", async () => {
    // mixed preset: architecture → claude-opus (claude), tf-infra → gpt-5.4 (codex)
    const OMA_CONFIG_YAML = ["language: en", "model_preset: mixed"].join("\n");

    const cwdSpy = vi.spyOn(process, "cwd").mockReturnValue("/project");

    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).endsWith("/project/.agents")) return true;
      if (n(target).endsWith("/project/.agents/oma-config.yaml")) return true;
      if (n(target).includes("cli-config.yaml")) return false;
      if (n(target).endsWith("/project")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return OMA_CONFIG_YAML;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 77777, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent(
      "architecture-reviewer",
      "review architecture",
      "session1",
      "/project",
    );
    expect(child_process.spawn).toHaveBeenLastCalledWith(
      "claude",
      expect.any(Array),
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]project(?:[\\/]|$)/),
      }),
    );

    await spawnAgent(
      "tf-infra-engineer",
      "review terraform",
      "session2",
      "/project",
    );
    expect(child_process.spawn).toHaveBeenLastCalledWith(
      "codex",
      expect.any(Array),
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]project(?:[\\/]|$)/),
      }),
    );

    cwdSpy.mockRestore();
  });

  it("prints log output on non-zero exit", async () => {
    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).endsWith("/tmp")) return true;
      if (n(target).includes("subagent-") && n(target).endsWith(".log"))
        return true;
      return false;
    });
    mockFsFunctions.statSync.mockReturnValue({
      isDirectory: () => true,
      isFile: () => false,
    });
    mockFsFunctions.openSync.mockReturnValue(123);
    mockFsFunctions.readFileSync.mockReturnValue("Error: something failed");

    let exitHandler: ((code: number | null) => void) | undefined;
    const mockChild = {
      pid: 55555,
      on: vi.fn((event: string, handler: (code: number | null) => void) => {
        if (event === "exit") exitHandler = handler;
      }),
      unref: vi.fn(),
    };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    const exitSpy = vi
      .spyOn(process, "exit")
      .mockImplementation(() => undefined as never);
    const consoleSpy = vi.spyOn(console, "log").mockImplementation(() => {});

    await spawnAgent("agent1", "do stuff", "session1", "/tmp");

    expect(exitHandler).toBeDefined();
    exitHandler?.(1);
    await vi.waitFor(() => expect(exitSpy).toHaveBeenCalledWith(1));

    expect(consoleSpy).toHaveBeenCalledWith(
      expect.stringContaining("Log output"),
    );
    expect(consoleSpy).toHaveBeenCalledWith("Error: something failed");
    expect(exitSpy).toHaveBeenCalledWith(1);
  });

  // Regression for #583: on a clean (code 0) exit the child must leave a
  // durable, session-specific terminal status behind and the log must survive
  // cleanup, so `agent:status` can tell a successful short-lived run from a
  // crash. Only the PID file is removed.
  it("persists a completed status file and preserves the log on clean exit", async () => {
    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = n(pathArg.toString());
      if (target.endsWith("/tmp")) return true;
      // PID file is present at cleanup time; status file is absent at spawn.
      if (target.includes("subagent-") && target.endsWith(".pid")) return true;
      return false;
    });
    mockFsFunctions.statSync.mockReturnValue({
      isDirectory: () => true,
      isFile: () => false,
      // Fresh mtime so the workspace-artifact guard sees the result file
      // below as written during this run (clean-exit path stays exit 0).
      mtimeMs: Date.now() + 60_000,
    });
    // A session result artifact exists under the workspace: this test models
    // a SUCCESSFUL run (#583 status persistence), not the no-artifact
    // fail-loud path, and must stay deterministic across dispatch modes.
    mockFsFunctions.readdirSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = n(pathArg.toString());
      if (target.includes(".agents")) return ["result-agent1-session1.md"];
      return [];
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    let exitHandler: ((code: number | null) => void) | undefined;
    const mockChild = {
      pid: 44444,
      on: vi.fn((event: string, handler: (code: number | null) => void) => {
        if (event === "exit") exitHandler = handler;
      }),
      unref: vi.fn(),
    };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    const exitSpy = vi
      .spyOn(process, "exit")
      .mockImplementation(() => undefined as never);

    await spawnAgent("agent1", "do stuff", "session1", "/tmp");

    expect(exitHandler).toBeDefined();
    exitHandler?.(0);
    await vi.waitFor(() => expect(exitSpy).toHaveBeenCalledWith(0));

    // A terminal "completed" status is persisted to the session-specific file.
    // The first .status write is the "running" spawn marker (M10b); the
    // terminal write is the last one.
    const statusWrites = mockFsFunctions.writeFileSync.mock.calls.filter(
      (call) => n(String(call[0])).endsWith(".status"),
    );
    const statusWrite = statusWrites.at(-1);
    expect(statusWrite).toBeDefined();
    expect(n(String(statusWrite?.[0]))).toContain(
      "subagent-session1-agent1.status",
    );
    expect(String(statusWrite?.[1])).toContain("completed");

    // The PID file is cleaned up, but the log is preserved for inspection.
    const unlinked = mockFsFunctions.unlinkSync.mock.calls.map((call) =>
      n(String(call[0])),
    );
    expect(unlinked.some((p) => p.endsWith(".pid"))).toBe(true);
    expect(unlinked.some((p) => p.endsWith(".log"))).toBe(false);

    expect(exitSpy).toHaveBeenCalledWith(0);
  });

  it("hands a checkpointed external rate-limit failure to the next configured vendor", async () => {
    const exitHandlers: Array<(code: number | null) => void> = [];
    const firstChild = {
      pid: 101,
      on: vi.fn((event: string, handler: (code: number | null) => void) => {
        if (event === "exit") exitHandlers.push(handler);
      }),
      unref: vi.fn(),
    };
    const secondChild = {
      pid: 102,
      on: vi.fn((event: string, handler: (code: number | null) => void) => {
        if (event === "exit") exitHandlers.push(handler);
      }),
      unref: vi.fn(),
    };
    vi.mocked(child_process.spawn)
      .mockReturnValueOnce(firstChild as unknown as child_process.ChildProcess)
      .mockReturnValueOnce(
        secondChild as unknown as child_process.ChildProcess,
      );
    vi.spyOn(agentConfig, "resolveVendor").mockImplementation(
      (_agent, override) => ({
        vendor: override ?? "claude",
        config: { vendors: { codex: {} } },
      }),
    );
    mockFsFunctions.existsSync.mockImplementation((value: fs.PathLike) => {
      const candidate = String(value);
      return (
        candidate.includes(".stderr.log") ||
        candidate.endsWith("failover-handoff-test-run.md")
      );
    });
    mockFsFunctions.readFileSync.mockImplementation((value: fs.PathLike) => {
      const candidate = String(value);
      if (candidate.includes(".stderr.log"))
        return "Error: HTTP 429 rate limited\n";
      if (candidate.includes("failover-handoff-test-run.md")) {
        return [
          "FAILOVER_HANDOFF: safe-to-resume",
          "Run: test-run",
          "Session: session1",
          "Agent: agent1",
          "Vendor: claude",
        ].join("\n");
      }
      return "";
    });
    mockFsFunctions.lstatSync.mockImplementation(
      () =>
        ({
          mtimeMs: Date.now() + 10_000,
          size: 100,
          isFile: () => true,
        }) as fs.Stats,
    );
    let finishMemory!: (event: events.OmaEvent) => void;
    const pendingMemory = new Promise<events.OmaEvent>((resolve) => {
      finishMemory = resolve;
    });
    vi.mocked(events.emitEventWithMemory).mockReturnValue(pendingMemory);
    const exitSpy = vi
      .spyOn(process, "exit")
      .mockImplementation(() => undefined as never);

    await spawnAgent(
      "agent1",
      "do the task",
      "session1",
      "/tmp",
      undefined,
      undefined,
      undefined,
      false,
      undefined,
      undefined,
      "codex",
    );
    expect(exitHandlers).toHaveLength(1);
    exitHandlers[0]?.(1);
    await vi.waitFor(() =>
      expect(child_process.spawn).toHaveBeenCalledTimes(2),
    );
    expect(child_process.spawn).toHaveBeenLastCalledWith(
      "codex",
      expect.any(Array),
      expect.any(Object),
    );
    expect(events.emitEventWithMemory).toHaveBeenCalledWith(
      expect.any(String),
      "session1",
      expect.objectContaining({
        kind: "decision.made",
        payload: expect.objectContaining({
          code: "failover.transition",
          subject: "agent.failover.agent1",
          decision: expect.stringContaining("codex"),
          rationale: expect.stringContaining("rate-limit"),
        }),
      }),
    );
    expect(events.emitEventWithMemory).not.toHaveBeenCalledWith(
      expect.any(String),
      "session1",
      expect.objectContaining({
        kind: "blocker.raised",
        payload: expect.objectContaining({ code: "spawn.incomplete-result" }),
      }),
    );
    expect(exitHandlers).toHaveLength(2);
    exitHandlers[1]?.(0);
    expect(exitSpy).not.toHaveBeenCalled();
    finishMemory({
      eventId: "memory-1",
      writerPid: process.pid,
      sid: "session1",
      ts: "2026-10-02T00:00:00.000Z",
      kind: "decision.made",
    });
    await vi.waitFor(() => expect(exitSpy).toHaveBeenCalledWith(0));
  });

  it("does not inject CODEX_HOME isolation env for codex fallback", async () => {
    const originalCodexHome = process.env.CODEX_HOME;
    delete process.env.CODEX_HOME;
    // `model_preset: none` resolves no preset, leaving `default_cli` to decide.
    const OMA_CONFIG_YAML = [
      "language: en",
      "model_preset: none",
      "default_cli: codex",
    ].join("\n");
    const CLI_CONFIG_YAML = [
      "vendors:",
      "  codex:",
      "    command: codex",
      "    subcommand: exec",
      "    prompt_flag: none",
      "    auto_approve_flag: --full-auto",
    ].join("\n");

    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return true;
      if (n(target).includes("cli-config.yaml")) return true;
      if (n(target).includes("user-preferences.yaml")) return false;
      if (n(target).endsWith("/workspace")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return OMA_CONFIG_YAML;
      if (n(target).includes("cli-config.yaml")) return CLI_CONFIG_YAML;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 77777, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent("qa-agent", "review code", "session1", "/workspace");

    expect(child_process.spawn).toHaveBeenCalledWith(
      "codex",
      expect.any(Array),
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]workspace(?:[\\/]|$)/),
      }),
    );

    const callArgs = vi.mocked(child_process.spawn).mock.calls[0];
    if (!callArgs) throw new Error("expected spawn to have been called");
    expect(callArgs[2]?.env).not.toHaveProperty("CODEX_HOME");
    if (originalCodexHome) {
      process.env.CODEX_HOME = originalCodexHome;
    }
  });

  it("uses Claude native agent dispatch when runtime and target are both claude", async () => {
    vi.stubEnv("OMA_RUNTIME_VENDOR", "claude");

    // claude preset: pm → claude
    const OMA_CONFIG_YAML = ["language: en", "model_preset: claude"].join("\n");
    const CLI_CONFIG_YAML = [
      "vendors:",
      "  claude:",
      "    command: claude",
      "    output_format_flag: --output-format",
      "    output_format: json",
      "    auto_approve_flag: --dangerously-skip-permissions",
      "    model_flag: --model",
      "    default_model: sonnet",
    ].join("\n");

    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return true;
      if (n(target).includes("cli-config.yaml")) return true;
      if (n(target).endsWith("/workspace")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return OMA_CONFIG_YAML;
      if (n(target).includes("cli-config.yaml")) return CLI_CONFIG_YAML;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 66666, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent("pm-planner", "plan the work", "session1", "/workspace");

    expect(child_process.spawn).toHaveBeenCalledWith(
      "claude",
      expect.arrayContaining([
        "--agent",
        "pm-planner",
        "--output-format",
        "json",
        "--model",
        "claude-sonnet-5-6",
        "--dangerously-skip-permissions",
        "-p",
        "plan the work",
      ]),
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]workspace(?:[\\/]|$)/),
      }),
    );
  });

  it("uses Codex native agent dispatch when runtime and target are both codex", async () => {
    vi.stubEnv("OMA_RUNTIME_VENDOR", "codex");

    // codex preset: backend → codex
    const OMA_CONFIG_YAML = ["language: en", "model_preset: codex"].join("\n");
    const CLI_CONFIG_YAML = [
      "vendors:",
      "  codex:",
      "    command: codex",
      "    subcommand: exec",
      "    prompt_flag: none",
      "    output_format_flag: --json",
      "    auto_approve_flag: --full-auto",
      "    model_flag: -m",
      "    default_model: gpt-6.1-terra",
    ].join("\n");

    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return true;
      if (n(target).includes("cli-config.yaml")) return true;
      if (n(target).endsWith("/workspace")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = pathArg.toString();
      if (n(target).includes("oma-config.yaml")) return OMA_CONFIG_YAML;
      if (n(target).includes("cli-config.yaml")) return CLI_CONFIG_YAML;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 66667, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    await spawnAgent(
      "backend-engineer",
      "implement auth",
      "session1",
      "/workspace",
    );

    expect(child_process.spawn).toHaveBeenCalledWith(
      "codex",
      expect.arrayContaining([
        "exec",
        "--json",
        "-m",
        "gpt-6.1-terra",
        "--sandbox",
        "workspace-write",
        expect.stringContaining("@backend-engineer\n\nimplement auth"),
      ]),
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]workspace(?:[\\/]|$)/),
      }),
    );
    expect(vi.mocked(child_process.spawn).mock.calls.at(-1)?.[1]).not.toContain(
      "--dangerously-bypass-approvals-and-sandbox",
    );
  });

  // ---------------------------------------------------------------------------
  // M10a: spawn 'error' event handling (missing vendor binary → ENOENT)
  // ---------------------------------------------------------------------------

  it("handles spawn 'error' with friendly failure, cleanup, and no double-exit", async () => {
    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = n(pathArg.toString());
      if (target.endsWith("/tmp")) return true;
      // PID file present at cleanup time.
      if (target.includes("subagent-") && target.endsWith(".pid")) return true;
      return false;
    });
    mockFsFunctions.statSync.mockReturnValue({
      isDirectory: () => true,
      isFile: () => false,
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const handlers: Record<string, (arg?: unknown) => void> = {};
    const mockChild = {
      pid: 55555,
      on: vi.fn((event: string, handler: (arg?: unknown) => void) => {
        handlers[event] = handler;
      }),
      unref: vi.fn(),
    };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );

    const exitSpy = vi.spyOn(process, "exit").mockImplementation((): never => {
      throw new Error("exit");
    });
    const errorSpy = vi.spyOn(console, "error").mockImplementation(() => {});

    await spawnAgent("agent1", "do stuff", "session1", "/tmp");

    // An 'error' listener must be registered so ENOENT cannot become an
    // uncaught exception.
    expect(handlers.error).toBeDefined();
    expect(() => handlers.error?.(new Error("spawn claude ENOENT"))).toThrow(
      "exit",
    );
    expect(exitSpy).toHaveBeenCalledTimes(1);
    expect(exitSpy).toHaveBeenCalledWith(1);
    expect(errorSpy).toHaveBeenCalledWith(expect.stringContaining("ENOENT"));
  });

  it("registers an error listener on the no-PID failure path", async () => {
    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) =>
      n(pathArg.toString()).endsWith("/tmp"),
    );
    mockFsFunctions.statSync.mockReturnValue({
      isDirectory: () => true,
      isFile: () => false,
    });
    mockFsFunctions.openSync.mockReturnValue(123);

    const registeredEvents: string[] = [];
    const mockChild = {
      pid: undefined,
      on: vi.fn((event: string) => {
        registeredEvents.push(event);
      }),
      unref: vi.fn(),
    };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );
    const exitSpy = vi.spyOn(process, "exit").mockImplementation((): never => {
      throw new Error("exit");
    });

    await expect(
      spawnAgent("agent1", "do stuff", "session1", "/tmp"),
    ).rejects.toThrow("exit");
    expect(exitSpy).toHaveBeenCalledWith(1);
    expect(registeredEvents).toContain("error");
    expect(mockFsFunctions.closeSync).toHaveBeenCalledWith(123);
  });

  // ---------------------------------------------------------------------------
  // M10c: quota reservation blocks concurrent spawns against the same cap
  // ---------------------------------------------------------------------------

  // Shared setup for the reservation tests: a spawn_count=1 cap plus an
  // in-memory append store backing the session-cost record file.
  const setupQuotaCap = () => {
    const cwdSpy = vi.spyOn(process, "cwd").mockReturnValue("/project");
    const CONFIG = [
      "language: en",
      "model_preset: claude",
      "session:",
      "  quota_cap:",
      "    spawn_count: 1",
    ].join("\n");
    const costStore = new Map<string, string>();
    mockFsFunctions.appendFileSync.mockImplementation(
      (p: fs.PathLike, data: string) => {
        const key = n(String(p));
        costStore.set(key, (costStore.get(key) ?? "") + data);
      },
    );
    mockFsFunctions.existsSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = n(pathArg.toString());
      if (costStore.has(target)) return true;
      if (target.endsWith("/project/.agents/oma-config.yaml")) return true;
      if (target.endsWith(".agents/state/memories")) return true;
      if (target.endsWith("/project")) return true;
      return false;
    });
    mockFsFunctions.readFileSync.mockImplementation((pathArg: fs.PathLike) => {
      const target = n(pathArg.toString());
      if (costStore.has(target)) return costStore.get(target) ?? "";
      if (target.includes("oma-config.yaml")) return CONFIG;
      return "";
    });
    mockFsFunctions.openSync.mockReturnValue(123);
    return { cwdSpy, costStore };
  };

  it("releases the reserved slot when the spawn errors out", async () => {
    const { cwdSpy } = setupQuotaCap();
    const handlers: Record<string, (arg?: unknown) => void> = {};
    const mockChild = {
      pid: 12345,
      on: vi.fn((event: string, handler: (arg?: unknown) => void) => {
        handlers[event] = handler;
      }),
      unref: vi.fn(),
    };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );
    const exitSpy = vi.spyOn(process, "exit").mockImplementation((): never => {
      throw new Error("exit");
    });
    vi.spyOn(console, "error").mockImplementation(() => {});

    await spawnAgent("agent1", "first task", "session1", "/project");
    expect(() => handlers.error?.(new Error("spawn claude ENOENT"))).toThrow(
      "exit",
    );
    expect(exitSpy).toHaveBeenCalledWith(1);

    // The cancellation released the slot: the next spawn passes the cap.
    await spawnAgent("agent2", "second task", "session1", "/project");
    expect(child_process.spawn).toHaveBeenCalledTimes(2);

    cwdSpy.mockRestore();
  });
});
