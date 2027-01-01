import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  BASE_KEYWORDS,
  buildPluginManifest,
  CODEX_PLUGIN_DIR,
  emitAgentPlugin,
  OMA_EXTENSION_NAMESPACE,
} from "./agent-plugin.js";
import { COPILOT_EXTENSION_NAMESPACE } from "./copilot-plugin.js";
import { buildMcpServers } from "./native-manifest.js";

const FIXTURES_REPO = path.resolve(import.meta.dirname, "__fixtures__", "repo");

/** Spec name shape: 1-64 chars of a-z 0-9 - . with alphanumeric ends. */
function isValidPluginName(name: string): boolean {
  return (
    name.length >= 1 &&
    name.length <= 64 &&
    /^[a-z0-9]([a-z0-9.-]*[a-z0-9])?$/.test(name) &&
    !name.includes("--") &&
    !name.includes("..")
  );
}

describe("portable MCP servers", () => {
  it("converts stdio and remote entries with explicit transport types", () => {
    const conversion = buildMcpServers(FIXTURES_REPO, { portable: true });
    expect(conversion).toBeDefined();
    expect(conversion?.mcpServers["good-stdio"]).toEqual({
      type: "stdio",
      command: "echo",
      args: ["hello"],
      env: { FIXTURE: "1" },
    });
    expect(conversion?.mcpServers["good-http"]).toEqual({
      type: "streamable-http",
      url: "https://example.com/mcp",
    });
    expect(conversion?.mcpServers["loopback-http"]).toEqual({
      type: "streamable-http",
      url: "http://localhost:8080/mcp",
    });
  });

  it("drops oma-only fields like available_tools", () => {
    const conversion = buildMcpServers(FIXTURES_REPO, { portable: true });
    expect(conversion?.mcpServers["good-stdio"]).not.toHaveProperty(
      "available_tools",
    );
  });

  it("skips invalid entries per-server instead of failing the config", () => {
    const conversion = buildMcpServers(FIXTURES_REPO, { portable: true });
    const skippedNames = conversion?.skipped.map((s) => s.server).sort();
    expect(skippedNames).toEqual([
      "bad-entry",
      "insecure-http",
      "shell-string",
    ]);
    expect(conversion?.servers.sort()).toEqual([
      "good-http",
      "good-stdio",
      "loopback-http",
    ]);
  });
});

describe("buildPluginManifest", () => {
  let repoDir: string;

  afterEach(() => {
    if (repoDir) rmSync(repoDir, { recursive: true, force: true });
  });

  it("uses the canonical 1.0.0 schema id and the stable oma plugin name", () => {
    const manifest = buildPluginManifest(FIXTURES_REPO, []);
    expect(manifest.$schema).toBe(
      "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json",
    );
    expect(manifest.name).toBe("oma");
    expect(isValidPluginName(manifest.name as string)).toBe(true);
  });

  it("pulls metadata from package.json", () => {
    const manifest = buildPluginManifest(FIXTURES_REPO, []);
    expect(manifest.version).toBe("0.0.1");
    expect(manifest.description).toBe("Fixture repo for oma emit tests");
    expect(manifest.author).toEqual({ name: "Fixture Author" });
    expect(manifest.homepage).toBe("https://example.test/fixture-repo");
  });

  it("always carries the activation keywords Kiro and humans search for", () => {
    const manifest = buildPluginManifest(FIXTURES_REPO, []);
    expect(manifest.keywords).toEqual([...BASE_KEYWORDS]);
    expect(manifest.keywords).toEqual(
      expect.arrayContaining(["oma", "oh-my-agent", "orchestrate", "skills"]),
    );
  });

  it("appends package.json keywords after the base set, minus the pi marker", () => {
    repoDir = mkdtempSync(path.join(tmpdir(), "oma-manifest-keywords-"));
    cpSync(FIXTURES_REPO, repoDir, { recursive: true });
    const pkgPath = path.join(repoDir, "package.json");
    const pkg = JSON.parse(readFileSync(pkgPath, "utf-8"));
    pkg.keywords = ["pi-package", "skills", "custom-tag"];
    writeFileSync(pkgPath, JSON.stringify(pkg));
    const manifest = buildPluginManifest(repoDir, []);
    expect(manifest.keywords).toEqual([...BASE_KEYWORDS, "custom-tag"]);
  });

  it("registers Copilot's client namespace as an empty object on request", () => {
    const plain = buildPluginManifest(FIXTURES_REPO, []);
    expect(plain.extensions).toBeUndefined();
    const copilot = buildPluginManifest(FIXTURES_REPO, [], { copilot: true });
    expect(copilot.extensions).toEqual({ [COPILOT_EXTENSION_NAMESPACE]: {} });
    const both = buildPluginManifest(FIXTURES_REPO, [".agents/workflows"], {
      copilot: true,
    });
    expect(Object.keys(both.extensions as object)).toEqual([
      OMA_EXTENSION_NAMESPACE,
      COPILOT_EXTENSION_NAMESPACE,
    ]);
  });

  it("declares the extension namespace only when payload entries exist", () => {
    const without = buildPluginManifest(FIXTURES_REPO, []);
    expect(without.extensions).toBeUndefined();

    const withEntries = buildPluginManifest(FIXTURES_REPO, [
      ".agents/workflows",
      ".agents/oma-config.yaml",
    ]);
    const extensions = withEntries.extensions as Record<
      string,
      { entries: string[] }
    >;
    expect(extensions[OMA_EXTENSION_NAMESPACE]?.entries).toEqual([
      "./.agents/workflows",
      "./.agents/oma-config.yaml",
    ]);

    const bundled = buildPluginManifest(
      FIXTURES_REPO,
      [".agents/workflows", ".agents/oma-config.yaml"],
      { extensionPrefix: OMA_EXTENSION_NAMESPACE },
    );
    const bundledExt = bundled.extensions as Record<
      string,
      { entries: string[] }
    >;
    expect(bundledExt[OMA_EXTENSION_NAMESPACE]?.entries).toEqual([
      `./${OMA_EXTENSION_NAMESPACE}/workflows`,
      `./${OMA_EXTENSION_NAMESPACE}/oma-config.yaml`,
    ]);
  });
});

describe("emitAgentPlugin", () => {
  let outDir: string;
  let repoDir: string;

  afterEach(() => {
    if (outDir) rmSync(outDir, { recursive: true, force: true });
    if (repoDir) rmSync(repoDir, { recursive: true, force: true });
  });

  function emit() {
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-agent-plugin-"));
    return emitAgentPlugin(FIXTURES_REPO, outDir);
  }

  it("writes a parseable plugin.json manifest at the package root", () => {
    const report = emit();
    expect(report.manifestPath).toBe(path.join(outDir, "plugin.json"));
    const manifest = JSON.parse(readFileSync(report.manifestPath, "utf-8"));
    expect(manifest.name).toBe("oma");
  });

  it("emits a separate Codex root without copying repository dependencies", () => {
    repoDir = mkdtempSync(path.join(tmpdir(), "oma-codex-source-"));
    cpSync(FIXTURES_REPO, repoDir, { recursive: true });
    mkdirSync(path.join(repoDir, "node_modules", "dependency"), {
      recursive: true,
    });
    writeFileSync(
      path.join(repoDir, "node_modules", "dependency", "index.js"),
      "unused",
    );
    writeFileSync(path.join(repoDir, "unrelated.txt"), "preserve");
    outDir = mkdtempSync(path.join(tmpdir(), "oma-codex-emit-"));

    const report = emitAgentPlugin(repoDir, outDir);
    const root = path.join(outDir, CODEX_PLUGIN_DIR);
    expect(report.codexPluginPath).toBe(root);
    expect(
      JSON.parse(readFileSync(path.join(root, "plugin.json"), "utf8")).name,
    ).toBe("oma");
    expect(
      existsSync(path.join(root, "skills", "valid-skill", "SKILL.md")),
    ).toBe(true);
    expect(existsSync(path.join(root, "mcp.json"))).toBe(true);
    expect(existsSync(path.join(root, "node_modules"))).toBe(false);
    expect(existsSync(path.join(root, "unrelated.txt"))).toBe(false);
    expect(readFileSync(path.join(repoDir, "unrelated.txt"), "utf8")).toBe(
      "preserve",
    );

    writeFileSync(path.join(root, "skills", "stale.txt"), "stale");
    emitAgentPlugin(repoDir, outDir);
    expect(existsSync(path.join(root, "skills", "stale.txt"))).toBe(false);
  });

  it("emits conformant skills under skills/ and ships _shared beside them", () => {
    const report = emit();
    expect(report.skills.length).toBeGreaterThan(0);
    expect(
      existsSync(path.join(outDir, "skills", "valid-skill", "SKILL.md")),
    ).toBe(true);
    expect(
      existsSync(
        path.join(outDir, "skills", "_shared", "core", "shared-note.md"),
      ),
    ).toBe(true);
  });

  it("shares one _shared tree across the clean package while the root package bundles per skill", () => {
    repoDir = mkdtempSync(path.join(tmpdir(), "oma-agent-plugin-source-"));
    cpSync(FIXTURES_REPO, repoDir, { recursive: true });
    writeFileSync(
      path.join(repoDir, ".agents", "skills", "valid-skill", "SKILL.md"),
      "---\nname: valid-skill\ndescription: Shared references fixture.\n---\n\n" +
        "[Shared note](../_shared/core/shared-note.md#details)\n",
    );
    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-agent-plugin-"));
    emitAgentPlugin(repoDir, outDir);

    // Root package: `skills use <repo>@<skill>` copies one skill directory,
    // so the reference is bundled inside the skill.
    expect(
      readFileSync(
        path.join(outDir, "skills", "valid-skill", "SKILL.md"),
        "utf-8",
      ),
    ).toContain("(references/_shared/core/shared-note.md#details)");
    expect(
      existsSync(
        path.join(outDir, "skills", "valid-skill", "references", "_shared"),
      ),
    ).toBe(true);

    // Clean package: hosts install the whole tree, so one copy at
    // skills/_shared/ is enough and no skill carries its own bundle.
    const clean = path.join(outDir, CODEX_PLUGIN_DIR, "skills");
    expect(
      readFileSync(path.join(clean, "valid-skill", "SKILL.md"), "utf-8"),
    ).toContain("(../_shared/core/shared-note.md#details)");
    expect(
      existsSync(path.join(clean, "_shared", "core", "shared-note.md")),
    ).toBe(true);
    expect(
      existsSync(path.join(clean, "valid-skill", "references", "_shared")),
    ).toBe(false);
    expect(existsSync(path.join(clean, "_shared", "SKILL.md"))).toBe(false);
  });

  it("keeps shared entry, nested, and overflow references usable when only one skill is installed", () => {
    repoDir = mkdtempSync(path.join(tmpdir(), "oma-agent-plugin-source-"));
    cpSync(FIXTURES_REPO, repoDir, { recursive: true });
    const sourceSkills = path.join(repoDir, ".agents", "skills");
    const validSource = path.join(sourceSkills, "valid-skill");
    writeFileSync(
      path.join(validSource, "SKILL.md"),
      "---\nname: valid-skill\ndescription: Shared references fixture.\n---\n\n" +
        "[Shared note](../_shared/core/shared-note.md#details)\n" +
        `${Array.from({ length: 510 }, () => "Filler line.").join("\n")}\n` +
        "[Shared note](.agents/skills/_shared/core/shared-note.md#details)\n" +
        "[Relative note](../_shared/core/shared-note.md)\n",
    );
    const nestedSource = path.join(validSource, "resources", "nested");
    mkdirSync(nestedSource, { recursive: true });
    writeFileSync(
      path.join(nestedSource, "guide.md"),
      "[Shared note](.agents/skills/_shared/core/shared-note.md#details)\n",
    );
    const sharedSource = path.join(sourceSkills, "_shared", "core");
    writeFileSync(
      path.join(sharedSource, "shared-note.md"),
      "# Shared note\n\n[Further reading](./nested-note.md)\n",
    );
    writeFileSync(path.join(sharedSource, "nested-note.md"), "Nested note.\n");

    outDir = mkdtempSync(path.join(tmpdir(), "oma-emit-agent-plugin-"));
    const originalPackage = path.join(outDir, "original");
    emitAgentPlugin(repoDir, originalPackage);
    const installedSkill = path.join(outDir, "installed", "valid-skill");
    mkdirSync(path.dirname(installedSkill), { recursive: true });
    cpSync(
      path.join(originalPackage, "skills", "valid-skill"),
      installedSkill,
      {
        recursive: true,
      },
    );
    rmSync(originalPackage, { recursive: true, force: true });
    rmSync(repoDir, { recursive: true, force: true });

    const sharedNote = path.join(
      installedSkill,
      "references",
      "_shared",
      "core",
      "shared-note.md",
    );
    const references = [
      ["SKILL.md", "references/_shared/core/shared-note.md#details"],
      [
        "resources/nested/guide.md",
        "../../references/_shared/core/shared-note.md#details",
      ],
      ["references/overflow.md", "_shared/core/shared-note.md#details"],
    ] as const;
    for (const [relativeFile, expectedTarget] of references) {
      const emittedFile = path.join(installedSkill, relativeFile);
      const content = readFileSync(emittedFile, "utf-8");
      const linkTarget = content.match(/\[Shared note\]\(([^)]+)\)/)?.[1];
      expect(linkTarget).toBe(expectedTarget);
      expect(
        path.resolve(
          path.dirname(emittedFile),
          linkTarget?.split("#")[0] ?? "",
        ),
      ).toBe(sharedNote);
      expect(existsSync(sharedNote)).toBe(true);
    }
    expect(
      readFileSync(
        path.join(installedSkill, "references", "overflow.md"),
        "utf-8",
      ),
    ).toContain("[Relative note](_shared/core/shared-note.md)");
    const nestedNote = path.resolve(
      path.dirname(sharedNote),
      readFileSync(sharedNote, "utf-8").match(
        /\[Further reading\]\(([^)]+)\)/,
      )?.[1] ?? "",
    );
    expect(readFileSync(nestedNote, "utf-8")).toBe("Nested note.\n");
    expect(existsSync(path.join(outDir, "installed", "_shared"))).toBe(false);
  });

  it("removes stale bundled shared resources when emitting the package again", () => {
    const report = emit();
    const sharedBundle = path.join(
      report.outDir,
      "skills",
      "valid-skill",
      "references",
      "_shared",
    );
    mkdirSync(sharedBundle, { recursive: true });
    writeFileSync(path.join(sharedBundle, "stale-note.md"), "stale\n");

    emitAgentPlugin(FIXTURES_REPO, report.outDir);

    expect(existsSync(sharedBundle)).toBe(false);
    expect(
      existsSync(
        path.join(report.outDir, "skills", "_shared", "core", "shared-note.md"),
      ),
    ).toBe(true);
  });

  it("writes a portable mcp.json with only $schema and mcpServers", () => {
    const report = emit();
    expect(report.mcp.emitted).toBe(true);
    const mcp = JSON.parse(
      readFileSync(path.join(outDir, "mcp.json"), "utf-8"),
    );
    expect(Object.keys(mcp).sort()).toEqual(["$schema", "mcpServers"]);
    expect(mcp.$schema).toBe(
      "https://agent-plugins.org/schemas/1.0.0/mcp.schema.json",
    );
    expect(mcp).not.toHaveProperty("memoryConfig");
  });

  it("references ./.agents/... from root plugin.json without duplicating com.firstfluke.oma/ while bundling it in codex-plugin/", () => {
    const report = emit();
    expect(report.extensionEntries).toEqual([
      ".agents/agents",
      ".agents/workflows",
      ".agents/rules",
      ".agents/oma-config.yaml",
    ]);
    // Root package avoids duplicating .agents/ into com.firstfluke.oma/
    expect(existsSync(path.join(outDir, OMA_EXTENSION_NAMESPACE))).toBe(false);
    const rootManifest = JSON.parse(readFileSync(report.manifestPath, "utf-8"));
    expect(rootManifest.extensions[OMA_EXTENSION_NAMESPACE]?.entries).toEqual([
      "./.agents/agents",
      "./.agents/workflows",
      "./.agents/rules",
      "./.agents/oma-config.yaml",
    ]);

    // Standalone codex-plugin/ has no .agents/, so it bundles com.firstfluke.oma/
    const codexExtDir = path.join(
      outDir,
      CODEX_PLUGIN_DIR,
      OMA_EXTENSION_NAMESPACE,
    );
    expect(
      existsSync(path.join(codexExtDir, "agents", "fixture-agent.md")),
    ).toBe(true);
    expect(
      existsSync(path.join(codexExtDir, "workflows", "fixture-workflow.md")),
    ).toBe(true);
    expect(existsSync(path.join(codexExtDir, "rules", "fixture-rule.md"))).toBe(
      true,
    );
    expect(existsSync(path.join(codexExtDir, "oma-config.yaml"))).toBe(true);
    const codexManifest = JSON.parse(
      readFileSync(path.join(outDir, CODEX_PLUGIN_DIR, "plugin.json"), "utf-8"),
    );
    expect(codexManifest.extensions[OMA_EXTENSION_NAMESPACE]?.entries).toEqual([
      `./${OMA_EXTENSION_NAMESPACE}/agents`,
      `./${OMA_EXTENSION_NAMESPACE}/workflows`,
      `./${OMA_EXTENSION_NAMESPACE}/rules`,
      `./${OMA_EXTENSION_NAMESPACE}/oma-config.yaml`,
    ]);
  });

  it("rebuilds owned artifacts and removes any stale root com.firstfluke.oma/ directory", () => {
    const report = emit();
    const staleSkill = path.join(report.outDir, "skills", "stale.txt");
    const staleExtensionDir = path.join(report.outDir, OMA_EXTENSION_NAMESPACE);
    const staleExtension = path.join(staleExtensionDir, "stale.txt");
    const staleCopilot = path.join(
      report.outDir,
      COPILOT_EXTENSION_NAMESPACE,
      "stale.txt",
    );
    mkdirSync(staleExtensionDir, { recursive: true });
    writeFileSync(staleSkill, "stale");
    writeFileSync(staleExtension, "stale");
    writeFileSync(staleCopilot, "stale");
    emitAgentPlugin(FIXTURES_REPO, report.outDir);
    expect(existsSync(staleSkill)).toBe(false);
    expect(existsSync(staleExtensionDir)).toBe(false);
    expect(existsSync(staleCopilot)).toBe(false);
  });

  it("ships the Copilot namespace in the root package and the Codex copy", () => {
    const report = emit();
    const rootNs = path.join(outDir, COPILOT_EXTENSION_NAMESPACE);
    expect(report.copilot.dir).toBe(rootNs);
    expect(report.copilot.agents).toEqual(["fixture-agent.agent.md"]);
    expect(report.copilot.commands).toEqual(["fixture-workflow.md"]);
    expect(report.copilot.rules).toEqual(["fixture-rule.instructions.md"]);
    const manifest = JSON.parse(readFileSync(report.manifestPath, "utf-8"));
    expect(manifest.extensions[COPILOT_EXTENSION_NAMESPACE]).toEqual({});
    expect(manifest.extensions[OMA_EXTENSION_NAMESPACE]).toBeDefined();
    // The spec forbids component-path fields on the manifest root.
    for (const field of ["skills", "agents", "hooks", "mcpServers", "commands"])
      expect(manifest).not.toHaveProperty(field);

    const codexNs = path.join(
      outDir,
      CODEX_PLUGIN_DIR,
      COPILOT_EXTENSION_NAMESPACE,
    );
    const list = (dir: string) =>
      ["agents", "commands", "rules"].flatMap((sub) =>
        readdirSync(path.join(dir, sub)).map((file) => `${sub}/${file}`),
      );
    expect(list(codexNs)).toEqual(list(rootNs));
    for (const file of list(rootNs)) {
      expect(readFileSync(path.join(codexNs, file), "utf-8")).toBe(
        readFileSync(path.join(rootNs, file), "utf-8"),
      );
    }
    const codexManifest = JSON.parse(
      readFileSync(path.join(outDir, CODEX_PLUGIN_DIR, "plugin.json"), "utf-8"),
    );
    expect(codexManifest.extensions[COPILOT_EXTENSION_NAMESPACE]).toEqual(
      manifest.extensions[COPILOT_EXTENSION_NAMESPACE],
    );
    expect(Object.keys(codexManifest.extensions)).toEqual(
      Object.keys(manifest.extensions),
    );
  });

  it("never removes the out dir itself — sibling files survive re-emit", () => {
    // The canonical out dir is the repo root; a whole-dir rm here would
    // delete the repository.
    const report = emit();
    const sibling = path.join(report.outDir, "README.md");
    writeFileSync(sibling, "not part of the package");
    emitAgentPlugin(FIXTURES_REPO, report.outDir);
    expect(existsSync(sibling)).toBe(true);
    expect(readFileSync(sibling, "utf-8")).toBe("not part of the package");
  });
});
