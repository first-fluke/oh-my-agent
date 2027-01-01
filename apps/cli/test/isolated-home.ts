import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { delimiter, join, parse } from "node:path";

/** Commands that change what the operating system starts for the user. */
export const SCHEDULER_COMMANDS = [
  "schtasks",
  "launchctl",
  "systemctl",
  "crontab",
] as const;

/** Variables that point a tool or a host at a folder outside the home. */
const LOCATION_VARIABLES = [
  "AGENTMEMORY_BIN",
  "AGENTMEMORY_DATA_DIR",
  "AGENTMEMORY_SECRET",
  "AGENTMEMORY_URL",
  "BUN_INSTALL",
  "BUN_INSTALL_BIN",
  "BUN_INSTALL_GLOBAL_DIR",
  "CLAUDE_CONFIG_DIR",
  "CODEX_HOME",
  "COPILOT_HOME",
  "CURSOR_DATA_DIR",
  "DSH_HOME",
  "GROK_HOME",
  "HERMES_HOME",
  "KIMI_CODE_HOME",
  "KIMI_SHARE_DIR",
  "KIRO_HOME",
  "MAVIS_DATA_DIR",
  "MINIMAX_DATA_DIR",
  "OMA_CODE_BIN",
  "OMA_HOME",
  "PI_CODING_AGENT_DIR",
  "QODER_CONFIG_DIR",
  "QWEN_CODE_HOOK_APPROVALS_PATH",
  "QWEN_CODE_TRUSTED_FOLDERS_PATH",
  "QWEN_HOME",
  "SERENA_HOME",
  "UV_TOOL_BIN_DIR",
  "UV_TOOL_DIR",
  "XDG_CACHE_HOME",
  "XDG_CONFIG_HOME",
  "XDG_DATA_HOME",
  "XDG_STATE_HOME",
];

/**
 * Give the whole run a home folder of its own, before any worker starts.
 *
 * Tests run on developers' machines, from the pre-push hook. One that stubbed
 * only HOME once uninstalled the developer's own services on Windows, where
 * `os.homedir()` reads USERPROFILE. The variables are set in this process, not
 * in a setup file, because `os.homedir()` in a worker thread ignores the
 * thread's own `process.env`. setup-real-machine-guard.ts checks the result.
 */
export function isolateHome(repositoryRoot: string): void {
  const { env, platform } = process;
  if (env.OMA_TEST_HOME) return;
  const windows = platform === "win32";
  const realHome = homedir();

  // On Windows %TEMP% is inside the home. Product code that walks up from a
  // path, or treats everything below the home as global config, then mistakes
  // test fixtures for the real setup. A folder at the drive's root gives the
  // separation that /tmp has elsewhere.
  let temporary = tmpdir();
  if (windows) {
    temporary = join(parse(temporary).root, "oma-vitest-tmp");
    mkdirSync(temporary, { recursive: true });
    env.TEMP = env.TMP = temporary;
  }
  const root = mkdtempSync(join(temporary, "oma-test-home-"));
  process.once("exit", () => {
    try {
      rmSync(root, { recursive: true, force: true });
    } catch {
      // Windows keeps files that a child process still has open.
    }
  });

  // mise starts bun and node for child processes. It keeps the installed tools
  // and the user's settings, and writes its own state to the new home.
  const share = env.XDG_DATA_HOME ?? join(realHome, ".local", "share");
  const config = env.XDG_CONFIG_HOME ?? join(realHome, ".config");
  const local = env.LOCALAPPDATA ?? join(realHome, "AppData", "Local");
  env.MISE_DATA_DIR ??= join(windows ? local : share, "mise");
  env.MISE_CONFIG_DIR ??= join(config, "mise");
  env.MISE_TRUSTED_CONFIG_PATHS = repositoryRoot;

  for (const name of LOCATION_VARIABLES) delete env[name];
  const home = join(root, "home");
  env.HOME = env.USERPROFILE = home;
  env.npm_config_prefix = join(home, ".npm-global");
  mkdirSync(home);
  if (windows) {
    env.APPDATA = join(home, "AppData", "Roaming");
    env.LOCALAPPDATA = join(home, "AppData", "Local");
    mkdirSync(env.APPDATA, { recursive: true });
    mkdirSync(env.LOCALAPPDATA);
  }

  // The guard sees calls inside a test, not those of the programs it starts.
  const bin = join(root, "bin");
  mkdirSync(bin);
  // `agentmemory stop` would end the developer's own memory server, migration
  // 046 changes the Serena that it finds, and Codex writes into its home even
  // when it is only asked for its version.
  for (const name of [...SCHEDULER_COMMANDS, "agentmemory", "serena", "codex"])
    stubCommand(bin, name);
  env.PATH = `${bin}${delimiter}${env.PATH ?? ""}`;
  env.OMA_TEST_SCHEDULER_STUBS = bin;

  env.OMA_TEST_REAL_HOME = realHome;
  env.OMA_TEST_HOME = home;
}

/**
 * Whether tests may use the real scheduler: only on GitHub's machines. The
 * pre-push hook sets CI too, so CI alone does not tell.
 */
export const REAL_SCHEDULER_ALLOWED = process.env.GITHUB_ACTIONS === "true";

/** Give the calling test file the real scheduler. */
export function useRealScheduler(): void {
  if (!REAL_SCHEDULER_ALLOWED)
    throw new Error("The real scheduler is only for GitHub Actions.");
  const { env } = process;
  env.PATH = env.PATH?.split(delimiter)
    .filter((entry) => entry !== env.OMA_TEST_SCHEDULER_STUBS)
    .join(delimiter);
  env.OMA_TEST_REAL_SCHEDULER = "1";
}

function stubCommand(bin: string, name: string): void {
  if (process.platform === "win32") {
    // Programs find only an .exe by its bare name. `where` changes nothing and
    // fails for the scheduler's arguments.
    const where = join(process.env.SystemRoot ?? "C:\\Windows", "System32");
    copyFileSync(join(where, "where.exe"), join(bin, `${name}.exe`));
    return;
  }
  const file = join(bin, name);
  const log = `[ -z "$OMA_TEST_VIOLATIONS" ] || echo "${name} $*" >> "$OMA_TEST_VIOLATIONS"`;
  const isScheduler = SCHEDULER_COMMANDS.some((command) => command === name);
  writeFileSync(file, `#!/bin/sh\n${isScheduler ? log : ""}\nexit 97\n`);
  chmodSync(file, 0o755);
}
