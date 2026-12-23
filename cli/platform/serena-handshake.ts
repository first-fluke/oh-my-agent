import { spawn } from "node:child_process";
import { currentOmaInvocation } from "./oma-invocation.js";

/** Internal: stores what Serena answers when a host connects. */
export const HANDSHAKE_COMMAND = "handshake";

/**
 * Store Serena's connection answers for `root` in a process that outlives this
 * one, so sessions there can connect without starting Serena. It runs the
 * installed oma, which can be newer than this process after an update.
 *
 * Resolves when that process ended, whatever its result. `wait: false` lets
 * this process exit first.
 */
export function storeSerenaHandshakeDetached(
  root: string,
  { wait = true }: { wait?: boolean } = {},
): Promise<void> {
  const [command = "oma", ...args] = currentOmaInvocation();
  return new Promise((resolve) => {
    const child = spawn(command, [...args, "serena", HANDSHAKE_COMMAND], {
      cwd: root,
      detached: true,
      stdio: "ignore",
      windowsHide: true,
    });
    child.once("error", () => resolve());
    child.once("exit", () => resolve());
    if (!wait) {
      child.unref();
      resolve();
    }
  });
}
