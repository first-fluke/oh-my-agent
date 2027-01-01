import {
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { hasWorkflowKindFrontmatter } from "../../../../../.agents/hooks/core/fs-utils.js";
import { ALL_CLI_VENDORS } from "../../../constants/vendors.js";
import { createLink } from "../../../platform/fs-link.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../../../platform/install-context.js";
import { createPersistentFixture } from "../../../test/persistent-fixture.js";
import type { CliVendor } from "../../../types/index.js";
import { link } from "../run.js";

const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));
// Settings, hooks and MCP servers are not counted here.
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

const REPOSITORY = fileURLToPath(new URL("../../../../../", import.meta.url));
const REPO_SKILLS_DIR = join(REPOSITORY, ".agents/skills");
const REPO_SKILL_ENTRIES = readdirSync(REPO_SKILLS_DIR).filter(
  (name) => !name.startsWith("_"),
);
const WORKFLOWS = REPO_SKILL_ENTRIES.filter((name) =>
  hasWorkflowKindFrontmatter(join(REPO_SKILLS_DIR, name, "SKILL.md")),
);
const SKILLS = REPO_SKILL_ENTRIES.filter((name) => !WORKFLOWS.includes(name));
const ALL = SKILLS.length + WORKFLOWS.length;

/**
 * Where each host reads skills or commands of its own, in a project and in a
 * global installation (`~` is HOME), and how many entries oma has there. A host
 * without any reads the shared folder. A `suffix` stands where older releases
 * showed the workflows as files.
 */
const OWN_FOLDERS: [
  host: CliVendor,
  project: string,
  global: string,
  entries: number,
  suffix?: string,
][] = [
  [
    "antigravity",
    "~/.gemini/antigravity-cli/skills",
    "~/.gemini/antigravity-cli/skills",
    0,
  ],
  ["claude", ".claude/skills", "~/.claude/skills", ALL],
  ["codex", ".codex/skills", "~/.codex/skills", 0],
  ["commandcode", ".commandcode/skills", "~/.commandcode/skills", 0],
  ["copilot", ".github/skills", "~/.copilot/skills", 0],
  ["copilot", ".github/prompts", "~/.github/prompts", 0, ".prompt.md"],
  ["cursor", ".cursor/skills", "~/.cursor/skills", 0],
  ["grok", ".grok/skills", "~/.grok/skills", 0],
  ["hermes", "~/.hermes/skills/oma", "~/.hermes/skills/oma", ALL],
  ["kilo", ".kilo/skills", "~/.config/kilo/skills", 0],
  ["kimi", "~/.kimi-code/skills", "~/.kimi-code/skills", 0],
  ["kiro", ".kiro/skills", "~/.kiro/skills", ALL],
  ["minimax", ".minimax/skills", "~/.minimax/skills", 0],
  ["opencode", ".opencode/skills", "~/.opencode/skills", 0],
  ["pi", ".pi/prompts", "~/.pi/agent/prompts", 0, ".md"],
  ["qoder", ".qoder/skills", "~/.qoder/skills", 0],
  ["qwen", ".qwen/skills", "~/.qwen/skills", 0],
  ["zcode", ".zcode/commands", "~/.zcode/commands", 0, ".md"],
];
/** oma never wrote there. */
const NEVER_FILLED = ["grok", "kilo"];

let scratch: string;
/** The folder with the originals: a project, or OMA_HOME. */
let root: string;

beforeEach(() => {
  scratch = createPersistentFixture(".oma-link-counts-");
  fixture.home = join(scratch, "home");
  root = join(scratch, "originals");
  vi.stubEnv("HOME", fixture.home);
  vi.stubEnv("USERPROFILE", fixture.home);
  vi.stubEnv("OMA_HOME", root);
  vi.stubEnv("OMA_STATE_HOME", join(scratch, "state"));
  vi.spyOn(console, "log").mockImplementation(() => {});
  for (const path of [
    "agents",
    "hooks/variants",
    ...SKILLS.map((name) => `skills/${name}/SKILL.md`),
    ...WORKFLOWS.map((name) => `skills/${name}`),
  ])
    cpSync(join(REPOSITORY, ".agents", path), join(root, ".agents", path), {
      recursive: true,
    });
  writeFileSync(
    join(root, ".agents", "oma-config.yaml"),
    `vendors: [${ALL_CLI_VENDORS.join(", ")}]\n`,
  );
});

afterEach(() => {
  _resetInstallContext();
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  rmSync(scratch, { recursive: true, force: true });
});

it("knows the folder of every host", () => {
  expect([...new Set(OWN_FOLDERS.map(([host]) => host))]).toEqual(
    ALL_CLI_VENDORS,
  );
});

describe.each(["project", "global"] as const)("a %s installation", (mode) => {
  const place = (path: string): string =>
    path.startsWith("~")
      ? join(fixture.home, path.slice(1))
      : join(mode === "global" ? fixture.home : root, path);
  const folders = OWN_FOLDERS.map(
    ([host, project, global, entries, suffix]) => ({
      host,
      folder: mode === "global" ? global : project,
      entries,
      suffix,
    }),
  );
  const count = (dir: string): number =>
    existsSync(dir) ? readdirSync(dir).length : 0;

  function run(): void {
    _resetInstallContext();
    setInstallContext({ installRoot: root, mode });
    link({ root, quiet: true });
  }

  /** Every host with the entries in its own folder and in the shared one. */
  function table(): string[] {
    const shared = count(place(".agents/skills"));
    return folders.map(
      ({ host, folder }) => `${host}: ${count(place(folder))} + ${shared}`,
    );
  }
  const expected = folders.map(
    ({ host, entries }) => `${host}: ${entries} + ${ALL}`,
  );

  it("shows each skill and workflow once to every host", () => {
    run();

    expect(table()).toEqual(expected);
    expect(readdirSync(place(".agents/skills")).sort()).toEqual(
      [...SKILLS, ...WORKFLOWS].sort(),
    );
  });

  it("is cleaned from what older releases left, and stays as it is then", () => {
    for (const { host, folder, suffix } of folders) {
      if (NEVER_FILLED.includes(host)) continue;
      const dir = place(folder);
      mkdirSync(dir, { recursive: true });
      if (!suffix)
        for (const name of SKILLS)
          symlinkSync(
            join(root, ".agents", "skills", name),
            join(dir, name),
            "junction",
          );
      for (const name of WORKFLOWS) {
        const file = join(dir, `${name}${suffix ?? "/SKILL.md"}`);
        mkdirSync(dirname(file), { recursive: true });
        createLink(
          join(root, ".agents", "skills", name, "SKILL.md"),
          file,
          "file",
        );
      }
      expect(count(dir)).toBe(suffix ? WORKFLOWS.length : ALL);
    }

    run();

    expect(table()).toEqual(expected);
    for (const { folder, entries } of folders)
      expect(existsSync(place(folder))).toBe(entries > 0);

    const links = (): string[] =>
      ["home", "originals"].flatMap((name) =>
        readdirSync(join(scratch, name), { recursive: true, encoding: "utf8" })
          .filter((path) => /skills|prompts|commands/.test(path))
          .map(
            (path) => `${path} ${lstatSync(join(scratch, name, path)).ctimeMs}`,
          ),
      );
    const before = links();
    run();
    expect(links()).toEqual(before);
  });
});
