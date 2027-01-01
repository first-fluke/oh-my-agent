import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { sha256Hex } from "../utils/hash.js";
import { studyTask, useStudyProject } from "./__fixtures__/study-project.js";
import type { AgentClaim, AgentRun } from "./agent-results.js";
import {
  changeSinceClaim,
  readCopy,
  restoreDelivered,
} from "./delivered-files.js";
import { runtimeStateDir } from "./project-runtime.js";

describe("a delivered file", () => {
  const app = useStudyProject();
  const patch = ".agents/results/t.patch";
  const both = "first hunk\nsecond hunk\n";
  const path = (name: string) => join(app.dir, name);
  const copy = (text: string | Buffer) =>
    join(runtimeStateDir(app.dir, "agent-runs"), "files", sha256Hex(text));
  const deliver = (...artifacts: string[]): AgentRun =>
    app.finish(app.begin(), { artifacts });
  beforeEach(() => {
    app.plan(studyTask());
    app.write(patch, both);
  });

  it("comes back byte for byte, and what was there stays as a copy", () => {
    const bytes = Buffer.from([0, 13, 10, 255, 10]);
    writeFileSync(path("lib/data.bin"), bytes);
    const run = deliver(patch, "lib/data.bin", "README.md");
    app.write(patch, "first hunk\n");
    rmSync(path("lib"), { recursive: true });
    expect(restoreDelivered(run)).toEqual([
      {
        name: patch,
        claimed: sha256Hex(both),
        found: sha256Hex("first hunk\n"),
        asClaimed: true,
        replaced: copy("first hunk\n"),
      },
      {
        name: "lib/data.bin",
        claimed: sha256Hex(bytes),
        found: null,
        asClaimed: true,
      },
      expect.objectContaining({ name: "README.md", asClaimed: true }),
    ]);
    expect(app.read(patch)).toBe(both);
    expect(readFileSync(path("lib/data.bin"))).toEqual(bytes);
    expect(readFileSync(copy("first hunk\n"), "utf8")).toBe("first hunk\n");
  });

  it("is only shown in a dry run", () => {
    const run = deliver(patch, "README.md");
    app.write(patch, "first hunk\r\nother hunk\n");
    rmSync(path("README.md"));
    expect(restoreDelivered(run, [], true)).toMatchObject([
      { name: patch, asClaimed: false },
      { name: "README.md", found: null, asClaimed: false },
    ]);
    expect(app.read(patch)).toBe("first hunk\r\nother hunk\n");
    expect(existsSync(copy("first hunk\r\nother hunk\n"))).toBe(false);
    const change = changeSinceClaim(run, [patch, "README.md"]);
    expect(change).toContain(`--- claimed/${patch}\n+++ now/${patch}\n`);
    expect(change).toContain(
      "-first hunk\n-second hunk\n+first hunk\r\n+other hunk\n",
    );
    expect(change).toContain("--- claimed/README.md\n+++ /dev/null\n");
  });

  it("comes back alone when somebody names it, and no other file does", () => {
    const run = deliver(patch, "README.md");
    app.write(patch, "changed");
    app.write("README.md", "changed");
    expect(restoreDelivered(run, ["./README.md"])).toMatchObject([
      { name: "README.md", asClaimed: true },
    ]);
    expect(app.read(patch)).toBe("changed");
    expect(() => restoreDelivered(run, ["lib/util.mjs", patch])).toThrow(
      `did not deliver lib/util.mjs, but ${patch} and README.md`,
    );
    expect(() => restoreDelivered(deliver())).toThrow(
      "did not deliver any file",
    );
  });

  describe("that several runs deliver", () => {
    const log = "CHANGELOG.md";
    const by = (
      taskId: string,
      text: string,
      claim: Partial<AgentClaim> = {},
    ): AgentRun => {
      app.write(log, text);
      return app.finish(app.begin(taskId), {
        artifacts: [log],
        verificationSkipped: "Nothing to run here",
        ...claim,
      });
    };
    beforeEach(() => {
      // Without a plan, OMA accepts a claim that has no open point.
      rmSync(path(".agents/results/plan-s1.json"));
    });

    it("stays when a later task has claimed what is there now", () => {
      const first = by("t", "one\n");
      const second = by("c", "one\ntwo\n");
      app.write(patch, "changed");
      const { sessionId, taskId, runId } = second;
      const claimedBy = { sessionId, taskId, runId };
      expect(restoreDelivered(first)).toMatchObject([
        { name: log, asClaimed: false, claimedBy },
      ]);
      expect(app.read(log)).toBe("one\ntwo\n");
      // Whoever names the file means it.
      expect(restoreDelivered(first, [log])).toMatchObject([
        { asClaimed: true, claimedBy, replaced: copy("one\ntwo\n") },
      ]);
      expect(app.read(log)).toBe("one\n");
    });

    it("stays when a later task has only named it as changed", () => {
      const first = by("t", "one\n");
      const changed = { artifacts: [], changedFiles: [log] };
      const { runId } = by("c", "one\ntwo\n", changed);
      expect(restoreDelivered(first)).toMatchObject([
        { asClaimed: false, claimedBy: { runId } },
      ]);
    });

    it("comes back when only an older claim names what is there now", () => {
      by("t", "one\n");
      const second = by("c", "one\ntwo\n");
      // Somebody checks the older version out.
      app.write(log, "one\n");
      const [file] = restoreDelivered(second);
      expect(file).toMatchObject({ asClaimed: true });
      expect(file?.claimedBy).toBeUndefined();
      expect(app.read(log)).toBe("one\ntwo\n");
    });

    it("comes back when nobody has accepted the claim for what is there now", () => {
      const first = by("t", "one\n");
      by("c", "one\ntw", { unresolved: ["the example is missing"] });
      expect(restoreDelivered(first)).toMatchObject([{ asClaimed: true }]);
      expect(app.read(log)).toBe("one\n");
    });

    it("stays when it is a report that another accepted claim needs", () => {
      const first = by("t", "one\n", { artifacts: [patch] });
      app.write(patch, "changed");
      const { runId } = by("c", "one\n", { artifacts: [patch] });
      expect(restoreDelivered(first)).toMatchObject([
        { asClaimed: false, claimedBy: { runId } },
      ]);
      expect(app.read(patch)).toBe("changed");
    });

    it("counts only the last run of a task", () => {
      const first = by("t", "one\n");
      const second = by("t", "two\n");
      expect(restoreDelivered(first)).toMatchObject([
        { asClaimed: false, claimedBy: { runId: second.runId } },
      ]);
      app.write(log, "one\n");
      const [file] = restoreDelivered(second);
      expect(file).toMatchObject({ asClaimed: true });
      expect(file?.claimedBy).toBeUndefined();
      expect(app.read(log)).toBe("two\n");
    });
  });

  it("stays as it is when OMA has no copy of the claimed content", () => {
    const large = Buffer.alloc(10 * 1024 * 1024 + 1, "a");
    writeFileSync(path("large.txt"), large);
    const run = deliver(patch, "large.txt", "README.md");
    // The copy of the README is damaged, the one of the patch is gone.
    rmSync(copy(both));
    writeFileSync(copy(app.read("README.md")), "something else");
    const names = [patch, "large.txt", "README.md"];
    for (const name of names) app.write(name, "changed");
    const problem = expect.stringContaining(
      "OMA has no copy of the claimed content",
    );
    expect(restoreDelivered(run)).toMatchObject(
      names.map((name) => ({ name, asClaimed: false, problem })),
    );
    expect(names.map(app.read)).toEqual(["changed", "changed", "changed"]);
  });

  it("is never written through a link or over a folder", () => {
    const run = deliver("docs/usage.md", patch);
    renameSync(path("docs"), path("elsewhere"));
    // A junction needs no rights on Windows. Other systems ignore the type.
    symlinkSync(path("elsewhere"), path("docs"), "junction");
    app.write("elsewhere/usage.md", "somebody else has written this");
    rmSync(path(patch));
    mkdirSync(path(patch));
    expect(restoreDelivered(run)).toMatchObject([
      { asClaimed: false, problem: `${path("docs")} is a link` },
      {
        asClaimed: false,
        problem: `${path(patch)} is not a file any more`,
      },
    ]);
    expect(app.read("elsewhere/usage.md")).toBe(
      "somebody else has written this",
    );
  });

  describe.skipIf(process.platform === "win32")("with a mode", () => {
    const mode = (file: string) => statSync(file).mode & 0o777;
    const script = () => {
      app.write("run.sh", "echo 1\n");
      chmodSync(path("run.sh"), 0o755);
    };

    it("gets it from Git when the script is gone", () => {
      script();
      app.commit();
      const run = deliver("run.sh", "README.md");
      const before = [path("run.sh"), path("README.md")].map(mode);
      rmSync(path("run.sh"));
      rmSync(path("README.md"));
      restoreDelivered(run);
      expect([path("run.sh"), path("README.md")].map(mode)).toEqual(before);
    });

    it("keeps it, and its copy is for the owner alone", () => {
      script();
      const run = deliver("run.sh");
      app.write("run.sh", "echo 2\n");
      restoreDelivered(run);
      expect(app.read("run.sh")).toBe("echo 1\n");
      expect(mode(path("run.sh"))).toBe(0o755);
      expect(mode(copy("echo 1\n"))).toBe(0o600);
      expect(mode(copy("echo 2\n"))).toBe(0o600);
    });
  });

  it("needs no copy to be claimed", () => {
    const run = app.begin();
    // A file in the place of the folder: nobody can write a copy.
    const files = join(runtimeStateDir(app.dir, "agent-runs"), "files");
    writeFileSync(files, "in the way");
    const { artifacts } = app.finish(run, { artifacts: [patch] });
    expect(artifacts).toEqual({ [patch]: sha256Hex(both) });
    expect(readCopy(app.dir, sha256Hex(both))).toBeNull();
  });
});
