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
import type { AgentRun } from "./agent-results.js";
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
    it("keeps it, and its copy is for the owner alone", () => {
      app.write("run.sh", "echo 1\n");
      chmodSync(path("run.sh"), 0o755);
      const run = deliver("run.sh");
      app.write("run.sh", "echo 2\n");
      restoreDelivered(run);
      const mode = (file: string) => statSync(file).mode & 0o777;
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
