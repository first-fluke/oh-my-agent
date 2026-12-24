import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runHookDispatch } from "./dispatch.js";

const FILTER = join(".agents", "hooks", "core", "filter-test-output.sh");
const READ = { toolName: "read_file", toolInput: { target_file: "a.md" } };

/** Payloads as Grok 2.0.25 sends them; `cursor-agent` starts the same program. */
describe("Grok hook compatibility", () => {
  let root: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-grok-dispatch-"));
    mkdirSync(join(root, ".git"));
    mkdirSync(join(root, ".serena"));
    writeFileSync(join(root, ".serena/project.yml"), "project_name: grok\n");
    mkdirSync(join(root, ".agents/hooks/core"), { recursive: true });
    writeFileSync(join(root, FILTER), "cat\n");
    writeFileSync(
      join(root, ".agents/oma-config.yaml"),
      "providers:\n  code_intelligence: serena\n  semantic_memory: none\n",
    );
    vi.stubEnv("GROK_WORKSPACE_ROOT", root);
    vi.stubEnv("OMA_NO_AGENTMEMORY", "1");
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
  });

  /** The parsed answer to one event, or null for an empty one. */
  async function fire(
    nativeEvent: string,
    payload: Record<string, unknown>,
    sid = "s1",
  ): Promise<Record<string, unknown> | null> {
    const { output } = await runHookDispatch({
      vendor: "grok",
      nativeEvent,
      cwd: root,
      sid,
      rawStdin: JSON.stringify({ sessionId: sid, cwd: root, ...payload }),
    });
    return output ? JSON.parse(output) : null;
  }

  const shell = (command: string, toolName = "run_terminal_command") =>
    fire("PreToolUse", { toolName, toolInput: { command, description: "x" } });

  it.each(["run_terminal_command", "run_terminal_cmd"])(
    "refuses to stage a secret file through %s",
    async (toolName) => {
      expect(await shell("git add .env", toolName)).toEqual({
        decision: "deny",
        reason: expect.stringContaining(".env"),
      });
    },
  );

  // The filter is a bash script; Windows runs the command as it is.
  describe.skipIf(process.platform === "win32")("test commands", () => {
    it("are filtered, and the permission stays with the user", async () => {
      expect(await shell("npm test")).toEqual({
        hookSpecificOutput: {
          hookEventName: "PreToolUse",
          updatedInput: {
            command: expect.stringContaining("filter-test-output.sh"),
            description: "x",
          },
        },
      });
    });
  });

  it("hands the context of a prompt over with the next tool call, once", async () => {
    expect(
      await fire("UserPromptSubmit", { prompt: "ultrawork: add a login page" }),
    ).toBeNull();
    // Grok drops context next to a refusal.
    expect(await shell("git add .env")).toMatchObject({ decision: "deny" });
    expect(await fire("PostToolUse", READ)).toEqual({
      hookSpecificOutput: {
        hookEventName: "PostToolUse",
        additionalContext: expect.stringContaining("[OMA WORKFLOW: ULTRAWORK]"),
      },
    });
    expect(await fire("PostToolUse", READ)).toBeNull();
  });

  it("hands over only what belongs to the current prompt", async () => {
    await fire("UserPromptSubmit", { prompt: "hello" });
    await fire("UserPromptSubmit", { prompt: "ultrawork: add a login page" });
    const answer = JSON.stringify(await fire("PostToolUse", READ));
    expect(answer).toContain("[OMA WORKFLOW: ULTRAWORK]");
    expect(answer).not.toContain("[OMA SERENA PRIMER]");
  });

  it("drops the context of a turn that ends without a tool call", async () => {
    await fire("UserPromptSubmit", { prompt: "hello" });
    await fire("Stop", { reason: "end_turn", backgroundTasks: [] });
    expect(await fire("PostToolUse", READ)).toBeNull();
  });

  it("starts no workflow from what an agent tells its subagent", async () => {
    await fire(
      "UserPromptSubmit",
      { prompt: "ultrawork: add a login page", subagentType: "qa-reviewer" },
      "child",
    );
    expect(await fire("PostToolUse", READ, "child")).toBeNull();
    expect(
      existsSync(join(root, ".agents/state/ultrawork-state-child.json")),
    ).toBe(false);
  });

  it("holds back only a turn that ends with nothing running", async () => {
    await fire("UserPromptSubmit", { prompt: "ultrawork: add a login page" });
    const task = { id: "t1", type: "subagent", status: "running" };
    expect(
      await fire("Stop", { reason: "end_turn", backgroundTasks: [task] }),
    ).toBeNull();
    expect(await fire("Stop", { reason: "shutdown" })).toBeNull();
    expect(
      await fire("Stop", { reason: "end_turn", backgroundTasks: [] }),
    ).toEqual({
      decision: "block",
      reason: expect.stringContaining("reinforcement 1/5"),
    });
  });
});
