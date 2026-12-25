import {
  cpSync,
  existsSync,
  linkSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { canCreateFileSymlink, linkedFile } from "../test/link-assertions.js";
import { createPersistentFixture } from "../test/persistent-fixture.js";
import { stampWorkflowWrapper } from "../test/workflow-wrapper.js";
import { hostFolder } from "../utils/host-folder.js";
import { _resetInstallContext, setInstallContext } from "./install-context.js";
import { recordManagedSkills } from "./managed-skill-ownership.js";
import {
  entryLabel,
  findOldEntries,
  moveToSharedFolder,
  oldEntryNotes,
  removeOldEntries,
} from "./old-host-entries.js";
import {
  WORKFLOW_LINK_LEDGER_PATH,
  WorkflowLinkLedger,
} from "./skills-installer/workflow-link-ledger.js";

const testHome = vi.hoisted(() => ({ path: undefined as string | undefined }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => testHome.path ?? actual.homedir() };
});

/** Hosts that read `.agents/skills`, and one that oma no longer serves. */
const READ_SHARED = [
  ".codex/skills",
  ".commandcode/skills",
  ".cursor/skills",
  ".gemini/skills",
  ".github/skills",
  ".minimax/skills",
  ".opencode/skills",
  ".qoder/skills",
  ".qwen/skills",
];
const READ_THEIR_OWN = [".claude/skills", ".kiro/skills"];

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

const text = (path: string): string => readFileSync(path, "utf-8");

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

/** `<shared>/<name>/SKILL.md` exposing the workflow in `.agents/skills`. */
function sharedWorkflow(name: string): string {
  return write(
    join(root, ".agents", "skills", name, "SKILL.md"),
    text(join(root, ".agents", "workflows", `${name}.md`)),
  );
}

/** `<vendor>/skills/<name>` linked at the skill directory. */
function skillLink(vendorSkills: string, name: string, target = name): string {
  const link = join(root, vendorSkills, name);
  mkdirSync(dirname(link), { recursive: true });
  symlinkSync(join(root, ".agents", "skills", target), link, "junction");
  return link;
}

const label = ({ path }: { path: string }): string => entryLabel(root, path);

const router = (name: string): string =>
  `---\nname: ${name}\ndescription: Workflow: ${name}\ndisable-model-invocation: true\n---\n\n# /${name}\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n`;
const copilotPrompt = (name: string): string =>
  `---\ndescription: Workflow: ${name}\nmode: agent\n---\n<!-- oma:generated -->\n\nRead and follow [.agents/workflows/${name}.md](../../.agents/workflows/${name}.md) step by step.\n`;
const piPrompt = (name: string, file = `.agents/workflows/${name}.md`) =>
  `---\ndescription: Workflow: ${name}\n---\n<!-- oma:generated -->\n\nRead and follow \`${file}\` step by step.\n\nUser request:\n$ARGUMENTS\n`;

beforeEach(() => {
  base = mkdtempSync(join(tmpdir(), "oma-old-entries-"));
  root = join(base, "project");
  // The folders exist, so an entry whose target is missing in them is a retired
  // one rather than a sign of a broken install.
  workflow("work");
  skill("oma-live");
});

afterEach(() => {
  testHome.path = undefined;
  vi.unstubAllEnvs();
  _resetInstallContext();
  rmSync(base, { recursive: true, force: true });
});

describe("old entries in a project", () => {
  it.each([...READ_SHARED, ...READ_THEIR_OWN])(
    "removes a workflow and a skill that are gone from %s",
    (vendorSkills) => {
      const retiredWorkflow = workflowLink(vendorSkills, "ralph");
      const retiredSkill = skillLink(vendorSkills, "oma-retired");
      write(join(root, vendorSkills, "notes.md"), "mine\n");

      const removed = removeOldEntries(root);

      expect(removed.map(label)).toEqual([
        `${vendorSkills}/oma-retired`,
        `${vendorSkills}/ralph/SKILL.md`,
      ]);
      expect(removed.map(({ target }) => target)).toEqual([
        ".agents/skills/oma-retired",
        ".agents/workflows/ralph.md",
      ]);
      expect(present(retiredWorkflow)).toBe(false);
      expect(present(retiredSkill)).toBe(false);
      expect(readdirSync(join(root, vendorSkills))).toEqual(["notes.md"]);
    },
  );

  it.each(READ_SHARED)(
    "removes everything that the host reads in .agents/skills from %s",
    (vendorSkills) => {
      skill("my-skill");
      sharedWorkflow("work");
      workflowLink(vendorSkills, "work");
      skillLink(vendorSkills, "oma-live");
      skillLink(vendorSkills, "my-skill");

      expect(removeOldEntries(root)).toHaveLength(3);

      expect(present(join(root, vendorSkills))).toBe(false);
      expect(existsSync(dirname(join(root, vendorSkills)))).toBe(true);
      for (const name of ["oma-live", "my-skill"])
        expect(
          existsSync(join(root, ".agents", "skills", name, "SKILL.md")),
        ).toBe(true);
      expect(findOldEntries(root)).toEqual([]);
    },
  );

  it.each(READ_THEIR_OWN)("keeps what the host reads in %s", (vendorSkills) => {
    workflowLink(vendorSkills, "work");
    skillLink(vendorSkills, "oma-live");

    expect(removeOldEntries(root)).toEqual([]);
    expect(readdirSync(join(root, vendorSkills)).sort()).toEqual([
      "oma-live",
      "work",
    ]);
  });

  it("removes what stands for a link where Windows or Git made none", () => {
    recordManagedSkills(root, ["oma-live"]);
    const skills = join(root, ".codex", "skills");
    sharedWorkflow("work");
    // A copy that a teammate committed, with the line ends of a checkout.
    write(
      join(skills, "work", "SKILL.md"),
      text(join(root, ".agents", "workflows", "work.md")).replaceAll(
        "\n",
        "\r\n",
      ),
    );
    workflow("plan");
    sharedWorkflow("plan");
    mkdirSync(join(skills, "plan"));
    linkSync(
      join(root, ".agents", "workflows", "plan.md"),
      join(skills, "plan", "SKILL.md"),
    );
    // Git holds a junction as a copy of the folder, and a link as its path.
    cpSync(
      join(root, ".agents", "skills", "oma-live"),
      join(skills, "oma-live"),
      {
        recursive: true,
      },
    );
    skill("oma-text");
    write(join(skills, "oma-text"), "../../.agents/skills/oma-text");
    workflow("review");
    sharedWorkflow("review");
    write(
      join(skills, "review", "SKILL.md"),
      "../../../.agents/workflows/review.md",
    );

    expect(removeOldEntries(root).map(label)).toEqual([
      ".codex/skills/oma-live",
      ".codex/skills/oma-text",
      ".codex/skills/plan/SKILL.md",
      ".codex/skills/review/SKILL.md",
      ".codex/skills/work/SKILL.md",
    ]);
    expect(present(skills)).toBe(false);
  });

  it("removes the generated files and commands that the skills replace", () => {
    sharedWorkflow("work");
    write(join(root, ".qwen/skills/work/SKILL.md"), router("work"));
    write(join(root, ".github/prompts/work.prompt.md"), copilotPrompt("work"));
    write(
      join(root, ".github/prompts/ralph.prompt.md"),
      copilotPrompt("ralph"),
    );
    write(join(root, ".pi/prompts/work.md"), piPrompt("work"));
    mkdirSync(join(root, ".zcode/commands"), { recursive: true });
    for (const name of ["work", "ralph"])
      symlinkSync(
        `../../.agents/workflows/${name}.md`,
        join(root, ".zcode/commands", `${name}.md`),
        "file",
      );

    expect(removeOldEntries(root).map(label)).toEqual([
      ".github/prompts/ralph.prompt.md",
      ".github/prompts/work.prompt.md",
      ".pi/prompts/work.md",
      ".qwen/skills/work/SKILL.md",
      ".zcode/commands/ralph.md",
      ".zcode/commands/work.md",
    ]);
    for (const folder of [
      ".qwen/skills",
      ".github/prompts",
      ".pi/prompts",
      ".zcode/commands",
    ])
      expect(present(join(root, folder))).toBe(false);
  });

  it("removes a link to a text of the skill lab", () => {
    const overlay = ".agents/evolution/skills/oma-live/versions/0123";
    write(join(root, overlay, "SKILL.md"), "overlay\n");
    const link = join(root, ".cursor", "skills", "oma-live");
    mkdirSync(dirname(link), { recursive: true });
    symlinkSync(join(root, overlay), link, "junction");

    expect(removeOldEntries(root).map(label)).toEqual([
      ".cursor/skills/oma-live",
    ]);
    expect(text(join(root, overlay, "SKILL.md"))).toBe("overlay\n");
  });

  it("keeps what a person wrote or changed, whatever its name is", () => {
    recordManagedSkills(root, ["oma-live"]);
    const mine = [
      // The names of a skill and of a workflow.
      write(join(root, ".codex/skills/oma-live/SKILL.md"), "# Mine\n"),
      write(join(root, ".codex/skills/work/SKILL.md"), "# My way to work\n"),
      write(
        join(root, ".qwen/skills/work/SKILL.md"),
        `${text(join(root, ".agents/workflows/work.md"))}One step more.\n`,
      ),
      // Generated once, changed since.
      write(
        join(root, ".claude/skills/ralph/SKILL.md"),
        `${router("ralph")}\nThen open a pull request.\n`,
      ),
      write(
        join(root, ".github/prompts/work.prompt.md"),
        copilotPrompt("work").replace("step by step", "and report back"),
      ),
      write(join(root, ".zcode/commands/work.md"), "Run my own loop.\n"),
      write(join(root, ".pi/prompts/work.md"), "Run my own loop.\n"),
      // A link under another name, and links to somewhere else.
      skillLink(".cursor/skills", "alias", "oma-live"),
    ];
    const elsewhere = join(root, ".claude", "skills", "their-skill");
    symlinkSync(join(base, "other", ".agents", "skills", "x"), elsewhere);
    const local = join(root, ".codex", "skills", "local");
    symlinkSync("../../tools/missing", local);

    expect(removeOldEntries(root)).toEqual([]);
    for (const path of [...mine, elsewhere, local])
      expect(present(path)).toBe(true);
  });

  it("keeps a link to a skill of the user where oma never wrote", () => {
    skill("my-skill");
    const link = skillLink(".codex/skills", "my-skill");

    expect(removeOldEntries(root)).toEqual([]);
    expect(present(link)).toBe(true);
  });

  it("removes only its own file from a folder that the user also uses", () => {
    sharedWorkflow("work");
    const link = workflowLink(".codex/skills", "work");
    const notes = write(join(dirname(link), "notes.md"), "mine\n");

    removeOldEntries(root);

    expect(present(link)).toBe(false);
    expect(text(notes)).toBe("mine\n");
  });

  it("keeps everything when the folder of the originals is missing", () => {
    // A half-copied install must not look as if every workflow were gone.
    const link = workflowLink(".claude/skills", "work");
    const generated = write(
      join(root, ".kiro", "skills", "work", "SKILL.md"),
      router("work"),
    );
    rmSync(join(root, ".agents", "workflows"), { recursive: true });

    expect(removeOldEntries(root)).toEqual([]);
    expect(present(link)).toBe(true);
    expect(existsSync(generated)).toBe(true);
  });

  it("removes dangling .agents/workflows/ links once native workflows live in .agents/skills/", () => {
    const codex = workflowLink(".codex/skills", "work");
    const claude = workflowLink(".claude/skills", "work");
    const prompt = write(
      join(root, ".github/prompts/work.prompt.md"),
      copilotPrompt("work"),
    );
    rmSync(join(root, ".agents", "workflows"), { recursive: true });
    write(
      join(root, ".agents", "skills", "work", "SKILL.md"),
      "---\nname: work\ndescription: work\ndisable-model-invocation: true\nmetadata:\n  oma-kind: workflow\n---\n",
    );

    expect(removeOldEntries(root).map(label)).toEqual([
      ".claude/skills/work/SKILL.md",
      ".codex/skills/work/SKILL.md",
      ".github/prompts/work.prompt.md",
    ]);
    expect(present(codex)).toBe(false);
    expect(present(claude)).toBe(false);
    expect(present(prompt)).toBe(false);
  });

  it("never reaches the originals or a host's own entries through a link", () => {
    // Codex and Qwen Code read the originals here, Cursor what Claude Code has.
    symlinkSync(join(root, ".agents"), join(root, ".codex"), "junction");
    mkdirSync(join(root, ".qwen"));
    symlinkSync(
      join(root, ".agents", "skills"),
      join(root, ".qwen", "skills"),
      "junction",
    );
    const link = skillLink(".claude/skills", "oma-live");
    symlinkSync(join(root, ".claude"), join(root, ".cursor"), "junction");
    mkdirSync(join(root, ".agents", "skills", "work"));
    const shared = join(root, ".agents", "skills", "work", "SKILL.md");
    linkSync(join(root, ".agents", "workflows", "work.md"), shared);

    expect(removeOldEntries(root)).toEqual([]);
    expect(present(link)).toBe(true);
    expect(present(shared)).toBe(true);
    expect(existsSync(join(root, ".agents/skills/oma-live/SKILL.md"))).toBe(
      true,
    );
  });

  it("removes a recorded copy once its workflow is gone, unless it was edited", () => {
    const source = workflow("ralph");
    const copy = write(
      join(root, ".claude", "skills", "ralph", "SKILL.md"),
      text(source),
    );
    const edited = write(
      join(root, ".codex", "skills", "ralph", "SKILL.md"),
      text(source),
    );
    const ledger = new WorkflowLinkLedger(root);
    ledger.record(copy, source, "copy");
    ledger.record(edited, source, "copy");
    ledger.save();
    writeFileSync(edited, "my own text\n");
    rmSync(source);

    expect(removeOldEntries(root).map(label)).toEqual([
      ".claude/skills/ralph/SKILL.md",
    ]);
    expect(present(copy)).toBe(false);
    expect(text(edited)).toBe("my own text\n");
    const { links } = JSON.parse(text(join(root, WORKFLOW_LINK_LEDGER_PATH)));
    expect(Object.keys(links)).toEqual([edited]);
  });

  it("finds without removing, and has nothing to do the second time", () => {
    sharedWorkflow("work");
    const link = workflowLink(".codex/skills", "work");

    expect(findOldEntries(root).map(label)).toEqual([
      ".codex/skills/work/SKILL.md",
    ]);
    expect(present(link)).toBe(true);

    expect(removeOldEntries(root)).toHaveLength(1);
    expect(removeOldEntries(root)).toEqual([]);
    expect(findOldEntries(root)).toEqual([]);
  });

  it("keeps a retired live entry when .agents/skills lacks a usable replacement", () => {
    const missingShared = workflowLink(".codex/skills", "work");
    const prompt = write(
      join(root, ".github/prompts/work.prompt.md"),
      copilotPrompt("work"),
    );

    // Neither entry is in .agents/skills yet, so removing them would drop /work.
    expect(findOldEntries(root)).toEqual([]);
    expect(removeOldEntries(root)).toEqual([]);
    expect(present(missingShared)).toBe(true);
    expect(present(prompt)).toBe(true);

    // Plain Git link-text in .agents/skills/work/SKILL.md is not usable either.
    write(
      join(root, ".agents", "skills", "work", "SKILL.md"),
      "../../workflows/work.md",
    );
    expect(findOldEntries(root)).toEqual([]);
    expect(present(missingShared)).toBe(true);
    expect(present(prompt)).toBe(true);

    // Once .agents/skills/work/SKILL.md is a real file or working link, both are old.
    sharedWorkflow("work");
    expect(findOldEntries(root).map(label)).toEqual([
      ".codex/skills/work/SKILL.md",
      ".github/prompts/work.prompt.md",
    ]);
  });

  it("names each entry that is gone, and one number for each folder", () => {
    sharedWorkflow("work");
    workflowLink(".claude/skills", "ralph");
    workflowLink(".codex/skills", "work");
    skillLink(".codex/skills", "oma-live");
    workflowLink(".qwen/skills", "work");

    expect(
      oldEntryNotes(root, findOldEntries(root)).map(
        ({ label, reason }) => `${label} (${reason})`,
      ),
    ).toEqual([
      ".claude/skills/ralph/SKILL.md (.agents/workflows/ralph.md no longer exists)",
      ".codex/skills/* (2 entries, the host reads .agents/skills)",
      ".qwen/skills/* (1 entry, the host reads .agents/skills)",
    ]);
  });
});

describe("the folders in HOME", () => {
  let home: string;
  let persistent: string;

  beforeEach(() => {
    home = join(base, "home");
    testHome.path = home;
    // `root` is a temporary folder, and HOME must not depend on one.
    persistent = createPersistentFixture("oma-old-entries-");
    write(join(persistent, ".agents/skills/oma-live/SKILL.md"), "# live\n");
    write(join(persistent, ".agents/workflows/work.md"), "# work\n");
    write(join(persistent, ".agents/workflows/daily.md"), "# daily\n");
  });
  afterEach(() => rmSync(persistent, { recursive: true, force: true }));

  function homeLink(source: string, folder: string, name: string): string {
    const link = join(home, folder, name);
    mkdirSync(dirname(link), { recursive: true });
    symlinkSync(join(source, ".agents", "skills", name), link, "junction");
    return link;
  }

  it("takes a project out of a host there that reads .agents/skills", () => {
    const old = homeLink(
      persistent,
      ".gemini/antigravity-cli/skills",
      "oma-live",
    );
    const hermes = homeLink(persistent, ".hermes/skills/oma", "oma-retired");

    expect(removeOldEntries(persistent).map(({ path }) => path)).toEqual([old]);
    // Hermes reads this folder, and the selection of the hosts decides about it.
    expect(present(hermes)).toBe(true);
  });

  it("changes nothing there for a temporary project", () => {
    const link = homeLink(root, ".gemini/antigravity-cli/skills", "oma-live");

    expect(removeOldEntries(root)).toEqual([]);
    expect(present(link)).toBe(true);
  });

  it("changes nothing there for a temporary global install", () => {
    const link = homeLink(root, ".codex/skills", "oma-live");
    setInstallContext({ installRoot: root, mode: "global" });

    expect(moveToSharedFolder(root)).toEqual({
      removed: [],
      skipped: [`${join("~", ".agents", "skills")} (transient source)`],
    });
    expect(present(link)).toBe(true);
  });

  it("cleans the folder that a variable names, the standard one and the shared one", () => {
    const named = join(base, "an other folder");
    vi.stubEnv("CLAUDE_CONFIG_DIR", join(named, "claude"));
    vi.stubEnv("CODEX_HOME", join(named, "codex"));
    vi.stubEnv("PI_CODING_AGENT_DIR", join(named, "pi"));
    setInstallContext({ installRoot: persistent, mode: "global" });
    const source = relative(home, join(named, "claude", "skills"));
    const gone = [
      homeLink(persistent, source, "oma-retired"),
      homeLink(persistent, ".claude/skills", "oma-retired"),
      homeLink(persistent, ".agents/skills", "oma-retired"),
      homeLink(persistent, ".codex/skills", "oma-live"),
      homeLink(
        persistent,
        relative(home, join(named, "codex", "skills")),
        "oma-live",
      ),
      write(
        join(named, "pi", "prompts", "work.md"),
        stampWorkflowWrapper(
          piPrompt("work", join(persistent, ".agents", "workflows", "work.md")),
        ),
      ),
    ];
    const kept = [
      homeLink(persistent, ".claude/skills", "oma-live"),
      homeLink(persistent, ".agents/skills", "oma-live"),
      write(
        join(home, ".agents", "skills", "work", "SKILL.md"),
        text(join(persistent, ".agents", "workflows", "work.md")),
      ),
    ];

    expect(
      removeOldEntries(persistent)
        .map(({ path }) => path)
        .sort(),
    ).toEqual([...gone].sort());
    expect(gone.filter(present)).toEqual([]);
    expect(kept.filter(present)).toEqual(kept);
  });

  it("knows a mirror of a host when the standard folder has no skills left", () => {
    setInstallContext({ installRoot: persistent, mode: "global" });
    homeLink(persistent, ".agents/skills", "oma-live");
    const link = homeLink(persistent, ".codex/skills", "oma-live");
    const standard = join(home, ".codex");
    const account = join(base, "account");
    mkdirSync(account);
    symlinkSync(join(standard, "skills"), join(account, "skills"), "junction");
    vi.stubEnv("CODEX_HOME", account);

    expect(removeOldEntries(persistent).map(({ path }) => path)).toEqual([
      link,
    ]);
    expect(readdirSync(standard)).toEqual([]);
    expect(hostFolder("codex", { home })).toMatchObject({
      install: standard,
      read: account,
    });
  });

  it("keeps a skill that another program linked from ~/.agents/skills", () => {
    setInstallContext({ installRoot: persistent, mode: "global" });
    homeLink(persistent, ".agents/skills", "oma-live");
    homeLink(persistent, ".codex/skills", "oma-live");
    write(join(home, ".agents/skills/theirs/SKILL.md"), "# theirs\n");
    const theirs = join(home, ".codex", "skills", "theirs");
    symlinkSync(join(home, ".agents", "skills", "theirs"), theirs, "junction");

    expect(removeOldEntries(persistent)).toHaveLength(1);
    expect(existsSync(join(theirs, "SKILL.md"))).toBe(true);
  });

  it("keeps a retired global entry when ~/.agents/skills has a broken link", {
    skip: process.platform === "win32",
  }, () => {
    setInstallContext({ installRoot: persistent, mode: "global" });
    const retired = homeLink(persistent, ".codex/skills", "oma-live");
    const broken = join(home, ".agents", "skills", "oma-live");
    mkdirSync(dirname(broken), { recursive: true });
    symlinkSync(join(base, "does-not-exist"), broken, "dir");

    expect(findOldEntries(persistent).map(({ path }) => path)).not.toContain(
      retired,
    );
    expect(present(retired)).toBe(true);
  });

  it("puts everything into the shared folder before it takes anything away", () => {
    setInstallContext({ installRoot: persistent, mode: "global" });
    write(join(persistent, ".agents/skills/my-skill/SKILL.md"), "# mine\n");
    for (const name of ["oma-live", "my-skill"])
      homeLink(persistent, ".codex/skills", name);

    const { removed, skipped } = moveToSharedFolder(persistent);

    expect(removed).toHaveLength(2);
    // It has no entry without the skills that it needs.
    expect(skipped).toEqual([
      expect.stringContaining("work (disabled: missing required skills"),
    ]);
    expect(existsSync(join(home, ".codex", "skills"))).toBe(false);
    const shared = join(home, ".agents", "skills");
    expect(readdirSync(shared).sort()).toEqual([
      "daily",
      "my-skill",
      "oma-live",
    ]);
    expect(text(join(shared, "my-skill", "SKILL.md"))).toBe("# mine\n");
    const original = join(persistent, ".agents", "workflows", "daily.md");
    expect(linkedFile(join(shared, "daily", "SKILL.md"), original)).toBe(
      original,
    );
    expect(moveToSharedFolder(persistent).removed).toEqual([]);
  });
});

describe("a project that Git checked out without links", () => {
  const TARGET = "../../workflows/daily.md";
  let file: string;
  beforeEach(() => {
    rmSync(join(root, ".agents/workflows/work.md"));
    workflow("daily");
    file = write(join(root, ".agents/skills/daily/SKILL.md"), TARGET);
  });

  it("gets a real link for the text", { skip: !canCreateFileSymlink() }, () => {
    expect(moveToSharedFolder(root).skipped).toEqual([]);
    expect(lstatSync(file).isSymbolicLink()).toBe(true);
  });

  // Any other file in that place would be committed as the path of the link.
  it("keeps the text without that right", {
    skip: canCreateFileSymlink(),
  }, () => {
    expect(moveToSharedFolder(root).skipped).toEqual([
      `${join(".agents/skills", "daily")} (Git holds the link as text)`,
    ]);
    expect(text(file)).toBe(TARGET);
  });
});
