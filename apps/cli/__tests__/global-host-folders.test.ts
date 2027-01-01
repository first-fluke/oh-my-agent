import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { stripVTControlCharacters } from "node:util";
import { parse as parseToml } from "smol-toml";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { link } from "../commands/link/run.js";
import { uninstall } from "../commands/uninstall/run.js";
import {
  _resetInstallContext,
  setInstallContext,
} from "../platform/install-context.js";
import { recordManagedSkills } from "../platform/managed-skill-ownership.js";
import { HOST_FOLDERS_PATH } from "../platform/other-host-folders.js";
import {
  createVendorSymlinks,
  createVendorWorkflowSymlinks,
} from "../platform/skills-installer.js";
import { createPersistentFixture } from "../test/persistent-fixture.js";
import type { CliTool } from "../types/index.js";
import { hostHookFiles } from "../vendors/antigravity/hud.js";

const fixture = vi.hoisted(() => ({ home: "/unused-fixture-home" }));
vi.mock("node:os", async (original) => ({
  ...(await original<typeof import("node:os")>()),
  homedir: () => fixture.home,
}));

// Never touch this machine's real launchd, systemd or Task Scheduler.
vi.mock("../platform/agentmemory-service.js", () => ({
  uninstallAgentMemoryService: vi.fn(),
}));

const repository = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const VENDORS: CliTool[] = ["claude", "codex"];

/** Every file and link below `folder`, with its text or its target. */
function snapshot(folder: string): string[] {
  const entries = readdirSync(folder, { withFileTypes: true });
  return entries
    .flatMap((entry) => {
      const path = join(folder, entry.name);
      if (entry.isDirectory()) return snapshot(path);
      const text = entry.isSymbolicLink()
        ? readlinkSync(path)
        : readFileSync(path, "utf8");
      return [`${path}\n${text}`];
    })
    .sort();
}

/** The same without the texts, seen from `folder`. */
const names = (folder: string): string[] =>
  snapshot(folder).map((entry) =>
    entry.slice(folder.length + 1, entry.indexOf("\n")),
  );

describe("a global installation when a host has two folders", () => {
  let scratch: string;
  let root: string;
  let named: string;
  /** The standard folder of each host, and the one that its variable names. */
  let standard: string[];
  let other: string[];

  beforeEach(() => {
    scratch = createPersistentFixture("oma-link-folders-");
    fixture.home = join(scratch, "home");
    root = join(scratch, "installed");
    named = join(scratch, "an other folder");
    standard = VENDORS.map((vendor) => join(fixture.home, `.${vendor}`));
    other = VENDORS.map((vendor) => join(named, vendor));
    const agents = join(root, ".agents");
    for (const part of ["agents", "rules", "hooks/variants"])
      cpSync(join(repository, ".agents", part), join(agents, part), {
        recursive: true,
      });
    for (const [file, text] of [
      ["skills/oma-fixture/SKILL.md", "---\nname: oma-fixture\n---\n"],
      ["workflows/work.md", "---\nname: work\n---\n"],
      ["oma-config.yaml", "language: en\nvendors: [claude, codex]\n"],
    ] as const) {
      mkdirSync(dirname(join(agents, file)), { recursive: true });
      writeFileSync(join(agents, file), text);
    }
    recordManagedSkills(root, ["oma-fixture"]);
    mkdirSync(fixture.home);
    vi.stubEnv("OMA_HOME", root);
    setInstallContext({ mode: "global", installRoot: root });
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    _resetInstallContext();
    rmSync(scratch, { recursive: true, force: true });
  });

  function setVariables([claude, codex]: string[]): void {
    vi.stubEnv("CLAUDE_CONFIG_DIR", claude);
    vi.stubEnv("CODEX_HOME", codex);
  }

  /** What `oma install` and `oma update` do for the hosts; what it prints. */
  function run(dryRun = false): string[] {
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    log.mockClear();
    link({
      root,
      vendorFilter: VENDORS,
      quiet: true,
      refreshSymlinks: false,
      dryRun,
    });
    if (!dryRun) {
      createVendorSymlinks(root, VENDORS, ["oma-fixture"]);
      createVendorWorkflowSymlinks(root, VENDORS, ["work"]);
    }
    return log.mock.calls.map(([line]) =>
      stripVTControlCharacters(String(line)),
    );
  }

  const notice = (folders: string): string =>
    `⚠ oh-my-agent is also installed in ${folders}, and stays there. oma uninstall --global removes it from every folder.`;
  const home = (path: string): string => join("~", path);

  it("fills the folders that the variables name, and leaves the first ones", () => {
    expect(run()).toEqual([]);
    const before = standard.flatMap(snapshot);

    setVariables(other);
    expect(run()).toEqual([notice(`${home(".claude")} and ${home(".codex")}`)]);

    expect(standard.flatMap(snapshot)).toEqual(before);
    // Only a named folder of Claude Code holds the file with its servers. The
    // standard one has it beside it, in HOME.
    expect(existsSync(join(fixture.home, ".claude.json"))).toBe(true);
    const [claude = [], codex] = standard.map(names);
    expect(other.map(names)).toEqual([[".claude.json", ...claude], codex]);
    expect(names(join(named, "claude"))).toEqual(
      expect.arrayContaining(["settings.json", join("skills", "oma-fixture")]),
    );
    expect(existsSync(join(named, "claude", "hooks", "oma-hook.sh"))).toBe(
      false,
    );
    expect(existsSync(join(root, "hooks", "oma-hook.sh"))).toBe(true);
    const claudeSettings = JSON.parse(
      readFileSync(join(named, "claude", "settings.json"), "utf8"),
    ) as { hooks: { Stop: Array<{ hooks: Array<{ command: string }> }> } };
    expect(claudeSettings.hooks.Stop[0]?.hooks[0]?.command).toContain(
      `${join(root, "hooks")}/oma-hook.sh`,
    );
  });

  it("remembers a named folder for a run without the variable", () => {
    setVariables(other);
    expect(run()).toEqual([]);
    const before = other.flatMap(snapshot);

    setVariables([]);
    expect(run()).toEqual([notice(other.join(" and "))]);

    expect(other.flatMap(snapshot)).toEqual(before);
    expect(
      JSON.parse(readFileSync(join(root, HOST_FOLDERS_PATH), "utf8")).folders,
    ).toEqual({ claude: [other[0]], codex: [other[1]] });
  });

  it("puts oma-code in the place of oma's Serena in both folders", () => {
    const files = [standard, other].map(([, codex = ""]) =>
      join(codex, "config.toml"),
    );
    for (const file of files) {
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(
        file,
        '[mcp_servers.serena]\ncommand = "oma"\nargs = ["bridge", "--context", "ide"]\n',
      );
    }

    setVariables(other);
    run();

    for (const file of files) {
      const servers = parseToml(readFileSync(file, "utf8")).mcp_servers;
      expect(servers).toHaveProperty("oma-code");
      expect(servers).not.toHaveProperty("serena");
    }

    // A Serena that the user has set up is theirs.
    const [first = ""] = files;
    const mine = '[mcp_servers.serena]\ncommand = "my-serena"\n';
    writeFileSync(first, mine);
    run();
    expect(readFileSync(first, "utf8")).toBe(mine);
  });

  it("changes nothing in a preview", () => {
    run();
    const before = snapshot(scratch);

    setVariables(other);
    expect(run(true)).toEqual([
      notice(`${home(".claude")} and ${home(".codex")}`),
    ]);

    expect(snapshot(scratch)).toEqual(before);
  });

  it("goes on using the standard folder when the named one mirrors it", () => {
    run();
    const before = standard.flatMap(snapshot);
    for (const [index, folder] of other.entries()) {
      mkdirSync(folder, { recursive: true });
      symlinkSync(
        join(standard[index] ?? "", "skills"),
        join(folder, "skills"),
        "junction",
      );
    }

    setVariables(other);
    expect(run()).toEqual([]);

    expect(standard.flatMap(snapshot)).toEqual(before);
    expect(other.map((folder) => readdirSync(folder))).toEqual([
      ["skills"],
      ["skills"],
    ]);
    expect(existsSync(join(root, HOST_FOLDERS_PATH))).toBe(false);
  });

  it("goes from both with one uninstall, in a shell without the variable", async () => {
    const folders = [...standard, ...other];
    const mine = join("skills", "mine", "SKILL.md");
    for (const folder of folders) {
      mkdirSync(dirname(join(folder, mine)), { recursive: true });
      writeFileSync(join(folder, mine), "my own skill");
    }
    run();
    setVariables(other);
    run();
    setVariables([]);
    const before = snapshot(scratch);

    await uninstall({ dryRun: true });
    expect(snapshot(scratch)).toEqual(before);
    await uninstall({ yes: true });

    // Settings stay, because the user can have changed them since.
    expect(folders.flatMap(snapshot).join()).not.toContain("oma-hook.sh");
    for (const folder of folders)
      expect(
        names(folder).filter((name) =>
          /^(agents|hooks|rules|skills)/.test(name),
        ),
      ).toEqual([mine]);
    expect(existsSync(join(root, HOST_FOLDERS_PATH))).toBe(false);
  });

  /** Antigravity's folder of hook copies, filled the way install fills it. */
  function agyHookCopies(): { dir: string; copies: Map<string, string> } {
    cpSync(
      join(repository, ".agents/hooks/core"),
      join(root, ".agents/hooks/core"),
      {
        recursive: true,
      },
    );
    const dir = join(fixture.home, ".gemini/antigravity-cli/hooks");
    mkdirSync(dir, { recursive: true });
    const copies = hostHookFiles(root, dir, root);
    for (const [name, text] of copies) {
      mkdirSync(dirname(join(dir, name)), { recursive: true });
      writeFileSync(join(dir, name), text);
    }
    return { dir, copies };
  }

  it("removes the hook copies of the status line from Antigravity's folder", async () => {
    const { dir, copies } = agyHookCopies();
    const before = snapshot(scratch);

    await uninstall({ dryRun: true });
    expect(snapshot(scratch)).toEqual(before);
    await uninstall({ yes: true });

    for (const name of copies.keys())
      expect(existsSync(join(dir, name))).toBe(false);
    expect(existsSync(dir)).toBe(false);
  });

  it("keeps a hook copy the user changed, and a file of the user", async () => {
    const { dir, copies } = agyHookCopies();
    const changed = join(dir, "hud.ts");
    writeFileSync(changed, "// my version\n");
    writeFileSync(join(dir, "mine.ts"), "// my own hook\n");

    await uninstall({ yes: true });

    expect(readFileSync(changed, "utf8")).toBe("// my version\n");
    expect(readFileSync(join(dir, "mine.ts"), "utf8")).toBe("// my own hook\n");
    const rest = [...copies.keys()].filter((name) => name !== "hud.ts");
    for (const name of rest) expect(existsSync(join(dir, name))).toBe(false);
  });
});
