import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { discoverSkills } from "../../../.agents/hooks/core/skill-injector.ts";
import { knownSkillNames } from "../../../.agents/hooks/core/skill-route.ts";
import { inspectInstallManifests } from "../commands/install/install-summary.js";
import { auditSkills } from "../commands/skills/audit.js";
import { loadSkillCatalog } from "../commands/skills/eval/routing.js";
import { lintSkills } from "../commands/skills/lint.js";
import { discoverSkillDirs } from "../platform/emit/agent-skills.js";
import {
  readManagedSkills,
  recordUpdatedSkills,
} from "../platform/managed-skill-ownership.js";
import { getInstalledSkillNames } from "../platform/skills-installer/skill-symlinks.js";
import { linkSharedWorkflows } from "../platform/skills-installer/workflow-links.js";
import { collectSkills } from "../scripts/generate-skill-catalog.mjs";
import { buildGraph } from "../utils/graph.js";

let root: string;

function write(path: string, text: string): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-workflow-folders-"));
  for (const name of ["oma-qa", "my-skill"])
    write(
      `.agents/skills/${name}/SKILL.md`,
      `---\nname: ${name}\ndescription: ${name}\n---\n`,
    );
  for (const name of ["linked", "copied", "text"])
    write(
      `.agents/workflows/${name}.md`,
      `---\nname: ${name}\ndescription: ${name}\n---\n`,
    );
  // Native OMA workflow living directly under .agents/skills/ (including an `oma-` prefix).
  for (const name of ["native", "oma-mode"])
    write(
      `.agents/skills/${name}/SKILL.md`,
      `---\nname: ${name}\ndescription: ${name}\ndisable-model-invocation: true\nmetadata:\n  oma-kind: workflow\n---\n`,
    );
  linkSharedWorkflows(root);
  // As Windows and Git have it where they can make no link.
  const file = (name: string) => `.agents/skills/${name}/SKILL.md`;
  for (const name of ["copied", "text"]) rmSync(join(root, file(name)));
  write(
    file("copied"),
    "---\r\nname: copied\r\ndescription: copied\r\n---\r\n",
  );
  write(file("text"), "../../workflows/text.md");
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

it.each<[string, count: () => number]>([
  ["getInstalledSkillNames", () => getInstalledSkillNames(root).length],
  ["the hook that suggests skills", () => discoverSkills(root, null).length],
  ["the hook that records skills", () => knownSkillNames(root, null).size],
  [
    "the summary of an installation",
    () => inspectInstallManifests(root, [], []).installedSkills.length,
  ],
  ["oma skill audit", () => auditSkills(root).skillCount],
  ["oma skill lint", () => lintSkills(root).skillCount],
  ["the evaluation of skills", () => loadSkillCatalog(root).length],
  [
    "oma visualize",
    () =>
      buildGraph(root).nodes.filter(({ category }) => category === "skill")
        .length,
  ],
  ["the emitted packages", () => discoverSkillDirs(root).length],
  [
    "the list in the README",
    () => collectSkills(join(root, ".agents", "skills")).length,
  ],
  [
    "recordUpdatedSkills",
    () => {
      recordUpdatedSkills(root, root);
      return readManagedSkills(root).size;
    },
  ],
])("a folder that only shows a workflow is no skill for %s", (_, count) => {
  expect(readdirSync(join(root, ".agents", "skills"))).toHaveLength(7);
  expect(count()).toBe(2);
});
