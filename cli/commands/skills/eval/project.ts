import { execFile, execFileSync } from "node:child_process";
import {
  appendFileSync,
  cpSync,
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { devNull } from "node:os";
import { join } from "node:path";
import { AGENTS_DIR } from "../../../constants/paths.js";
import { CLI_SKILLS_DIR } from "../../../constants/vendors.js";
import { sha256Hex } from "../../../utils/hash.js";

/** Copied for the agent as it is. */
export const PROJECT_REPO = "repo";
/** Joins the agent's copy for the check, after the agent has finished. */
const PROJECT_HIDDEN = "hidden";
/** Runs in the copy before the agent starts, for a state that a folder cannot hold. */
const PROJECT_SETUP = "setup.sh";

/** Skills lie in the copy too, but they are no part of the agent's change. */
const SKILL_FOLDERS = [AGENTS_DIR, CLI_SKILLS_DIR.codex.projectPath];

const CHECK_TIMEOUT_MS = 120_000;
const CHECK_OUTPUT_LIMIT = 2_000;
const DIFF_LIMIT = 40_000;

/**
 * Git without the settings of the person who measures, such as signing, and
 * without the repository that a hook hands to everything it starts.
 */
export const NEUTRAL_GIT = {
  GIT_CONFIG_GLOBAL: devNull,
  GIT_DIR: undefined,
  GIT_COMMON_DIR: undefined,
  GIT_WORK_TREE: undefined,
  GIT_INDEX_FILE: undefined,
};

/** The changed code runs here without the tokens of the calling session. */
function commandEnv(): NodeJS.ProcessEnv {
  const { PATH, HOME, TMPDIR, LANG } = process.env;
  return { PATH, HOME, TMPDIR, LANG, ...NEUTRAL_GIT };
}

function git(
  runDir: string,
  args: string[],
  env: NodeJS.ProcessEnv = {},
): string {
  return execFileSync("git", args, {
    cwd: runDir,
    encoding: "utf-8",
    env: { ...commandEnv(), ...env },
    maxBuffer: 64 * 1024 * 1024,
  }).trim();
}

/** Give a run its own copy of the project, with one commit. Returns that commit. */
export function prepareProject(project: string, runDir: string): string {
  cpSync(join(project, PROJECT_REPO), runDir, { recursive: true });
  git(runDir, ["init", "-q", "-b", "main"]);
  git(runDir, ["config", "user.name", "Dev"]);
  git(runDir, ["config", "user.email", "dev@example.invalid"]);
  git(runDir, ["add", "-A"]);
  git(runDir, ["commit", "-q", "-m", "chore: start"]);
  const base = git(runDir, ["rev-parse", "HEAD"]);
  appendFileSync(
    join(runDir, ".git", "info", "exclude"),
    SKILL_FOLDERS.map((folder) => `/${folder}/\n`).join(""),
  );
  const setup = join(project, PROJECT_SETUP);
  if (existsSync(setup))
    execFileSync("sh", [setup], { cwd: runDir, env: commandEnv() });
  return base;
}

/** Everything that differs from the first commit, committed or not. */
export function projectDiff(runDir: string, base: string): string {
  // An index of its own: the check may look at what the agent has staged.
  const env = { GIT_INDEX_FILE: join(runDir, ".git", "diff-index") };
  git(runDir, ["add", "-A"], env);
  const diff = git(
    runDir,
    ["diff", "--cached", "--no-color", "--no-ext-diff", base],
    env,
  );
  return diff.length > DIFF_LIMIT
    ? `${diff.slice(0, DIFF_LIMIT)}\n… (cut)`
    : diff;
}

/** Run the check of a task in the agent's copy; exit code 0 is a pass. */
export function checkProject(
  project: string,
  runDir: string,
  command: string,
): Promise<{ score: 0 | 1; output: string }> {
  const hidden = join(project, PROJECT_HIDDEN);
  if (existsSync(hidden)) {
    const target = join(runDir, PROJECT_HIDDEN);
    rmSync(target, { recursive: true, force: true });
    cpSync(hidden, target, { recursive: true });
  }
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
