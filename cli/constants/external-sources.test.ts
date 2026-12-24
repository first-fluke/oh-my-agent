import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";
import { EXTERNAL_PACKAGES, EXTERNAL_SKILLS } from "./external-sources.js";

const REPO_ROOT = join(import.meta.dirname, "../..");

/** The folders of `.agents/` whose texts tell an agent what to run. */
const TEXT_DIRS = ["agents", "hooks", "rules", "skills", "workflows"];

/** `skills use <source>` and `skills add <source>`, with the tool's version. */
const LOAD_COMMAND = /\bskills(?:@([\w.-]+))? (?:use|add) ([\w./:@-]*\w)/g;

function textFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return textFiles(path);
    return /\.(?:md|ya?ml|json|toml|ts)$/.test(entry.name) ? [path] : [];
  });
}

/** Mentions of a listed skill that name no commit in a command, or another one. */
function otherVersions(text: string): string[] {
  return Object.entries(EXTERNAL_SKILLS).flatMap(([repo, commit]) => {
    const commands = [...text.matchAll(LOAD_COMMAND)].filter(
      ([, tool, source = ""]) =>
        source.toLowerCase().includes(repo.toLowerCase()) &&
        (tool !== EXTERNAL_PACKAGES.skills || !source.includes(commit)),
    );
    // `owner/repo@ref` in a table, `owner/repo/blob/ref/…` in a link.
    const refs = [
      ...text.matchAll(
        new RegExp(`${repo}(?:@|/(?:blob|tree)/)([\\w-]+)`, "gi"),
      ),
    ].filter(([, ref]) => ref !== commit);
    return [...commands, ...refs].map(([mention]) => mention);
  });
}

describe("versions of outside skills", () => {
  it("are the same in the list and in every text that ships", () => {
    const files = TEXT_DIRS.flatMap((dir) =>
      textFiles(join(REPO_ROOT, ".agents", dir)),
    );
    const differing = files.flatMap((file) =>
      otherVersions(readFileSync(file, "utf8")).map(
        (mention) => `${relative(REPO_ROOT, file)}: ${mention}`,
      ),
    );
    expect(differing).toEqual([]);
  });

  it("show up when a command or a link names another one", () => {
    const commit = EXTERNAL_SKILLS["oso95/scroll-world"];
    const tool = `bunx skills@${EXTERNAL_PACKAGES.skills} use`;
    const newer = "0123456789abcdef0123456789abcdef01234567";

    expect(
      otherVersions(`${tool} oso95/scroll-world@${commit} --skill scroll-world
[engine](https://github.com/oso95/scroll-world/blob/${commit}/SKILL.md)
The skill comes from https://github.com/oso95/scroll-world.`),
    ).toEqual([]);
    expect(
      otherVersions("bunx skills use oso95/scroll-world@scroll-world"),
    ).toEqual([
      "skills use oso95/scroll-world@scroll-world",
      "oso95/scroll-world@scroll-world",
    ]);
    expect(otherVersions(`${tool} oso95/scroll-world`)).toEqual([
      `skills@${EXTERNAL_PACKAGES.skills} use oso95/scroll-world`,
    ]);
    expect(
      otherVersions(`bunx skills use oso95/scroll-world@${commit}`),
    ).toEqual([`skills use oso95/scroll-world@${commit}`]);
    expect(
      otherVersions(`github.com/oso95/scroll-world/tree/${newer}/skills`),
    ).toEqual([`oso95/scroll-world/tree/${newer}`]);
  });
});
