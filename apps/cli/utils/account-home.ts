/**
 * launchd, systemd --user, cron and the Windows Task Scheduler know the account
 * and nothing of HOME. A job registered from another home folder, such as a
 * scratch HOME, replaces the real job of the same name.
 */
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { resolve } from "node:path";

/**
 * `userInfo()` ignores HOME in Node and in Bun from 1.5. Older Bun answers with
 * the HOME it started with, so a process without one is asked.
 */
function accountHome(): string | undefined {
  try {
    if (!process.versions.bun) return userInfo().homedir;
    const { HOME: _home, USERPROFILE: _profile, ...env } = process.env;
    const child = spawnSync(
      process.execPath,
      ["-p", 'require("node:os").userInfo().homedir'],
      { env, encoding: "utf-8", windowsHide: true },
    );
    return child.stdout.trim() || undefined;
  } catch {
    // A user id without an account entry, as in some containers.
    return undefined;
  }
}

function folder(path: string): string {
  let real: string;
  try {
    real = realpathSync.native(path);
  } catch {
    real = resolve(path);
  }
  return process.platform === "win32" ? real.toLowerCase() : real;
}

/** Why no job may be registered or removed for this home; undefined when it may. */
export function foreignHomeReason(
  homeDir: string = homedir(),
): string | undefined {
  const account = accountHome();
  if (account && folder(homeDir) === folder(account)) return undefined;
  return `${homeDir} is not the home folder of this account (${account ?? "unknown"}), and the system scheduler knows only that one`;
}
