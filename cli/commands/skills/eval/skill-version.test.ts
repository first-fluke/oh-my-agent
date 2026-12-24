import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  loadDraft,
  loadSkill,
  placeSkill,
  skillMentions,
} from "./skill-version.js";

describe("skill versions of an evaluation", () => {
  let root: string;

  const write = (path: string, text: string) => {
    const file = join(root, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
    return file;
  };
  const installed = () => loadSkill("oma-test", root);

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-skill-version-"));
    write(".agents/skills/oma-test/SKILL.md", "Reports go to reports/.");
    write(".agents/skills/oma-test/resources/form.md", "Save in reports/.");
    write(".agents/skills/_shared/core/style.md", "Short sentences.");
    write(".agents/skills/oma-other/SKILL.md", "Another skill.");
  });

  afterEach(() => rmSync(root, { recursive: true, force: true }));

  it("lays the folder and the shared files beside the run and names the folder", () => {
    const run = join(root, "run");
    const folder = join(run, ".agents/skills/oma-test");
    expect(placeSkill(installed(), run)).toBe(
      `Base directory for this skill: ${folder}\n\nReports go to reports/.`,
    );
    expect(readFileSync(join(folder, "resources/form.md"), "utf-8")).toBe(
      "Save in reports/.",
    );
    expect(existsSync(join(folder, "../_shared/core/style.md"))).toBe(true);
    expect(existsSync(join(folder, "../oma-other"))).toBe(false);
  });

  it("replaces a name in the text and in every file, but not in the installed skill", () => {
    const run = join(root, "run");
    const text = placeSkill(installed(), run, { "reports/": "k7/" });
    expect(text).toContain("Reports go to k7/.");
    const folder = join(run, ".agents/skills/oma-test");
    for (const file of ["SKILL.md", "resources/form.md"])
      expect(readFileSync(join(folder, file), "utf-8")).toContain("k7/");
    expect(installed().body).toContain("reports/");
    expect(skillMentions(installed(), "Save in")).toBe(true);
    expect(skillMentions(installed(), "k7/")).toBe(false);
  });

  it("changes its hash with every file that the agent could open", () => {
    const { hash } = installed();
    expect(installed().hash).toBe(hash);
    write(".agents/skills/oma-other/SKILL.md", "Changed.");
    expect(installed().hash).toBe(hash);
    for (const file of [
      "oma-test/resources/form.md",
      "_shared/core/style.md",
    ]) {
      const before = installed().hash;
      write(`.agents/skills/${file}`, "Changed.");
      expect(installed().hash).not.toBe(before);
    }
  });

  it("takes a file as another SKILL.md and a folder as another skill", () => {
    const run = join(root, "run");
    const form = join(run, ".agents/skills/oma-test/resources/form.md");

    const text = loadDraft(write("draft.md", "Shorter."), installed());
    expect(placeSkill(text, run)).toContain("\n\nShorter.");
    expect(readFileSync(form, "utf-8")).toBe("Save in reports/.");
    expect(text.hash).not.toBe(installed().hash);
    rmSync(run, { recursive: true });

    write("draft/SKILL.md", "Without the form.");
    const folder = loadDraft(join(root, "draft"), installed());
    expect(placeSkill(folder, run)).toContain("\n\nWithout the form.");
    expect(existsSync(form)).toBe(false);
    expect(existsSync(join(run, ".agents/skills/_shared/core/style.md"))).toBe(
      true,
    );

    expect(() => loadDraft(join(root, "missing.md"), installed())).toThrow(
      "--against",
    );
  });
});
