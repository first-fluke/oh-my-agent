import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createPersistentFixture } from "../../test/persistent-fixture.js";
import { _resetInstallContext, setInstallContext } from "../install-context.js";
import {
  findDanglingVendorWrappers,
  removeDanglingVendorWrappers,
} from "./dangling-wrappers.js";
import {
  WORKFLOW_LINK_LEDGER_PATH,
  WorkflowLinkLedger,
} from "./workflow-link-ledger.js";
import {
  generatedWrapperWorkflow,
  stampWorkflowWrapper,
} from "./wrapper-ownership.js";

const testHome = vi.hoisted(() => ({ path: undefined as string | undefined }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => testHome.path ?? actual.homedir() };
});

let base: string;
let root: string;

/** Present on disk, including as a link that no longer resolves. */
function present(path: string): boolean {
  return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
}

function write(path: string, content: string): string {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
  return path;
}

function workflow(name: string): string {
  return write(
    join(root, ".agents", "workflows", `${name}.md`),
    `---\nname: ${name}\ndescription: ${name}\n---\nsteps\n`,
  );
}

function skill(name: string): string {
  write(join(root, ".agents", "skills", name, "SKILL.md"), `# ${name}\n`);
  return join(root, ".agents", "skills", name);
}

/** `<vendor>/skills/<name>/SKILL.md` linked at the workflow file. */
function workflowLink(vendorSkills: string, name: string): string {
  const dir = join(root, vendorSkills, name);
  mkdirSync(dir, { recursive: true });
  const file = join(dir, "SKILL.md");
  symlinkSync(
    relative(dir, join(root, ".agents", "workflows", `${name}.md`)),
    file,
    "file",
  );
  return file;
}

/** `<vendor>/skills/<name>` linked at the skill directory. */
function skillLink(vendorSkills: string, name: string): string {
  const dir = join(root, vendorSkills);
  mkdirSync(dir, { recursive: true });
  const link = join(dir, name);
  symlinkSync(
    relative(dir, join(root, ".agents", "skills", name)),
    link,
    "junction",
  );
  return link;
}

const routerBody = (name: string): string =>
  `---\nname: ${name}\ndescription: Workflow: ${name}\ndisable-model-invocation: true\n---\n\n# /${name}\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n`;
const markedBody = (name: string): string =>
  `---\nname: ${name}\ndescription: Workflow: ${name}\n---\n<!-- oma:generated -->\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n`;
const copilotPrompt = (name: string): string =>
  `---\ndescription: Workflow: ${name}\nmode: agent\n---\n<!-- oma:generated -->\n\nRead and follow [.agents/workflows/${name}.md](../../.agents/workflows/${name}.md) step by step.\n`;
const piPrompt = (name: string): string =>
  `---\ndescription: Workflow: ${name}\n---\n<!-- oma:generated -->\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n\nUser request:\n$ARGUMENTS\n`;

beforeEach(() => {
  base = mkdtempSync(join(tmpdir(), "oma-dangling-wrappers-"));
  root = join(base, "project");
  // A live workflow and skill: the folders exist, so a missing entry in them
  // is a retired one rather than a broken install.
  workflow("work");
  skill("oma-live");
});

afterEach(() => {
  testHome.path = undefined;
  rmSync(base, { recursive: true, force: true });
});

describe("generatedWrapperWorkflow", () => {
  it("recognizes signed Pi prompts using native Windows global paths", () => {
    const target = String.raw`C:\Users\tester\.agents\workflows\ralph.md`;
    const body = stampWorkflowWrapper(
      piPrompt("ralph").replace(".agents/workflows/ralph.md", target),
    );
    expect(generatedWrapperWorkflow(body)).toBe(target);
    expect(
      generatedWrapperWorkflow(
        body.replace("description: Workflow: ralph", "description: My policy"),
      ),
    ).toBeUndefined();
  });

  it("stamps LF and CRLF wrappers identically and verifies CRLF checkouts", () => {
    const lf = stampWorkflowWrapper(copilotPrompt("ralph"));
    const crlf = stampWorkflowWrapper(
      copilotPrompt("ralph").replace(/\n/g, "\r\n"),
    );
    const stamp = (text: string) =>
      text.match(/oma:wrapper-sha256=([a-f0-9]{64})/)?.[1];
    expect(stamp(crlf)).toBe(stamp(lf));
    const checkout = lf.replace(/\n/g, "\r\n");
    expect(generatedWrapperWorkflow(checkout)).toBe(
      ".agents/workflows/ralph.md",
    );
    expect(
      generatedWrapperWorkflow(
        checkout.replace("step by step", "step by step, carefully"),
      ),
    ).toBeUndefined();
  });

  it.each([
    ["Claude router", routerBody("ralph")],
    ["marked wrapper", markedBody("ralph")],
    ["Copilot prompt", copilotPrompt("ralph")],
    ["pi prompt", piPrompt("ralph")],
    ["CRLF checkout", routerBody("ralph").replace(/\n/g, "\r\n")],
  ])("recognizes the %s body and names its workflow", (_label, content) => {
    expect(generatedWrapperWorkflow(content)).toBe(
      ".agents/workflows/ralph.md",
    );
  });

  // Routers earlier releases wrote with a YAML-wrapped description, found in
  // projects whose `vendors:` list has no claude.
  it.each([
    [
      "orchestrate",
      "Automated CLI-based parallel agent execution that spawns subagents\n  via Gemini CLI, coordinates through MCP Memory, monitors progress, and runs\n  verification",
    ],
    [
      "ralph",
      "Ralph - persistent self-referential execution loop wrapping\n  ultrawork with independent verifier verification",
    ],
  ])("recognizes the shipped %s router", (name, description) => {
    expect(
      generatedWrapperWorkflow(
        `---\nname: ${name}\ndescription: ${description}\ndisable-model-invocation: true\n---\n\n# /${name}\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n`,
      ),
    ).toBe(`.agents/workflows/${name}.md`);
  });

  it.each([
    [
      "an edited description",
      routerBody("ralph").replace("Workflow: ralph", "Our release procedure"),
    ],
    [
      "a changed permission",
      routerBody("ralph").replace(
        "disable-model-invocation: true",
        "disable-model-invocation: false",
      ),
    ],
    [
      "an additional permission",
      markedBody("ralph").replace(
        "name: ralph",
        "allowed-tools: Read\nname: ralph",
      ),
    ],
    ["an added line", `${routerBody("ralph")}\nAlso run the linter.\n`],
    [
      "a changed instruction",
      routerBody("ralph").replace("step by step", "carefully"),
    ],
    ["no frontmatter", "# /ralph\n\nRead and follow `x` step by step.\n"],
    [
      "a heading for another workflow",
      routerBody("ralph").replace("# /ralph", "# /mine"),
    ],
    [
      "a name for another workflow",
      routerBody("ralph").replace("name: ralph", "name: mine"),
    ],
    ["a user skill", "---\nname: ralph\n---\n\n# Ralph\n\nMy own notes.\n"],
  ])("does not claim a file with %s", (_label, content) => {
    expect(generatedWrapperWorkflow(content)).toBeUndefined();
  });
});

describe("removeDanglingVendorWrappers", () => {
  // Folders of vendors the project selected and of vendors it did not look
  // the same on disk; the pass takes no vendor list, so every folder is
  // covered, including `.gemini/`, which oma no longer emits.
  const VENDOR_SKILLS = [
    ".claude/skills",
    ".codex/skills",
    ".commandcode/skills",
    ".cursor/skills",
    ".github/skills",
    ".kiro/skills",
    ".opencode/skills",
    ".qwen/skills",
    ".gemini/skills",
  ];

  it.each(VENDOR_SKILLS)(
    "removes workflow and skill links whose target is gone under %s",
    (vendorSkills) => {
      const retiredWorkflow = workflowLink(vendorSkills, "ralph");
      const retiredSkill = skillLink(vendorSkills, "oma-retired");
      const liveWorkflow = workflowLink(vendorSkills, "work");
      const liveSkill = skillLink(vendorSkills, "oma-live");

      const removed = removeDanglingVendorWrappers(root);

      expect(removed.map((w) => w.display)).toEqual([
        `${vendorSkills}/oma-retired`,
        `${vendorSkills}/ralph/SKILL.md`,
      ]);
      expect(removed.map((w) => w.target)).toEqual([
        ".agents/skills/oma-retired",
        ".agents/workflows/ralph.md",
      ]);
      expect(present(retiredWorkflow)).toBe(false);
      expect(present(dirname(retiredWorkflow))).toBe(false);
      expect(present(retiredSkill)).toBe(false);
      expect(existsSync(liveWorkflow)).toBe(true);
      expect(existsSync(liveSkill)).toBe(true);
    },
  );

  it("removes generated wrapper files of a retired workflow and keeps live ones", () => {
    const router = write(
      join(root, ".claude", "skills", "ralph", "SKILL.md"),
      routerBody("ralph"),
    );
    const marked = write(
      join(root, ".qwen", "skills", "ralph", "SKILL.md"),
      markedBody("ralph"),
    );
    const prompt = write(
      join(root, ".github", "prompts", "ralph.prompt.md"),
      copilotPrompt("ralph"),
    );
    const pi = write(
      join(root, ".pi", "prompts", "ralph.md"),
      piPrompt("ralph"),
    );
    const live = write(
      join(root, ".claude", "skills", "work", "SKILL.md"),
      routerBody("work"),
    );
    const livePrompt = write(
      join(root, ".github", "prompts", "work.prompt.md"),
      copilotPrompt("work"),
    );

    const removed = removeDanglingVendorWrappers(root);

    expect(removed.map((w) => [w.display, w.kind])).toEqual([
      [".claude/skills/ralph/SKILL.md", "generated"],
      [".github/prompts/ralph.prompt.md", "generated"],
      [".pi/prompts/ralph.md", "generated"],
      [".qwen/skills/ralph/SKILL.md", "generated"],
    ]);
    for (const path of [router, marked, prompt, pi])
      expect(present(path)).toBe(false);
    expect(present(dirname(router))).toBe(false);
    expect(existsSync(live)).toBe(true);
    expect(existsSync(livePrompt)).toBe(true);
  });

  it("removes a flat command link to a retired workflow", () => {
    const commands = join(root, ".zcode", "commands");
    mkdirSync(commands, { recursive: true });
    const retired = join(commands, "ralph.md");
    symlinkSync("../../.agents/workflows/ralph.md", retired, "file");
    const live = join(commands, "work.md");
    symlinkSync("../../.agents/workflows/work.md", live, "file");

    removeDanglingVendorWrappers(root);

    expect(present(retired)).toBe(false);
    expect(existsSync(live)).toBe(true);
  });

  it("keeps files a person wrote or changed, even under a retired workflow's name", () => {
    const edited = write(
      join(root, ".claude", "skills", "ralph", "SKILL.md"),
      `${routerBody("ralph")}\nThen open a pull request.\n`,
    );
    const authored = write(
      join(root, ".codex", "skills", "ralph", "SKILL.md"),
      "---\nname: ralph\ndescription: Mine\n---\n\n# Ralph\n\nMy own loop.\n",
    );
    const editedPrompt = write(
      join(root, ".github", "prompts", "ralph.prompt.md"),
      copilotPrompt("ralph").replace("step by step", "and report back"),
    );
    const userCommand = write(
      join(root, ".zcode", "commands", "ralph.md"),
      "Run my own loop.\n",
    );

    expect(findDanglingVendorWrappers(root)).toEqual([]);
    expect(removeDanglingVendorWrappers(root)).toEqual([]);
    for (const path of [edited, authored, editedPrompt, userCommand])
      expect(existsSync(path)).toBe(true);
  });

  it("removes only its own file from a directory the user also uses", () => {
    const link = workflowLink(".claude/skills", "ralph");
    const notes = write(join(dirname(link), "notes.md"), "mine\n");

    removeDanglingVendorWrappers(root);

    expect(present(link)).toBe(false);
    expect(readFileSync(notes, "utf-8")).toBe("mine\n");
  });

  it("keeps dangling links that do not point into this install's .agents", () => {
    const skills = join(root, ".claude", "skills");
    mkdirSync(skills, { recursive: true });
    const elsewhere = join(skills, "their-skill");
    symlinkSync(join(base, "other", ".agents", "skills", "x"), elsewhere);
    const inProject = join(skills, "local");
    symlinkSync("../../tools/missing", inProject);

    expect(removeDanglingVendorWrappers(root)).toEqual([]);
    expect(present(elsewhere)).toBe(true);
    expect(present(inProject)).toBe(true);
  });

  it("removes nothing when the folder that should hold the target is missing", () => {
    // A half-copied install must not read as every workflow being retired.
    const link = workflowLink(".claude/skills", "work");
    const generated = write(
      join(root, ".qwen", "skills", "work", "SKILL.md"),
      markedBody("work"),
    );
    rmSync(join(root, ".agents", "workflows"), { recursive: true });

    expect(removeDanglingVendorWrappers(root)).toEqual([]);
    expect(present(link)).toBe(true);
    expect(existsSync(generated)).toBe(true);
  });

  it("does not walk a vendor skills folder that is itself a link", () => {
    mkdirSync(join(root, ".claude"), { recursive: true });
    const shared = join(base, "shared-skills");
    mkdirSync(shared);
    symlinkSync(shared, join(root, ".claude", "skills"), "junction");
    const inside = join(shared, "oma-retired");
    symlinkSync(join(root, ".agents", "skills", "oma-retired"), inside);

    expect(removeDanglingVendorWrappers(root)).toEqual([]);
    expect(present(inside)).toBe(true);
  });

  it("removes a recorded copy fallback once its workflow is gone, unless it was edited", () => {
    const source = workflow("ralph");
    const copy = write(
      join(root, ".claude", "skills", "ralph", "SKILL.md"),
      readFileSync(source, "utf-8"),
    );
    const edited = write(
      join(root, ".codex", "skills", "ralph", "SKILL.md"),
      readFileSync(source, "utf-8"),
    );
    const ledger = new WorkflowLinkLedger(root);
    ledger.record(copy, source, "copy");
    ledger.record(edited, source, "copy");
    ledger.save();
    writeFileSync(edited, "my own text\n");
    rmSync(source);

    const removed = removeDanglingVendorWrappers(root);

    expect(removed.map((w) => w.display)).toEqual([
      ".claude/skills/ralph/SKILL.md",
    ]);
    expect(present(copy)).toBe(false);
    expect(readFileSync(edited, "utf-8")).toBe("my own text\n");
    const links = JSON.parse(
      readFileSync(join(root, WORKFLOW_LINK_LEDGER_PATH), "utf-8"),
    ).links;
    expect(Object.keys(links)).toEqual([edited]);
  });

  it("leaves HOME-scoped vendor folders of a project install alone", () => {
    // Antigravity's skills live under HOME even for a project install. That
    // folder is outside the native root: only the vendor selection writes it.
    testHome.path = join(base, "home");
    const home = join(testHome.path, ".gemini", "antigravity-cli", "skills");
    mkdirSync(home, { recursive: true });
    const link = join(home, "oma-retired");
    symlinkSync(join(root, ".agents", "skills", "oma-retired"), link);

    expect(removeDanglingVendorWrappers(root)).toEqual([]);
    expect(present(link)).toBe(true);
  });

  it("cleans a global install's HOME folders only from a persistent source", () => {
    // Global mode: definitions live in the install root, vendor folders in
    // HOME. `root` is under the OS temp directory, which a global projection
    // must never be pruned from; a checkout-local fixture is persistent.
    const home = join(base, "home");
    const seed = (installRoot: string, name: string): string => {
      write(join(installRoot, ".agents", "skills", "oma-live", "SKILL.md"), "");
      const dir = join(home, ".claude", "skills");
      mkdirSync(dir, { recursive: true });
      const link = join(dir, name);
      symlinkSync(join(installRoot, ".agents", "skills", name), link);
      return link;
    };
    const persistent = createPersistentFixture("oma-dangling-wrappers-");
    try {
      const fromTemp = seed(root, "oma-retired-temp");
      const fromPersistent = seed(persistent, "oma-retired");

      expect(removeDanglingVendorWrappers(root, home)).toEqual([]);
      expect(
        removeDanglingVendorWrappers(persistent, home).map((w) => w.display),
      ).toEqual([".claude/skills/oma-retired"]);
      expect(present(fromTemp)).toBe(true);
      expect(present(fromPersistent)).toBe(false);
    } finally {
      rmSync(persistent, { recursive: true, force: true });
    }
  });

  it("cleans the folder that a variable names and the standard one", () => {
    const persistent = createPersistentFixture("oma-dangling-folders-");
    const agents = join(persistent, ".agents");
    testHome.path = join(base, "home");
    const named = join(base, "an other folder");
    vi.stubEnv("CLAUDE_CONFIG_DIR", join(named, "claude"));
    vi.stubEnv("PI_CODING_AGENT_DIR", join(named, "pi"));
    setInstallContext({ installRoot: persistent, mode: "global" });
    try {
      write(join(agents, "skills", "oma-live", "SKILL.md"), "");
      write(join(agents, "workflows", "work.md"), "");
      const links = [join(named, "claude"), join(testHome.path, ".claude")].map(
        (folder) => {
          mkdirSync(join(folder, "skills"), { recursive: true });
          const link = join(folder, "skills", "oma-retired");
          symlinkSync(join(agents, "skills", "oma-retired"), link, "junction");
          return link;
        },
      );
      const prompt = write(
        join(named, "pi", "prompts", "ralph.md"),
        stampWorkflowWrapper(
          piPrompt("ralph").replace(
            ".agents/workflows/ralph.md",
            join(agents, "workflows", "ralph.md"),
          ),
        ),
      );

      const removed = removeDanglingVendorWrappers(persistent, testHome.path);

      expect(removed.map((wrapper) => wrapper.display).sort()).toEqual(
        [links[0], prompt, ".claude/skills/oma-retired"].sort(),
      );
      expect([...links, prompt].filter(present)).toEqual([]);
    } finally {
      vi.unstubAllEnvs();
      _resetInstallContext();
      rmSync(persistent, { recursive: true, force: true });
    }
  });

  it("finds without removing, and is idempotent once removed", () => {
    const link = workflowLink(".kiro/skills", "ralph");

    expect(findDanglingVendorWrappers(root).map((w) => w.display)).toEqual([
      ".kiro/skills/ralph/SKILL.md",
    ]);
    expect(present(link)).toBe(true);

    expect(removeDanglingVendorWrappers(root)).toHaveLength(1);
    expect(removeDanglingVendorWrappers(root)).toEqual([]);
    expect(findDanglingVendorWrappers(root)).toEqual([]);
  });
});
