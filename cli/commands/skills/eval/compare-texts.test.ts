import { describe, expect, it } from "vitest";
import { compareTexts } from "./compare-texts.js";
import { skillVersion } from "./skill-version.js";
import type { EvalArm, RolloutEntry, TaskFixture } from "./types.js";

const task = (id: string, domain: string): TaskFixture => ({
  id,
  skill: "oma-test",
  domain,
  prompt: id,
  checker: { type: "judge" },
  weight: 1,
});

const run = (
  taskId: string,
  arm: EvalArm,
  score?: 0 | 1,
  trial = 0,
): RolloutEntry => ({
  taskId,
  arm,
  score,
  trial,
  output: "",
  usage: {
    status: "actual",
    inputTokens: 1,
    outputTokens: 1,
    costUsd: arm === "draft" ? 0.01 : 0.03,
    durationMs: 4_000,
    model: null,
  },
});

describe("compareTexts", () => {
  const skill = skillVersion("oma-test", "x".repeat(400));
  const draft = { path: "short.md", version: skillVersion("oma-test", "x") };
  const tasks = [task("bug", "bugs"), task("clean", "clean changes")];

  it("counts passes, size and cost per text and per domain", () => {
    const { texts, draft: result } = compareTexts(
      tasks,
      [
        run("bug", "baseline", 0),
        run("bug", "draft", 1),
        run("bug", "treatment", 1),
        run("clean", "baseline", 1),
        run("clean", "draft", 0),
        run("clean", "treatment", 1),
      ],
      skill,
      draft,
    );
    expect(texts).toMatchObject([
      { text: "none", tokens: 0, passed: 1, runs: 2, costUsd: 0.03 },
      { text: "draft", tokens: 1, passed: 1, runs: 2, costUsd: 0.01 },
      { text: "current", tokens: 100, passed: 2, runs: 2, seconds: 4 },
    ]);
    expect(texts[1]?.domains).toEqual({
      bugs: { passed: 1, runs: 1 },
      "clean changes": { passed: 0, runs: 1 },
    });
    expect(result).toMatchObject({ path: "short.md", difference: -0.5 });
  });

  it("leaves out a trial that one of the texts has not finished", () => {
    const { texts } = compareTexts(
      tasks,
      [
        run("bug", "baseline", 1),
        run("bug", "draft", 1),
        run("bug", "treatment", 1),
        run("bug", "baseline", 1, 1),
        run("bug", "treatment", 1, 1),
        run("clean", "baseline", 1),
        run("clean", "draft"),
        run("clean", "treatment", 1),
      ],
      skill,
      draft,
    );
    expect(texts.map(({ runs }) => runs)).toEqual([1, 1, 1]);
  });

  it("compares two texts when there is no draft", () => {
    const result = compareTexts(
      tasks,
      [run("bug", "baseline", 0), run("bug", "treatment", 1)],
      skill,
    );
    expect(result.texts.map(({ text }) => text)).toEqual(["none", "current"]);
    expect(result.draft).toBeUndefined();
  });
});
