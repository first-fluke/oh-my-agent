import * as child_process from "node:child_process";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { committedChangesCommand, getHeadCommit } from "../../io/git.js";
import { loadUserConfig } from "../../io/runtime-dispatch/config-loader.js";
import { reviewerLaunch } from "../../io/runtime-dispatch/reviewer-launch.js";
import { probeFreeProvider } from "../../utils/free-provider.js";
import { reviewAgent } from "./review.js";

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

const mockFsFunctions = vi.hoisted(() => ({
  existsSync: vi.fn(),
  readFileSync: vi.fn(),
  writeFileSync: vi.fn(),
  unlinkSync: vi.fn(),
  openSync: vi.fn(),
  closeSync: vi.fn(),
}));

vi.mock("node:fs", async () => ({
  default: mockFsFunctions,
  ...mockFsFunctions,
}));

vi.mock("node:child_process", () => ({
  spawn: vi.fn(),
}));

vi.mock("../../io/git.js", async (original) => ({
  ...(await original<typeof import("../../io/git.js")>()),
  committedChangesCommand: vi.fn(),
  getHeadCommit: vi.fn(),
}));

vi.mock("../../io/runtime-dispatch/config-loader.js", () => ({
  loadUserConfig: vi.fn(() => ({})),
}));
// Its own tests say what each CLI gets.
vi.mock("../../io/runtime-dispatch/reviewer-launch.js", async (original) => ({
  ...(await original<
    typeof import("../../io/runtime-dispatch/reviewer-launch.js")
  >()),
  reviewerLaunch: vi.fn(() => ({
    args: ["--change-nothing"],
    env: { REVIEWER: "1" },
  })),
}));
vi.mock("../../utils/free-provider.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../utils/free-provider.js")>()),
  probeFreeProvider: vi.fn(),
}));

describe("agent/review.ts", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(loadUserConfig).mockReturnValue({});
    vi.mocked(getHeadCommit).mockReturnValue("head");
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
  });

  it("spawns codex review with --uncommitted by default", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 44444, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );
    vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({ model: "codex", workspace: "/tmp" });

    expect(child_process.spawn).toHaveBeenCalledWith(
      "codex",
      ["review", "--uncommitted", "--change-nothing"],
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]tmp(?:[\\/]|$)/),
      }),
    );
  });

  it("runs in a session of its own without --session", async () => {
    // `oma memory init` writes this file, and nothing updates it afterwards.
    mockFsFunctions.existsSync.mockImplementation((file: string) =>
      String(file).endsWith("orchestrator-session.md"),
    );
    mockFsFunctions.readFileSync.mockReturnValue(
      "## ID: session-20260101-000000\n## Status: idle\n",
    );
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 44452,
      on: vi.fn(),
    } as unknown as child_process.ChildProcess);
    const log = vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({ model: "codex", workspace: "/tmp" });

    const lines = log.mock.calls.flat().map(String);
    const session = lines.find((line) => line.includes("Session:"));
    expect(session).toMatch(/Session: \d{8}-\d{6}/);
    expect(session).not.toContain("20260101-000000");
  });

  it("asks codex for the committed changes only without --uncommitted", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(committedChangesCommand).mockReturnValue("git diff base head");

    const mockChild = { pid: 44445, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );
    vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({
      model: "codex",
      workspace: "/tmp",
      uncommitted: false,
      prompt: "Look at security.",
    });

    // Without a target `codex review` fails, and `--base` includes uncommitted
    // changes.
    expect(child_process.spawn).toHaveBeenCalledWith(
      "codex",
      [
        "review",
        "Review only the committed changes that `git diff base head` shows. Look at security.",
        "--change-nothing",
      ],
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]tmp(?:[\\/]|$)/),
      }),
    );
  });

  it.each([
    ["git diff HEAD", "head"],
    // Nothing is committed yet, so there is no HEAD.
    ["git diff --cached", null],
  ])(
    "tells codex to look at %s when it gets a prompt",
    async (command, head) => {
      mockFsFunctions.openSync.mockReturnValue(123);
      vi.mocked(getHeadCommit).mockReturnValue(head);
      vi.mocked(child_process.spawn).mockReturnValue({
        pid: 44451,
        on: vi.fn(),
      } as unknown as child_process.ChildProcess);
      vi.spyOn(console, "log").mockImplementation(() => {});

      await reviewAgent({
        model: "codex",
        workspace: "/tmp",
        prompt: "Look at security.",
      });

      // `codex review` takes no prompt beside `--uncommitted`.
      const args = vi.mocked(child_process.spawn).mock.calls[0]?.[1];
      expect(args?.[1]).toBe(
        `Review only the uncommitted changes that \`${command}\` shows, and in full each file that \`git status --short --untracked-files=all\` marks with \`??\`. Look at security.`,
      );
    },
  );

  it.each(["claude", "qwen", "grok"])(
    "starts a %s review that may change nothing, whatever is configured",
    async (vendor) => {
      mockFsFunctions.existsSync.mockImplementation((file: string) =>
        String(file).endsWith("cli-config.yaml"),
      );
      mockFsFunctions.readFileSync.mockReturnValue(
        `vendors:\n  ${vendor}:\n    command: my-${vendor}\n    auto_approve_flag: "--approve-all"\n`,
      );
      mockFsFunctions.openSync.mockReturnValue(123);
      vi.mocked(child_process.spawn).mockReturnValue({
        pid: 44453,
        on: vi.fn(),
      } as unknown as child_process.ChildProcess);
      vi.spyOn(console, "log").mockImplementation(() => {});

      await reviewAgent({ model: vendor, workspace: "/tmp" });

      const cwd = expect.stringMatching(/[\\/]tmp$/);
      expect(reviewerLaunch).toHaveBeenCalledWith(vendor, `my-${vendor}`, cwd);
      const [command, args, options] =
        vi.mocked(child_process.spawn).mock.calls[0] ?? [];
      expect(command).toBe(`my-${vendor}`);
      expect(args).toContain("--change-nothing");
      expect(args).not.toContain("--approve-all");
      expect(options).toMatchObject({ env: { REVIEWER: "1" } });
    },
  );

  it("spawns claude review with prompt flag and output format", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 44446, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );
    vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({ model: "claude", workspace: "/tmp" });

    expect(child_process.spawn).toHaveBeenCalledWith(
      "claude",
      expect.arrayContaining([
        "-p",
        expect.stringContaining("Review only the uncommitted changes"),
        "--output-format",
        "text",
      ]),
      expect.objectContaining({
        cwd: expect.stringMatching(/[\\/]tmp(?:[\\/]|$)/),
      }),
    );
  });

  it.each([
    ["auto", undefined],
    ["claude", "claude-sonnet-5-6"],
  ])("routes a claude review with the %s preset", async (preset, model) => {
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(loadUserConfig).mockReturnValue({ model_preset: preset });
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 44448,
      on: vi.fn(),
    } as unknown as child_process.ChildProcess);
    vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({ model: "claude", workspace: "/tmp" });

    const args = vi.mocked(child_process.spawn).mock.calls[0]?.[1] as string[];
    const flag = args.indexOf("--model");
    expect(flag < 0 ? undefined : args[flag + 1]).toBe(model);
    expect(args).not.toContain("--effort");
  });

  it("gives a claude review the model and effort of agents.qa", async () => {
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(loadUserConfig).mockReturnValue({
      model_preset: "auto",
      agents: { qa: { model: "anthropic/claude-opus-5-6", effort: "xhigh" } },
    });
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 44449,
      on: vi.fn(),
    } as unknown as child_process.ChildProcess);
    vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({ model: "claude", workspace: "/tmp" });

    const args = vi.mocked(child_process.spawn).mock.calls[0]?.[1] as string[];
    expect(args.slice(args.indexOf("--model"))).toEqual(
      expect.arrayContaining([
        "--model",
        "claude-opus-5-6",
        "--effort",
        "xhigh",
      ]),
    );
  });

  it("spawns qwen review with prompt flag", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.openSync.mockReturnValue(123);

    const mockChild = { pid: 44447, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );
    vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({ model: "qwen", workspace: "/tmp" });

    expect(child_process.spawn).toHaveBeenCalledWith(
      "qwen",
      expect.arrayContaining([
        "-p",
        expect.stringContaining("Review only the uncommitted changes"),
      ]),
      expect.anything(),
    );
    const args = vi.mocked(child_process.spawn).mock.calls[0]?.[1] as
      | string[]
      | undefined;
    expect(args).not.toContain("--output-format");
  });

  it("names the committed changes in a claude review", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(committedChangesCommand).mockReturnValue("git diff base head");

    const mockChild = { pid: 44449, on: vi.fn(), unref: vi.fn() };
    vi.mocked(child_process.spawn).mockReturnValue(
      mockChild as unknown as child_process.ChildProcess,
    );
    vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({
      model: "claude",
      workspace: "/tmp",
      uncommitted: false,
    });

    const args = vi.mocked(child_process.spawn).mock.calls[0]?.[1] as
      | string[]
      | undefined;
    expect(args?.[1]).toMatch(
      /^Review only the committed changes that `git diff base head` shows\. /,
    );
  });

  it("starts no review of committed changes without a commit", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    vi.mocked(committedChangesCommand).mockReturnValue(null);
    vi.spyOn(console, "log").mockImplementation(() => {});

    await expect(
      reviewAgent({ model: "codex", workspace: "/tmp", uncommitted: false }),
    ).rejects.toThrow("There is no commit to review in");
    expect(child_process.spawn).not.toHaveBeenCalled();
  });

  it("prints review output on exit", async () => {
    mockFsFunctions.existsSync.mockImplementation(
      (file: string) => !String(file).includes("oma-config"),
    );
    mockFsFunctions.openSync.mockReturnValue(123);
    mockFsFunctions.readFileSync.mockReturnValue(
      "Found 2 issues:\n- P1: SQL injection\n- P2: Missing auth",
    );

    let exitHandler: ((code: number | null) => void) | undefined;
    const mockChild = {
      pid: 44450,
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

    await reviewAgent({ model: "codex", workspace: "/tmp" });

    expect(exitHandler).toBeDefined();
    exitHandler?.(0);
    await vi.waitFor(() => expect(exitSpy).toHaveBeenCalledWith(0));
    expect(consoleSpy).toHaveBeenCalledWith(
      expect.stringContaining("SQL injection"),
    );
    expect(exitSpy).toHaveBeenCalledWith(0);
    expect(
      mockFsFunctions.unlinkSync.mock.calls.some(([file]) =>
        String(file).endsWith(".log"),
      ),
    ).toBe(false);
  });

  it("does not call a review complete that Grok ended early", async () => {
    mockFsFunctions.existsSync.mockImplementation(
      (file: string) => !String(file).includes("oma-config"),
    );
    mockFsFunctions.openSync.mockReturnValue(123);
    mockFsFunctions.readFileSync.mockReturnValue(
      "permission required: Execute `rm b.txt` was not run, as a headless run cannot ask for approval\n",
    );
    const on = vi.fn();
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 44454,
      on,
    } as unknown as child_process.ChildProcess);
    const exit = vi
      .spyOn(process, "exit")
      .mockImplementation(() => undefined as never);
    const log = vi.spyOn(console, "log").mockImplementation(() => {});

    await reviewAgent({ model: "grok", workspace: "/tmp" });
    on.mock.calls.find(([event]) => event === "exit")?.[1](0);

    await vi.waitFor(() => expect(exit).toHaveBeenCalledWith(1));
    expect(log).toHaveBeenCalledWith(
      expect.stringContaining("The review is not complete"),
    );
  });

  it("starts a free qwen review, which may change nothing either", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(loadUserConfig).mockReturnValue({ model_preset: "free" });
    vi.stubEnv("FREELLM_API_KEY", "review-test-key");
    vi.stubEnv("OMA_RUNTIME_VENDOR", "qwen");
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 44455,
      on: vi.fn(),
    } as unknown as child_process.ChildProcess);
    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});

    await reviewAgent({ model: "qwen", workspace: "/tmp" });

    const [, args, options] =
      vi.mocked(child_process.spawn).mock.calls[0] ?? [];
    expect(args).toContain("--change-nothing");
    expect(args).not.toContain("--yolo");
    expect(options).toMatchObject({ env: { REVIEWER: "1" } });
  });

  it("routes free reviews through the gateway with the free model", async () => {
    mockFsFunctions.existsSync.mockReturnValue(false);
    mockFsFunctions.openSync.mockReturnValue(123);
    vi.mocked(loadUserConfig).mockReturnValue({ model_preset: "free" });
    vi.stubEnv("FREELLM_API_KEY", "review-test-key");
    vi.stubEnv("OMA_RUNTIME_VENDOR", "codex");
    vi.mocked(child_process.spawn).mockReturnValue({
      pid: 44444,
      on: vi.fn(),
    } as unknown as child_process.ChildProcess);
    vi.spyOn(console, "log").mockImplementation(() => {});
    await reviewAgent({ model: "codex", workspace: "/tmp" });
    expect(probeFreeProvider).toHaveBeenCalledOnce();
    const [, args, options] =
      vi.mocked(child_process.spawn).mock.calls[0] ?? [];
    expect(args).toContain("auto");
    expect(args).toContain('model_provider="oma_free"');
    expect(JSON.stringify(args)).not.toContain("review-test-key");
    expect(options).toMatchObject({
      env: { OMA_MODEL_PRESET: "free", OMA_FREELLM_API_KEY: "review-test-key" },
    });
  });
});
