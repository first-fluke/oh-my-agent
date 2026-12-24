/**
 * T10 - resolve.test.ts
 *
 * Tests for the resolveRefs function in resolve.ts.
 * External I/O is mocked: child_process.
 *
 * Design: docs/plans/designs/008-oma-docs.md section Resolver
 */

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// ---------------------------------------------------------------------------
// Mock child_process (git ls-files)
// ---------------------------------------------------------------------------

const mockExecSync = vi.hoisted(() => vi.fn());

vi.mock("node:child_process", async (importOriginal) => {
  const original = await importOriginal<typeof import("node:child_process")>();
  return {
    ...original,
    execSync: mockExecSync,
    execFileSync: (file: string, args: string[]) =>
      mockExecSync([file, ...args].join(" ")),
  };
});

import type { DocRefsIndex } from "../../types/docs.js";
import { resolveRefs } from "./resolve.js";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function makeIndex(
  docPath: string,
  refs: DocRefsIndex["docs"][0]["refs"],
): DocRefsIndex {
  return {
    schemaVersion: 1,
    generator: "oma-docs/0.1.0",
    docs: [{ path: docPath, refs }],
  };
}

function makeTmpDir(): string {
  return fs.mkdtempSync(path.join(os.tmpdir(), "oma-docs-test-"));
}

function cleanupDir(dir: string): void {
  fs.rmSync(dir, { recursive: true, force: true });
}

// ---------------------------------------------------------------------------
// File resolution
// ---------------------------------------------------------------------------

describe("resolveRefs - file: doc-relative then repo-root fallback", () => {
  let tmp: string;

  beforeEach(() => {
    tmp = makeTmpDir();
    // Default: no which calls
    mockExecSync.mockImplementation((cmd: string) => {
      if (cmd.includes("git ls-files")) return Buffer.from("");
      if (cmd.includes("grep")) throw new Error("no match");
      return Buffer.from("");
    });
  });

  afterEach(() => {
    vi.clearAllMocks();
    cleanupDir(tmp);
  });

  it("resolves doc-relative path when file exists", async () => {
    // Create doc at tmp/docs/guide.md and target at tmp/docs/src/auth.ts
    const docsDir = path.join(tmp, "docs");
    const srcDir = path.join(tmp, "docs", "src");
    fs.mkdirSync(srcDir, { recursive: true });
    fs.writeFileSync(path.join(srcDir, "auth.ts"), "");
    fs.writeFileSync(path.join(docsDir, "guide.md"), "");

    const index = makeIndex("docs/guide.md", [
      { kind: "file", target: "src/auth.ts", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
    expect(report.scannedDocs).toBe(1);
    expect(report.totalRefs).toBe(1);
  });

  it("falls back to repo-root when doc-relative fails but repo-root exists", async () => {
    // File at repo root: tmp/src/auth.ts
    const srcDir = path.join(tmp, "src");
    fs.mkdirSync(srcDir, { recursive: true });
    fs.writeFileSync(path.join(srcDir, "auth.ts"), "");
    // Doc lives at tmp/docs/guide.md (no docs/src/ directory)
    fs.mkdirSync(path.join(tmp, "docs"), { recursive: true });
    fs.writeFileSync(path.join(tmp, "docs", "guide.md"), "");

    const index = makeIndex("docs/guide.md", [
      { kind: "file", target: "src/auth.ts", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("reports broken when both doc-relative and repo-root paths fail", async () => {
    fs.mkdirSync(path.join(tmp, "docs"), { recursive: true });
    fs.writeFileSync(path.join(tmp, "docs", "guide.md"), "");

    const index = makeIndex("docs/guide.md", [
      { kind: "file", target: "src/nonexistent.ts", line: 5 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(1);
    expect(report.broken[0]?.kind).toBe("file");
    expect(report.broken[0]?.reason).toMatch(/file_missing/);
    // Both attempted paths should appear in the reason
    expect(report.broken[0]?.reason).toMatch(/tried:/);
  });

  it("broken reason contains both attempted paths", async () => {
    fs.mkdirSync(path.join(tmp, "docs"), { recursive: true });

    const index = makeIndex("docs/guide.md", [
      { kind: "file", target: "missing/file.ts", line: 3 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken[0]?.reason).toMatch(/docs[/\\]missing[/\\]file\.ts/);
    expect(report.broken[0]?.reason).toMatch(/missing[/\\]file\.ts/);
  });
});

// ---------------------------------------------------------------------------
// File resolution - issue #533 (anchors, routes, extensionless, ancestors)
// ---------------------------------------------------------------------------

describe("resolveRefs - file: anchor, route, and ancestor resolution", () => {
  let tmp: string;

  beforeEach(() => {
    tmp = makeTmpDir();
    mockExecSync.mockImplementation((cmd: string) => {
      if (cmd.includes("git ls-files")) return Buffer.from("");
      if (cmd.includes("grep")) throw new Error("no match");
      return Buffer.from("");
    });
  });

  afterEach(() => {
    vi.clearAllMocks();
    cleanupDir(tmp);
  });

  it("strips anchor fragments before resolving", async () => {
    const subDir = path.join(tmp, "sub");
    fs.mkdirSync(subDir, { recursive: true });
    fs.writeFileSync(path.join(subDir, "commands.md"), "");

    const index = makeIndex("README.md", [
      { kind: "file", target: "sub/commands.md#doctor", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("resolves Docusaurus /docs/ routes to web/docs/**.md", async () => {
    const routeDir = path.join(tmp, "web", "docs", "core-concepts");
    fs.mkdirSync(routeDir, { recursive: true });
    fs.writeFileSync(path.join(routeDir, "agents.md"), "");

    const index = makeIndex("web/docs/guide/intro.md", [
      { kind: "file", target: "/docs/core-concepts/agents", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("resolves /docs/ routes to web/docs/**/index.md", async () => {
    const routeDir = path.join(tmp, "web", "docs", "core-concepts", "agents");
    fs.mkdirSync(routeDir, { recursive: true });
    fs.writeFileSync(path.join(routeDir, "index.md"), "");

    const index = makeIndex("README.md", [
      { kind: "file", target: "/docs/core-concepts/agents", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("missing route is broken with a route-specific reason", async () => {
    const index = makeIndex("README.md", [
      { kind: "file", target: "/docs/gone/page", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(1);
    expect(report.broken[0]?.reason).toMatch(/file_missing/);
    expect(report.broken[0]?.reason).toMatch(/route/);
  });

  it("resolves extensionless relative doc links via .md expansion", async () => {
    const guideDir = path.join(tmp, "guide");
    fs.mkdirSync(guideDir, { recursive: true });
    fs.writeFileSync(path.join(guideDir, "intro.md"), "");

    const index = makeIndex("README.md", [
      { kind: "file", target: "guide/intro", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("resolves multi-segment refs via repo-wide suffix match on tracked files", async () => {
    mockExecSync.mockImplementation((cmd: string) => {
      if (cmd.includes("git ls-files")) {
        return ".agents/skills/oma-a/resources/checklist.md\n";
      }
      throw new Error("no match");
    });

    // Nothing on disk in tmp — only the tracked-file index matches.
    const index = makeIndex("web/docs/agents.md", [
      { kind: "file", target: "resources/checklist.md", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("does NOT suffix-match bare filenames (too loose to verify)", async () => {
    mockExecSync.mockImplementation((cmd: string) => {
      if (cmd.includes("git ls-files")) {
        return ".agents/skills/oma-a/resources/checklist.md\n";
      }
      throw new Error("no match");
    });

    const index = makeIndex("web/docs/agents.md", [
      { kind: "file", target: "checklist.md", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(1);
  });

  it("resolves skill-root-relative refs via ancestor directory walk", async () => {
    // Doc at skills/oma-x/resources/protocol.md references
    // `resources/checklist.md` relative to the skill root, not the doc dir.
    const resourcesDir = path.join(tmp, "skills", "oma-x", "resources");
    fs.mkdirSync(resourcesDir, { recursive: true });
    fs.writeFileSync(path.join(resourcesDir, "protocol.md"), "");
    fs.writeFileSync(path.join(resourcesDir, "checklist.md"), "");

    const index = makeIndex("skills/oma-x/resources/protocol.md", [
      { kind: "file", target: "resources/checklist.md", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });
});

// ---------------------------------------------------------------------------
// File resolution - case sensitivity
// ---------------------------------------------------------------------------

describe("resolveRefs - file: case-sensitive matching", () => {
  let tmp: string;

  beforeEach(() => {
    tmp = makeTmpDir();
    mockExecSync.mockImplementation((cmd: string) => {
      if (cmd.includes("git ls-files")) return Buffer.from("");
      if (cmd.includes("grep")) throw new Error("no match");
      return Buffer.from("");
    });
  });

  afterEach(() => {
    vi.clearAllMocks();
    cleanupDir(tmp);
  });

  it("enforces case-sensitive matching via fs.readdir", async () => {
    // Create the file as lowercase
    const srcDir = path.join(tmp, "src");
    fs.mkdirSync(srcDir, { recursive: true });
    fs.writeFileSync(path.join(srcDir, "foo.ts"), "");

    // Reference uses uppercase — should be broken (case-sensitive enforcement)
    const index = makeIndex("README.md", [
      { kind: "file", target: "src/Foo.ts", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    // On case-insensitive FS (macOS) this is the key test:
    // the resolver uses fs.readdir to check actual directory entries.
    // "Foo.ts" is NOT in the readdir entries (only "foo.ts" is).
    expect(report.broken).toHaveLength(1);
  });
});

// ---------------------------------------------------------------------------
// Script resolution
// ---------------------------------------------------------------------------

describe("resolveRefs - script: package.json lookup", () => {
  let tmp: string;

  beforeEach(() => {
    tmp = makeTmpDir();
    mockExecSync.mockImplementation((cmd: string) => {
      if (cmd.includes("git ls-files")) return Buffer.from("");
      if (cmd.includes("grep")) throw new Error("no match");
      return Buffer.from("");
    });
  });

  afterEach(() => {
    vi.clearAllMocks();
    cleanupDir(tmp);
  });

  it("script present in nearest package.json is ok", async () => {
    const pkg = { scripts: { test: "vitest run", lint: "biome check ." } };
    fs.writeFileSync(path.join(tmp, "package.json"), JSON.stringify(pkg));

    const index = makeIndex("README.md", [
      { kind: "script", target: "test", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("script absent from package.json is broken", async () => {
    const pkg = { scripts: { build: "bun build" } };
    fs.writeFileSync(path.join(tmp, "package.json"), JSON.stringify(pkg));

    const index = makeIndex("README.md", [
      { kind: "script", target: "missing-script", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(1);
    expect(report.broken[0]?.reason).toMatch(/script_not_in_package_json/);
  });

  it("no package.json found while walking up is broken", async () => {
    // No package.json created in tmp - use a subdirectory as docPath root
    const subDir = path.join(tmp, "deep", "docs");
    fs.mkdirSync(subDir, { recursive: true });

    // Resolve from a path that resolveRefs places outside the tmp repoRoot
    // by pointing docPath within tmp but with no package.json present
    const index = makeIndex("docs/guide.md", [
      { kind: "script", target: "test", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(1);
    expect(report.broken[0]?.reason).toMatch(/package_json_not_found/);
  });

  it("script in workspace root is ok when nearest package.json lacks it", async () => {
    const rootPkg = {
      scripts: { test: "vitest run", lint: "biome check ." },
      workspaces: ["web"],
    };
    fs.writeFileSync(path.join(tmp, "package.json"), JSON.stringify(rootPkg));
    const webDir = path.join(tmp, "web");
    fs.mkdirSync(webDir, { recursive: true });
    const webPkg = { scripts: { dev: "docusaurus start" } };
    fs.writeFileSync(path.join(webDir, "package.json"), JSON.stringify(webPkg));
    fs.mkdirSync(path.join(webDir, "docs"), { recursive: true });

    const index = makeIndex("web/docs/guide.md", [
      { kind: "script", target: "test", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(0);
  });

  it("script absent from all ancestor package.json files is broken with full chain", async () => {
    fs.writeFileSync(
      path.join(tmp, "package.json"),
      JSON.stringify({ scripts: { build: "bun build" } }),
    );
    const webDir = path.join(tmp, "web");
    fs.mkdirSync(path.join(webDir, "docs"), { recursive: true });
    fs.writeFileSync(
      path.join(webDir, "package.json"),
      JSON.stringify({ scripts: { dev: "docusaurus start" } }),
    );

    const index = makeIndex("web/docs/guide.md", [
      { kind: "script", target: "missing-script", line: 1 },
    ]);

    const report = await resolveRefs(index, tmp);
    expect(report.broken).toHaveLength(1);
    expect(report.broken[0]?.reason).toMatch(/script_not_in_package_json/);
    expect(report.broken[0]?.reason).toContain("web/package.json");
    expect(report.broken[0]?.reason).toContain("package.json");
  });
});

// ---------------------------------------------------------------------------
// DriftReport totals
// ---------------------------------------------------------------------------

describe("resolveRefs - DriftReport totals", () => {
  beforeEach(() => {
    mockExecSync.mockImplementation(() => Buffer.from(""));
  });

  afterEach(() => {
    vi.clearAllMocks();
  });

  it("scannedDocs equals the number of docs in the index", async () => {
    const index: DocRefsIndex = {
      schemaVersion: 1,
      generator: "oma-docs/0.1.0",
      docs: [
        { path: "doc1.md", refs: [] },
        { path: "doc2.md", refs: [] },
        { path: "doc3.md", refs: [] },
      ],
    };

    const report = await resolveRefs(index, "/tmp");
    expect(report.scannedDocs).toBe(3);
  });

  it("totalRefs counts every ref except URLs, which lychee checks", async () => {
    const index: DocRefsIndex = {
      schemaVersion: 1,
      generator: "oma-docs/0.1.0",
      docs: [
        {
          path: "doc1.md",
          refs: [
            { kind: "script", target: "test", line: 1 },
            { kind: "url", target: "https://example.com", line: 2 },
          ],
        },
        {
          path: "doc2.md",
          refs: [{ kind: "file", target: "missing.ts", line: 5 }],
        },
      ],
    };

    const report = await resolveRefs(index, "/tmp");
    expect(report.totalRefs).toBe(2);
  });

  it("empty index produces zeroed totals", async () => {
    const index: DocRefsIndex = {
      schemaVersion: 1,
      generator: "oma-docs/0.1.0",
      docs: [],
    };

    const report = await resolveRefs(index, "/tmp");
    expect(report.scannedDocs).toBe(0);
    expect(report.totalRefs).toBe(0);
    expect(report.broken).toHaveLength(0);
    expect(report.skipped).toHaveLength(0);
  });

  it("doc with no refs contributes 0 to totalRefs but 1 to scannedDocs", async () => {
    const index = makeIndex("empty.md", []);

    const report = await resolveRefs(index, "/tmp");
    expect(report.scannedDocs).toBe(1);
    expect(report.totalRefs).toBe(0);
  });
});
