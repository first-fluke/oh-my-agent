import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const execFileSync = vi.hoisted(() => vi.fn());
const promptState = vi.hoisted(() => ({
  confirm: vi.fn(),
  isCancel: vi.fn((value: unknown) => typeof value === "symbol"),
  note: vi.fn(),
  spinner: vi.fn(() => ({ start: vi.fn(), stop: vi.fn() })),
}));

vi.mock("node:child_process", () => ({ execFileSync }));
vi.mock("@clack/prompts", () => promptState);

import { promptUninstallCompetitors } from "./competitors.js";

function writeFixture(root: string, path: string, content = "keep"): string {
  const target = join(root, path);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, content);
  return target;
}

/** The documented superpowers setup: a skill link into its clone. */
function linkSuperpowers(home: string): string {
  const link = join(home, ".agents/skills/superpowers");
  mkdirSync(dirname(link), { recursive: true });
  symlinkSync(join(home, ".codex/superpowers/skills"), link, "junction");
  return link;
}

describe("promptUninstallCompetitors", () => {
  let tempRoot: string;
  let home: string;
  let project: string;

  beforeEach(() => {
    vi.clearAllMocks();
    tempRoot = mkdtempSync(join(tmpdir(), "oma-competitor-"));
    home = join(tempRoot, "home");
    project = join(tempRoot, "project");
    mkdirSync(home);
    mkdirSync(project);
    vi.stubEnv("HOME", home);
    vi.stubEnv("USERPROFILE", home);
    execFileSync.mockReset().mockImplementation(() => {
      throw new Error("not installed globally");
    });
    promptState.confirm.mockReset().mockResolvedValue(false);
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(tempRoot, { recursive: true, force: true });
  });

  it("does not prompt when no other tools are detected", async () => {
    expect(await promptUninstallCompetitors(project)).toEqual([]);
    expect(promptState.confirm).not.toHaveBeenCalled();
    expect(promptState.spinner).not.toHaveBeenCalled();
  });

  it("lists the project folders of other tools without offering to delete them", async () => {
    const omc = writeFixture(project, ".omc/plans/mine.md");
    const omx = writeFixture(project, ".omx/state.json");

    expect(await promptUninstallCompetitors(project)).toEqual([]);

    expect(promptState.confirm).not.toHaveBeenCalled();
    const listed = String(promptState.note.mock.calls[0]?.[0]);
    expect(listed).toContain(join(project, ".omc"));
    expect(listed).toContain(join(project, ".omx"));
    expect(readFileSync(omc, "utf-8")).toBe("keep");
    expect(readFileSync(omx, "utf-8")).toBe("keep");
  });

  it("never deletes files that only share a name with another tool", async () => {
    writeFixture(
      home,
      ".claude/CLAUDE.md",
      "<!-- OMC:START -->\nOMC\n<!-- OMC:END -->\n",
    );
    const own = [
      ".claude/agents/planner.md",
      ".claude/commands/plan.md",
      ".claude/skills/git-master/SKILL.md",
      ".claude/hooks/stop-continuation.sh",
      ".agents/skills/superpowers/SKILL.md",
      ".codex/superpowers/notes.md",
    ].map((path) => writeFixture(home, path));
    const settings = writeFixture(
      home,
      ".claude/settings.json",
      JSON.stringify({
        hooks: {
          Stop: [
            { hooks: [{ command: "~/.claude/hooks/stop-continuation.sh" }] },
          ],
        },
      }),
    );
    const settingsBefore = readFileSync(settings, "utf-8");
    promptState.confirm.mockResolvedValue(true);

    await promptUninstallCompetitors(project);

    for (const path of own) expect(readFileSync(path, "utf-8")).toBe("keep");
    expect(readFileSync(settings, "utf-8")).toBe(settingsBefore);
    const listed = String(promptState.note.mock.calls[0]?.[0]);
    for (const path of [
      ".claude/agents/planner.md",
      ".claude/commands/plan.md",
      ".claude/skills/git-master",
      ".agents/skills/superpowers",
      ".codex/superpowers",
    ])
      expect(listed).toContain(join(home, path));
  });

  it.each([false, Symbol("cancel")])(
    "preserves global tools and settings when confirmation returns %s",
    async (answer) => {
      const fixtures = [
        writeFixture(
          home,
          ".claude/CLAUDE.md",
          "<!-- OMC:START -->\nOMC\n<!-- OMC:END -->",
        ),
        writeFixture(home, ".claude/agents/architect.md"),
        writeFixture(
          home,
          ".config/opencode/opencode.json",
          '{"plugin":["oh-my-opencode","other"]}',
        ),
        writeFixture(home, ".codex/superpowers/skills/brainstorm/SKILL.md"),
      ];
      linkSuperpowers(home);
      const originals = fixtures.map((path) => readFileSync(path, "utf-8"));
      execFileSync.mockReturnValue(Buffer.from("oh-my-codex"));
      promptState.confirm.mockResolvedValue(answer);

      expect(await promptUninstallCompetitors(project)).toEqual([]);

      expect(promptState.confirm).toHaveBeenCalledWith({
        message: expect.stringMatching(
          /oh-my-claudecode.*oh-my-opencode.*superpowers.*oh-my-codex.*Uninstall/,
        ),
        initialValue: false,
      });
      expect(fixtures.map((path) => readFileSync(path, "utf-8"))).toEqual(
        originals,
      );
      expect(execFileSync).not.toHaveBeenCalledWith(
        "npx",
        expect.anything(),
        expect.anything(),
      );
    },
  );

  it("uninstalls detected global tools only after explicit confirmation", async () => {
    const claude = writeFixture(
      home,
      ".claude/CLAUDE.md",
      "User instructions\n<!-- OMC:START -->\nOMC\n<!-- OMC:END -->\n",
    );
    const opencode = writeFixture(
      home,
      ".config/opencode/opencode.json",
      '{"plugin":["oh-my-opencode","other"],"model":"keep"}',
    );
    const clone = writeFixture(home, ".codex/superpowers/skills/a/SKILL.md");
    const link = linkSuperpowers(home);
    execFileSync.mockReturnValue(Buffer.from("oh-my-codex"));
    promptState.confirm.mockImplementation(async () => {
      expect(existsSync(link)).toBe(true);
      expect(execFileSync).toHaveBeenCalledTimes(1);
      return true;
    });

    expect(await promptUninstallCompetitors(project)).toEqual([
      `oh-my-claudecode block removed from ${claude}`,
      `oh-my-opencode removed from ${opencode}`,
      `superpowers link removed: ${link}`,
      "oh-my-codex removed by its own uninstaller",
    ]);

    expect(readFileSync(claude, "utf-8")).toBe("User instructions\n");
    expect(JSON.parse(readFileSync(opencode, "utf-8"))).toEqual({
      plugin: ["other"],
      model: "keep",
    });
    expect(existsSync(link)).toBe(false);
    expect(readFileSync(clone, "utf-8")).toBe("keep");
    expect(execFileSync).toHaveBeenCalledWith(
      "npx",
      ["oh-my-codex@latest", "uninstall", "--yes"],
      { cwd: project, stdio: "pipe", timeout: 60_000 },
    );
  });

  it.each([
    '"oh-my-opencode"',
    '"oh-my-opencode@3.1.0"',
    '["oh-my-openagent", { "agents": {} }]',
  ])("removes the plugin entry %s and keeps comments", async (entry) => {
    // The `//` in the schema URL is not a comment.
    const config = (plugins: string) => `{
  "$schema": "https://opencode.ai/config.json",
  // my model
  "model": "keep",
  "plugin": [${plugins}],
}
`;
    const path = writeFixture(
      home,
      ".config/opencode/opencode.jsonc",
      config(`"other", ${entry}`),
    );
    promptState.confirm.mockResolvedValue(true);

    expect(await promptUninstallCompetitors(project)).toEqual([
      `oh-my-opencode removed from ${path}`,
    ]);
    expect(readFileSync(path, "utf-8")).toBe(config('"other"'));
  });

  it("reports a failed uninstall without deleting that tool's project files", async () => {
    const state = writeFixture(project, ".omx/state.json");
    execFileSync.mockImplementation((command: string) => {
      if (command === "npx") throw new Error("uninstall failed");
      return Buffer.from("oh-my-codex");
    });
    promptState.confirm.mockResolvedValue(true);

    expect(await promptUninstallCompetitors(project)).toEqual([
      "oh-my-codex removal failed: uninstall failed",
    ]);
    expect(readFileSync(state, "utf-8")).toBe("keep");
  });
});
