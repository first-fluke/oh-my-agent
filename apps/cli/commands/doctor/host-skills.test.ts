import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../platform/install-context.js";
import {
  findOldEntries,
  moveToSharedFolder,
} from "../../platform/old-host-entries.js";
import { createVendorSymlinks } from "../../platform/skills-installer/skill-symlinks.js";
import { createVendorWorkflowSymlinks } from "../../platform/skills-installer/workflow-links.js";
import { createPersistentFixture } from "../../test/persistent-fixture.js";
import { collectHostSkills, formatHostSkills } from "./host-skills.js";

const testHome = vi.hoisted(() => ({ path: undefined as string | undefined }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => testHome.path ?? actual.homedir() };
});

let root: string;

function write(path: string, text: string): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
}

/** Two skills, a workflow that can run and one that cannot. */
function install(vendors: string): void {
  write(".agents/oma-config.yaml", `vendors: ${vendors}\n`);
  for (const name of ["oma-qa", "my-skill"])
    write(`.agents/skills/${name}/SKILL.md`, `---\nname: ${name}\n---\n`);
  write(".agents/workflows/daily.md", "---\nname: daily\n---\n");
  write(
    ".agents/workflows/weekly.md",
    "---\nname: weekly\ndependencies: {required: [oma-pm]}\n---\n",
  );
}

/** The note as a user sees it, without colours. */
function note(): string | undefined {
  return formatHostSkills({
    installRoot: root,
    hostSkills: collectHostSkills(root),
    oldEntries: findOldEntries(root),
    // biome-ignore lint/suspicious/noControlCharactersInRegex: ANSI escape
  })?.replace(/\u001b\[[0-9;]*m/g, "");
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-host-skills-"));
});

afterEach(() => {
  testHome.path = undefined;
  _resetInstallContext();
  rmSync(root, { recursive: true, force: true });
});

describe("the skills that the hosts of a project find", () => {
  it("looks into the folder that each host reads", () => {
    install("[claude, codex, cursor]");

    expect(collectHostSkills(root)).toEqual([
      {
        folder: ".claude/skills",
        hosts: ["claude"],
        missing: ["my-skill", "oma-qa", "daily"],
      },
      {
        folder: ".agents/skills",
        hosts: ["codex", "cursor"],
        missing: ["daily"],
      },
    ]);
    expect(note()).toBe(
      [
        "⚠️  .claude/skills (read by claude) lacks 3: my-skill, oma-qa, daily",
        "⚠️  .agents/skills (read by codex, cursor) lacks 1: daily",
        "Run oma link to put this right.",
      ].join("\n"),
    );
  });

  it("has nothing to say when every host finds everything", () => {
    install("[claude, codex]");
    moveToSharedFolder(root);
    createVendorSymlinks(root, ["claude"], ["my-skill", "oma-qa"]);
    createVendorWorkflowSymlinks(root, ["claude"], ["daily", "weekly"]);

    expect(collectHostSkills(root)).toEqual([]);
    expect(note()).toBeUndefined();
  });

  it("does not take the text that Git holds for a link as a skill", () => {
    install("[codex]");
    write(".agents/skills/daily/SKILL.md", "../../workflows/daily.md");

    expect(collectHostSkills(root)).toEqual([
      { folder: ".agents/skills", hosts: ["codex"], missing: ["daily"] },
    ]);
  });

  // `linkTextsMessage` names that folder, and `oma link` would not fill it.
  it("lists no skill for a folder that Git wrote as text", () => {
    install("[claude]");
    write(".claude/skills", "../.agents/skills");

    expect(collectHostSkills(root)).toEqual([]);
  });

  it("says nothing without a list of hosts", () => {
    install("[claude]");
    write(".agents/oma-config.yaml", "language: en\n");

    expect(collectHostSkills(root)).toEqual([]);
  });

  it("names an entry that opens nothing, and the folder with second ones", () => {
    install("[codex]");
    moveToSharedFolder(root);
    mkdirSync(join(root, ".kiro", "skills"), { recursive: true });
    mkdirSync(join(root, ".codex", "skills"), { recursive: true });
    for (const [folder, name] of [
      [".kiro/skills", "oma-gone"],
      [".codex/skills", "oma-qa"],
      [".codex/skills", "my-skill"],
    ] as const)
      symlinkSync(
        join(root, ".agents", "skills", name),
        join(root, folder, name),
        "junction",
      );

    expect(note()).toBe(
      [
        "⚠️  .kiro/skills/oma-gone is old: .agents/skills/oma-gone no longer exists",
        "⚠️  .codex/skills/* is old: 2 entries, the host reads .agents/skills",
        "Run oma link to put this right.",
      ].join("\n"),
    );
    // The command that the note names.
    moveToSharedFolder(root);
    expect(note()).toBeUndefined();
    expect(existsSync(join(root, ".codex", "skills"))).toBe(false);
  });

  it("shows ten lines and the number of the others", () => {
    install("[]");
    for (let index = 0; index < 12; index++) {
      const dir = join(root, ".kiro", "skills");
      mkdirSync(dir, { recursive: true });
      symlinkSync(
        join(root, ".agents", "skills", `oma-gone-${index}`),
        join(dir, `oma-gone-${index}`),
        "junction",
      );
    }

    const lines = note()?.split("\n") ?? [];
    expect(lines).toHaveLength(12);
    expect(lines[10]).toBe("… and 2 more");
  });
});

describe("the skills that the hosts of a global installation find", () => {
  it("looks into ~/.agents/skills", () => {
    rmSync(root, { recursive: true, force: true });
    root = createPersistentFixture("oma-host-skills-");
    testHome.path = join(root, "home");
    setInstallContext({ installRoot: root, mode: "global" });
    install("[codex]");

    expect(collectHostSkills(root)).toEqual([
      {
        folder: join("~", ".agents", "skills"),
        hosts: ["codex"],
        missing: ["my-skill", "oma-qa", "daily"],
      },
    ]);
    moveToSharedFolder(root);
    expect(note()).toBeUndefined();
  });
});
