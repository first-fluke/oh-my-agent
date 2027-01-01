import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { migrateSerenaToOmaCode } from "./046-oma-code-replaces-serena.js";

const state = vi.hoisted(() => ({
  mode: "project",
  home: "",
  python: undefined as string | undefined,
  retireSerena: vi.fn((): string[] => []),
}));

vi.mock("../../io/serena-adapter.js", () => ({
  serenaPython: () => state.python,
}));
vi.mock("../../platform/serena-retirement.js", () => ({
  retireSerena: state.retireSerena,
}));
vi.mock("../../platform/install-context.js", () => ({
  safeGetInstallMode: () => state.mode,
}));
vi.mock("node:os", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:os")>()),
  homedir: () => state.home,
}));

const CONFIG = ".agents/oma-config.yaml";
const allowed = (server: string) => ({
  permissions: { allow: [`mcp__${server}__*`, "Bash(ls *)"] },
});
const ALLOWED = allowed("serena");
const OMA_ENTRY = {
  command: "oma",
  args: ["bridge", "--context", "ide", "--project-from-cwd"],
};

let root: string;

function write(path: string, content: unknown): void {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(
    file,
    typeof content === "string" ? content : JSON.stringify(content),
  );
}
const read = (path: string) => readFileSync(join(root, path), "utf8");
const migrate = () => migrateSerenaToOmaCode.up(root);

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-code-migration-"));
  Object.assign(state, {
    mode: "project",
    home: join(root, "home"),
    python: undefined,
  });
  state.retireSerena.mockReset().mockReturnValue([]);
});
afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(root, { recursive: true, force: true });
});

describe("046-oma-code-replaces-serena", () => {
  it("saves the new provider and says once what changes", () => {
    write(
      CONFIG,
      "language: ko\nproviders:\n  web: exa\n  code_intelligence: serena # code\n",
    );
    state.retireSerena.mockReturnValue(["removed a timer"]);

    const [note, ...others] = migrate();

    expect(read(CONFIG)).toBe(
      "language: ko\nproviders:\n  web: exa\n  code_intelligence: oma-code # code\n",
    );
    expect(note).toMatch(/^oma-code replaces Serena/);
    expect(note).toContain("In other languages agents search the text.");
    expect(note).toContain("oma install --code-intelligence serena");
    expect(others).toEqual(["removed a timer"]);
    expect(migrate()).toEqual(["removed a timer"]);
  });

  it("honors an edit after 046 even if the old version stamp remains", () => {
    const choice = "providers:\n  code_intelligence: serena\n";
    write(".agents/skills/_version.json", { version: "28.7.4" });
    write(CONFIG, choice);
    expect(migrate()).toHaveLength(1);
    expect(read(CONFIG)).toContain("code_intelligence: oma-code");
    write(CONFIG, choice);
    expect(migrate()).toEqual([]);
    expect(read(CONFIG)).toBe(choice);
  });

  it.each(["29.0.0", "29.16.5"])(
    "keeps a post-046 opt-in and its permissions (installed %s)",
    (version) => {
      const choice = "providers:\n  code_intelligence: serena\n";
      write(".agents/skills/_version.json", { version });
      write(CONFIG, choice);
      write(".claude/settings.local.json", {
        enabledMcpjsonServers: ["serena"],
      });
      expect(migrate()).toEqual([]);
      expect(read(CONFIG)).toBe(choice);
      expect(read(".claude/settings.local.json")).toContain("serena");
      expect(state.retireSerena).toHaveBeenCalled();
    },
  );

  it("keeps a fresh install's explicit choice even without a version stamp", () => {
    expect(migrate()).toEqual([]);
    const config = "providers: {code_intelligence: serena}\n";
    write(CONFIG, config);
    expect(
      migrateSerenaToOmaCode.up(root, {
        vendors: ["claude"],
        providerSelected: true,
      }),
    ).toEqual([]);
    expect(migrate()).toEqual([]);
    expect(read(CONFIG)).toBe(config);
  });

  it("saves it also where no provider is named", () => {
    write(CONFIG, "language: en\n");

    expect(migrate()).toHaveLength(1);
    expect(read(CONFIG)).toContain("code_intelligence: oma-code");
  });

  it("leaves Gortex alone and creates no configuration", () => {
    expect(migrate()).toEqual([]);
    expect(existsSync(join(root, CONFIG))).toBe(false);

    const gortex = "providers:\n  code_intelligence: gortex\n";
    write(CONFIG, gortex);

    expect(migrate()).toEqual([]);
    expect(read(CONFIG)).toBe(gortex);
  });

  it("replaces OMA's Serena in the servers that the project names", () => {
    const template = (mcpServers: object) => ({
      mcpServers,
      memoryConfig: { basePath: "notes" },
    });
    const docs = { url: "https://docs.example/mcp" };
    // As the template of version 28 had it.
    const serena = {
      command: "serena",
      args: ["start-mcp-server", "--context", "oma", "--project-from-cwd"],
      available_tools: ["serena_repl"],
    };
    write(".agents/mcp.json", template({ serena, docs }));

    expect(migrate()).toHaveLength(1);
    expect(JSON.parse(read(".agents/mcp.json"))).toEqual(
      template({ "oma-code": { command: "oma-code", args: ["mcp"] }, docs }),
    );
    expect(migrate()).toEqual([]);

    const own = template({ serena: { command: "my-serena" } });
    write(".agents/mcp.json", own);

    expect(migrate()).toEqual([]);
    expect(JSON.parse(read(".agents/mcp.json"))).toEqual(own);
  });

  it("names the command that removes Serena where uv has installed it", () => {
    state.python = "/home/me/.local/share/uv/tools/serena-agent/bin/python3";
    write(CONFIG, "language: en\n");

    expect(migrate()[0]).toContain("`uv tool uninstall serena-agent`");
  });

  it("says it after the run in which everything worked", () => {
    write(CONFIG, "language: en\n");
    state.retireSerena.mockImplementationOnce(() => {
      throw new Error("EACCES");
    });

    expect(migrate).toThrow("EACCES");
    expect(migrate()[0]).toMatch(/^oma-code replaces Serena/);
  });

  // Command Code shares `.mcp.json`, so its entry moves without Claude Code.
  it.each(["claude", "commandcode"] as const)(
    "lets Claude Code do with oma-code what it did with Serena (%s)",
    (vendor) => {
      const run = () => migrateSerenaToOmaCode.up(root, { vendors: [vendor] });
      write(".mcp.json", { mcpServers: { serena: OMA_ENTRY } });
      write(".claude/settings.json", ALLOWED);
      write(".claude/settings.local.json", {
        enabledMcpjsonServers: ["serena", "docs", "oma-code"],
      });

      expect(run()).toHaveLength(2);

      expect(JSON.parse(read(".claude/settings.json"))).toEqual(
        allowed("oma-code"),
      );
      expect(JSON.parse(read(".claude/settings.local.json"))).toEqual({
        enabledMcpjsonServers: ["docs", "oma-code"],
      });
      expect(run()).toEqual([]);
    },
  );

  it.each([
    [
      "the user has a Serena of their own",
      "project",
      { command: "my-serena" },
      ["claude"],
    ],
    ["no host is selected", "project", OMA_ENTRY, []],
    [
      "Claude Code is not selected for all projects",
      "global",
      OMA_ENTRY,
      ["codex"],
    ],
  ] as const)("keeps the permissions when %s", (_, mode, serena, vendors) => {
    state.mode = mode;
    const folder = mode === "global" ? "home/" : "";
    write(".mcp.json", { mcpServers: { serena } });
    write(`${folder}.claude/settings.json`, ALLOWED);

    expect(migrateSerenaToOmaCode.up(root, { vendors })).toEqual([]);
    expect(JSON.parse(read(`${folder}.claude/settings.json`))).toEqual(ALLOWED);
  });

  it.each(["\n", "\r\n"])(
    "takes OMA's part about Serena out of the page for the stack (%j)",
    (end) => {
      const page = ".agents/skills/oma-backend/stack/tech-stack.md";
      const lines = (...parts: string[]) => [...parts, ""].join(end);
      const shortcuts = [
        "",
        "## Serena MCP Shortcuts",
        '- `find_symbol("create_todo")`: Locate existing function',
        '- `get_symbols_overview("app/api")`: List all endpoints',
        '- `find_referencing_symbols("User")`: Find all usages of a model',
      ];
      write(page, lines("# Stack", "- mine", ...shortcuts, "", "## More"));

      expect(migrate()).toHaveLength(1);
      expect(read(page)).toBe(lines("# Stack", "- mine", "", "## More"));

      const extended = lines("# Stack", ...shortcuts, "- `my_tool`: mine");
      write(page, extended);
      expect(migrate()).toEqual([]);
      expect(read(page)).toBe(extended);
    },
  );

  it("does not stop at a settings file that is broken", () => {
    write(CONFIG, "language: en\n");
    write(".mcp.json", "{ broken");
    write(".claude/settings.json", "{ broken");

    expect(migrate()).toHaveLength(1);
    expect(read(".claude/settings.json")).toBe("{ broken");
  });

  it("looks into the home folder for an installation for all projects", () => {
    state.mode = "global";
    write("home/.claude.json", { mcpServers: { serena: OMA_ENTRY } });
    write("home/.claude/settings.json", ALLOWED);
    // The answer of the user to a question of Claude Code, not OMA's.
    const local = JSON.stringify({ enabledMcpjsonServers: ["serena"] });
    write("home/.claude/settings.local.json", local);

    expect(migrate()).toHaveLength(1);
    expect(JSON.parse(read("home/.claude/settings.json"))).toEqual(
      allowed("oma-code"),
    );
    expect(read("home/.claude/settings.local.json")).toBe(local);
  });

  it("looks into every folder that Claude Code has", () => {
    state.mode = "global";
    vi.stubEnv("CLAUDE_CONFIG_DIR", join(root, "work"));
    // Older releases wrote only this one, whatever the variable named.
    write("home/.claude/settings.json", ALLOWED);
    write("work/settings.json", ALLOWED);

    expect(migrate()).toHaveLength(2);
    expect(read("home/.claude/settings.json")).not.toContain("serena");
    expect(read("work/settings.json")).not.toContain("serena");

    // A Serena of the user counts for the folder that has it.
    write("home/.claude/settings.json", ALLOWED);
    write("work/settings.json", ALLOWED);
    write("work/.claude.json", { mcpServers: { serena: { command: "mine" } } });
    expect(migrate()).toEqual([
      `${join("~", ".claude", "settings.json")} (oma-code in place of Serena)`,
    ]);
  });
});
