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
import { basename, join, relative, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { linkedFile } from "../../test/link-assertions.js";
import { createPersistentFixture } from "../../test/persistent-fixture.js";
import { toPosixPath } from "../../utils/fs-utils.js";
import { _resetInstallContext, setInstallContext } from "../install-context.js";
import { recordManagedSkills } from "../managed-skill-ownership.js";
import {
  createGlobalSkillDiscoveryLinks,
  createVendorSymlinks,
} from "./skill-symlinks.js";
import { createVendorWorkflowSymlinks } from "./workflow-links.js";

const testHome = vi.hoisted(() => ({ path: undefined as string | undefined }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => testHome.path ?? actual.homedir() };
});

const CURSOR_SKILLS = ".cursor/skills";

function setupSsotSkill(root: string, name: string): string {
  const skillDir = join(root, ".agents", "skills", name);
  mkdirSync(skillDir, { recursive: true });
  writeFileSync(join(skillDir, "SKILL.md"), `---\nname: ${name}\n---\n`);
  return skillDir;
}

function linkSkill(root: string, name: string): string {
  const linkRoot = join(root, CURSOR_SKILLS);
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

    const result = createVendorSymlinks(root, ["cursor"], ["oma-test"]);

    expect(result.created.map(toPosixPath)).toContain(
      `${CURSOR_SKILLS}/oma-test`,
    );
    const link = join(root, CURSOR_SKILLS, "oma-test");
    expect(lstatSync(link).isSymbolicLink()).toBe(true);
  });

  it("shows a line with the separator of the system", () => {
    setupSsotSkill(root, "oma-test");

    const result = createVendorSymlinks(root, ["cursor"], ["oma-test"]);

    expect(result.created).toEqual([join(CURSOR_SKILLS, "oma-test")]);
  });

  it("keeps an already-correct symlink instead of recreating it", () => {
    setupSsotSkill(root, "oma-test");
    const link = linkSkill(root, "oma-test");
    const before = readlinkSync(link);

    const result = createVendorSymlinks(root, ["cursor"], ["oma-test"]);

    expect(result.created).toHaveLength(0);
    expect(result.removed).toHaveLength(0);
    expect(result.skipped.map(toPosixPath)).toContain(
      `${CURSOR_SKILLS}/oma-test (already linked)`,
    );
    expect(readlinkSync(link)).toBe(before);
  });

  it("prunes dangling symlinks (e.g. legacy skill names after a rename)", () => {
    setupSsotSkill(root, "oma-backend");
    // Legacy link whose SSOT target no longer exists
    const dangling = linkSkill(root, "backend-agent");

    const result = createVendorSymlinks(root, ["cursor"], ["oma-backend"]);

    expect(result.removed.map(toPosixPath)).toContain(
      `${CURSOR_SKILLS}/backend-agent`,
    );
    expect(existsSync(dangling)).toBe(false);
    expect(lstatSync(join(root, CURSOR_SKILLS, "oma-backend"))).toBeDefined();
  });

  it("keeps a broken link the user pointed outside .agents", () => {
    setupSsotSkill(root, "oma-test");
    const link = join(root, CURSOR_SKILLS, "my-skill");
    mkdirSync(join(root, CURSOR_SKILLS), { recursive: true });
    symlinkSync(join(root, "unmounted", "my-skill"), link, "junction");

    const result = createVendorSymlinks(root, ["cursor"], ["oma-test"]);

    expect(result.removed).toEqual([]);
    expect(lstatSync(link).isSymbolicLink()).toBe(true);
  });

  it("never touches real directories or live foreign symlinks", () => {
    setupSsotSkill(root, "oma-test");

    // Workflow-style real dir with a SKILL.md inside
    const workflowDir = join(root, CURSOR_SKILLS, "work");
    mkdirSync(workflowDir, { recursive: true });
    writeFileSync(join(workflowDir, "SKILL.md"), "---\nname: work\n---\n");

    // User-authored symlink pointing at a live target outside SSOT
    const userTarget = join(root, "my-skill");
    mkdirSync(userTarget, { recursive: true });
    const userLink = join(root, CURSOR_SKILLS, "my-skill");
    symlinkSync(userTarget, userLink, "junction");

    const result = createVendorSymlinks(root, ["cursor"], ["oma-test"]);

    expect(result.removed).toHaveLength(0);
    expect(existsSync(join(workflowDir, "SKILL.md"))).toBe(true);
    expect(lstatSync(userLink).isSymbolicLink()).toBe(true);
  });

  it("lets qwen discover shared skills without creating a vendor skills directory", () => {
    setupSsotSkill(root, "oma-test");

    const result = createVendorSymlinks(root, ["qwen", "cursor"], ["oma-test"]);

    expect(existsSync(join(root, ".qwen", "skills"))).toBe(false);
    expect(result.created.map(toPosixPath)).toEqual([
      `${CURSOR_SKILLS}/oma-test`,
    ]);
    expect(
      existsSync(join(root, ".agents", "skills", "oma-test", "SKILL.md")),
    ).toBe(true);
  });

  it("removes live and dangling legacy qwen links without recreating them", () => {
    const source = setupSsotSkill(root, "oma-test");
    const skills = join(root, ".qwen", "skills");
    mkdirSync(skills, { recursive: true });
    const targets: [string, string][] = [
      ["oma-test", relative(skills, source)],
      ["oma-old", join(root, ".agents", "skills", "oma-old")],
    ];
    for (const [name, target] of targets)
      symlinkSync(target, join(skills, name), "junction");

    const result = createVendorSymlinks(root, ["qwen"], ["oma-test"]);

    expect(result.created).toEqual([]);
    expect(result.removed.map(toPosixPath).sort()).toEqual([
      ".qwen/skills/oma-old",
      ".qwen/skills/oma-test",
    ]);
    for (const [name] of targets)
      expect(() => lstatSync(join(skills, name))).toThrow(
        expect.objectContaining({ code: "ENOENT" }),
      );
    expect(createVendorSymlinks(root, ["qwen"], ["oma-test"]).removed).toEqual(
      [],
    );
  });

  it("preserves qwen user skills and foreign links, including dangling links", () => {
    setupSsotSkill(root, "oma-test");
    const skills = join(root, ".qwen", "skills");
    const userSkill = join(skills, "oma-user");
    mkdirSync(userSkill, { recursive: true });
    writeFileSync(join(userSkill, "SKILL.md"), "user skill");
    const foreign = join(root, "user-skills");
    mkdirSync(foreign);
    symlinkSync(foreign, join(skills, "oma-live"), "junction");
    symlinkSync(
      join(foreign, "missing"),
      join(skills, "oma-dangling"),
      "junction",
    );
    symlinkSync(
      join(root, "other", ".agents", "skills", "oma-other"),
      join(skills, "oma-other"),
      "junction",
    );
    const sharedCustom = setupSsotSkill(root, "user-skill");
    symlinkSync(sharedCustom, join(skills, "user-skill"), "junction");
    writeFileSync(join(skills, "oma-file"), "user file");

    const result = createVendorSymlinks(root, ["qwen"], ["oma-test"]);

    expect(result.removed).toEqual([]);
    expect(readFileSync(join(userSkill, "SKILL.md"), "utf8")).toBe(
      "user skill",
    );
    expect(readFileSync(join(skills, "oma-file"), "utf8")).toBe("user file");
    for (const name of ["oma-live", "oma-dangling", "oma-other", "user-skill"])
      expect(lstatSync(join(skills, name)).isSymbolicLink()).toBe(true);
  });

  it("retires legacy qwen links even after the last shared skill was removed", () => {
    const skills = join(root, ".qwen", "skills");
    mkdirSync(skills, { recursive: true });
    const link = join(skills, "oma-old");
    symlinkSync(join(root, ".agents", "skills", "oma-old"), link, "junction");

    const result = createVendorSymlinks(root, ["qwen"], []);

    expect(result.removed.map(toPosixPath)).toEqual([".qwen/skills/oma-old"]);
    expect(() => lstatSync(link)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
  });

  it("removes a legacy managed overlay link without creating another qwen link", () => {
    setupSsotSkill(root, "oma-test");
    const overlay = join(
      root,
      ".agents/evolution/skills/oma-test/versions/0123456789abcdef",
    );
    mkdirSync(overlay, { recursive: true });
    const skills = join(root, ".qwen", "skills");
    mkdirSync(skills, { recursive: true });
    const link = join(skills, "oma-test");
    symlinkSync(overlay, link, "junction");

    const result = createVendorSymlinks(root, ["qwen"], ["oma-test"]);

    expect(result.removed.map(toPosixPath)).toEqual([".qwen/skills/oma-test"]);
    expect(() => lstatSync(link)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
    expect(result.created).toEqual([]);
  });

  it("keeps qwen workflow commands linked after retiring skill links", () => {
    setupSsotSkill(root, "oma-test");
    const workflows = join(root, ".agents", "workflows");
    mkdirSync(workflows, { recursive: true });
    writeFileSync(
      join(workflows, "demo.md"),
      "---\nname: demo\n---\nDemo workflow",
    );
    createVendorWorkflowSymlinks(root, ["qwen"], ["demo"]);

    createVendorSymlinks(root, ["qwen"], ["oma-test"]);

    const command = join(root, ".qwen", "skills", "demo", "SKILL.md");
    // Symlink on POSIX; hardlink fallback on unprivileged Windows.
    expect(linkedFile(command, join(workflows, "demo.md"))).toBe(
      resolve(join(workflows, "demo.md")),
    );
    expect(readFileSync(command, "utf8")).toContain("Demo workflow");
  });

  it("uses global shared discovery while retiring HOME-scoped qwen skill links", () => {
    setupSsotSkill(root, "oma-test");
    setupSsotSkill(root, "oma-shared");
    recordManagedSkills(root, ["oma-test", "oma-shared"]);
    testHome.path = join(root, "home");
    setInstallContext({ installRoot: root, mode: "global" });
    createGlobalSkillDiscoveryLinks(root);
    const skills = join(testHome.path, ".qwen", "skills");
    mkdirSync(skills, { recursive: true });
    const link = join(skills, "oma-test");
    symlinkSync(join(root, ".agents", "skills", "oma-test"), link, "junction");
    const sharedLink = join(skills, "oma-shared");
    symlinkSync(
      join(testHome.path, ".agents", "skills", "oma-shared"),
      sharedLink,
      "junction",
    );

    const result = createVendorSymlinks(
      root,
      ["qwen"],
      ["oma-test", "oma-shared"],
    );

    expect(result.removed.map(toPosixPath).sort()).toEqual([
      "~/.qwen/skills/oma-shared",
      "~/.qwen/skills/oma-test",
    ]);
    expect(() => lstatSync(link)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
    expect(() => lstatSync(sharedLink)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
    expect(
      readFileSync(
        join(testHome.path, ".agents", "skills", "oma-test", "SKILL.md"),
        "utf8",
      ),
    ).toContain("name: oma-test");
  });

  it("lets kimi use native .agents/skills discovery while retiring legacy HOME skill links", () => {
    setupSsotSkill(root, "oma-test");
    recordManagedSkills(root, ["oma-test"]);
    testHome.path = join(root, "home");
    setInstallContext({ installRoot: root, mode: "global" });
    createGlobalSkillDiscoveryLinks(root);
    const kimiSkills = join(testHome.path, ".kimi-code", "skills");
    mkdirSync(kimiSkills, { recursive: true });
    const legacyLink = join(kimiSkills, "oma-test");
    symlinkSync(
      join(root, ".agents", "skills", "oma-test"),
      legacyLink,
      "junction",
    );
    const userSkill = join(kimiSkills, "my-custom");
    mkdirSync(userSkill, { recursive: true });
    writeFileSync(join(userSkill, "SKILL.md"), "user skill");

    const result = createVendorSymlinks(root, ["kimi"], ["oma-test"]);

    expect(result.created).toEqual([]);
    expect(result.removed.map(toPosixPath)).toEqual([
      "~/.kimi-code/skills/oma-test",
    ]);
    expect(() => lstatSync(legacyLink)).toThrow(
      expect.objectContaining({ code: "ENOENT" }),
    );
    expect(readFileSync(join(userSkill, "SKILL.md"), "utf8")).toBe(
      "user skill",
    );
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
