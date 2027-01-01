import { execFileSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readlinkSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createLink } from "../../../platform/fs-link.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import {
  createVendorSymlinks,
  createVendorWorkflowSymlinks,
} from "../../../platform/skills-installer.js";
import { linkedFile } from "../../../test/link-assertions.js";
import { link } from "../run.js";

const fixture = vi.hoisted(() => ({
  home: "/unused-fixture-home",
  gitStarts: 0,
}));
vi.mock("node:child_process", async (original) => {
  const actual = await original<typeof import("node:child_process")>();
  return {
    ...actual,
    execFileSync: ((...args: Parameters<typeof actual.execFileSync>) => {
      if (args[0] === "git") fixture.gitStarts++;
      return actual.execFileSync(...args);
    }) as typeof actual.execFileSync,
  };
});
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));
// Keep the link kernel and all skill/workflow writers real. Other projections
// are outside these regressions and must never touch installed vendor state.
vi.mock("../internal/vendor-settings.js", () => ({
  syncVendorSettings: () => ({ agyInstalled: false, hostTrust: {} }),
}));
vi.mock("../../../platform/vendor-adapter.js", () => ({
  installVendorAdaptations: vi.fn(),
}));
vi.mock("../../../platform/provider-mcp.js", () => ({
  syncProviderMcp: () => [],
}));
vi.mock("../../../io/git-hooks.js", () => ({
  OMA_HOOKS_DIR: ".githooks",
  ensureCoAuthorGuardHook: () => ({ status: "unchanged" }),
}));

let scratch: string;
let temporary: string;
let main: string;
let linked: string;
const skill = "oma-fixture";
const workflow = "fixture";
/** Hermes reads its folder in HOME, also for a project. */
const globalSkills = () => join(fixture.home, ".hermes", "skills", "oma");

function seed(root: string): void {
  mkdirSync(join(root, ".agents", "skills", skill), { recursive: true });
  mkdirSync(join(root, ".agents", "workflows"), { recursive: true });
  writeFileSync(
    join(root, ".agents", "skills", skill, "SKILL.md"),
    "fixture skill",
  );
  writeFileSync(
    join(root, ".agents", "workflows", `${workflow}.md`),
    "---\nname: fixture\ndescription: Fixture\n---\nworkflow\n",
  );
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    "language: en\nmodel_preset: auto\nvendors: [hermes, claude]\n",
  );
  mkdirSync(join(root, ".claude", "skills"), { recursive: true });
}

beforeEach(() => {
  // A checkout-relative scratch directory is stable; only the second fixture
  // is under an OS temp root. Everything, including HOME, stays disposable.
  scratch = mkdtempSync(join(process.cwd(), ".oma-link-persistence-"));
  temporary = mkdtempSync(join(tmpdir(), "oma-link-transient-"));
  fixture.home = join(scratch, "home");
  mkdirSync(fixture.home);
  vi.stubEnv("HOME", fixture.home);
  vi.stubEnv("USERPROFILE", fixture.home);
  vi.stubEnv("OMA_HOME", join(fixture.home, ".oma"));
  vi.stubEnv("OMA_STATE_HOME", join(scratch, "state"));
  vi.stubEnv("XDG_CONFIG_HOME", join(fixture.home, ".config"));
  vi.stubEnv("GIT_CONFIG_GLOBAL", join(fixture.home, ".gitconfig"));
  vi.stubEnv("GIT_CONFIG_NOSYSTEM", "1");
  vi.stubEnv("GIT_DIR", undefined);
  vi.stubEnv("GIT_COMMON_DIR", undefined);
  vi.stubEnv("GIT_WORK_TREE", undefined);
  execFileSync("git", ["init", "--quiet", scratch]);
  main = join(scratch, "checkout");
  linked = join(scratch, "linked");
  mkdirSync(main);
  execFileSync("git", ["init", "--quiet", main]);
  execFileSync(
    "git",
    [
      "-c",
      "user.name=Fixture",
      "-c",
      "user.email=fixture@example.invalid",
      "commit",
      "--quiet",
      "--allow-empty",
      "-m",
      "fixture",
    ],
    { cwd: main },
  );
  execFileSync(
    "git",
    ["worktree", "add", "--quiet", "--detach", linked, "HEAD"],
    { cwd: main },
  );
  seed(main);
  seed(linked);
  seed(temporary);
  mkdirSync(globalSkills(), { recursive: true });
});
afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  rmSync(scratch, { recursive: true, force: true });
  rmSync(temporary, { recursive: true, force: true });
});

function run(root: string): void {
  _resetInstallContext();
  setInstallContext({ mode: "project", installRoot: root });
  link({ root, quiet: true });
}

describe("link preserves global skill and workflow sources", () => {
  it.each(["worktree", "temp", "temp-alias"])(
    "keeps healthy global entries on repeated %s links and still refreshes local outputs",
    (kind) => {
      run(main);
      const globalSkill = join(globalSkills(), skill);
      const globalWorkflow = join(globalSkills(), workflow, "SKILL.md");
      const priorSkill = readlinkSync(globalSkill);
      const priorWorkflow = readFileSync(globalWorkflow, "utf8");
      // A dangling legacy entry must survive the skipped global prune, too.
      const dangling = join(globalSkills(), "oma-missing");
      symlinkSync(
        join(main, ".agents", "skills", "missing"),
        dangling,
        "junction",
      );
      let source = kind === "worktree" ? linked : temporary;
      if (kind === "temp-alias") {
        source = join(scratch, "alias");
        symlinkSync(temporary, source, "junction");
      }
      for (let count = 0; count < 2; count++) run(source);
      expect(readlinkSync(globalSkill)).toBe(priorSkill);
      expect(
        linkedFile(
          globalWorkflow,
          join(main, ".agents", "workflows", `${workflow}.md`),
        ),
      ).toBe(resolve(join(main, ".agents", "workflows", `${workflow}.md`)));
      expect(readFileSync(globalWorkflow, "utf8")).toBe(priorWorkflow);
      expect(lstatSync(dangling).isSymbolicLink()).toBe(true);
      expect(
        linkedFile(
          join(source, ".claude", "skills", skill),
          join(source, ".agents", "skills", skill),
        ),
      ).toBe(resolve(join(source, ".agents", "skills", skill)));
      expect(
        linkedFile(
          join(source, ".claude", "skills", workflow, "SKILL.md"),
          join(source, ".agents", "workflows", `${workflow}.md`),
        ),
      ).toBe(resolve(join(source, ".agents", "workflows", `${workflow}.md`)));
    },
  );

  it("preflights aliased skill sources before any global pruning", () => {
    run(main);
    const source = join(scratch, "aliased-source");
    seed(source);
    const aliasedSkill = join(source, ".agents", "skills", skill);
    rmSync(aliasedSkill, { recursive: true });
    symlinkSync(
      join(temporary, ".agents", "skills", skill),
      aliasedSkill,
      "junction",
    );
    const dangling = join(globalSkills(), "oma-missing");
    symlinkSync(
      join(main, ".agents", "skills", "missing"),
      dangling,
      "junction",
    );
    run(source);
    run(source);
    expect(
      linkedFile(
        join(globalSkills(), skill),
        join(main, ".agents", "skills", skill),
      ),
    ).toBe(resolve(join(main, ".agents", "skills", skill)));
    expect(lstatSync(dangling).isSymbolicLink()).toBe(true);
  });

  it("skips global workflow prune and legacy directory-link replacement", () => {
    const wrapper = join(main, ".agents", "skills", workflow);
    mkdirSync(wrapper);
    writeFileSync(
      join(wrapper, "SKILL.md"),
      "<!-- oma:generated -->\nlegacy\n",
    );
    symlinkSync(wrapper, join(globalSkills(), workflow), "junction");
    const unavailable = join(globalSkills(), "docs", "SKILL.md");
    mkdirSync(dirname(unavailable));
    const unavailableSource = join(linked, ".agents", "workflows", "docs.md");
    writeFileSync(unavailableSource, "---\nname: docs\n---\nneeds oma-docs\n");
    createLink(unavailableSource, unavailable, "file");
    run(linked);
    run(linked);
    expect(
      resolve(globalSkills(), readlinkSync(join(globalSkills(), workflow))),
    ).toBe(wrapper);
    expect(readFileSync(unavailable, "utf8")).toContain("needs oma-docs");
  });

  it("distinguishes a separate Git directory from a linked worktree and ignores inherited Git overrides", () => {
    const separate = join(scratch, "separate-checkout");
    execFileSync("git", [
      "init",
      "--quiet",
      "--separate-git-dir",
      join(scratch, "metadata"),
      separate,
    ]);
    seed(separate);
    run(separate);
    expect(
      linkedFile(
        join(globalSkills(), skill),
        join(separate, ".agents", "skills", skill),
      ),
    ).toBe(resolve(join(separate, ".agents", "skills", skill)));
    vi.stubEnv("GIT_DIR", join(main, ".git"));
    vi.stubEnv("GIT_COMMON_DIR", join(main, ".git"));
    vi.stubEnv("GIT_WORK_TREE", main);
    run(linked);
    expect(
      linkedFile(
        join(globalSkills(), skill),
        join(separate, ".agents", "skills", skill),
      ),
    ).toBe(resolve(join(separate, ".agents", "skills", skill)));
  });

  // Regression: git ran for every skill of every vendor, about 200 times per
  // global link. On Windows one start remains, for all vendors in the project
  // together: where Git has a folder, link must not put a junction.
  it("preserves global links from linked worktrees without starting git", () => {
    run(main);
    fixture.gitStarts = 0;
    createVendorSymlinks(linked, ["hermes", "claude"], [skill]);
    createVendorWorkflowSymlinks(linked, ["hermes", "claude"], [workflow]);
    expect(fixture.gitStarts).toBe(process.platform === "win32" ? 1 : 0);
    expect(
      linkedFile(
        join(globalSkills(), skill),
        join(main, ".agents", "skills", skill),
      ),
    ).toBe(resolve(join(main, ".agents", "skills", skill)));
    expect(
      linkedFile(
        join(globalSkills(), workflow, "SKILL.md"),
        join(main, ".agents", "workflows", `${workflow}.md`),
      ),
    ).toBe(resolve(join(main, ".agents", "workflows", `${workflow}.md`)));
  });

  it("refreshes ordinary checkouts and a deliberate stable global install", () => {
    run(main);
    const other = join(scratch, "installed");
    seed(other);
    run(other);
    expect(
      linkedFile(
        join(globalSkills(), skill),
        join(other, ".agents", "skills", skill),
      ),
    ).toBe(resolve(join(other, ".agents", "skills", skill)));
    _resetInstallContext();
    setInstallContext({ mode: "global", installRoot: other });
    createVendorSymlinks(other, ["hermes", "claude"], [skill]);
    createVendorWorkflowSymlinks(other, ["hermes", "claude"], [workflow]);
    expect(
      linkedFile(
        join(fixture.home, ".claude", "skills", skill),
        join(other, ".agents", "skills", skill),
      ),
    ).toBe(resolve(join(other, ".agents", "skills", skill)));
    expect(
      linkedFile(
        join(globalSkills(), workflow, "SKILL.md"),
        join(other, ".agents", "workflows", `${workflow}.md`),
      ),
    ).toBe(resolve(join(other, ".agents", "workflows", `${workflow}.md`)));
    expect(existsSync(join(other, ".agents", "skills", skill))).toBe(true);
  });
});

// Regression: link only looked for skill folders that were already there. A
// fresh checkout got agents and hooks, but no skill and no workflow command.
describe("link fills the skill folders of its vendors", () => {
  beforeEach(() => {
    rmSync(join(main, ".claude"), { recursive: true });
    rmSync(globalSkills(), { recursive: true });
  });

  it("creates the folders that are missing", () => {
    run(main);
    for (const dir of [join(main, ".claude", "skills"), globalSkills()]) {
      expect(readFileSync(join(dir, skill, "SKILL.md"), "utf8")).toBe(
        "fixture skill",
      );
      expect(existsSync(join(dir, workflow, "SKILL.md"))).toBe(true);
    }
    expect(existsSync(join(main, ".kiro"))).toBe(false);
  });

  it("creates no HOME folder without a vendor list, and refreshes one that is there", () => {
    writeFileSync(
      join(main, ".agents", "oma-config.yaml"),
      "language: en\nmodel_preset: auto\n",
    );
    run(main);
    expect(existsSync(join(main, ".claude", "skills", skill))).toBe(true);
    expect(existsSync(globalSkills())).toBe(false);

    mkdirSync(globalSkills(), { recursive: true });
    run(main);
    expect(existsSync(join(globalSkills(), skill))).toBe(true);
  });
});
