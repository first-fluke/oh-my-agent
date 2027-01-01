import { join, relative, resolve, sep } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { tryGit } from "../io/git.js";
import { files, links, written } from "../test/files-in-memory.js";
import type { CliTool } from "../types/index.js";
import { setInstallContext } from "./install-context.js";
import { changedCommandNotes, moveToSharedFolder } from "./old-host-entries.js";
import {
  createVendorWorkflowSymlinks,
  linkSharedWorkflows,
} from "./skills-installer/workflow-links.js";

vi.mock(
  "node:fs",
  async () => (await import("../test/files-in-memory.js")).fsInMemory,
);
vi.mock("../io/git.js", () => ({ tryGit: vi.fn() }));

const root = resolve("/project");
const at = (path: string) => join(root, path);
const add = (path: string, text: string) => files.set(at(path), text);

// What releases wrote while the workflows were in `.agents/workflows/`. The
// descriptions are older than the ones the workflows have now.
const claude = (name: string, description: string) =>
  `---\nname: ${name}\ndescription: ${description}\ndisable-model-invocation: true\n---\n\n# /${name}\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n`;
const deepinit = claude(
  "deepinit",
  "Initialize project harness with AGENTS.md as table of contents,\n  ARCHITECTURE.md as domain map, and a structured docs/ knowledge base",
);
const STACK =
  "Auto-detect project tech stack and configure language-specific references";
const copilot = `---\ndescription: ${STACK}\nmode: agent\n---\n<!-- oma:generated -->\n\nRead and follow [.agents/workflows/stack-set.md](../../.agents/workflows/stack-set.md) step by step.\n`;
const pi = `---\ndescription: ${STACK}\n---\n<!-- oma:generated -->\n\nRead and follow \`.agents/workflows/stack-set.md\` step by step.\n\nUser request:\n$ARGUMENTS\n`;

/** What a workflow is today. */
const skillText = (name: string) =>
  `---\nname: ${name}\ndescription: Today\nmetadata:\n  oma-kind: workflow\n---\n`;

/** One run of the step. The files in memory stay, so take out what it removed. */
function run(): string[] {
  return moveToSharedFolder(root).removed.map(({ path }) => {
    files.delete(path);
    return relative(root, path).replaceAll(sep, "/");
  });
}

beforeEach(() => {
  for (const name of ["deepinit", "stack-set"])
    add(`.agents/skills/${name}/SKILL.md`, skillText(name));
});

afterEach(() => {
  files.clear();
  links.clear();
  vi.resetAllMocks();
  vi.restoreAllMocks();
});

describe("commands of older releases whose workflow is gone", () => {
  it.each([
    ["the file that oma wrote", deepinit],
    ["it in a checkout on Windows", deepinit.replaceAll("\n", "\r\n")],
    ["a link that Git holds as text", "../../../.agents/workflows/deepinit.md"],
  ])("get the link of today in place of %s", (_label, text) => {
    add(".claude/skills/deepinit/SKILL.md", text);

    expect(run()).toEqual([".claude/skills/deepinit/SKILL.md"]);
    createVendorWorkflowSymlinks(root, ["claude"], ["deepinit"]);

    expect(written).toHaveBeenCalledWith(
      join("..", "..", ".agents", "skills", "deepinit"),
      at(".claude/skills/deepinit"),
      "dir",
    );
    expect(changedCommandNotes(root)).toEqual([]);
  });

  it("go when no skill replaces them", () => {
    add(
      ".claude/skills/coordinate/SKILL.md",
      claude(
        "coordinate",
        "Coordinate multiple agents for a complex multi-domain project using PM planning, parallel agent spawning, and QA review",
      ),
    );

    expect(run()).toEqual([".claude/skills/coordinate/SKILL.md"]);
    expect(changedCommandNotes(root)).toEqual([]);
  });

  it("go from hosts that are not selected, which get nothing new", () => {
    add(".agents/oma-config.yaml", "vendors: [cursor]\n");
    add(".claude/skills/deepinit/SKILL.md", deepinit);
    add(".github/prompts/stack-set.prompt.md", copilot);
    add(".pi/prompts/stack-set.md", pi);

    expect(run()).toEqual([
      ".claude/skills/deepinit/SKILL.md",
      ".github/prompts/stack-set.prompt.md",
      ".pi/prompts/stack-set.md",
    ]);
    createVendorWorkflowSymlinks(root, ["cursor"], ["deepinit", "stack-set"]);
    // Only a call that removes has nothing but a path.
    expect(written.mock.calls.filter((call) => call.length > 1)).toEqual([]);
  });

  it("stay with a line of the user, and one note names them", () => {
    const changed = [
      ".claude/skills/deepinit/SKILL.md",
      ".pi/prompts/stack-set.md",
    ];
    add(changed[0] ?? "", `${deepinit}\nAlso run the linter.\n`);
    add(changed[1] ?? "", pi.replace(STACK, "How our team starts"));

    expect(run()).toEqual([]);
    expect(changedCommandNotes(root)).toEqual([
      expect.stringContaining(`: ${changed.join(", ")}. `),
    ]);
    expect(written).not.toHaveBeenCalled();
  });

  it("stay when their workflow is there: it is the user's", () => {
    add(".agents/workflows/deepinit.md", "My own steps\n");
    add(".claude/skills/deepinit/SKILL.md", deepinit);

    expect(run()).toEqual([]);
    expect(
      createVendorWorkflowSymlinks(root, ["claude"], ["deepinit"]).created,
    ).toEqual([]);
    expect(changedCommandNotes(root)).toEqual([]);
  });

  it("need no second run", () => {
    add(".claude/skills/deepinit/SKILL.md", deepinit);
    add(".github/prompts/stack-set.prompt.md", copilot);
    expect(run()).toHaveLength(2);
    written.mockClear();

    expect(run()).toEqual([]);
    expect(written).not.toHaveBeenCalled();
  });
});

describe("a command on Windows without the right to make links", () => {
  const folder = ".claude/skills/deepinit";
  const file = `${folder}/SKILL.md`;
  const skill = at(".agents/skills/deepinit");
  const text = "../../../.agents/skills/deepinit/SKILL.md";
  const hardLink = [join(skill, "SKILL.md"), at(file)];
  const linkText = [at(file), text];
  const junction = [skill, at(folder), "junction"];
  const modes = { "a file": "100644", "a link": "120000", nothing: undefined };

  it.each<[keyof typeof modes, string, string | undefined, string[]]>([
    ["a file", "the file that oma wrote", deepinit, hardLink],
    ["a file", "a junction", undefined, hardLink],
    ["a link", "its text", text, linkText],
    [
      "a link",
      "the text of a dead one",
      "../../../.agents/workflows/deepinit.md",
      linkText,
    ],
    ["a link", "a copy of the skill", skillText("deepinit"), linkText],
    ["a link", "a junction", undefined, linkText],
    ["nothing", "the file that oma wrote", deepinit, junction],
  ])(
    "is a junction only where Git has no folder (Git has %s, there is %s)",
    (inGit, _there, content, made) => {
      vi.spyOn(process, "platform", "get").mockReturnValue("win32");
      const mode = modes[inGit];
      vi.mocked(tryGit).mockReturnValue(
        mode ? `${mode} 47dc 0\t${file}\0` : "",
      );
      written.mockImplementation((path, to, kind) => {
        if (kind === "file" || kind === "dir")
          throw Object.assign(new Error("EPERM"), { code: "EPERM" });
        if (to === undefined) {
          files.delete(path);
          links.delete(path);
        } else if (String(to).startsWith("../")) files.set(path, to);
      });
      if (content) add(file, content);
      else links.set(at(folder), skill);

      run();
      createVendorWorkflowSymlinks(root, ["claude"], ["deepinit"]);

      const { calls, results } = written.mock;
      expect(
        calls.findLast(
          ([, to], call) =>
            typeof to === "string" && results[call]?.type === "return",
        ),
      ).toEqual(made);
    },
  );

  it("asks Git once for all hosts in the project, and never about HOME", () => {
    vi.spyOn(process, "platform", "get").mockReturnValue("win32");
    const linkFor = (...hosts: CliTool[]) =>
      createVendorWorkflowSymlinks(root, hosts, ["deepinit", "stack-set"])
        .created.length;

    expect(linkFor("claude", "kiro", "hermes")).toBe(6);
    expect(tryGit).toHaveBeenCalledTimes(1);

    expect(linkFor("hermes")).toBe(2);
    setInstallContext({ mode: "global", installRoot: root });
    expect(linkSharedWorkflows(root).created).toHaveLength(2);
    expect(linkFor("claude", "kiro", "hermes")).toBe(6);
    expect(tryGit).toHaveBeenCalledTimes(1);
  });
});
