import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const terminals = vi.hoisted(() => new Set<number>());
vi.mock("node:tty", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:tty")>()),
  isatty: (fd: number) => terminals.has(fd),
}));

const prompts = vi.hoisted(() => ({
  confirm: vi.fn(async (_options: { message: string }) => false),
  isCancel: () => false,
  intro: vi.fn(),
  outro: vi.fn(),
  note: vi.fn(),
  log: { info: vi.fn(), warn: vi.fn(), error: vi.fn() },
}));
vi.mock("@clack/prompts", () => prompts);
vi.mock("picocolors", () => ({
  default: new Proxy({}, { get: () => (value: string) => value }),
}));
vi.mock("../../io/github.js", () => ({ checkStarred: () => true }));
// A git that has none of the recommended settings.
vi.mock("node:child_process", async (importOriginal) => ({
  ...(await importOriginal<typeof import("node:child_process")>()),
  execFileSync: (_command: string, args: string[]) => {
    if (args[0] === "--version") return "git version 2.54.0";
    throw new Error("not set");
  },
}));

import type { DoctorReport } from "./types.js";
import { renderDoctorReport } from "./ui.js";

/** A project with one missing skill and one missing git setting. */
const report = {
  installRoot: "/repo",
  dualInstall: {
    project: { installed: true, version: "1.0.0", mode: "project" },
    global: { installed: false },
    warnings: [],
  },
  clis: [],
  missingCLIs: [],
  mcpChecks: [],
  skillChecks: [
    { name: "oma-frontend", installed: true, hasSkillMd: true },
    { name: "oma-backend", installed: false, hasSkillMd: false },
  ],
  missingSkills: [{ name: "oma-backend", installed: false, hasSkillMd: false }],
  skillAudit: { skillCount: 1 },
  providers: {
    docs: {},
    codeIntelligence: {},
    semanticMemory: { provider: "none" },
    issues: [],
  },
  state: {
    index: { active: {}, missingActive: [] },
    sessions: [],
    hookOrder: [],
    issues: [],
  },
  hookWrappers: [],
  gitRecommended: {
    available: true,
    allOk: false,
    issueCount: 1,
    items: [
      {
        key: "rerere.enabled",
        desired: "true",
        current: null,
        ok: false,
        fixHint: "git config --global rerere.enabled true",
      },
    ],
  },
  vendorDocs: [],
  totalIssues: 2,
} as unknown as DoctorReport;

const notes = () => prompts.note.mock.calls.flat().join("\n");

describe("renderDoctorReport", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.stubEnv("CI", "");
    vi.stubEnv("OMA_YES", "");
    vi.spyOn(console, "clear").mockImplementation(() => {});
    terminals.clear();
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
  });

  // It stopped at "Enable git rerere?" with exit code 13.
  it.each([
    ["no terminal", []],
    ["a terminal only for its input", [0]],
    ["a terminal only for its output", [1]],
  ])("asks nothing and reports every finding with %s", async (_name, fds) => {
    for (const fd of fds) terminals.add(fd);

    await renderDoctorReport(report);

    expect(prompts.confirm).not.toHaveBeenCalled();
    expect(notes()).toContain("rerere.enabled (unset, want true)");
    expect(notes()).toContain("git config --global rerere.enabled true");
    expect(notes()).toContain("Found 1 missing/incomplete skill(s)");
    expect(notes()).toContain("Fix: oma update --with-new-skills");
    // The end of the report, which leaves the exit code alone.
    expect(prompts.outro).toHaveBeenCalledWith(
      expect.stringContaining("Found 2 issue(s)"),
    );
  });

  it("names the installer when no skill is installed", async () => {
    await renderDoctorReport({ ...report, skillChecks: [] });
    expect(notes()).toContain("Fix: oma install");
  });

  it("names a link that Git wrote as text", async () => {
    await renderDoctorReport({
      ...report,
      linkTexts: [
        {
          path: ".claude/skills",
          target: ".agents/skills",
          readers: ["claude"],
          filled: true,
        },
      ],
    });
    expect(prompts.log.warn).toHaveBeenCalledWith(
      expect.stringContaining(
        "Git wrote .claude/skills as a text file instead of a link, so claude does not see",
      ),
    );
  });

  it("tells about the reports of a Codex session, as a hint only", async () => {
    const message =
      "Codex keeps .agents/results read-only: https://example.com";

    await renderDoctorReport({
      ...report,
      codexReports: { message, url: "https://example.com" },
    });

    expect(notes()).toContain(message);
    expect(prompts.outro).toHaveBeenCalledWith(
      expect.stringContaining("Found 2 issue(s)"),
    );
  });

  it("names role files of hosts that vendors does not list, as a hint only", async () => {
    await renderDoctorReport({
      ...report,
      unlistedRoleFiles: [
        { host: "claude", folder: ".claude", files: 30 },
        { host: "codex", folder: ".codex", files: 30 },
      ],
    });

    expect(notes()).toContain(
      ".claude and .codex have role files from an older OMA, but claude and codex are not in `vendors` (.agents/oma-config.yaml), so they were not updated.",
    );
    // A hint, not a problem: the count at the end stays as it was.
    expect(prompts.outro).toHaveBeenCalledWith(
      expect.stringContaining("Found 2 issue(s)"),
    );
  });

  it("shows the compiler of each language, or why there is none", async () => {
    await renderDoctorReport({
      ...report,
      providers: {
        ...report.providers,
        codeIntelligence: {
          provider: "oma-code",
          languages: [
            {
              language: "python",
              engine: "ty",
              version: "0.0.40",
              ready: true,
            },
            {
              language: "dart",
              engine: "dart",
              ready: false,
              message: "no SDK",
            },
          ],
        },
      },
    } as unknown as DoctorReport);

    expect(notes()).toContain(
      "Code intelligence: oma-code\n  python: ty 0.0.40\n  dart: dart is not ready: no SDK\n",
    );
  });

  it("reports Serena's binary and MCP entry without a daemon probe", async () => {
    await renderDoctorReport({
      ...report,
      providers: {
        ...report.providers,
        codeIntelligence: {
          provider: "serena",
          experimental: false,
          binaryAvailable: true,
          mcpConfigured: true,
          fallback: "native search/read",
        },
      },
    } as DoctorReport);

    expect(notes()).toContain(
      "Code intelligence: serena\n  Binary on PATH, MCP configured\n",
    );
  });

  it("offers both repairs to a person at a terminal", async () => {
    terminals.add(0).add(1);

    await renderDoctorReport(report);

    expect(prompts.confirm.mock.calls.map(([{ message }]) => message)).toEqual([
      "Found 1 missing/incomplete skill(s). Install them?",
      expect.stringContaining("Enable git rerere?"),
      expect.stringContaining("Set git init.defaultBranch to main?"),
    ]);
    expect(prompts.outro).toHaveBeenCalledOnce();
  });
});
