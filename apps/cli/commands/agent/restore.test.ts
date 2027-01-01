import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useStudyProject } from "../../state/__fixtures__/study-project.js";
import { restoreFiles } from "./restore.js";

describe("oma agent restore", () => {
  const app = useStudyProject();
  const log = "CHANGELOG.md";
  /** What the command prints for `run`, and its exit code. */
  const restore = (runId: string, names: string[] = [], dryRun = false) => {
    const stdout = vi.mocked(console.log).mockClear();
    const stderr = vi.mocked(console.error).mockClear();
    process.exitCode = undefined;
    restoreFiles(runId, names, { root: app.dir, dryRun });
    return {
      files: JSON.parse(stdout.mock.calls.flat().join("")).files,
      said: stderr.mock.calls.flat().join("\n"),
      exitCode: process.exitCode,
    };
  };
  beforeEach(() => {
    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
  });
  afterEach(() => {
    process.exitCode = undefined;
    vi.restoreAllMocks();
  });

  it("leaves a file whose content another run has claimed, unless it is named", () => {
    const [first, second] = ["t", "c"].map((taskId) => {
      app.write(log, `changed by ${taskId}\n`);
      // Without a plan, OMA accepts a claim that has no open point.
      const verificationSkipped = "Nothing to run here";
      const claim = { artifacts: [log], verificationSkipped };
      return app.finish(app.begin(taskId), claim);
    });
    const id = first?.runId ?? "";
    const why = `as it is, because run ${second?.runId} of task c has claimed what is there now. To bring the content of this claim back all the same, name the file.`;

    const shown = restore(id, [], true);
    expect(shown).toMatchObject({
      said: `${log} would stay ${why}`,
      exitCode: undefined,
    });
    // The difference is what the reader decides by.
    expect(vi.mocked(process.stderr.write).mock.calls.join()).toContain(
      "-changed by t\n+changed by c\n",
    );
    expect(restore(id)).toMatchObject({
      files: [{ asClaimed: false, claimedBy: { taskId: "c" } }],
      said: `${log} stays ${why}`,
      exitCode: 1,
    });
    expect(app.read(log)).toBe("changed by c\n");
    expect(restore(id, [log])).toMatchObject({
      files: [{ asClaimed: true }],
      exitCode: undefined,
    });
    expect(app.read(log)).toBe("changed by t\n");
  });
});
