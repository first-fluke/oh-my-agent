import { describe, expect, it } from "vitest";
import {
  foregroundMatcher,
  shellHookGroups,
  supportsBackgroundHooks,
} from "../../platform/hooks-composer/background-hooks.js";
import { mergeHookGroups } from "../../platform/hooks-composer/settings-merge.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import { codexOmaHookTrustEntries } from "../../vendors/codex/hook-trust.js";
import { askFiles, stalePaths } from "./diagnostic-feedback.js";
import {
  capture,
  expire,
  finishLook,
  finishStop,
  hash,
  LEASE_MS,
  MAIN,
  mailbox,
  pending,
  requestLook,
  takeAnswer,
  takeOver,
  thread,
  type Work,
} from "./diagnostic-state.js";

describe("the session's shell checks", () => {
  const child = thread("writer");
  const other = thread("second");

  it("joins a baseline without scheduling another look", () => {
    const work: Work = {};
    expect(requestLook(work, 1, undefined, 0)).toBe("run");
    expect(requestLook(work, 2, undefined, 1, false)).toBe("baseline");
    expect(requestLook(work, 3, undefined, 2)).toBe("skip");
    expect(requestLook(work, 4, undefined, 3, false)).toBe("skip");
    expect(work.waiting).toBeUndefined();
    expect(finishLook(work, 1, "", MAIN, true, 2)).toBe("");
    expect(work).toEqual({});
  });

  it("never queues behind a synchronous baseline or check", () => {
    const work: Work = {};
    expect(requestLook(work, 1, undefined, 0, false)).toBe("run");
    expect(requestLook(work, 2, undefined, 1, false)).toBe("skip");
    finishLook(work, 1, "", MAIN, false, 2);
    expect(requestLook(work, 3, MAIN, 3, false)).toBe("run");
    expect(requestLook(work, 4, child, 4, false)).toBe("skip");
    expect(work.waiting).toBeUndefined();
    expect(work.owner?.agents).toEqual([MAIN]);
  });

  it("returns the first result at once and gives one waiting process its own budget", () => {
    const work: Work = {};
    expect(requestLook(work, 1, MAIN, 0)).toBe("run");
    expect(requestLook(work, 2, MAIN, 1)).toBe("wait");
    for (let pid = 3; pid <= 10; pid++)
      expect(requestLook(work, pid, MAIN, pid)).toBe("skip");
    expect(finishLook(work, 1, "first", MAIN, true, 19_990)).toBe("first");
    expect(requestLook(work, 11, MAIN, 19_991)).toBe("skip");
    expect(takeOver(work, 11, 19_992)).toBe(false);
    expect(takeOver(work, 2, 20_000)).toBe(true);
    expect(work.owner).toEqual({
      pid: 2,
      at: 20_000,
      agents: [MAIN],
      commands: 10,
    });
    expect(work.waiting).toBeUndefined();
    expire(work, 39_000, () => true);
    expect(finishLook(work, 2, "second", MAIN, true, 39_000)).toBe("second");
  });

  it("retires a recycled pid without letting a late release remove its successor", () => {
    const work: Work = {};
    requestLook(work, 1, MAIN, 0);
    requestLook(work, 2, MAIN, 2);
    expire(work, LEASE_MS + 100, () => true);
    expect(takeOver(work, 2, LEASE_MS + 100)).toBe(true);
    expect(finishLook(work, 1, "old", MAIN, false, LEASE_MS)).toBe("");
    expect(work.owner?.pid).toBe(2);
    expire(work, LEASE_MS + 1, () => false);
    expect(work.owner).toBeUndefined();
  });

  it("hands a late answer only to the waiting thread", () => {
    const work: Work = {};
    requestLook(work, 1, child, 1);
    mailbox(work, child).stopUntil = 3000;
    expect(pending(work, MAIN)).toBe(false);
    expect(finishLook(work, 1, "diagnostic", child, true, 2999)).toBe("");
    expect(takeAnswer(work, MAIN)).toBeUndefined();
    expect(finishStop(work, child, MAIN, undefined, 3000)).toBe("diagnostic");
    expect(work.mail?.[child]).toBeUndefined();
    expect(takeAnswer(work, child)).toBeUndefined();
  });

  it("includes overlapping agents until the current files have been captured", () => {
    const work: Work = {};
    requestLook(work, 1, child, 0);
    requestLook(work, 2, other, 1);
    expect(capture(work, 1)).toBe(2);
    requestLook(work, 3, MAIN, 2);
    expect(finishLook(work, 1, "first", child, true, 3)).toBe("first");
    expect(takeAnswer(work, other)).toBe("first");
    expect(takeAnswer(work, MAIN)).toBeUndefined();
    expect(work.waiting?.agents).toEqual([other, MAIN]);
  });

  it("only asks the printing thread to continue when its receipt is uncertain", () => {
    const work: Work = {};
    requestLook(work, 1, child, 0);
    finishLook(work, 1, "first", child, true, 1);
    expect(finishStop(work, MAIN, MAIN, undefined, 2)).toBeUndefined();
    expect(finishStop(work, child, MAIN, undefined, 3)).toContain(
      "automatically",
    );
    expect(work.mail?.[child]).toBeUndefined();
    requestLook(work, 2, child, 4);
    finishLook(work, 2, "second", child, true, 5);
    expect(finishStop(work, child, MAIN, hash("second"), 6)).toBeUndefined();
    expect(work.mail?.[child]?.parent).toBe(MAIN);
  });

  it("forwards a late check once, even if both children have already finished", () => {
    const work: Work = {};
    expect(finishStop(work, child, other, undefined, 0)).toBeUndefined();
    requestLook(work, 1, child, 1);
    expect(pending(work, other)).toBe(true);
    expect(finishStop(work, other, MAIN, undefined, 3001)).toBeUndefined();
    requestLook(work, 2, other, 3002);
    expect(finishLook(work, 1, "late", child, true, 3003)).toBe("");
    expect(takeAnswer(work, MAIN)).toBe("late");
    expect(takeAnswer(work, MAIN)).toBeUndefined();
    expire(work, 60_000, () => true);
    expect(work.mail).toEqual({});
  });

  it("delivers a shared look once to each waiting agent, including callers that already exited", () => {
    const work: Work = {};
    requestLook(work, 1, MAIN, 0);
    requestLook(work, 2, child, 10);
    requestLook(work, 3, other, 20);
    requestLook(work, 4, other, 30);
    finishLook(work, 1, "", MAIN, true, 50);
    expect(pending(work, other)).toBe(true);
    takeOver(work, 2, 60);
    expect(finishLook(work, 2, "finding", child, true, 90)).toBe("finding");
    expect(work.mail?.[child]?.sent).toBe(hash("finding"));
    expect(work.mail?.[MAIN]).toBeUndefined();
    expect(takeAnswer(work, child)).toBeUndefined();
    expect(takeAnswer(work, other)).toBe("finding");
    expect(takeAnswer(work, other)).toBeUndefined();
  });

  it("keeps Claude's child feedback off the main thread until the child ends", () => {
    const work: Work = {};
    requestLook(work, 1, child, 1);
    expect(finishLook(work, 1, "first", MAIN, false, 2)).toBe("");
    expect(takeAnswer(work, child)).toBe("first");
    requestLook(work, 2, child, 3);
    mailbox(work, child).parent = MAIN;
    expect(finishLook(work, 2, "late", MAIN, false, 4)).toBe("late");
    expect(takeAnswer(work, child)).toBeUndefined();
  });

  it("keeps a late Codex child finding for its parent without printing it back to the child", () => {
    const work: Work = {};
    requestLook(work, 1, child, 0);
    mailbox(work, child).parent = MAIN;
    expect(pending(work, MAIN)).toBe(true);
    expect(finishLook(work, 1, "late", child, true, 3001)).toBe("");
    expect(takeAnswer(work, MAIN)).toBe("late");
    expect(takeAnswer(work, child)).toBeUndefined();
  });

  it("never promotes a waiter after session end", () => {
    const work: Work = {};
    requestLook(work, 1, MAIN, 0);
    requestLook(work, 2, child, 2);
    work.ended = true;
    expect(finishLook(work, 1, "diagnostic", MAIN, false, 3)).toBe("");
    expect(takeOver(work, 2, 4)).toBe(false);
    expect(requestLook(work, 3, MAIN, 5)).toBe("skip");
  });

  it("isolates a refusal and keeps the other files' diagnostics", async () => {
    const files = ["heavy.ts", "ok.ts", "bad.ts"].map((path) => ({
      path,
      before: null,
      now: "asked",
    }));
    const asked: string[][] = [];
    const error = {
      path: "bad.ts",
      line: 1,
      column: 1,
      message: "new",
      severity: "error" as const,
    };
    const answer = await askFiles(
      files,
      new AbortController().signal,
      async (group) => {
        const paths = group.map((file) => file.path);
        asked.push(paths);
        return paths.includes("heavy.ts")
          ? { status: "refused", message: "memoryLimit" }
          : {
              status: "complete",
              result: paths.includes("bad.ts") ? [error] : [],
            };
      },
    );
    expect(asked).toEqual([
      ["heavy.ts", "ok.ts", "bad.ts"],
      ["heavy.ts"],
      ["ok.ts"],
      ["bad.ts"],
    ]);
    expect(answer.refused).toEqual(files.slice(0, 1));
    expect(answer.files).toEqual(files.slice(1));
    expect(answer.diagnostics).toEqual([error]);
  });

  it("never retries a refused singleton or restarts the clock", async () => {
    const files = ["a.ts", "b.ts"].map((path) => ({
      path,
      before: null,
      now: "asked",
    }));
    const controller = new AbortController();
    let calls = 0;
    const answer = await askFiles(files, controller.signal, async () => {
      if (++calls === 2) controller.abort();
      return { status: "refused", message: "memoryLimit" };
    });
    expect(calls).toBe(2);
    expect(answer.refused).toEqual([files[0]]);
    expect(answer.files).toEqual([]);
  });

  it("drops only findings for changed or deleted text", () => {
    const files = ["a.ts", "b.ts", "c.ts"].map((path) => ({
      path,
      before: null,
      now: "asked",
    }));
    const texts = new Map([
      ["a.ts", "asked"],
      ["b.ts", "newer"],
    ]);
    expect(stalePaths(files, (path) => texts.get(path) ?? null)).toEqual(
      new Set(["b.ts", "c.ts"]),
    );
  });

  it("counts commands independently of the number of agents and changed files", () => {
    const work: Work = {};
    requestLook(work, 1, MAIN, 0);
    expect(capture(work, 1)).toBe(1);
    requestLook(work, 2, child, 1);
    requestLook(work, 3, child, 2);
    requestLook(work, 4, MAIN, 3);
    expect(work.owner?.commands).toBe(1);
    finishLook(work, 1, "", MAIN, true, 4);
    takeOver(work, 2, 5);
    expect(capture(work, 1)).toBe(0);
    expect(capture(work, 2)).toBe(3);
    expect(work.owner?.agents).toEqual([child, MAIN]);
  });
});

describe("installed shell hooks", () => {
  it("only disables background hooks for a known older Codex", () => {
    expect(supportsBackgroundHooks("codex", null)).toBe(true);
    expect(supportsBackgroundHooks("codex", "codex-cli 0.147.0")).toBe(false);
    expect(supportsBackgroundHooks("codex", "codex-cli 0.148.0")).toBe(true);
    expect(supportsBackgroundHooks("codex", "unknown")).toBe(true);
    expect(supportsBackgroundHooks("claude", null)).toBe(true);
    expect(supportsBackgroundHooks("claude", "2.1.68")).toBe(true);
    expect(supportsBackgroundHooks("claude", "2.1.69 (Claude Code)")).toBe(
      true,
    );
  });

  it("leaves all guards and edits synchronous, including Claude failures", () => {
    const tools = "Skill|Read|Edit|Write|MultiEdit|Bash|PowerShell";
    expect(foregroundMatcher("claude", "PreToolUse", tools)).toBe(tools);
    expect(foregroundMatcher(undefined, "PostToolUse", tools)).toBe(tools);
    expect(foregroundMatcher("claude", "PostToolUse", tools)).toBe(
      "Skill|Read|Edit|Write|MultiEdit",
    );
    expect(
      foregroundMatcher("codex", "PostToolUse", "Bash|apply_patch|Edit|Write"),
    ).toBe("apply_patch|Edit|Write");
    const groups = shellHookGroups(HOOK_VARIANTS.claude, "claude");
    for (const group of [groups.PostToolUse, groups.PostToolUseFailure]) {
      expect(group).toMatchObject({
        matcher: "Bash|PowerShell",
        hooks: [
          { asyncRewake: true, command: expect.stringContaining("exit 2") },
        ],
      });
    }
    expect(groups.SessionStart.hooks[0]).toMatchObject({ async: true });
    expect(groups.SessionEnd.hooks[0]).not.toHaveProperty("async");
  });

  it("starts Claude's shell check with the wrapper, as Windows gets `bash ` in front", () => {
    const groups = shellHookGroups(HOOK_VARIANTS.claude, "claude");
    for (const group of [groups.PostToolUse, groups.PostToolUseFailure])
      expect(group?.hooks[0]?.command).toMatch(
        /^"\$CLAUDE_PROJECT_DIR\/\.claude\/hooks\/oma-hook\.sh" /,
      );
  });

  it("preserves user handlers in a mixed group and hashes only the new Codex handler", () => {
    const user = { type: "command", command: "my-check" };
    const old = {
      matcher: "Bash",
      hooks: [{ name: "oma-hook-PostToolUse" }, user],
    };
    const { PostToolUse: shell } = shellHookGroups(
      HOOK_VARIANTS.codex,
      "codex",
    );
    expect(shell).toMatchObject({
      matcher: "Bash",
      hooks: [
        {
          async: true,
          commandWindows: expect.stringContaining("--background"),
        },
      ],
    });
    const merged = mergeHookGroups([old], [shell]);
    expect(merged).toEqual([{ matcher: "Bash", hooks: [user] }, shell]);
    expect(mergeHookGroups(merged, [shell])).toEqual(merged);
    expect(
      codexOmaHookTrustEntries({ hooks: { PostToolUse: merged } }, "file").map(
        ({ key }) => key,
      ),
    ).toEqual(["file:post_tool_use:1:0"]);
  });
});
