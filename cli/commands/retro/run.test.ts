import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const prompts = vi.hoisted(() => ({
  intro: vi.fn(),
  outro: vi.fn(),
  note: vi.fn(),
  spinner: vi.fn(() => ({ start: vi.fn(), message: vi.fn(), stop: vi.fn() })),
}));
vi.mock("@clack/prompts", () => prompts);

const metrics = vi.hoisted(() => ({ commits: 0 }));
vi.mock("./internal/git.js", () => ({
  fetchOrigin: vi.fn(),
  getGitUserName: vi.fn(() => "dev"),
}));
vi.mock("./internal/analysis.js", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./internal/analysis.js")>()),
  analyze: vi.fn(() => ({
    snapshot: { window: "7d", metrics: { ...metrics } },
    sessions: [],
    hourly: [],
  })),
}));
vi.mock("./internal/harness-signals.js", () => ({
  collectHarnessSignals: vi.fn(() => []),
}));
vi.mock("./internal/persistence.js", () => ({
  saveSnapshot: vi.fn(() => "snapshot.json"),
  loadPreviousSnapshot: vi.fn(() => null),
}));

import { retro } from "./run.js";

describe("retro --json", () => {
  let log: ReturnType<typeof vi.spyOn>;
  let clear: ReturnType<typeof vi.spyOn>;

  beforeEach(() => {
    log = vi.spyOn(console, "log").mockImplementation(() => {});
    clear = vi.spyOn(console, "clear").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.clearAllMocks();
    vi.restoreAllMocks();
  });

  /** How often retro touched each console and prompt surface. */
  function outputCallCounts(): Record<string, number> {
    return {
      clear: clear.mock.calls.length,
      intro: prompts.intro.mock.calls.length,
      spinner: prompts.spinner.mock.calls.length,
      note: prompts.note.mock.calls.length,
      outro: prompts.outro.mock.calls.length,
      log: log.mock.calls.length,
    };
  }
  const ONLY_ONE_LOG = {
    clear: 0,
    intro: 0,
    spinner: 0,
    note: 0,
    outro: 0,
    log: 1,
  };

  function firstLoggedJson(): unknown {
    return JSON.parse(log.mock.calls[0]?.[0] as string);
  }

  it("prints a single JSON document even when the window has no commits", async () => {
    metrics.commits = 0;
    await retro("7d", { json: true });
    expect(outputCallCounts()).toEqual(ONLY_ONE_LOG);
    expect(firstLoggedJson()).toMatchObject({
      metrics: { commits: 0 },
      harnessSignals: [],
    });
  });

  it("prints a single JSON document in compare mode", async () => {
    metrics.commits = 3;
    await retro("7d", { json: true, compare: true });
    expect(outputCallCounts()).toEqual(ONLY_ONE_LOG);
    expect(firstLoggedJson()).toMatchObject({
      current: { metrics: { commits: 3 } },
      previous: { metrics: { commits: 3 } },
    });
  });

  it.each([true, false])(
    "throws an invalid window before any output (json: %s)",
    async (json) => {
      await expect(retro("not-a-window", { json })).rejects.toThrow(
        "Invalid window: not-a-window.",
      );
      expect(outputCallCounts()).toEqual({ ...ONLY_ONE_LOG, log: 0 });
    },
  );
});
