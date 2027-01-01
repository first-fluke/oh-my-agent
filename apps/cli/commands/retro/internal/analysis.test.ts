import { afterEach, describe, expect, it, vi } from "vitest";
import { analyze, detectSessions, isTestFile } from "./analysis.js";
import { getCommits, isPartialClone, type RetroCommit } from "./git.js";

vi.mock("./git.js", () => ({
  getCommits: vi.fn(() => []),
  getDefaultBranch: vi.fn(() => "origin/main"),
  getShippingStreak: vi.fn(() => 4),
  isPartialClone: vi.fn(() => false),
}));

const WINDOW = { since: "7 days ago", label: "7d", days: 7 };
const START = 1_710_000_000;
const commit = (
  minutes: number,
  subject: string,
  files: Array<[string, number, number]>,
  author = "Grace",
): RetroCommit => ({
  author,
  timestamp: START + minutes * 60,
  subject,
  aiAssisted: false,
  files: files.map(([file, insertions, deletions]) => ({
    file,
    binary: insertions < 0,
    insertions: Math.max(insertions, 0),
    deletions,
  })),
});

afterEach(() => vi.clearAllMocks());

describe("retro/analysis.ts", () => {
  it("builds the snapshot from the window's commits", () => {
    vi.mocked(getCommits).mockReturnValue([
      commit(0, "feat(auth): add login", [
        ["src/auth.ts", 10, 2],
        ["src/auth.test.ts", 5, 0],
      ]),
      {
        ...commit(10, "fix: patch", [["src/auth.ts", 5, 0]]),
        aiAssisted: true,
      },
      commit(200, "misc update", [["docs/logo.png", -1, 0]], "Ada"),
    ]);

    const { snapshot, sessions, hourly } = analyze("/repo", WINDOW);

    expect(snapshot).toMatchObject({
      window: "7d",
      metrics: {
        commits: 3,
        contributors: 2,
        insertions: 20,
        deletions: 2,
        netLoc: 18,
        testLoc: 5,
        testRatio: 25,
        sessions: 2,
        focusScore: 100,
        focusArea: "src",
        streakDays: 4,
        aiAssistedCommits: 1,
      },
      authors: {
        Grace: { commits: 2, insertions: 20, topArea: "src" },
        Ada: { commits: 1, insertions: 0, topArea: "-" },
      },
      commitTypes: { feat: 1, fix: 1, other: 1 },
    });
    expect(snapshot.hotspots).toEqual([
      { file: "src/auth.ts", count: 2 },
      { file: "src/auth.test.ts", count: 1 },
      { file: "docs/logo.png", count: 1 },
    ]);
    expect(sessions.map((session) => session.commits)).toEqual([2, 1]);
    expect(hourly).toHaveLength(24);
    expect(hourly.reduce((sum, count) => sum + count, 0)).toBe(3);
  });

  it("reports no line counts in a partial clone", () => {
    vi.mocked(isPartialClone).mockReturnValueOnce(true);
    vi.mocked(getCommits).mockReturnValue([
      commit(0, "feat: x", [["src/auth.ts", 0, 0]]),
    ]);

    const { snapshot } = analyze("/repo", WINDOW);

    expect(getCommits).toHaveBeenCalledWith(
      "/repo",
      WINDOW,
      "origin/main",
      false,
    );
    expect(snapshot.metrics).toMatchObject({
      commits: 1,
      insertions: null,
      netLoc: null,
      testRatio: null,
      locPerSessionHour: null,
      focusArea: "src",
    });
    expect(snapshot.authors.Grace).toMatchObject({
      commits: 1,
      insertions: null,
      topArea: "src",
    });
  });

  it("reports zeros for a window without commits", () => {
    vi.mocked(getCommits).mockReturnValue([]);
    const { snapshot } = analyze("/repo", WINDOW);
    expect(snapshot.metrics).toMatchObject({
      commits: 0,
      testRatio: 0,
      avgSessionMinutes: 0,
      locPerSessionHour: 0,
      peakHour: 0,
      focusScore: 0,
      focusArea: "-",
    });
  });

  it("splits sessions after a gap of more than 45 minutes", () => {
    const at = (minutes: number) => commit(minutes, "feat: x", []);
    expect(detectSessions([at(120), at(0), at(45), at(60)])).toEqual([
      { commits: 3, durationMinutes: 60, type: "deep" },
      { commits: 1, durationMinutes: 1, type: "micro" },
    ]);
  });

  it("detects test files", () => {
    expect(isTestFile("src/auth.test.ts")).toBe(true);
    expect(isTestFile("src/auth.ts")).toBe(false);
  });
});
