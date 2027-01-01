import {
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { DOMAIN_PRESETS } from "../../../../packages/config/domain-presets.js";
import { PRESETS } from "../../constants/index.js";
import { parseFrontmatter } from "../../utils/frontmatter.js";
import {
  buildMarketplaceManifest,
  emitClaudePlugin,
  emitCodexMarketplace,
} from "./claude-plugin.js";

const FIXTURES_REPO = path.resolve(import.meta.dirname, "__fixtures__", "repo");

describe("buildMarketplaceManifest", () => {
  it("keeps the full oma entry and adds isolated domain source roots", () => {
    const manifest = buildMarketplaceManifest(FIXTURES_REPO);
    const plugins = manifest.plugins as Array<Record<string, unknown>>;
    expect(plugins.map((plugin) => plugin.name)).toEqual([
      "oma",
      "oma-frontend",
      "oma-security",
      "oma-research",
    ]);
    expect(plugins[0]).toMatchObject({ source: "./" });
    expect(plugins[0]).not.toHaveProperty("skills");
    expect(plugins[0]).not.toHaveProperty("agents");
    expect(plugins[1]?.source).toBe("./.claude-plugin/domains/frontend");
  });

  it("uses the stable public marketplace name, not the package.json name", () => {
    const manifest = buildMarketplaceManifest(FIXTURES_REPO);
    expect(manifest.name).toBe("oh-my-agent");
  });

  it("pulls version from package.json", () => {
    const manifest = buildMarketplaceManifest(FIXTURES_REPO);
    expect((manifest.metadata as { version: string }).version).toBe("0.0.1");
  });
});

describe("emitClaudePlugin", () => {
  let outDir: string;

  afterEach(() => {
    if (outDir) rmSync(outDir, { recursive: true, force: true });
  });

  it("writes marketplace.json to the given outDir verbatim", () => {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-claude-plugin-"));
    const report = emitClaudePlugin(FIXTURES_REPO, outDir);

    expect(report.outPath).toBe(path.join(outDir, "marketplace.json"));
    expect(existsSync(report.outPath)).toBe(true);
  });

  it("emits the full manifest with valid agent file paths", () => {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-full-manifest-"));
    emitClaudePlugin(FIXTURES_REPO, outDir);
    const manifest = JSON.parse(
      readFileSync(path.join(outDir, "plugin.json"), "utf8"),
    );
    expect(manifest.agents).toEqual(["./.agents/agents/fixture-agent.md"]);
    // Claude Code adds listed folders to its own scan of `skills/`.
    expect(manifest).not.toHaveProperty("skills");
  });

  it("packages only each domain's selected skills, roles, and preset bootstrap", () => {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-domains-"));
    const root = path.resolve(import.meta.dirname, "../../../..");
    emitClaudePlugin(root, outDir);
    expect(readdirSync(path.join(outDir, "domains")).sort()).toEqual(
      Object.keys(DOMAIN_PRESETS).sort(),
    );
    for (const [domain, preset] of Object.entries(DOMAIN_PRESETS)) {
      const domainRoot = path.join(outDir, "domains", domain);
      // The shared references are emitted once per domain package.
      expect(
        readdirSync(path.join(domainRoot, "skills"))
          .filter((name) => name !== "_shared")
          .sort(),
      ).toEqual([...preset.skills].sort());
      expect(
        existsSync(path.join(domainRoot, "skills", "_shared", "core")),
      ).toBe(true);
      for (const skill of preset.skills)
        expect(
          existsSync(
            path.join(domainRoot, "skills", skill, "references", "_shared"),
          ),
        ).toBe(false);
      expect(PRESETS[domain]).toEqual([...preset.skills]);
      const manifest = JSON.parse(
        readFileSync(
          path.join(domainRoot, ".claude-plugin/plugin.json"),
          "utf8",
        ),
      );
      expect(manifest.name).toBe(`oma-${domain}`);
      expect(manifest.agents).toEqual(
        preset.agents.map((name) => `./agents/${name}.md`),
      );
      expect(manifest.hooks.SessionStart[0].hooks[0].command).toContain(
        `plugin-bootstrap.sh" ${domain}`,
      );
      expect(manifest.hooks.SessionStart[0].hooks[0].async).toBe(true);
      const portable = JSON.parse(
        readFileSync(path.join(domainRoot, "plugin.json"), "utf8"),
      );
      expect(portable.name).toBe(`oma-${domain}`);
      expect(
        existsSync(path.join(domainRoot, "scripts/plugin-bootstrap.sh")),
      ).toBe(true);
    }
  });

  it("offers workflows as commands, in a domain only those it can run", () => {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-commands-"));
    emitClaudePlugin(path.resolve(import.meta.dirname, "../../../.."), outDir);
    const commandsOf = (manifest: string): string[] =>
      JSON.parse(readFileSync(manifest, "utf8")).commands;

    // The full entry's paths start at the repository root.
    const full = commandsOf(path.join(outDir, "plugin.json"));
    expect(full).toContain("./.claude-plugin/commands/work.md");
    for (const command of full)
      expect(
        existsSync(path.join(outDir, "commands", path.basename(command))),
        command,
      ).toBe(true);
    const work = readFileSync(path.join(outDir, "commands/work.md"), "utf8");
    // Workflows are started by name, so nothing is added to the model's context.
    expect(work).toContain("disable-model-invocation: true");
    expect(work).toContain("`.agents/skills/work/SKILL.md`");

    const domain = (name: string) => {
      const root = path.join(outDir, "domains", name);
      return commandsOf(path.join(root, ".claude-plugin/plugin.json")).map(
        (command) => {
          expect(existsSync(path.join(root, command)), command).toBe(true);
          return path.basename(command, ".md");
        },
      );
    };
    expect(domain("frontend")).toContain("work");
    expect(domain("frontend")).not.toContain("security");
    expect(domain("security")).toContain("security");
    expect(domain("research")).not.toContain("plan");
  });

  it("names only files of the package in the agents of packages with skills", () => {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-agent-paths-"));
    emitClaudePlugin(path.resolve(import.meta.dirname, "../../../.."), outDir);
    const packages = [
      path.join(outDir, "directory"),
      ...Object.keys(DOMAIN_PRESETS).map((domain) =>
        path.join(outDir, "domains", domain),
      ),
    ];
    const agents = packages.flatMap((root) =>
      readdirSync(path.join(root, "agents")).map((name) => ({
        root,
        name,
        text: readFileSync(path.join(root, "agents", name), "utf8"),
      })),
    );
    expect(agents.length).toBeGreaterThan(packages.length);
    for (const { root, name, text } of agents) {
      const files = [
        ...text.matchAll(/\$\{CLAUDE_PLUGIN_ROOT\}\/([^\s`]+)/g),
      ].map((match) => match[1] as string);
      // The project of a plugin may have no `.agents/` folder, and oma started
      // no run whose result contract the role could follow.
      expect(text, name).not.toContain(".agents/skills/");
      expect(text, name).not.toContain("result-contract.md");
      expect(files, name).toContain("skills/_shared/core/execution-policy.md");
      for (const file of files)
        expect(existsSync(path.join(root, file)), `${name}: ${file}`).toBe(
          true,
        );
    }
  });

  it("emits a self-contained directory entry with no executable components", () => {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-directory-"));
    emitClaudePlugin(FIXTURES_REPO, outDir);
    const root = path.join(outDir, "directory");
    const manifest = JSON.parse(
      readFileSync(path.join(root, ".claude-plugin/plugin.json"), "utf8"),
    );

    expect(manifest.name).toBe("oh-my-agent");
    expect(manifest.version).toBe("0.0.1");
    expect(manifest.license).toBe("MIT");
    expect(manifest).not.toHaveProperty("hooks");
    expect(manifest).not.toHaveProperty("mcpServers");
    expect(manifest).not.toHaveProperty("commands");
    expect(manifest.agents).toEqual(["./agents/fixture-agent.md"]);
    expect(manifest.skills).toHaveLength(4);
    for (const entry of [...manifest.skills, ...manifest.agents]) {
      expect(existsSync(path.join(root, entry))).toBe(true);
    }
    expect(existsSync(path.join(root, "scripts"))).toBe(false);
    expect(existsSync(path.join(root, "hooks"))).toBe(false);
    const readme = readFileSync(path.join(root, "README.md"), "utf8");
    expect(readme).toContain(
      "**Ship 600+ contributions a day, safely and maintainably.**",
    );
    expect(readme).toContain("no hooks, no MCP servers, and no install step");
    expect(readme.split(/\s+/).filter(Boolean).length).toBeGreaterThan(40);
  });

  it("emits native Codex local sources with explicit installation policy", () => {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-codex-catalog-"));
    const file = emitCodexMarketplace(FIXTURES_REPO, outDir);
    const manifest = JSON.parse(readFileSync(file, "utf8"));
    expect(manifest.name).toBe("oh-my-agent");
    expect(manifest.plugins[0]).toMatchObject({
      source: { source: "local", path: "./" },
    });
    expect(
      manifest.plugins.map((plugin: { name: string }) => plugin.name),
    ).toEqual(["oma", "oma-frontend", "oma-security", "oma-research"]);
    expect(manifest.plugins[1]).toMatchObject({
      source: { source: "local", path: "./.claude-plugin/domains/frontend" },
      policy: { installation: "AVAILABLE", authentication: "ON_INSTALL" },
    });
  });

  it("leaves the repo-root .claude-plugin untouched when emitting elsewhere", () => {
    const rootManifest = path.join(
      FIXTURES_REPO,
      ".claude-plugin",
      "marketplace.json",
    );
    const before = readFileSync(rootManifest, "utf-8");
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-claude-plugin-"));
    emitClaudePlugin(FIXTURES_REPO, outDir);
    expect(readFileSync(rootManifest, "utf-8")).toBe(before);
  });
});

describe("the role files of the Claude packages", () => {
  // The packages ship these definitions, not the files that `oma install`
  // composes from the Claude variant.
  const REPO = path.resolve(import.meta.dirname, "../../../..");

  it("deny the tools that the installed roles are denied", () => {
    const variant = JSON.parse(
      readFileSync(
        path.join(REPO, ".agents/agents/variants/claude.json"),
        "utf-8",
      ),
    ) as { agents: Record<string, { extra?: { disallowedTools?: string } }> };
    const installed = Object.entries(variant.agents).flatMap(([role, entry]) =>
      entry.extra?.disallowedTools ? [[role, entry.extra.disallowedTools]] : [],
    );
    const packaged = readdirSync(path.join(REPO, ".agents/agents"))
      .filter((name) => name.endsWith(".md"))
      .flatMap((name) => {
        const denied = parseFrontmatter(
          readFileSync(path.join(REPO, ".agents/agents", name), "utf-8"),
        ).frontmatter.disallowedTools;
        return denied ? [[name.replace(/\.md$/, ""), denied]] : [];
      });

    expect(installed.length).toBeGreaterThan(0);
    expect(Object.fromEntries(packaged)).toEqual(Object.fromEntries(installed));
  });
});
