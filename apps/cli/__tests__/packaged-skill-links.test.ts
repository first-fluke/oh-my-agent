import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";

/** The committed output of `oma emit`: the skills that hosts install. */
const SKILLS = resolve(import.meta.dirname, "../../../skills");

// A path that climbs out of its folder, in a link, inline code or prose.
const CLIMBING_PATH =
  /(?<![\w./:\\-])(?:\.\.\/)+(?:[\w.-]+\/)*[\w.-]+\.[a-zA-Z0-9]+(?![\w./-])/g;

/** Written by `oma stack` in the project, so no package holds it. */
const PROJECT_FILES = new Set(["../stack/stack.yaml"]);

describe("the published skills", () => {
  it("name no file beside them that the package lacks", () => {
    const dead = readdirSync(SKILLS, { recursive: true, encoding: "utf8" })
      .filter((file) => /\.(md|yaml)$/.test(file))
      .flatMap((file) => {
        const path = join(SKILLS, file);
        const text = readFileSync(path, "utf8").replace(
          /^\s*(```|~~~)[\s\S]*?^\s*\1/gm,
          "",
        );
        return [...text.matchAll(CLIMBING_PATH)]
          .map(([link]) => link)
          .filter(
            (link) =>
              !PROJECT_FILES.has(link) &&
              !existsSync(resolve(dirname(path), link)),
          )
          .map((link) => `${relative(SKILLS, path)}: ${link}`);
      });
    expect(dead).toEqual([]);
  });
});
