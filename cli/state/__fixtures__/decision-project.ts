import type { ExecFileSyncOptions, SpawnSyncOptions } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import * as git from "../../io/git.js";
import * as results from "../agent-results.js";
import { contentNow } from "../file-claims.js";
import * as trees from "../tree-snapshot.js";
import { BUGGY, FIXED, useStudyProject } from "./study-project.js";

// Process ownership and cleanup have their own execution-lifecycle tests.
vi.mock("../../io/owned-process.js", async () =>
  (await import("../../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../../io/subagent-process.js", async () =>
  (
    await import("../../test/agent-execution-fixture.js")
  ).subagentProcessFixture(),
);

const fixture = vi.hoisted(() => ({ plain: false, passing: false }));

function noop(command: string, args: string[]) {
  return (
    command === process.execPath &&
    args.length === 2 &&
    args[0] === "-e" &&
    args[1] === "0"
  );
}

vi.mock("node:child_process", async (original) => {
  const child = await original<typeof import("node:child_process")>();
  return {
    ...child,
    execFileSync(
      command: string,
      args: string[],
      options: ExecFileSyncOptions,
    ) {
      // Let workspaceFingerprint walk the folder for tasks without inputs.
      if (fixture.plain && command === "git" && args[1] === "--show-toplevel")
        throw new Error("Outside Git");
      return child.execFileSync(command, args, options);
    },
    spawnSync(command: string, args: string[], options: SpawnSyncOptions) {
      if (noop(command, args)) return { status: 0 };
      // Only the given, passing run. Edits, failures and rechecks run the
      // study's actual programs, as do all checks with side effects.
      if (
        fixture.passing &&
        command === process.execPath &&
        args.length === 1 &&
        (args[0] === "tests/repro.test.mjs" ||
          args[0] === "tests/limit.test.mjs")
      )
        return { status: 0 };
      return child.spawnSync(command, args, options);
    },
  };
});

/** Keep the study's files and run records. Git-specific cases opt in. */
export function useDecisionProject({ repository = false, inner = "" } = {}) {
  beforeEach(() => {
    fixture.plain = !repository;
    if (repository) return;
    // useGitProject writes its local config immediately after init.
    vi.spyOn(git, "git").mockImplementation((root, [command]) => {
      if (command === "init") mkdirSync(join(root, ".git"));
      else if (command !== "add" && command !== "commit")
        throw new Error(`Unexpected git ${command}`);
      return "";
    });
    vi.spyOn(git, "runGit").mockReturnValue({
      ok: false,
      stdout: "",
      message: "Outside Git",
    });
    // Use OMA's folder walk, but compare bytes as Git would. Restoring the
    // same content must restore the snapshot even if the mtime changed.
    const take = trees.takeSnapshot;
    vi.spyOn(trees, "takeSnapshot").mockImplementation((root) => {
      const snapshot = take(root);
      for (const name of Object.keys(snapshot.files))
        snapshot.files[name] = contentNow(root, name) ?? null;
      return snapshot;
    });
    const run = results.runCheck;
    vi.spyOn(results, "runCheck").mockImplementation(
      (root, context, execution) => {
        const { command, args } = context.prepared;
        return noop(command, args)
          ? Promise.resolve(0)
          : run(root, context, execution);
      },
    );
  });
  const app = useStudyProject(inner);
  afterEach(() => {
    fixture.plain = false;
    vi.restoreAllMocks();
  });

  const verified = (taskId?: string) => {
    if (!app.read("lib/limit.mjs").includes(FIXED))
      app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin(taskId);
    fixture.passing = !repository;
    try {
      results.verifyRequiredChecks(app.dir, run.runId);
    } finally {
      fixture.passing = false;
    }
    return run;
  };
  const accepted = (taskId?: string, artifacts: string[] = []) => {
    const run = verified(taskId);
    const finished = app.finish(run, { artifacts });
    if (finished.status !== "completed") throw new Error("Not accepted");
    return finished;
  };
  return { app, verified, accepted };
}
