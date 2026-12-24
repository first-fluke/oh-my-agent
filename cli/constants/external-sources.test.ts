import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";
import { EXTERNAL_PACKAGES, EXTERNAL_SKILLS } from "./external-sources.js";

const REPO_ROOT = join(import.meta.dirname, "../..");

/** Texts that tell an agent or a reader what to run. */
const TEXT_DIRS = [
  ".agents/agents",
  ".agents/hooks",
  ".agents/rules",
  ".agents/skills",
  ".agents/workflows",
  "web/docs",
];

function textFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return textFiles(path);
    return /\.(?:mdx?|ya?ml|json|toml|ts)$/.test(entry.name) ? [path] : [];
  });
}

/** `skills use <source>` and `skills add <source>`, with the tool's version. */
const LOAD_COMMAND =
  /\bskills(?:@([\w.-]+))? (?:use|add) (https?:\/\/\S+|[\w.-]+\/[\w./@-]*\w)/g;

/** What a text gets from another repository in a version that is not listed. */
function otherVersions(text: string): string[] {
  const listed = Object.entries(EXTERNAL_SKILLS);
  const sources = listed.map((entry) => entry.join("@").toLowerCase());
  const commands = [...text.matchAll(LOAD_COMMAND)].filter(
    ([, tool, source = ""]) =>
      !source.startsWith("first-fluke/oh-my-agent") &&
      (tool !== EXTERNAL_PACKAGES.skills ||
        !sources.includes(source.toLowerCase())),
  );
  const others = listed.flatMap(([repo, commit]) => {
    const all = (pattern: string) => [
      ...text.matchAll(new RegExp(pattern, "gi")),
    ];
    return [
      // `owner/repo@ref`, `owner/repo/blob/ref/…`, `…usercontent.com/owner/repo/ref/…`
      ...all(`${repo}(?:@|/(?:blob|tree)/)([\\w-]+)`),
      ...all(`githubusercontent\\.com/${repo}/([\\w-]+)`),
    ]
      .filter(([, ref]) => ref !== commit)
      .concat(
        text.includes(`checkout ${commit}`) ? [] : all(`git clone .*${repo}`),
      );
  });
  return [...commands, ...others].map(([mention]) => mention);
}

describe("versions of outside skills", () => {
  it("are the same in the list and in every text", () => {
    const files = TEXT_DIRS.flatMap((dir) => textFiles(join(REPO_ROOT, dir)));
    const differing = files.flatMap((file) =>
      otherVersions(readFileSync(file, "utf8")).map(
        (mention) => `${relative(REPO_ROOT, file)}: ${mention}`,
      ),
    );
    expect(differing).toEqual([]);
  });

  it("show up when a text names another one, or a skill that is not listed", () => {
    const repo = "oso95/scroll-world";
    const commit = EXTERNAL_SKILLS[repo];
    const tool = `bunx skills@${EXTERNAL_PACKAGES.skills} use`;
    const newer = "0123456789abcdef0123456789abcdef01234567";

    expect(
      otherVersions(`${tool} ${repo}@${commit} --skill scroll-world
[engine](https://github.com/${repo}/blob/${commit}/SKILL.md)
The skill comes from https://github.com/${repo}.
git clone https://github.com/${repo}.git "$DIR"
git -C "$DIR" checkout ${commit}
bunx skills use first-fluke/oh-my-agent@oma-qa
Shipped skills use the shared text.`),
    ).toEqual([]);
    expect(otherVersions(`bunx skills use ${repo}@scroll-world`)).toEqual([
      `skills use ${repo}@scroll-world`,
      `${repo}@scroll-world`,
    ]);
    expect(otherVersions(`${tool} ${repo}`)).toEqual([
      `skills@${EXTERNAL_PACKAGES.skills} use ${repo}`,
    ]);
    expect(otherVersions(`bunx skills use ${repo}@${commit}`)).toEqual([
      `skills use ${repo}@${commit}`,
    ]);
    expect(otherVersions(`${tool} acme/tool@${newer} --skill tool`)).toEqual([
      `skills@${EXTERNAL_PACKAGES.skills} use acme/tool@${newer}`,
    ]);
    expect(otherVersions(`github.com/${repo}/tree/${newer}/skills`)).toEqual([
      `${repo}/tree/${newer}`,
    ]);
    expect(
      otherVersions(`https://raw.githubusercontent.com/${repo}/main/SKILL.md`),
    ).toEqual([`githubusercontent.com/${repo}/main`]);
    expect(otherVersions(`git clone https://github.com/${repo} dir`)).toEqual([
      `git clone https://github.com/${repo}`,
    ]);
  });
});
