import { join, relative, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { migrateBackgroundHooks } from "../commands/migrations/050-background-hooks.js";
import { tryGit } from "../io/git.js";
import { ensureCoAuthorGuardHook } from "../io/git-hooks.js";
import { ensureOmaProjectGitignore } from "../io/gitignore.js";
import { files, written } from "../test/files-in-memory.js";
import type { CliVendor } from "../types/index.js";
import { syncBrowserMcp } from "../vendors/browser-mcp.js";
import { applyKiroOmaHooksAgent } from "../vendors/kiro/settings.js";
import { installVendorAgents } from "./agent-composer.js";
import {
  claudeMdShadowsAgentsMd,
  ensureAgentsMdImport,
} from "./agents-md-import.js";
import { HOOK_VARIANTS } from "./hooks-composer/variants.js";
import { installHooksFromVariant } from "./hooks-composer.js";
import {
  findLinkTexts,
  linkTextsMessage,
  neededLinkProblem,
} from "./link-texts.js";
import {
  installOpencodePlugin,
  registerOpencodePlugin,
} from "./opencode-plugin-composer.js";
import { installPiExtension } from "./pi-extension-composer.js";
import {
  applyCursorRules,
  generateClaudeRules,
  mergeRulesIndexForVendor,
} from "./rules.js";
import { createVendorSymlinks } from "./skills-installer/skill-symlinks.js";
import {
  installAgents,
  installHooks,
  installRules,
} from "./skills-installer/ssot-install.js";
import { createVendorWorkflowSymlinks } from "./skills-installer/workflow-links.js";

vi.mock(
  "node:fs",
  async () => (await import("../test/files-in-memory.js")).fsInMemory,
);
vi.mock("../io/git.js", () => ({ tryGit: vi.fn() }));

const root = resolve("/project");
const release = resolve("/release");
const at = (path: string) => join(root, path);
/** Files that Git wrote instead of links, with where these lead. */
const linkTexts = (texts: Record<string, string>) => {
  for (const [path, target] of Object.entries(texts))
    files.set(at(path), target);
  inGit(Object.keys(texts));
};
/** A repository with these links, and with hooks of its own. */
const inGit = (links: string[]) =>
  vi
    .mocked(tryGit)
    .mockImplementation((cwd, args) =>
      args.includes("ls-files")
        ? links
            .map((path) => `120000 47dc 0\t${relative(cwd, at(path))}\0`)
            .join("")
        : "true",
    );
/** What would have changed at `place` or below it. */
const touched = (place: string) =>
  written.mock.calls.flat().filter((arg) => String(arg).startsWith(at(place)));
const message = (...hosts: CliVendor[]) =>
  linkTextsMessage(findLinkTexts(root, hosts));

beforeEach(() => {
  inGit([]);
  for (const path of [
    ".agents/skills/oma-qa/SKILL.md",
    ".agents/workflows/daily.md",
    ".agents/rules/quality.md",
    ".agents/agents/qa-reviewer.md",
  ])
    files.set(at(path), "---\nname: x\ndescription: x\n---\n");
  files.set(
    at(".agents/agents/variants/claude.json"),
    JSON.stringify({ vendor: "claude", destDir: ".claude/agents", agents: {} }),
  );
  for (const name of ["pi/index.ts", "opencode/oma.ts", "opencode/index.ts"])
    files.set(at(`.agents/hooks/variants/${name}`), "");
  files.set(
    at(".agents/oma-config.yaml"),
    "scm:\n  co_author:\n    enabled: true\n",
  );
  for (const folder of ["agents", "hooks", "rules"])
    files.set(join(release, ".agents", folder, "a.md"), "");
});

afterEach(() => {
  files.clear();
  vi.clearAllMocks();
  vi.restoreAllMocks();
});

describe("what OMA writes for a host", () => {
  it.each<[string, () => unknown]>([
    [
      ".claude/skills",
      () => createVendorSymlinks(root, ["claude"], ["oma-qa"]),
    ],
    [
      ".claude/skills",
      () => createVendorWorkflowSymlinks(root, ["claude"], ["daily"]),
    ],
    [".claude/rules", () => generateClaudeRules(root)],
    [".cursor/rules", () => applyCursorRules(root)],
    [".claude/agents", () => installVendorAgents(root, root, "claude")],
    [
      ".claude",
      () => installHooksFromVariant(root, root, HOOK_VARIANTS.claude),
    ],
    [
      ".grok/hooks",
      () => installHooksFromVariant(root, root, HOOK_VARIANTS.grok),
    ],
    [".opencode/plugins", () => installOpencodePlugin(root, root)],
    [".opencode", () => registerOpencodePlugin(root)],
    [".pi/extensions", () => installPiExtension(root, root)],
    [".kiro", () => applyKiroOmaHooksAgent(root, root)],
    [".cursor", () => syncBrowserMcp(root, ["aside"], ["cursor"], {})],
    [".githooks", () => ensureCoAuthorGuardHook(root)],
    [".gitignore", () => ensureOmaProjectGitignore(root)],
    [".agents/agents", () => installAgents(release, root)],
    [".agents/hooks", () => installHooks(release, root)],
    [".agents/rules", () => installRules(release, root)],
  ])(
    "leaves %s as it is when Git wrote a link as text there",
    (place, write) => {
      write();
      expect(touched(place)).not.toEqual([]);

      written.mockClear();
      for (const path of files.keys())
        if (path.startsWith(at(place))) files.delete(path);
      linkTexts({ [place]: "../shared" });
      write();
      expect(touched(place)).toEqual([]);
    },
  );

  it.each<[string, () => unknown]>([
    [
      ".claude/hooks",
      () => installHooksFromVariant(root, root, HOOK_VARIANTS.claude),
    ],
    [".kiro/hooks", () => applyKiroOmaHooksAgent(root, root)],
    [".opencode/plugins", () => registerOpencodePlugin(root)],
  ])("names no program below %s that cannot be there", (folder, register) => {
    const named = () =>
      /oma-hook\.sh|plugins\/oma/.test(JSON.stringify(written.mock.calls));
    register();
    expect(named()).toBe(true);

    written.mockClear();
    linkTexts({ [folder]: "../shared" });
    register();
    expect(named()).toBe(false);
  });

  it.each(["claude", "codex"] as const)(
    "leaves what the hooks of %s have for a session when the wrapper cannot be there",
    (host) => {
      const { hookDir, settingsFile } = HOOK_VARIANTS[host];
      const ours = [{ hooks: [{ command: `${hookDir}/oma-hook.sh` }] }];
      const hooks = { SessionStart: ours, SessionEnd: ours };
      files.set(at(settingsFile), JSON.stringify({ hooks }));
      linkTexts({ [hookDir]: "../shared" });
      installHooksFromVariant(root, root, HOOK_VARIANTS[host]);
      const texts = written.mock.calls.map(([, text]) => String(text));
      const saved = texts.find((text) => text.includes('"hooks"')) ?? "{}";
      expect(JSON.parse(saved).hooks).toEqual(hooks);
    },
  );

  it("asks for no newer hooks where the wrapper cannot be there", () => {
    const { hookDir, settingsFile } = HOOK_VARIANTS.claude;
    const PostToolUse = [{ hooks: [{ command: `${hookDir}/oma-hook.sh` }] }];
    files.set(at(settingsFile), JSON.stringify({ hooks: { PostToolUse } }));
    const asked = () =>
      migrateBackgroundHooks.up(root, { vendors: ["claude"] });
    expect(asked()).toHaveLength(1);
    linkTexts({ [hookDir]: "../shared" });
    expect(asked()).toEqual([]);
  });
});

describe("a document", () => {
  it("is written where the text leads", () => {
    files.set(at("CLAUDE.md"), "# Mine\n");
    linkTexts({ "AGENTS.md": "CLAUDE.md" });
    mergeRulesIndexForVendor(root, "claude");
    const targets = written.mock.calls.map(([, target]) => target);
    expect(targets).toContain(at("CLAUDE.md"));
    expect(targets).not.toContain(at("AGENTS.md"));
  });

  it("needs no import of AGENTS.md when the text leads there", () => {
    files.set(at("AGENTS.md"), "# Mine\n");
    linkTexts({ "CLAUDE.md": "AGENTS.md" });
    expect(claudeMdShadowsAgentsMd(root)).toBe(false);
    expect(ensureAgentsMdImport(root)).toBe(false);
  });
});

describe("the message at the end", () => {
  const onSystem = (platform: NodeJS.Platform) =>
    vi.spyOn(process, "platform", "get").mockReturnValue(platform);
  beforeEach(() => {
    onSystem("win32");
  });

  const help = (
    then = "",
  ) => `To get real links, first turn on Developer Mode in the settings of Windows. Then run in the repository:
  git config core.symlinks true
  git diff --name-only --relative --diff-filter=T | git checkout --pathspec-from-file=-${then}
The second command also undoes what somebody has written into these files, so save that first.`;

  it("says what a host does not see, and that OMA fills it anyway", () => {
    linkTexts({ ".claude/skills": "../.agents/skills" });
    expect(message("claude", "codex")).toBe(
      `Git wrote .claude/skills as a text file instead of a link, so claude does not see what it leads to. OMA left it as it is.
It leads to .agents/skills, which OMA fills: only the real link is missing.
${help()}`,
    );
    linkTexts({ "CLAUDE.md": "AGENTS.md" });
    expect(message("claude", "codex")).toBe(
      `Git wrote .claude/skills and CLAUDE.md as text files instead of links, so claude does not see what they lead to. OMA left them as they are.
They lead to .agents/skills and AGENTS.md, which OMA fills: only the real links are missing.
${help()}`,
    );
  });

  it.each([
    [".claude/agents", "../team/agents", "claude", "oma link"],
    [".agents/hooks", "../team/hooks", "OMA", "oma install"],
  ])(
    "names the command that fills %s afterwards",
    (path, target, reader, command) => {
      linkTexts({ [path]: target });
      expect(message("claude")).toBe(
        `Git wrote ${path} as a text file instead of a link, so ${reader} does not see what it leads to. OMA left it as it is.
${help(`\n  ${command}`)}`,
      );
    },
  );

  it("speaks of Developer Mode on Windows only", () => {
    linkTexts({ ".claude/skills": "../.agents/skills" });
    onSystem("darwin");
    expect(message("claude")).toContain(
      "missing.\nTo get real links, run in the repository:\n",
    );
  });

  it("counts many links of one folder", () => {
    const names = Array.from({ length: 6 }, (_, index) => `skill-${index}`);
    linkTexts(
      Object.fromEntries(
        names.map((name) => [
          `.claude/skills/${name}`,
          `../../.agents/skills/${name}`,
        ]),
      ),
    );
    expect(message("claude")).toContain(
      "Git wrote 6 entries in .claude/skills as text files instead of links",
    );
    expect(message("claude")).toContain("They lead to .agents/skills, which");
  });

  it("is about the selected hosts only, and never about a regular file", () => {
    linkTexts({ ".cursor/rules": "../team/rules" });
    files.set(at("CLAUDE.md"), "AGENTS.md");
    expect(message("claude")).toBeUndefined();
  });
});

describe("a link that OMA needs", () => {
  it.each([
    ".agents",
    ".agents/skills",
    ".agents/state",
    ".agents/oma-config.yaml",
  ])("stops the command when Git wrote %s as text", (path) => {
    expect(neededLinkProblem(root)).toBeUndefined();
    files.clear();
    linkTexts({ [path]: "../team" });
    const problem = neededLinkProblem(root);
    expect(problem).toContain(
      `Git wrote ${path} as a text file instead of a link, and OMA does not work without this link. Nothing was changed.\n`,
    );
    expect(problem).toContain(
      "so save that first.\nThen run this command again.",
    );
  });
});
