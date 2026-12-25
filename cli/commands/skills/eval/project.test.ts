import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { loadTaskFixtures } from "./fixtures.js";
import {
  checkProject,
  NEUTRAL_GIT,
  prepareProject,
  projectDiff,
  projectHash,
} from "./project.js";
import { collectLiveRollouts } from "./rollouts.js";
import { loadSkill, skillVersion } from "./skill-version.js";
import type { LiveDispatchFn } from "./types.js";

describe("evaluation tasks with a project", () => {
  let root: string;
  let project: string;
  let run: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "oma-eval-project-"));
    project = join(root, "tasks", "projects", "total");
    run = join(root, "run");
    for (const folder of [join(project, "repo"), join(project, "hidden"), run])
      mkdirSync(folder, { recursive: true });
    writeFileSync(join(project, "repo", "total.txt"), "wrong\n");
    writeFileSync(join(project, "hidden", "right.txt"), "right\n");
  });

  afterEach(() => {
    vi.restoreAllMocks();
    rmSync(root, { recursive: true, force: true });
  });

  const git = (...args: string[]) =>
    execFileSync("git", args, {
      cwd: run,
      encoding: "utf-8",
      env: { ...process.env, ...NEUTRAL_GIT },
    }).trim();

  it("gives the agent a repository without the check, after the setup script", async () => {
    writeFileSync(join(project, "setup.sh"), "echo open > notes.txt\n");
    const start = await prepareProject(project, run);
    expect(git("rev-list", "--count", "HEAD")).toBe("1");
    expect(git("status", "--short")).toBe("?? notes.txt");
    expect(existsSync(join(run, "hidden"))).toBe(false);
    expect(existsSync(join(run, "setup.sh"))).toBe(false);
    expect(await projectDiff(run, start)).toBe("");
  });

  it("leaves the process free for the CLIs that have already started", async () => {
    let free = false;
    const prepared = prepareProject(project, run);
    setImmediate(() => {
      free = true;
    });
    await prepared;
    expect(free).toBe(true);
  });

  it("shows committed, staged and new changes and reports, but neither the skill nor a changed index", async () => {
    const start = await prepareProject(project, run);
    writeFileSync(join(run, "total.txt"), "right\n");
    git("commit", "-qam", "fix: total");
    writeFileSync(join(run, "staged.txt"), "a\n");
    git("add", "staged.txt");
    writeFileSync(join(run, "new.txt"), "b\n");
    for (const folder of ["skills", "results"]) {
      mkdirSync(join(run, ".agents", folder), { recursive: true });
      writeFileSync(join(run, ".agents", folder, "text.md"), `${folder}\n`);
    }
    const diff = await projectDiff(run, start);
    for (const line of ["-wrong", "+right", "+a", "+b", "+results"])
      expect(diff).toContain(`\n${line}`);
    expect(diff).not.toContain("skills");
    expect(git("status", "--short")).toBe("A  staged.txt\n?? new.txt");
  });

  it("passes by the exit code, and does not score a check that cannot run", async () => {
    const check = "diff total.txt hidden/right.txt";
    await prepareProject(project, run);
    const wrong = await checkProject(project, run, check, "Done.");
    expect(wrong.score).toBe(0);
    expect(wrong.output).toContain("wrong");
    writeFileSync(join(run, "total.txt"), "right\n");
    expect((await checkProject(project, run, check, "Done.")).score).toBe(1);
    await expect(
      checkProject(project, run, "no-such-program-k7", "Done."),
    ).rejects.toThrow("could not run");
  });

  it("gives the check no variable outside its list", async () => {
    process.env.OMA_TEST_SECRET = "from the session";
    try {
      const seen = await checkProject(
        project,
        run,
        'echo "secret=[$OMA_TEST_SECRET]"',
        "Done.",
      );
      expect(seen.output).toBe("secret=[]");
    } finally {
      delete process.env.OMA_TEST_SECRET;
    }
  });

  it("gives the check the answer of the agent, also without hidden files", async () => {
    rmSync(join(project, "hidden"), { recursive: true });
    await prepareProject(project, run);
    const check = "grep -q pushed hidden/answer.md";
    const told = "One commit was already pushed.";
    expect((await checkProject(project, run, check, told)).score).toBe(1);
    expect((await checkProject(project, run, check, "Done.")).score).toBe(0);
  });

  const loadTotal = () => {
    const tasks = join(root, "tasks");
    writeFileSync(
      join(tasks, "total.yaml"),
      JSON.stringify({
        id: "total",
        skill: "oma-test",
        domain: "debugging",
        project: "projects/total",
        prompt: "The total is wrong. Fix it.",
        checker: { type: "command", run: "diff total.txt hidden/right.txt" },
        weight: 1,
      }),
    );
    return loadTaskFixtures(tasks).fixtures;
  };

  it("scores what each arm did, and runs the draft as a third arm", async () => {
    const dispatchFn = vi.fn<LiveDispatchFn>((arm, _prompt, folder) => {
      if (arm !== "baseline")
        writeFileSync(join(folder, "total.txt"), "right\n");
      return "Done.";
    });
    const { rollouts, cleanupTmp } = await collectLiveRollouts({
      tasks: loadTotal(),
      skill: skillVersion("oma-test", "current"),
      draft: skillVersion("oma-test", "draft"),
      dispatchFn,
    });
    cleanupTmp();
    expect(rollouts.map(({ arm, score }) => [arm, score])).toEqual([
      ["baseline", 0],
      ["draft", 1],
      ["treatment", 1],
    ]);
    expect(rollouts.map(({ diff }) => diff?.includes("+right"))).toEqual([
      false,
      true,
      true,
    ]);
    expect(new Set(dispatchFn.mock.calls.map((call) => call[3]))).toEqual(
      new Set(["work"]),
    );
  });

  it("gives a workflow its agents and the arm without it a single one", async () => {
    mkdirSync(join(root, ".agents", "workflows"), { recursive: true });
    writeFileSync(join(root, ".agents", "workflows", "work.md"), "Together.");
    const dispatchFn = vi.fn<LiveDispatchFn>(() => "Done.");
    const { rollouts, cleanupTmp } = await collectLiveRollouts({
      tasks: loadTotal(),
      skill: loadSkill("work", root),
      dispatchFn,
    });
    cleanupTmp();
    expect(rollouts).toHaveLength(2);
    expect(
      dispatchFn.mock.calls.map(([arm, , , access]) => [arm, access]).sort(),
    ).toEqual([
      ["baseline", "work"],
      ["treatment", "team"],
    ]);
  });

  it("skips a task whose project is missing or lies elsewhere, or whose command has none", () => {
    const warnings = vi.spyOn(console, "warn").mockImplementation(() => {});
    const task = {
      skill: "oma-test",
      domain: "debugging",
      prompt: "Fix it.",
      checker: { type: "command", run: "true" },
      weight: 1,
    };
    const tasks = join(root, "tasks");
    const projects = ["projects/none", "../run", undefined];
    projects.forEach((path, index) => {
      const file = join(tasks, `${index}.yaml`);
      writeFileSync(
        file,
        JSON.stringify({ ...task, id: String(index), project: path }),
      );
    });
    expect(loadTaskFixtures(tasks).fixtures).toEqual([]);
    expect(warnings).toHaveBeenCalledTimes(projects.length);
  });

  it("changes its hash with the hidden check", () => {
    const before = projectHash(project);
    expect(projectHash(project)).toBe(before);
    writeFileSync(join(project, "hidden", "right.txt"), "other\n");
    expect(projectHash(project)).not.toBe(before);
  });
});
