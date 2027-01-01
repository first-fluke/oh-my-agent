import { readdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { loadTaskFixtures } from "./fixtures.js";
import { loadSkill, skillMentions } from "./skill-version.js";

const root = join(import.meta.dirname, "../../../../..");
const evalRoot = join(root, ".agents/eval");
const skills = readdirSync(evalRoot, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map((entry) => entry.name);

/** Tasks whose right answer repeats a text of the prompt word for word. */
const REPEATS_THE_PROMPT = [
  "oma-market-badge-first-line",
  "developer-reference",
];

describe.each(skills)("evaluation tasks of %s", (skill) => {
  const { fixtures, skippedFiles } = loadTaskFixtures(join(evalRoot, skill));

  it("load without a skipped file", () => {
    expect(fixtures.length).toBeGreaterThan(0);
    expect(skippedFiles).toEqual([]);
  });

  it("ask every question once", () => {
    const prompts = fixtures.map((task) => task.prompt.trim());
    const repeated = fixtures.filter(
      (task, at) => prompts.indexOf(task.prompt.trim()) !== at,
    );
    expect(repeated.map((task) => task.id)).toEqual([]);
  });

  it("tell the judge what a right answer is", () => {
    const withoutRubric = fixtures.filter(
      ({ checker }) => checker.type === "judge" && !checker.rubric,
    );
    expect(withoutRubric.map((task) => task.id)).toEqual([]);
  });

  it("keep the expected words out of the prompt", () => {
    const givenAway = fixtures.filter(
      ({ id, prompt, checker }) =>
        checker.type === "assert" &&
        checker.expect_contains.some((text) => prompt.includes(text)) &&
        !REPEATS_THE_PROMPT.includes(id),
    );
    expect(givenAway.map((task) => task.id)).toEqual([]);
  });

  it("replace words that the skill says, and ask for the made-up ones", () => {
    const installed = loadSkill(skill, root);
    const pointless = fixtures.filter(({ replace_in_skill = {}, checker }) =>
      Object.entries(replace_in_skill).some(
        ([word, name]) =>
          !skillMentions(installed, word) ||
          !JSON.stringify(checker).includes(name),
      ),
    );
    expect(pointless.map((task) => task.id)).toEqual([]);
  });
});
