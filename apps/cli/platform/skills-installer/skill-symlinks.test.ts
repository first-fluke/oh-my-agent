import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { basename, join, relative } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createPersistentFixture } from "../../test/persistent-fixture.js";
import { toPosixPath } from "../../utils/fs-utils.js";
import { _resetInstallContext, setInstallContext } from "../install-context.js";
import {
  createVendorSymlinks,
  getInstalledSkillNames,
} from "./skill-symlinks.js";
import {
  createVendorWorkflowSymlinks,
  linkSharedWorkflows,
} from "./workflow-links.js";

const testHome = vi.hoisted(() => ({ path: undefined as string | undefined }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => testHome.path ?? actual.homedir() };
});

const CLAUDE_SKILLS = ".claude/skills";

function setupSsotSkill(root: string, name: string): string {
  const skillDir = join(root, ".agents", "skills", name);
  mkdirSync(skillDir, { recursive: true });
  writeFileSync(join(skillDir, "SKILL.md"), `---\nname: ${name}\n---\n`);
  return skillDir;
}

function linkSkill(root: string, name: string): string {
  const linkRoot = join(root, CLAUDE_SKILLS);
  mkdirSync(linkRoot, { recursive: true });
  const link = join(linkRoot, name);
  symlinkSync(
    relative(linkRoot, join(root, ".agents", "skills", name)),
    link,
    "junction",
  );
  return link;
}

describe("createVendorSymlinks (real fs)", () => {
  let root: string;
  beforeEach(() => {
    root = createPersistentFixture("oma-skill-symlinks-");
  });
  afterEach(() => {
    _resetInstallContext();
    testHome.path = undefined;
    rmSync(root, { recursive: true, force: true });
  });

  it("creates a missing symlink", () => {
    setupSsotSkill(root, "oma-test");

    const result = createVendorSymlinks(root, ["claude"], ["oma-test"]);

    expect(result.created.map(toPosixPath)).toContain(
      `${CLAUDE_SKILLS}/oma-test`,
    );
    const link = join(root, CLAUDE_SKILLS, "oma-test");
    expect(lstatSync(link).isSymbolicLink()).toBe(true);
  });

  it("shows a line with the separator of the system", () => {
    setupSsotSkill(root, "oma-test");

    const result = createVendorSymlinks(root, ["claude"], ["oma-test"]);

    expect(result.created).toEqual([join(CLAUDE_SKILLS, "oma-test")]);
  });

  it("keeps an already-correct symlink instead of recreating it", () => {
    setupSsotSkill(root, "oma-test");
    const link = linkSkill(root, "oma-test");
    const before = readlinkSync(link);

    const result = createVendorSymlinks(root, ["claude"], ["oma-test"]);

    expect(result.created).toHaveLength(0);
    expect(result.removed).toHaveLength(0);
    expect(result.skipped.map(toPosixPath)).toContain(
      `${CLAUDE_SKILLS}/oma-test (already linked)`,
    );
    expect(readlinkSync(link)).toBe(before);
  });

  it("prunes dangling symlinks (e.g. legacy skill names after a rename)", () => {
    setupSsotSkill(root, "oma-backend");
    // Legacy link whose SSOT target no longer exists
    const dangling = linkSkill(root, "backend-agent");

    const result = createVendorSymlinks(root, ["claude"], ["oma-backend"]);

    expect(result.removed.map(toPosixPath)).toContain(
      `${CLAUDE_SKILLS}/backend-agent`,
    );
    expect(existsSync(dangling)).toBe(false);
    expect(lstatSync(join(root, CLAUDE_SKILLS, "oma-backend"))).toBeDefined();
  });

  it("keeps a broken link the user pointed outside .agents", () => {
    setupSsotSkill(root, "oma-test");
    const link = join(root, CLAUDE_SKILLS, "my-skill");
    mkdirSync(join(root, CLAUDE_SKILLS), { recursive: true });
    symlinkSync(join(root, "unmounted", "my-skill"), link, "junction");

    const result = createVendorSymlinks(root, ["claude"], ["oma-test"]);

    expect(result.removed).toEqual([]);
    expect(lstatSync(link).isSymbolicLink()).toBe(true);
  });

  it("never touches real directories or live foreign symlinks", () => {
    setupSsotSkill(root, "oma-test");

    // Workflow-style real dir with a SKILL.md inside
    const workflowDir = join(root, CLAUDE_SKILLS, "work");
    mkdirSync(workflowDir, { recursive: true });
    writeFileSync(join(workflowDir, "SKILL.md"), "---\nname: work\n---\n");

    // User-authored symlink pointing at a live target outside SSOT
    const userTarget = join(root, "my-skill");
    mkdirSync(userTarget, { recursive: true });
    const userLink = join(root, CLAUDE_SKILLS, "my-skill");
    symlinkSync(userTarget, userLink, "junction");

    const result = createVendorSymlinks(root, ["claude"], ["oma-test"]);

    expect(result.removed).toHaveLength(0);
    expect(existsSync(join(workflowDir, "SKILL.md"))).toBe(true);
    expect(lstatSync(userLink).isSymbolicLink()).toBe(true);
  });

  it("makes and removes nothing for a host that reads .agents/skills", () => {
    setupSsotSkill(root, "oma-test");
    const folder = join(root, ".cursor", "skills");
    mkdirSync(folder, { recursive: true });
    const old = join(root, ".agents", "skills", "oma-old");
    symlinkSync(old, join(folder, "oma-old"), "junction");

    expect(
      createVendorSymlinks(root, ["cursor", "qwen"], ["oma-test"]),
    ).toEqual({ created: [], skipped: [], removed: [] });

    // `removeOldEntries` takes the old one away.
    expect(readdirSync(folder)).toEqual(["oma-old"]);
    expect(existsSync(join(root, ".qwen"))).toBe(false);
  });
});

describe("getInstalledSkillNames", () => {
  let root: string;
  beforeEach(() => {
    root = createPersistentFixture("oma-skill-names-");
    setupSsotSkill(root, "oma-test");
    mkdirSync(join(root, ".agents", "workflows"));
    for (const name of ["daily", "demo"])
      writeFileSync(
        join(root, ".agents", "workflows", `${name}.md`),
        `---\nname: ${name}\n---\n# ${name}\n`,
      );
  });
  afterEach(() => rmSync(root, { recursive: true, force: true }));

  it("leaves out a folder that only shows a workflow", () => {
    linkSharedWorkflows(root);

    expect(readdirSync(join(root, ".agents", "skills")).sort()).toEqual([
      "daily",
      "demo",
      "oma-test",
    ]);
    expect(getInstalledSkillNames(root)).toEqual(["oma-test"]);
  });

  it("names a skill of the user that has the name of a workflow", () => {
    setupSsotSkill(root, "demo");
    linkSharedWorkflows(root);

    expect(getInstalledSkillNames(root).sort()).toEqual(["demo", "oma-test"]);
  });
});

describe("skill and workflow links of a global installation", () => {
  let root: string;
  let standard: string;
  let named: string;
  beforeEach(() => {
    root = createPersistentFixture("oma-skill-folder-");
    testHome.path = join(root, "home");
    standard = join(testHome.path, ".claude", "skills");
    named = join(root, "an other folder");
    vi.stubEnv("CLAUDE_CONFIG_DIR", named);
    setInstallContext({ installRoot: root, mode: "global" });
    setupSsotSkill(root, "oma-test");
    mkdirSync(join(root, ".agents", "workflows"));
    writeFileSync(
      join(root, ".agents", "workflows", "demo.md"),
      "---\nname: demo\n---\nDemo workflow",
    );
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    _resetInstallContext();
    testHome.path = undefined;
    rmSync(root, { recursive: true, force: true });
  });

  /** Link both, and return the names of what was new. */
  const link = (): string[] =>
    [
      createVendorSymlinks(root, ["claude"], ["oma-test"]),
      createVendorWorkflowSymlinks(root, ["claude"], ["demo"]),
    ].flatMap(({ created }) => created.map((path) => basename(path)));

  /** What a host reads below `folder`. */
  const read = (folder: string): string[] =>
    ["oma-test", "demo"].map((name) =>
      readFileSync(join(folder, "skills", name, "SKILL.md"), "utf8"),
    );
  const texts = [
    expect.stringContaining("name: oma-test"),
    expect.stringContaining("Demo workflow"),
  ];

  it.each(["a folder", "a link to a folder"])(
    "are made in what CLAUDE_CONFIG_DIR names: %s",
    (kind) => {
      if (kind === "a link to a folder") {
        // A relative link would start from here, not from the named folder.
        const real = join(root, "some", "way", "down");
        mkdirSync(real, { recursive: true });
        symlinkSync(real, named, "junction");
      }

      expect(link()).toEqual(["oma-test", "demo"]);
      expect(read(named)).toEqual(texts);
      expect(existsSync(standard)).toBe(false);
      expect(link()).toEqual([]);
    },
  );

  it("are made in the standard folder for a mirror, which shows them", () => {
    mkdirSync(standard, { recursive: true });
    mkdirSync(named);
    symlinkSync(standard, join(named, "skills"), "junction");

    expect(link()).toEqual(["oma-test", "demo"]);
    expect(readdirSync(standard).sort()).toEqual(["demo", "oma-test"]);
    expect(read(named)).toEqual(texts);
    expect(readdirSync(named)).toEqual(["skills"]);
    expect(link()).toEqual([]);
  });
});
