import type { ExecFileSyncOptions, SpawnSyncOptions } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import * as locks from "../../../../.agents/hooks/core/state-index-lock.ts";
import * as git from "../../io/git.js";
import * as writes from "../../utils/safe-write.js";
import * as results from "../agent-results.js";
import * as places from "../check-place.js";
import * as events from "../events.js";
import * as harness from "../harness-evolution.js";
import * as runtime from "../project-runtime.js";
import type { GitProject } from "./git-project.js";
import {
  BUGGY,
  check,
  FIXED,
  STUDY_FILES,
  studyTask,
  useStudyProject,
} from "./study-project.js";

// Process ownership and cleanup have their own execution-lifecycle tests.
vi.mock("../../io/owned-process.js", async () =>
  (await import("../../test/agent-execution-fixture.js")).ownedProcessFixture(),
);
vi.mock("../../io/subagent-process.js", async () =>
  (
    await import("../../test/agent-execution-fixture.js")
  ).subagentProcessFixture(),
);

const fixture = vi.hoisted(() => ({
  root: "",
  memory: false,
  files: new Map<string, { bytes: Buffer; mtimeMs: number }>(),
  version: 0,
}));

// The only storage in a decision case is a map of bytes. Directories are
// implicit. OMA still serializes the plan, runs, snapshots, copies and lease.
vi.mock("node:fs", async (original) => {
  const fs = await original<typeof import("node:fs")>();
  const children = (path: string) => {
    // The snapshot walk passes folders with a trailing separator.
    const dir = resolve(path);
    const names = new Set<string>();
    for (const file of fixture.files.keys()) {
      if (file.startsWith(dir + sep))
        names.add(file.slice(dir.length + 1).split(sep)[0] as string);
    }
    return [...names];
  };
  const missing = (file: string) =>
    Object.assign(new Error(file), { code: "ENOENT" });
  return {
    ...fs,
    existsSync(path: string) {
      if (!fixture.memory) return fs.existsSync(path);
      return fixture.files.has(path) || children(path).length > 0;
    },
    readFileSync(path: string, encoding?: BufferEncoding) {
      if (!fixture.memory) return fs.readFileSync(path, encoding);
      const bytes = fixture.files.get(path)?.bytes;
      if (!bytes) throw missing(path);
      return encoding ? bytes.toString(encoding) : bytes;
    },
    readdirSync(dir: string, options?: { withFileTypes: true }) {
      if (!fixture.memory)
        return options ? fs.readdirSync(dir, options) : fs.readdirSync(dir);
      return children(dir).map((name) =>
        options?.withFileTypes
          ? { name, isDirectory: () => !fixture.files.has(join(dir, name)) }
          : name,
      );
    },
    lstatSync(path: string, options?: { throwIfNoEntry: false }) {
      if (!fixture.memory) return fs.lstatSync(path, options);
      const file = fixture.files.get(path);
      if (!file && !children(path).length) {
        if (options?.throwIfNoEntry === false) return;
        throw missing(path);
      }
      return {
        isFile: () => !!file,
        isDirectory: () => !file,
        isSymbolicLink: () => false,
        mode: file ? 0o100644 : 0o40755,
        size: file?.bytes.length,
        mtimeMs: file?.mtimeMs,
      };
    },
    mkdirSync(path: string, options: { recursive: true }) {
      if (!fixture.memory) return fs.mkdirSync(path, options);
      if (!options?.recursive || !path.startsWith(fixture.root + sep))
        throw new Error(path);
    },
    unlinkSync(path: string) {
      if (!fixture.memory) return fs.unlinkSync(path);
      if (!fixture.files.delete(path)) throw missing(path);
    },
  };
});

// Each in-memory write advances the timestamp even on a coarse host clock.
function put(path: string, value: string | Buffer) {
  if (!path.startsWith(fixture.root + sep)) throw new Error(path);
  fixture.files.set(path, {
    bytes: Buffer.from(value),
    mtimeMs: ++fixture.version,
  });
}

// These commands exist only in memory. No Node script is given a canned exit.
export const readable = (id: string, file: string) => ({
  ...check(id),
  command: ["fixture-read", file],
});
export function decisionTask(extra: Record<string, unknown> = {}) {
  return studyTask({
    required_checks: ["repro", "limit"].map((name) => ({
      ...check(name === "limit" ? "suite" : name),
      command: [
        "fixture-match",
        `tests/${name}.test.mjs`,
        "lib/limit.mjs",
        "lib/util.mjs",
      ],
    })),
    ...extra,
  });
}
const fixed = {
  ...STUDY_FILES,
  "lib/limit.mjs": STUDY_FILES["lib/limit.mjs"].replace(BUGGY, FIXED),
};
function execute(command: string, args: string[], cwd: unknown) {
  if (cwd !== fixture.root || !args.length)
    throw new Error(`Unexpected check directory: ${cwd}`);
  const read = (name: string) =>
    fixture.files.get(join(fixture.root, name))?.bytes.toString();
  if (command === "fixture-read" && args.length === 1)
    return read(args[0] as string) === undefined ? 1 : 0;
  if (
    command !== "fixture-match" ||
    args.some((name) => !Object.hasOwn(fixed, name))
  )
    throw new Error(`Unexpected check: ${command} ${args.join(" ")}`);
  return args.every((name) => read(name) === fixed[name as keyof typeof fixed])
    ? 0
    : 1;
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
      if (fixture.root && command === "git" && args[1] === "--show-toplevel")
        throw new Error("Outside Git");
      return child.execFileSync(command, args, options);
    },
    spawnSync(command: string, args: string[], options: SpawnSyncOptions) {
      if (fixture.memory)
        return { status: execute(command, args, options.cwd) };
      return child.spawnSync(command, args, options);
    },
  };
});

function inMemory() {
  fixture.memory = true;
  vi.spyOn(runtime, "runtimeStateDir").mockImplementation((root, area) =>
    join(root, ".agents/state", area),
  );
  vi.spyOn(locks, "withStateIndexLock").mockImplementation((_root, action) =>
    action(),
  );
  vi.spyOn(events, "atomicWriteJson").mockImplementation((path, record) =>
    put(path, JSON.stringify(record)),
  );
  vi.spyOn(writes, "atomicWriteFileSync").mockImplementation(put);
  vi.spyOn(harness, "recordHarnessEvolutionEvidence").mockImplementation(
    () => {},
  );
  vi.stubEnv("MEMORIES_DIR", fixture.root);
  vi.spyOn(results, "runCheck").mockImplementation(
    async (_root, { prepared, directory }, execution) => {
      execution.assertActive();
      return execute(prepared.command, prepared.args, directory);
    },
  );
}

function useFolder(disk: boolean): GitProject {
  const noGit = (): never => {
    throw new Error("This case requires a repository");
  };
  const project: GitProject = {
    dir: "",
    git: noGit,
    commit: noGit,
    read: (name) => readFileSync(join(project.dir, name), "utf8"),
    write(name, text) {
      const path = join(project.dir, name);
      if (!disk) return put(path, text);
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, text);
    },
    edit(name, from, to) {
      const text = project.read(name);
      if (!text.includes(from)) throw new Error(`${from} is not in ${name}`);
      project.write(name, text.replace(from, to));
    },
  };
  beforeEach(() => {
    project.dir = disk
      ? mkdtempSync(join(tmpdir(), "oma study "))
      : resolve(tmpdir(), "oma in memory");
    fixture.root = project.dir;
    if (!disk) inMemory();
    vi.spyOn(places, "placeHere").mockReturnValue(undefined);
    vi.spyOn(places, "placeOfAgent").mockReturnValue(undefined);
    vi.spyOn(git, "runGit").mockImplementation((root, args) => {
      if (
        root !== project.dir ||
        !["rev-parse", "ls-files"].includes(args[1] ?? "")
      )
        throw new Error(`Unexpected git ${args.join(" ")}`);
      return { ok: false, stdout: "", message: "Outside Git" };
    });
    for (const [name, text] of Object.entries(STUDY_FILES))
      project.write(name, text);
  });
  afterEach(() => {
    if (disk)
      rmSync(project.dir, { recursive: true, force: true, maxRetries: 5 });
    fixture.root = "";
    fixture.files.clear();
    fixture.memory = false;
    fixture.version = 0;
    vi.unstubAllEnvs();
  });
  return project;
}

export function useDecisionProject({
  repository = false,
  inner = "",
  disk = false,
} = {}) {
  const app = useStudyProject(inner, repository ? undefined : useFolder(disk));
  afterEach(() => {
    vi.restoreAllMocks();
  });
  const verified = (taskId?: string) => {
    if (!app.read("lib/limit.mjs").includes(FIXED))
      app.edit("lib/limit.mjs", BUGGY, FIXED);
    const run = app.begin(taskId);
    results.verifyRequiredChecks(app.dir, run.runId);
    return run;
  };
  const accepted = (taskId?: string, artifacts: string[] = []) => {
    const run = verified(taskId);
    const finished = app.finish(run, { artifacts });
    if (finished.status !== "completed") throw new Error("Not accepted");
    return finished;
  };
  const remove = (name: string) => {
    const path = resolve(app.dir, name);
    const files = fixture.files;
    if (!fixture.memory) throw new Error("Not an in-memory case");
    for (const key of files.keys())
      if (key === path || key.startsWith(path + sep)) files.delete(key);
  };
  return { app, verified, accepted, remove };
}
