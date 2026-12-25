import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { hostFolder } from "../../utils/host-folder.js";

/**
 * Files whose presence means the user has run mcode in this data directory.
 *
 * The public docs pin the data directory and `config.yaml` but not the
 * credential file name, so this is a best-effort "configured" probe (the same
 * shape `oma auth status` uses for Command Code) — it is not a token check.
 */
const CONFIGURED_FILES = ["config.yaml", "auth.json", "credentials.json"];

/**
 * Whether MiniMax Code looks configured for this user.
 *
 * `MINIMAX_API_KEY` counts for headless / CI use; otherwise a configured
 * profile in the data directory counts.
 */
export function isMiniMaxAuthenticated(
  env: NodeJS.ProcessEnv = process.env,
  home: string = homedir(),
): boolean {
  if (env.MINIMAX_API_KEY?.trim()) return true;
  const base = hostFolder("minimax", { env, home }).read;
  return CONFIGURED_FILES.some((file) => existsSync(join(base, file)));
}
