import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

/**
 * MiniMax Code (mcode) data directory.
 *
 * mcode reads `MINIMAX_DATA_DIR`, then `MAVIS_DATA_DIR`, before falling back
 * to `~/.minimax` (docs/installation.md, "Accounts and data"). The profile
 * `config.yaml` and the user-scope `hooks.json` both live there.
 */
export function minimaxHome(
  env: NodeJS.ProcessEnv = process.env,
  home: string = homedir(),
): string {
  return (
    env.MINIMAX_DATA_DIR?.trim() ||
    env.MAVIS_DATA_DIR?.trim() ||
    join(home, ".minimax")
  );
}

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
  const base = minimaxHome(env, home);
  return CONFIGURED_FILES.some((file) => existsSync(join(base, file)));
}
