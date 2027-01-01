/**
 * Tests for docs/command.ts (CLI glue)
 *
 * Regression: `oma docs verify --report-file <path>` must write the full
 * markdown report file regardless of stdout format. The file write used to
 * live inside the markdown-only branch, so `--json --report-file` silently
 * skipped the file.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// ---------------------------------------------------------------------------
// Mock sibling modules (must be hoisted before the import under test)
// ---------------------------------------------------------------------------

const fsMock = vi.hoisted(() => ({
  existsSync: vi.fn(() => false),
  statSync: vi.fn(),
  readFileSync: vi.fn(),
  mkdirSync: vi.fn(),
  writeFileSync: vi.fn(),
}));

const extractMock = vi.hoisted(() => ({
  extractDocRefs: vi.fn(async () => ({
    schemaVersion: 1,
    generator: "test",
    docs: [{ path: "a.md", refs: [] }],
  })),
  writeDocRefsIndex: vi.fn(),
}));

const resolveMock = vi.hoisted(() => ({
  resolveRefs: vi.fn(async () => ({
    scannedDocs: 0,
    totalRefs: 0,
    skippedCount: 0,
    broken: [],
  })),
}));

const reporterMock = vi.hoisted(() => ({
  renderJson: vi.fn(() => '{"broken":[]}'),
  renderMarkdown: vi.fn(() => "# Drift Report\n"),
}));

const urlCheckMock = vi.hoisted(() => ({
  countUrlRefs: vi.fn(() => 0),
  hasLychee: vi.fn(() => false),
  readCheckUrlsConfig: vi.fn(() => false),
  readDocsExcludeConfig: vi.fn(() => [] as string[]),
  runLycheeSync: vi.fn(),
  spawnLycheeBackground: vi.fn(),
  urlReportPath: vi.fn(() => "/fake/url-drift.json"),
}));

const syncMock = vi.hoisted(() => ({
  proposeSyncPatches: vi.fn(async () => []),
}));

vi.mock("node:fs", () => ({ default: fsMock, ...fsMock }));
vi.mock("../../io/doc-refs/extract.js", () => extractMock);
vi.mock("../../io/doc-refs/resolve.js", () => resolveMock);
vi.mock("./reporter.js", () => reporterMock);
vi.mock("./command/url-check.js", () => urlCheckMock);
vi.mock("./sync-propose.js", () => syncMock);
vi.mock("./i18n-drift.js", () => ({
  detectI18nDrift: vi.fn(() => []),
  isSeverity: (value: string) => value === "MEDIUM",
  summarizeDrift: vi.fn(),
}));
vi.mock("./lint-i18n.js", () => ({
  lintI18nStyle: vi.fn(() => []),
  summarizeStyleIssues: vi.fn(),
}));

import { Command } from "commander";
import { registerDocsCommands } from "./command.js";
import { detectI18nDrift } from "./i18n-drift.js";

function buildProgram(): Command {
  const program = new Command();
  program.exitOverride();
  registerDocsCommands(program);
  return program;
}

async function runVerify(...flags: string[]): Promise<void> {
  await buildProgram().parseAsync(["node", "oma", "docs", "verify", ...flags]);
}

describe("oma docs verify --report-file", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.spyOn(console, "log").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.restoreAllMocks();
    process.exitCode = undefined;
  });

  it("writes the markdown report file in markdown mode", async () => {
    await runVerify("--no-urls", "--report-file", "./drift.md");

    expect(reporterMock.renderMarkdown).toHaveBeenCalled();
    expect(fsMock.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining("drift.md"),
      "# Drift Report\n",
      "utf-8",
    );
  });

  it("writes the markdown report file alongside --json output (regression)", async () => {
    await runVerify("--json", "--no-urls", "--report-file", "./drift.md");

    expect(reporterMock.renderJson).toHaveBeenCalled();
    expect(fsMock.writeFileSync).toHaveBeenCalledWith(
      expect.stringContaining("drift.md"),
      "# Drift Report\n",
      "utf-8",
    );
  });

  it("does not write a report file when --report-file is absent", async () => {
    await runVerify("--json", "--no-urls");

    expect(fsMock.writeFileSync).not.toHaveBeenCalled();
  });
});

describe("oma docs with nothing to look at", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.restoreAllMocks();
    process.exitCode = undefined;
  });

  it("fails verify for a path that matches no doc and keeps the old index", async () => {
    extractMock.extractDocRefs.mockResolvedValueOnce({
      schemaVersion: 1,
      generator: "test",
      docs: [],
    });
    await runVerify("nope.md", "--no-urls");

    expect(process.exitCode).toBe(1);
    expect(console.error).toHaveBeenCalledWith(
      expect.stringContaining("Nothing checked: no Markdown file matches nope"),
    );
    expect(console.log).not.toHaveBeenCalled();
    expect(extractMock.writeDocRefsIndex).not.toHaveBeenCalled();
  });

  it("reports the reason on stdout with --json", async () => {
    vi.mocked(detectI18nDrift).mockImplementationOnce(() => {
      throw new Error("Nothing compared.");
    });
    await buildProgram().parseAsync(["node", "oma", "docs", "i18n", "--json"]);

    expect(process.exitCode).toBe(1);
    expect(console.log).toHaveBeenCalledWith(
      JSON.stringify({ error: "Nothing compared." }, null, 2),
    );
  });

  it("rejects an unknown severity instead of finding no drift", async () => {
    const argv = ["node", "oma", "docs", "i18n", "--min-severity", "hihg"];
    await buildProgram().parseAsync(argv);

    expect(process.exitCode).toBe(1);
    expect(detectI18nDrift).not.toHaveBeenCalled();
  });
});

describe("oma docs sync", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.spyOn(console, "log").mockImplementation(() => {});
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  // Regression: `docs verify <file>` writes an index of only that file, and
  // sync reused any index younger than five minutes.
  it("ignores a fresh index on disk that covers only one doc", async () => {
    fsMock.existsSync.mockReturnValue(true);
    fsMock.statSync.mockReturnValue({ mtimeMs: Date.now() });
    fsMock.readFileSync.mockReturnValue(
      JSON.stringify({ docs: [{ path: "only.md", refs: [] }] }),
    );
    const fullIndex = {
      schemaVersion: 1,
      generator: "test",
      docs: [
        { path: "only.md", refs: [] },
        { path: "other.md", refs: [] },
      ],
    };
    extractMock.extractDocRefs.mockResolvedValueOnce(fullIndex as never);

    await buildProgram().parseAsync(["node", "oma", "docs", "sync", "--json"]);

    expect(syncMock.proposeSyncPatches).toHaveBeenCalledWith(
      expect.objectContaining({ index: fullIndex }),
    );
    expect(extractMock.writeDocRefsIndex).toHaveBeenCalledWith(
      fullIndex,
      expect.any(String),
    );
  });
});
