import {
  existsSync,
  mkdtempSync,
  readdirSync,
  realpathSync,
  rmSync,
  utimesSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { profileDir } from "../../../../.agents/hooks/core/session-storage.js";
import { answeringOmaCode } from "../../__tests__/fake-oma-code.js";
import { useGitProject } from "../../state/__fixtures__/git-project.js";
import { run } from "./diagnostic-feedback.js";
import { runHookDispatch } from "./dispatch.js";
import type { HandlerCtx } from "./types.js";

describe("errors after a shell command", () => {
  const project = useGitProject({ "cart.ts": "before\n", "README.md": "\n" });
  const complete = {
    status: "complete",
    result: [
      {
        path: "cart.ts",
        line: 4,
        column: 3,
        severity: "error",
        code: "2322",
        message: "Type 'string' is not assignable to type 'number'.",
      },
    ],
  };
  let folder: string;
  let ctx: HandlerCtx;

  const call = (
    kind: "pre_tool" | "post_tool",
    toolName = "Bash",
    toolInput: Record<string, unknown> = { command: "make" },
  ) => run({ kind, toolName, toolInput, cwd: project.dir }, ctx);
  /** Run a tool with the hook around it. Returns what the agent gets to read. */
  async function use(
    change = () => {},
    ...tool: [name?: string, input?: Record<string, unknown>]
  ) {
    await call("pre_tool", ...tool);
    change();
    const result = await call("post_tool", ...tool);
    return result?.type === "context" ? result.additionalContext : null;
  }
  const change = (text: string) => () => project.write("cart.ts", `${text}\n`);

  beforeEach(() => {
    folder = realpathSync(mkdtempSync(join(tmpdir(), "oma-code-shell-")));
    ctx = {
      vendor: "claude",
      cwd: project.dir,
      sid: "session",
      config: {
        providers: { code_intelligence: "oma-code" },
        diagnostic_feedback: { timeout_ms: 10_000 },
      },
    };
  });
  afterEach(() => {
    vi.useRealTimers();
    rmSync(folder, { recursive: true, force: true });
  });

  it("asks once about the files that have changed, with their earlier texts", async () => {
    const asked = answeringOmaCode(folder, { diagnostics: complete });

    expect(
      await use(() => {
        project.write("cart.ts", "after\n");
        project.write("new.ts", "new\n");
        project.write("README.md", "after\n");
      }),
    ).toMatch(
      /changed since the last check .*\ncart\.ts:4:3: error 2322: Type 'string' is not assignable to type 'number'\.$/,
    );
    expect(await use()).toBeNull();
    expect(asked()).toMatchObject([
      {
        args: ["ask", "--project", realpathSync(project.dir)],
        question: {
          operation: "diagnostics",
          paths: ["cart.ts", "new.ts"],
          baseline: [{ path: "cart.ts", text: "before\n" }],
          severity: "warning",
          limit: 8,
        },
      },
    ]);
  });

  it.each([
    ["claude", "PowerShell"],
    ["qwen", "run_shell_command"],
    ["grok", "run_terminal_command"],
    ["kiro", "execute_bash"],
  ] as const)("knows the shell of %s, %s", async (vendor, tool) => {
    answeringOmaCode(folder, { diagnostics: complete });
    ctx.vendor = vendor;

    expect(await use(change("after"), tool)).toContain("error 2322");
  });

  it("does not look after a command that only reads", async () => {
    const asked = answeringOmaCode(folder, { diagnostics: complete });
    const reading = { command: "cat cart.ts | head -5" };
    // This is the first look, which the next ones compare with.
    await call("pre_tool", "Bash", reading);

    expect(await use(change("after"), "Bash", reading)).toBeNull();
    expect(asked()).toEqual([]);
    expect(await use()).toContain("error 2322");
  });

  it("looks after each command where the shell can be PowerShell", async () => {
    answeringOmaCode(folder, { diagnostics: complete });
    const reading = { command: "cat cart.ts" };
    await use();
    expect(await use(change("after"), "PowerShell", reading)).toContain(
      "error 2322",
    );

    ctx = { ...ctx, vendor: "qwen", sid: "other" };
    await use();
    const told = await use(change("later"), "run_shell_command", reading);
    expect(told !== null).toBe(process.platform === "win32");
  });

  it("asks nothing about what was there before the first command", async () => {
    const asked = answeringOmaCode(folder, { diagnostics: complete });
    change("after")();

    expect(await use()).toBeNull();
    expect(await use()).toBeNull();
    expect(asked()).toEqual([]);
  });

  it("answers Claude Code after a command that failed", async () => {
    vi.stubEnv("OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS", "10000");
    answeringOmaCode(folder, { diagnostics: complete });
    const fire = async (nativeEvent: string) => {
      const { output } = await runHookDispatch({
        vendor: "claude",
        nativeEvent,
        cwd: project.dir,
        sid: "session",
        rawStdin: JSON.stringify({
          cwd: project.dir,
          tool_name: "Bash",
          tool_input: { command: "make && make test" },
        }),
      });
      return output && JSON.parse(output).hookSpecificOutput;
    };

    expect(await fire("PreToolUse")).toBe("");
    change("after")();
    expect(await fire("PostToolUseFailure")).toEqual({
      hookEventName: "PostToolUseFailure",
      additionalContext: expect.stringContaining("error 2322"),
    });
  });

  it("does without the call before a command", async () => {
    answeringOmaCode(folder, { diagnostics: complete });

    expect(await call("post_tool")).toBeNull();
    change("after")();
    expect(await call("post_tool")).toMatchObject({ type: "context" });
  });

  it("tells later what a command has done after which nobody called the hook", async () => {
    answeringOmaCode(folder, { diagnostics: complete });
    await call("pre_tool");
    change("after")();

    expect(await use()).toContain("error 2322");
  });

  it("does not repeat what it has said after an edit", async () => {
    const asked = answeringOmaCode(folder, { diagnostics: complete });
    await use();
    const edit = { file_path: join(project.dir, "cart.ts") };

    expect(await use(change("after"), "Edit", edit)).toContain("error 2322");
    expect(await use()).toBeNull();
    expect(asked()).toHaveLength(1);
  });

  it("asks about the files of a patch that were too many after it", async () => {
    const asked = answeringOmaCode(folder, { diagnostics: complete });
    const paths = ["1.ts", "2.ts", "3.ts", "4.ts"];
    const patch = paths.map((path) => `*** Add File: ${path}`).join("\n");
    await use();
    const add = () => {
      for (const path of paths) project.write(path, "new\n");
    };

    await use(add, "apply_patch", { patch });
    await use();
    expect(asked().map(({ question }) => question.paths)).toEqual([
      ["1.ts", "2.ts", "3.ts"],
      ["4.ts"],
    ]);
  });

  it("asks nothing for a minute after a question that failed", async () => {
    vi.useFakeTimers({ toFake: ["Date"] });
    answeringOmaCode(folder, {});
    expect(await use(change("after"))).toBeNull();

    const asked = answeringOmaCode(folder, { diagnostics: complete });
    rmSync(join(folder, "asked.jsonl"));
    expect(await use(change("later"))).toBeNull();
    expect(asked()).toEqual([]);

    vi.setSystemTime(Date.now() + 61_000);
    expect(await use()).toContain("error 2322");
    expect(asked()[0]?.question.baseline).toEqual([
      { path: "cart.ts", text: "after\n" },
    ]);
  });

  it("does not look for ten minutes where Git did not work", async () => {
    vi.useFakeTimers({ toFake: ["Date"] });
    const asked = answeringOmaCode(folder, { diagnostics: complete });
    rmSync(join(project.dir, ".git"), { recursive: true });
    expect(await use()).toBeNull();

    project.git("init", "-q");
    await use();
    expect(await use(change("after"))).toBeNull();
    expect(asked()).toEqual([]);

    vi.setSystemTime(Date.now() + 601_000);
    await use();
    expect(await use(change("later"))).toContain("error 2322");
  });

  it("tells every session of a change", async () => {
    answeringOmaCode(folder, { diagnostics: complete });
    await use();
    ctx.sid = "other";
    expect(await use(change("after"))).toContain("error 2322");

    ctx.sid = "session";
    expect(await use()).toContain("error 2322");
  });

  it("removes what a session has left behind a day ago", async () => {
    answeringOmaCode(folder, { diagnostics: complete });
    const states = join(profileDir(), "diagnostic-feedback");
    await use();
    const [old = ""] = readdirSync(states);
    const past = new Date(Date.now() - 25 * 60 * 60 * 1000);
    ctx.sid = "second";
    await use();
    expect(readdirSync(states)).toHaveLength(2);

    for (const part of ["", "look"])
      utimesSync(join(states, old, part), past, past);
    ctx.sid = "third";
    await use();
    expect(readdirSync(states)).toHaveLength(2);
    expect(readdirSync(states)).not.toContain(old);
  });

  it("does not look without oma-code", async () => {
    vi.stubEnv("OMA_CODE_BIN", join(folder, "missing"));

    expect(await use(change("after"))).toBeNull();
    expect(existsSync(join(profileDir(), "diagnostic-feedback"))).toBe(false);
  });
});
