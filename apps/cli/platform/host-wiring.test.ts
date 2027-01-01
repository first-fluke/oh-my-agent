import * as fs from "node:fs";
import * as os from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { normalizedContentSha256 } from "../utils/hash.js";
import { installVendorAgents } from "./agent-composer.js";
import {
  generateOmaHookWrapper,
  type HookVariant,
  installHooksFromVariant,
} from "./hooks-composer.js";
import { findHostWiring } from "./host-wiring.js";
import {
  installOpencodePlugin,
  registerOpencodePlugin,
} from "./opencode-plugin-composer.js";
import { applyCursorRules, generateClaudeRules } from "./rules.js";

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

describe("findHostWiring", () => {
  let root: string;

  function write(path: string, content: unknown): string {
    const file = join(root, path);
    fs.mkdirSync(dirname(file), { recursive: true });
    fs.writeFileSync(
      file,
      typeof content === "string" ? content : JSON.stringify(content),
    );
    return file;
  }
  function installHooks(vendor: string): void {
    const variant = join(repoRoot, `.agents/hooks/variants/${vendor}.json`);
    installHooksFromVariant(
      repoRoot,
      root,
      JSON.parse(fs.readFileSync(variant, "utf-8")) as HookVariant,
    );
  }
  function find(path: string) {
    const { found } = findHostWiring(root, root, false);
    return found.find((entry) => entry.path === join(root, path));
  }

  beforeEach(() => {
    root = fs.mkdtempSync(join(os.tmpdir(), "oma-host-wiring-"));
  });
  afterEach(() => {
    fs.rmSync(root, { recursive: true, force: true });
  });

  it("finds nothing in a project oma never touched", () => {
    write(".claude/settings.json", {
      hooks: { Stop: [{ hooks: [{ type: "command", command: "say done" }] }] },
      statusLine: { type: "command", command: "my-status" },
    });
    write(".claude/agents/planner.md", "mine");
    write(".claude/rules/mobile.md", "mine");
    write(".mcp.json", { mcpServers: { mine: { command: "mine" } } });
    write("AGENTS.md", "# Mine\n");

    expect(findHostWiring(root, root, false)).toEqual({ found: [], kept: [] });
  });

  it("keeps the user's own hooks and settings when it removes oma's", () => {
    write(".claude/settings.json", {
      model: "opus",
      hooks: { Stop: [{ hooks: [{ type: "command", command: "say done" }] }] },
    });
    installHooks("claude");

    const settings = JSON.parse(find(".claude/settings.json")?.content ?? "");
    expect(settings.model).toBe("opus");
    expect(settings.statusLine).toBeUndefined();
    expect(settings.hooks).toEqual({
      Stop: [{ hooks: [{ type: "command", command: "say done" }] }],
    });
    expect(find(".claude/hooks/oma-hook.sh")).toBeDefined();
  });

  it("keeps a user hook that was added to oma's own group", () => {
    write(".codex/hooks.json", {
      hooks: {
        Stop: [
          {
            hooks: [
              { command: ".codex/hooks/oma-hook.sh --event Stop" },
              { command: "say done" },
            ],
          },
        ],
      },
    });

    expect(JSON.parse(find(".codex/hooks.json")?.content ?? "")).toEqual({
      hooks: { Stop: [{ hooks: [{ command: "say done" }] }] },
    });
  });

  it.each([
    ["codex", ".codex/hooks.json"],
    ["cursor", ".cursor/hooks.json"],
    ["copilot", ".github/hooks/oma.json"],
    ["grok", ".grok/hooks/oma-hooks.json"],
  ])("deletes the %s hook file when only oma used it", (vendor, file) => {
    installHooks(vendor);

    expect(find(file)).toMatchObject({ kind: "file" });
    expect(find(file)?.content).toBeUndefined();
  });

  it("keeps a script folder that holds a changed file", () => {
    installHooks("claude");
    write(".claude/hooks/oma/hud.ts", "// my version\n");

    const { found, kept } = findHostWiring(root, root, false);
    const scripts = join(root, ".claude/hooks/oma");
    expect(kept).toEqual([scripts]);
    expect(found.map((entry) => entry.path)).not.toContain(scripts);
  });

  it("finds the status line, and unchanged copies of an earlier version", () => {
    installHooks("claude");
    const copy = "// copied\n";
    write(".claude/hooks/oma/hud.ts", copy);
    write(".claude/hooks/oma/.oma-hook-files.json", {
      schemaVersion: 1,
      files: { "hud.ts": normalizedContentSha256(Buffer.from(copy)) },
    });

    expect(find(".claude/settings.json")?.content ?? "").not.toContain("hud");
    expect(find(".claude/hooks/oma")).toMatchObject({ kind: "dir" });
  });

  it("removes only MCP entries that start oma", () => {
    write(".mcp.json", {
      mcpServers: {
        serena: { command: "oma", args: ["bridge"] },
        "oma-code": { command: "oma-code", args: ["mcp"] },
        mine: { command: "mine" },
      },
    });

    expect(JSON.parse(find(".mcp.json")?.content ?? "")).toEqual({
      mcpServers: { mine: { command: "mine" } },
    });
  });

  it("removes generated agents and rules, not the user's own", () => {
    installVendorAgents(repoRoot, root, "claude");
    fs.cpSync(join(repoRoot, ".agents/rules"), join(root, ".agents/rules"), {
      recursive: true,
    });
    applyCursorRules(root);
    generateClaudeRules(root);
    write(".claude/agents/mine.md", "mine");
    write(".claude/rules/mine.md", "mine");

    expect(find(".claude/agents/backend-engineer.md")).toBeDefined();
    expect(find(".claude/rules/mobile.md")).toBeDefined();
    expect(find(".cursor/rules/mobile.mdc")).toBeDefined();
    expect(find(".claude/agents/mine.md")).toBeUndefined();
    expect(find(".claude/rules/mine.md")).toBeUndefined();
  });

  it("knows a Claude rule with absolute paths, and one that the user changed", () => {
    const home = join(root, "home");
    const rules = join(home, ".claude/rules");
    const change = (name: string, edit: (text: string) => string): void => {
      const file = join(rules, name);
      fs.writeFileSync(file, edit(fs.readFileSync(file, "utf-8")));
    };
    for (const name of ["as-installed", "longer", "narrower"])
      write(
        `.agents/rules/${name}.md`,
        "---\nalwaysApply: true\n---\nRead `.agents/oma-config.yaml`.\n",
      );
    generateClaudeRules(home, root);
    change("longer.md", (text) => `${text}\nUse tabs.\n`);
    change("narrower.md", (text) =>
      text.replace("---\n", "---\npaths: src/**\n"),
    );

    const untouched = join(rules, "as-installed.md");
    expect(fs.readFileSync(untouched, "utf-8")).toContain(`\`${root}`);
    const { found } = findHostWiring(root, home, false);
    expect(found.map(({ path }) => path)).toEqual([untouched, rules]);
  });

  it("unregisters the OpenCode plugin and keeps the rest of the config", () => {
    write(
      ".opencode/opencode.jsonc",
      '{ "theme": "dark", "plugin": ["mine"] }',
    );
    installOpencodePlugin(repoRoot, root);
    registerOpencodePlugin(root);

    expect(find(".opencode/plugins/oma")).toMatchObject({ kind: "dir" });
    expect(
      JSON.parse(find(".opencode/opencode.jsonc")?.content ?? ""),
    ).toMatchObject({ theme: "dark", plugin: ["mine"] });
  });

  it("takes only oma's block out of AGENTS.md", () => {
    write(
      "AGENTS.md",
      "# Mine\n\n<!-- OMA:START -->\noma\n<!-- OMA:END -->\n\nUse tabs.\n",
    );
    expect(find("AGENTS.md")?.content).toBe("# Mine\n\nUse tabs.\n");
  });

  it("removes the shared OMA_HOME/hooks/oma-hook.sh on global uninstall and keeps a user-modified copy", () => {
    const home = join(root, "home");
    const omaHome = join(root, "oma-home");
    fs.mkdirSync(home, { recursive: true });
    const sharedWrapper = join(omaHome, "hooks", "oma-hook.sh");
    fs.mkdirSync(dirname(sharedWrapper), { recursive: true });
    fs.writeFileSync(sharedWrapper, generateOmaHookWrapper(omaHome));

    const foundPaths = findHostWiring(omaHome, home, true).found.map(
      (entry) => entry.path,
    );
    expect(foundPaths).toContain(sharedWrapper);
    expect(foundPaths).toContain(join(omaHome, "hooks"));

    // User-modified wrapper must NOT be scheduled for removal.
    fs.writeFileSync(
      sharedWrapper,
      `${generateOmaHookWrapper(omaHome)}# user edit\n`,
    );
    expect(
      findHostWiring(omaHome, home, true).found.map((entry) => entry.path),
    ).not.toContain(sharedWrapper);
  });
});
