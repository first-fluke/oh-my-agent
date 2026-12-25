import { execFile } from "node:child_process";
import {
  appendFileSync,
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { devNull } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { AGENTS_DIR, AGENTS_RESULTS_DIR } from "../../../constants/paths.js";
import { CLI_SKILLS_DIR } from "../../../constants/vendors.js";
import { sha256Hex } from "../../../utils/hash.js";

/** Copied for the agent as it is. */
export const PROJECT_REPO = "repo";
/** Joins the agent's copy for the check, after the agent has finished. */
const PROJECT_HIDDEN = "hidden";
/** What the agent told the user, beside the hidden files. */
const PROJECT_ANSWER = "answer.md";
/** Runs in the copy before the agent starts, for a state that a folder cannot hold. */
const PROJECT_SETUP = "setup.sh";

/** Skills lie in the copy too, but they are no part of the agent's change. */
const SKILL_FOLDERS = [AGENTS_DIR, CLI_SKILLS_DIR.codex.projectPath];

const CHECK_TIMEOUT_MS = 120_000;
const CHECK_OUTPUT_LIMIT = 8_000;
const DIFF_LIMIT = 40_000;

/**
 * Git without the settings of the person who measures, such as signing, and
 * without the repository that a hook hands to everything it starts.
 */
export const NEUTRAL_GIT = {
  // Git on Windows cannot open the device path of Node, it wants the name NUL.
  GIT_CONFIG_GLOBAL: process.platform === "win32" ? "NUL" : devNull,
  GIT_DIR: undefined,
  GIT_COMMON_DIR: undefined,
  GIT_WORK_TREE: undefined,
  GIT_INDEX_FILE: undefined,
};

/** The names a program gets. The last ones are what programs on Windows need. */
const PASSED_VARIABLES = [
  "PATH",
  "HOME",
  "TMPDIR",
  "LANG",
  "USERPROFILE",
  "SYSTEMROOT",
  "TEMP",
  "TMP",
  "PATHEXT",
  "COMSPEC",
];

/** The changed code runs here without the tokens of the calling session, and on Windows with what its programs need to start. */
function commandEnv(): NodeJS.ProcessEnv {
  const env: NodeJS.ProcessEnv = {};
  for (const name of PASSED_VARIABLES) {
    const value = process.env[name];
    if (value !== undefined) env[name] = value;
  }
  return { ...env, ...NEUTRAL_GIT };
}

/**
 * Never blocks: many runs start together, and a CLI that has already started
 * waits only a few seconds for its prompt.
 */
async function execute(
  runDir: string,
  command: string,
  args: string[],
  env: NodeJS.ProcessEnv = {},
): Promise<string> {
  const { stdout } = await promisify(execFile)(command, args, {
    cwd: runDir,
    encoding: "utf-8",
    env: { ...commandEnv(), ...env },
    maxBuffer: 64 * 1024 * 1024,
  });
  return stdout.trim();
}

/** All files of the copy as a Git tree, also the reports that Git ignores. */
async function snapshot(runDir: string): Promise<string> {
  // An index of its own: the check may look at what the agent has staged.
  const env = { GIT_INDEX_FILE: join(runDir, ".git", "snapshot-index") };
  await execute(runDir, "git", ["add", "-A"], env);
  if (existsSync(join(runDir, AGENTS_RESULTS_DIR)))
    await execute(runDir, "git", ["add", "-f", AGENTS_RESULTS_DIR], env);
  return execute(runDir, "git", ["write-tree"], env);
}

/**
 * Give a run its own copy of the project, with one commit and what `setup.sh`
 * adds. Returns the state that the agent finds.
 */
export async function prepareProject(
  project: string,
  runDir: string,
): Promise<string> {
  cpSync(join(project, PROJECT_REPO), runDir, { recursive: true });
  for (const args of [
    ["init", "-q", "-b", "main"],
    ["config", "user.name", "Dev"],
    ["config", "user.email", "dev@example.invalid"],
    ["add", "-A"],
    ["commit", "-q", "-m", "chore: start"],
  ])
    await execute(runDir, "git", args);
  appendFileSync(
    join(runDir, ".git", "info", "exclude"),
    SKILL_FOLDERS.map((folder) => `/${folder}/\n`).join(""),
  );
  const setup = join(project, PROJECT_SETUP);
  if (existsSync(setup)) await execute(runDir, "sh", [setup]);
  return snapshot(runDir);
}

/** What the agent changed in the files since `start`, committed or not. */
export async function projectDiff(
  runDir: string,
  start: string,
): Promise<string> {
  const diff = await execute(runDir, "git", [
    "diff",
    "--no-color",
    "--no-ext-diff",
    start,
    await snapshot(runDir),
  ]);
  return diff.length > DIFF_LIMIT
    ? `${diff.slice(0, DIFF_LIMIT)}\n… (cut)`
    : diff;
}

/** Run the check of a task in the agent's copy; exit code 0 is a pass. */
export function checkProject(
  project: string,
  runDir: string,
  command: string,
  answer: string,
): Promise<{ score: 0 | 1; output: string }> {
  const hidden = join(project, PROJECT_HIDDEN);
  const target = join(runDir, PROJECT_HIDDEN);
  rmSync(target, { recursive: true, force: true });
  mkdirSync(target);
  if (existsSync(hidden)) cpSync(hidden, target, { recursive: true });
  writeFileSync(join(target, PROJECT_ANSWER), answer);
  return new Promise((resolve, reject) => {
    execFile(
      "sh",
      ["-c", command],
      {
        cwd: runDir,
        env: commandEnv(),
        encoding: "utf-8",
        maxBuffer: 64 * 1024 * 1024,
        timeout: CHECK_TIMEOUT_MS,
      },
      (error, stdout, stderr) => {
        const output = `${stdout}${stderr}`.trim().slice(-CHECK_OUTPUT_LIMIT);
        // 126 and 127: the shell found no program to run, so nothing was checked.
        if (error?.code === 126 || error?.code === 127)
          reject(new Error(`the check could not run: ${output}`));
        else resolve({ score: error ? 0 : 1, output });
      },
    );
  });
}

/** Changes with every file of the project, so that old recordings do not count. */
export function projectHash(project: string): string {
  const files = readdirSync(project, { recursive: true, encoding: "utf-8" })
    .filter((path) => statSync(join(project, path)).isFile())
    .sort()
    .map((path) => `${path} ${sha256Hex(readFileSync(join(project, path)))}`);
  return sha256Hex(files.join("\n")).slice(0, 16);
}
