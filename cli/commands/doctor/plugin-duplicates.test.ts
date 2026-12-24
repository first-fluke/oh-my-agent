import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  collectPluginDuplicates,
  formatPluginDuplicates,
} from "./plugin-duplicates.js";

let base: string;
let home: string;
let project: string;

beforeEach(() => {
  base = realpathSync(mkdtempSync(join(tmpdir(), "oma-plugin-twice-")));
  home = join(base, "home");
  project = join(base, "project");
  mkdirSync(home);
  mkdirSync(project);
});
afterEach(() => {
  rmSync(base, { recursive: true, force: true });
});

function write(path: string, content: unknown): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(
    path,
    typeof content === "string" ? content : JSON.stringify(content),
  );
}
const skills = (folder: string, ...names: string[]): void => {
  for (const name of names) write(join(folder, name, "SKILL.md"), "");
};
const collect = () => collectPluginDuplicates(project, { env: {}, home });

describe("the plugin and oma install in Claude Code", () => {
  const install = (id: string) => {
    const path = join(home, ".claude/plugins/cache/oh-my-agent/oma/1.0.0");
    skills(join(path, "skills"), "oma-backend", "oma-db", "oma-voice");
    write(join(home, ".claude/plugins/installed_plugins.json"), {
      plugins: { [id]: [{ scope: "user", installPath: path }] },
    });
    write(join(home, ".claude/settings.json"), {
      enabledPlugins: { [id]: true },
    });
  };

  it("names the skills that are listed twice and how to stop it", () => {
    install("oma@oh-my-agent");
    skills(join(project, ".claude/skills"), "oma-db", "oma-backend", "mine");

    const found = collect();

    expect(found).toEqual([
      {
        host: "Claude Code",
        plugin: "oma@oh-my-agent",
        skills: ["oma-backend", "oma-db"],
        turnOff: "claude plugin disable oma@oh-my-agent --scope local",
      },
    ]);
    expect(formatPluginDuplicates(found)).toContain("oma-backend, oma-db");
  });

  it("says nothing once the project switched the plugin off", () => {
    install("oma@oh-my-agent");
    skills(join(project, ".claude/skills"), "oma-db");
    write(join(project, ".claude/settings.local.json"), {
      enabledPlugins: { "oma@oh-my-agent": false },
    });

    expect(collect()).toEqual([]);
    expect(formatPluginDuplicates([])).toBe("");
  });

  it("leaves other plugins alone", () => {
    install("other@somewhere");
    skills(join(project, ".claude/skills"), "oma-db");

    expect(collect()).toEqual([]);
  });
});

describe("the plugin and oma install in Codex", () => {
  const install = (more = "") => {
    skills(
      join(home, ".codex/plugins/cache/oh-my-agent/oma/1.0.0/skills"),
      "oma-backend",
    );
    write(
      join(home, ".codex/config.toml"),
      `[plugins."oma@oh-my-agent"]\nenabled = true\n${more}`,
    );
    skills(join(project, ".agents/skills"), "oma-backend");
  };
  const off = () =>
    write(
      join(project, ".codex/config.toml"),
      '[plugins."oma@oh-my-agent"]\nenabled = false\n',
    );

  it("names the project config that switches the plugin off", () => {
    install();

    expect(collect()).toMatchObject([
      {
        host: "Codex",
        skills: ["oma-backend"],
        turnOff: expect.stringContaining(
          '[plugins."oma@oh-my-agent"]\nenabled = false',
        ),
      },
    ]);
  });

  it("follows the project config of a trusted project only", () => {
    install();
    off();
    expect(collect()).toHaveLength(1);

    install(`[projects.'${project}']\ntrust_level = "trusted"\n`);
    expect(collect()).toEqual([]);
  });
});
