import { execFileSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import {
  canCreateFileSymlink,
  seedFileLink,
} from "../../../test/link-assertions.js";
import { link } from "../run.js";

/**
 * What earlier releases left in the folders of the hosts, selected or not: a
 * second entry of a skill or workflow that the host reads in `.agents/skills`,
 * and an entry whose target is gone.
 */

const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));
// Keep the link kernel and the skill/workflow writers real. Other projections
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

/** The first host is the selected one. */
const READ_SHARED = [
  ".cursor/skills",
  ".codex/skills",
  ".commandcode/skills",
  ".github/skills",
  ".qwen/skills",
  // Retired vendor: oma no longer emits this folder at all.
  ".gemini/skills",
];
const READ_THEIR_OWN = [".claude/skills", ".kiro/skills"];
const RETIRED_WORKFLOW = "ralph";
const RETIRED_SKILL = "oma-retired";
// Not a shipped workflow name: those carry skill requirements this fixture
// does not install, and the link step disables a workflow that misses them.
const LIVE_WORKFLOW = "fixture";
const LIVE_SKILL = "oma-live";

let scratch: string;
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

function workflowLink(vendorSkills: string, name: string): string {
  const dir = join(root, vendorSkills, name);
  mkdirSync(dir, { recursive: true });
  const file = join(dir, "SKILL.md");
  seedFileLink(
    relative(dir, join(root, ".agents", "workflows", `${name}.md`)),
    file,
  );
  return file;
}

function skillLink(vendorSkills: string, name: string): string {
  const dir = join(root, vendorSkills);
  mkdirSync(dir, { recursive: true });
  const linkPath = join(dir, name);
  const target = join(root, ".agents", "skills", name);
  symlinkSync(
    process.platform === "win32" ? target : relative(dir, target),
    linkPath,
    "junction",
  );
  return linkPath;
}

/** What earlier releases left in one vendor folder. */
function seedVendor(vendorSkills: string): {
  retired: string[];
  live: string[];
} {
  return {
    retired: [
      workflowLink(vendorSkills, RETIRED_WORKFLOW),
      skillLink(vendorSkills, RETIRED_SKILL),
    ],
    live: [
      workflowLink(vendorSkills, LIVE_WORKFLOW),
      skillLink(vendorSkills, LIVE_SKILL),
    ],
  };
}

beforeEach(() => {
  scratch = mkdtempSync(join(process.cwd(), ".oma-link-old-"));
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
  root = join(scratch, "project");
  mkdirSync(root);
  execFileSync("git", ["init", "--quiet", root]);
  write(
    join(root, ".agents", "skills", LIVE_SKILL, "SKILL.md"),
    `---\nname: ${LIVE_SKILL}\ndescription: Live\n---\n`,
  );
  write(
    join(root, ".agents", "workflows", `${LIVE_WORKFLOW}.md`),
    `---\nname: ${LIVE_WORKFLOW}\ndescription: Live\n---\nsteps\n`,
  );
  write(
    join(root, ".agents", "oma-config.yaml"),
    "language: en\nmodel_preset: auto\nvendors: [cursor]\n",
  );
});

afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  rmSync(scratch, { recursive: true, force: true });
});

function run(options: { dryRun?: boolean } = {}): ReturnType<typeof link> {
  _resetInstallContext();
  setInstallContext({ mode: "project", installRoot: root });
  return link({ root, quiet: true, ...options });
}

describe("link removes oma's old entries in every vendor folder", () => {
  it.each(READ_SHARED)(
    "takes every entry out of %s and shows it in .agents/skills",
    (vendorSkills) => {
      seedVendor(vendorSkills);

      run();

      expect(present(join(root, vendorSkills))).toBe(false);
      for (const name of [LIVE_WORKFLOW, LIVE_SKILL])
        expect(
          existsSync(join(root, ".agents", "skills", name, "SKILL.md")),
        ).toBe(true);
    },
  );

  it.each(READ_THEIR_OWN)(
    "takes only what is gone out of %s, which its host reads",
    (vendorSkills) => {
      const { retired, live } = seedVendor(vendorSkills);

      run();

      for (const path of retired) expect(present(path)).toBe(false);
      // The retired workflow's directory held only oma's link.
      expect(present(join(root, vendorSkills, RETIRED_WORKFLOW))).toBe(false);
      for (const path of live) expect(existsSync(path)).toBe(true);
    },
  );

  it("changes nothing the second time", () => {
    // Without file symlinks, use a native workflow so live links can be
    // directory junctions. A host retries Git link-text on every link.
    if (!canCreateFileSymlink())
      write(
        join(root, ".agents", "skills", LIVE_WORKFLOW, "SKILL.md"),
        `---\nname: ${LIVE_WORKFLOW}\ndescription: Live\nmetadata:\n  oma-kind: workflow\n---\nsteps\n`,
      );
    for (const folder of [...READ_SHARED, ...READ_THEIR_OWN])
      seedVendor(folder);
    const entries = (): string[] =>
      readdirSync(root, { recursive: true, encoding: "utf8" })
        // AGENTS.md is written again on every run.
        .filter((path) => !/^(?:\.git\b|AGENTS\.md)/.test(path))
        .map((path) => `${path} ${lstatSync(join(root, path)).ctimeMs}`)
        .sort();
    run();
    const before = entries();

    run();

    expect(entries()).toEqual(before);
  });

  it("removes generated wrapper files and prompts of unselected vendors", () => {
    const router = write(
      join(root, ".claude", "skills", RETIRED_WORKFLOW, "SKILL.md"),
      `---\nname: ${RETIRED_WORKFLOW}\ndescription: Deprecated alias of oma-mode. Repeats work until an independent judge passes every completion criterion\ndisable-model-invocation: true\n---\n\n# /${RETIRED_WORKFLOW}\n\nRead and follow \`.agents/workflows/${RETIRED_WORKFLOW}.md\` step by step.\n`,
    );
    const prompt = write(
      join(root, ".github", "prompts", `${RETIRED_WORKFLOW}.prompt.md`),
      `---\ndescription: Deprecated alias of oma-mode. Repeats work until an independent judge passes every completion criterion\nmode: agent\n---\n<!-- oma:generated -->\n\nRead and follow [.agents/workflows/${RETIRED_WORKFLOW}.md](../../.agents/workflows/${RETIRED_WORKFLOW}.md) step by step.\n`,
    );

    run();

    expect(present(router)).toBe(false);
    expect(present(prompt)).toBe(false);
  });

  it("keeps files a person wrote or changed in any vendor folder", () => {
    const kept = [
      // A user's own skill that reuses the retired workflow's name.
      write(
        join(root, ".claude", "skills", RETIRED_WORKFLOW, "SKILL.md"),
        `---\nname: ${RETIRED_WORKFLOW}\ndescription: Mine\n---\n\n# My loop\n\nDo it my way.\n`,
      ),
      write(
        join(root, ".claude", "skills", RETIRED_WORKFLOW, "SKILL.md"),
        `---\nname: ${RETIRED_WORKFLOW}\ndescription: Team handoff\ndisable-model-invocation: true\n---\n\n# /${RETIRED_WORKFLOW}\n\nRead and follow \`.agents/workflows/${RETIRED_WORKFLOW}.md\` step by step.\n`,
      ),
      // A generated wrapper the user extended.
      write(
        join(root, ".kiro", "skills", RETIRED_WORKFLOW, "SKILL.md"),
        `---\nname: ${RETIRED_WORKFLOW}\ndescription: Deprecated alias of oma-mode. Repeats work until an independent judge passes every completion criterion\n---\n<!-- oma:generated -->\n\nRead and follow \`.agents/workflows/${RETIRED_WORKFLOW}.md\` step by step.\n\nThen deploy.\n`,
      ),
      // User files next to oma's link survive the link's removal.
      write(join(root, ".gemini", "skills", RETIRED_WORKFLOW, "notes.md"), "x"),
    ];
    const omaLink = workflowLink(".gemini/skills", RETIRED_WORKFLOW);
    // A user's own dangling link that does not point into `.agents/`.
    mkdirSync(join(root, ".qwen", "skills"), { recursive: true });
    const userLink = join(root, ".qwen", "skills", "scratch");
    seedFileLink("../../not-there", userLink);

    // One note for both wrappers, whose workflow is gone.
    expect(run().definitionLinks).toEqual([
      expect.stringContaining(
        `: .claude/skills/${RETIRED_WORKFLOW}/SKILL.md, .kiro/skills/${RETIRED_WORKFLOW}/SKILL.md. `,
      ),
    ]);

    for (const path of kept) expect(existsSync(path)).toBe(true);
    expect(present(omaLink)).toBe(false);
    expect(present(userLink)).toBe(true);
  });

  it("previews the removals under --dry-run without removing anything", () => {
    const { retired } = seedVendor(".kiro/skills");
    const second = skillLink(".codex/skills", LIVE_SKILL);

    const result = run({ dryRun: true });

    for (const path of [...retired, second]) expect(present(path)).toBe(true);
    expect(
      result.plan
        .filter((entry) => entry.kind === "remove")
        .map((entry) => relative(root, entry.path).split("\\").join("/"))
        .sort(),
    ).toEqual([
      ".codex/skills",
      `.kiro/skills/${RETIRED_SKILL}`,
      `.kiro/skills/${RETIRED_WORKFLOW}/SKILL.md`,
    ]);
  });
});
