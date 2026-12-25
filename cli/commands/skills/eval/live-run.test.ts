import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runSkillsEval } from "../eval.js";
import { resolveEvalRunner } from "./dispatch.js";
import { MIN_TASKS, type SkillsEvalOptions } from "./types.js";

vi.mock("./dispatch.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./dispatch.js")>()),
  resolveEvalRunner: vi.fn(),
}));

describe("runSkillsEval — live runs", () => {
  let root: string;
  let options: SkillsEvalOptions;
  let report: ReturnType<typeof vi.spyOn>;
  let notes: ReturnType<typeof vi.spyOn>;
  let warnings: ReturnType<typeof vi.spyOn>;

  beforeEach(() => {
    vi.mocked(resolveEvalRunner).mockReturnValue({
      vendor: "claude",
      model: "model-a",
    });
    report = vi.spyOn(console, "log").mockImplementation(() => {});
    notes = vi.spyOn(console, "error").mockImplementation(() => {});
    warnings = vi.spyOn(console, "warn").mockImplementation(() => {});
    root = mkdtempSync(join(tmpdir(), "oma-live-run-"));
    const taskDir = join(root, ".agents", "eval", "oma-test");
    mkdirSync(taskDir, { recursive: true });
    // A live run measures the installed skill, so the fixture installs one.
    const skillDir = join(root, ".agents", "skills", "oma-test");
    mkdirSync(skillDir, { recursive: true });
    writeFileSync(
      join(skillDir, "SKILL.md"),
      "---\nname: oma-test\ndescription: Fixture skill\n---\n",
    );
    for (let index = 0; index < MIN_TASKS; index += 1) {
      const task = {
        id: `task-${index}`,
        skill: "oma-test",
        domain: "test",
        prompt: `Task ${index}`,
        checker: { type: "judge" },
        weight: 1,
      };
      // JSON is YAML.
      writeFileSync(join(taskDir, `${task.id}.yaml`), JSON.stringify(task));
    }
    options = {
      skill: "oma-test",
      taskDir,
      _workspace: root,
      _liveDispatchFn: (arm) => arm,
      _judgeDispatchFn: (prompt) =>
        prompt.includes("\ntreatment\n") ? "PASS" : "FAIL",
    };
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    rmSync(root, { recursive: true, force: true });
  });

  const printedModels = () =>
    (JSON.parse(String(report.mock.lastCall?.[0])) as { models?: string[] })
      .models;

  it("shows and records the model, and says when a replay used another one", async () => {
    await runSkillsEval(true, {
      ...options,
      live: true,
      record: true,
      yes: true,
      trials: 2,
    });
    expect(notes.mock.calls.flat()).toContain(
      "  vendor/model: claude / model-a",
    );
    expect(printedModels()).toEqual(["claude / model-a"]);

    await runSkillsEval(true, options);
    expect(printedModels()).toEqual(["claude / model-a"]);
    expect(warnings).not.toHaveBeenCalled();

    vi.mocked(resolveEvalRunner).mockReturnValue({
      vendor: "claude",
      model: "model-b",
    });
    await runSkillsEval(true, options);
    expect(printedModels()).toEqual(["claude / model-a"]);
    expect(String(warnings.mock.lastCall?.[0])).toContain(
      "recorded with claude / model-a; the eval role now runs claude / model-b",
    );
  });

  it("compares another text with the installed one and says when there is no room left", async () => {
    const folder = join(root, ".agents", "skills", "oma-test");
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "SKILL.md"), "current text ".repeat(10));
    const draft = join(root, "draft.md");
    writeFileSync(draft, "draft text");
    const compare = {
      ...options,
      live: true,
      yes: true,
      trials: 2,
      against: draft,
      _liveDispatchFn: (_arm: string, prompt: string) =>
        prompt.includes("text") ? "treatment" : "baseline",
    };
    await runSkillsEval(false, compare);
    const printed = report.mock.calls.flat().join("\n");
    expect(printed).toContain("30 arm + 30 judge");
    expect(printed).toMatch(/none +0\/10 +0 /);
    expect(printed).toMatch(/draft +10\/10 +3 /);
    expect(printed).toMatch(/current +10\/10 +33 /);
    expect(printed).toContain("draft - current: 0.0%");
    expect(printed).toContain("No room left: all 5 tasks pass with the skill");

    report.mockClear();
    await runSkillsEval(false, { ...compare, maxTasks: 2 });
    const few = report.mock.calls.flat().join("\n");
    expect(few).toContain("INSUFFICIENT COVERAGE");
    expect(few).toMatch(/draft +4\/4 +3 /);

    await expect(
      runSkillsEval(false, { ...compare, live: false }),
    ).rejects.toThrow("--against needs --live");
  });

  it("stops before any model runs when a task replaces words that the skill lacks", async () => {
    const live = vi.fn();
    writeFileSync(
      join(String(options.taskDir), "names.yaml"),
      JSON.stringify({
        id: "names",
        skill: "oma-test",
        domain: "test",
        prompt: "Where?",
        replace_in_skill: { "old/folder": "k7/folder" },
        checker: { type: "assert", expect_contains: ["k7/folder"] },
        weight: 1,
      }),
    );
    await expect(
      runSkillsEval(false, {
        ...options,
        live: true,
        yes: true,
        _liveDispatchFn: live,
      }),
    ).rejects.toThrow('replaces "old/folder"');
    expect(live).not.toHaveBeenCalled();
  });

  it("measures a workflow like a skill, except for how it is chosen", async () => {
    rmSync(join(root, ".agents", "skills", "oma-test"), {
      recursive: true,
      force: true,
    });
    const folder = join(root, ".agents", "workflows");
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "oma-test.md"), "Follow these steps.");
    const live = vi.fn(options._liveDispatchFn);
    const run = { ...options, live: true, yes: true, _liveDispatchFn: live };
    await runSkillsEval(false, { ...run, maxTasks: 1 });
    expect(
      live.mock.calls
        .filter(([, prompt]) => prompt.includes("Follow these steps."))
        .map(([arm]) => arm),
    ).toEqual(["treatment"]);
    live.mockClear();
    await expect(
      runSkillsEval(false, { ...run, routing: true }),
    ).rejects.toThrow("--routing");
    expect(live).not.toHaveBeenCalled();
  });

  it("starts no more models at a time than OMA_SKILL_EVAL_CONCURRENCY says", async () => {
    vi.stubEnv("OMA_SKILL_EVAL_CONCURRENCY", "3");
    let running = 0;
    let most = 0;
    const slowly = async <T>(answer: T): Promise<T> => {
      running += 1;
      most = Math.max(most, running);
      await new Promise((resolve) => setImmediate(resolve));
      running -= 1;
      return answer;
    };
    const { _liveDispatchFn: live, _judgeDispatchFn: judge } = options;
    await runSkillsEval(true, {
      ...options,
      live: true,
      yes: true,
      _liveDispatchFn: async (...args) => slowly((await live?.(...args)) ?? ""),
      _judgeDispatchFn: async (prompt) => slowly((await judge?.(prompt)) ?? ""),
    });
    expect(most).toBe(3);
  });
});
