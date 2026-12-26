/** A small project in Git, for tests that change files around a check. */
import {
  appendFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import { git } from "../../io/git.js";

export interface GitProject {
  /** The project folder. */
  dir: string;
  write(file: string, text: string): void;
  read(file: string): string;
  /** Replace a text that has to be in the file. */
  edit(file: string, find: string, replace: string): void;
  git(...args: string[]): string;
  commit(message?: string): void;
}

/** What tells OMA that a command runs in the session of an agent. */
const AGENT_SIGNS =
  /^(ANTIGRAVITY_|CLAUDE_?CODE|CODEX_(CI|SANDBOX|THREAD_ID)|CURSOR_|GROK_|KILO|KIRO_|OMA_RUNTIME_VENDOR|PI_CODING_AGENT|QODER_|QWEN_CODE|SANDBOX)/;

/** `inner` is the way from the root of the repository to the project. */
export function useGitProject(
  files: Record<string, string>,
  inner = "",
): GitProject {
  let base = "";
  const project: GitProject = {
    dir: "",
    write(file, text) {
      const path = join(project.dir, file);
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, text);
    },
    read: (file) => readFileSync(join(project.dir, file), "utf8"),
    edit(file, find, replace) {
      const text = project.read(file);
      if (!text.includes(find)) throw new Error(`${find} is not in ${file}`);
      project.write(file, text.replace(find, replace));
    },
    git: (...args) => git(project.dir, args),
    commit(message = "change") {
      project.git("add", "-A");
      project.git("commit", "-q", "-m", message);
    },
  };

  beforeEach(() => {
    // A Git hook that runs these tests has them set for the repository of oma.
    for (const name of ["DIR", "COMMON_DIR", "WORK_TREE", "INDEX_FILE"])
      vi.stubEnv(`GIT_${name}`, undefined);
    // An agent can run these tests, but the decisions in them are nobody's.
    for (const name of Object.keys(process.env))
      if (AGENT_SIGNS.test(name)) vi.stubEnv(name, undefined);
    base = realpathSync.native(mkdtempSync(join(tmpdir(), "oma project ")));
    project.dir = join(base, inner);
    mkdirSync(project.dir, { recursive: true });
    git(base, ["init", "-q", "-b", "main"]);
    appendFileSync(
      join(base, ".git/config"),
      `[user]
name = Tester
email = tester@example.com
[commit]
gpgsign = false
[core]
autocrlf = false
`,
    );
    for (const [file, text] of Object.entries(files)) project.write(file, text);
    project.commit("init");
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(base, { recursive: true, force: true, maxRetries: 5 });
  });
  return project;
}
