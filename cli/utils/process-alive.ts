/** True while the process exists, also when it belongs to another user (EPERM). */
export function isProcessAlive(pid: unknown): boolean {
  if (!Number.isSafeInteger(pid) || (pid as number) <= 0) return false;
  try {
    process.kill(pid as number, 0);
    return true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ESRCH") return true;
    // A single Windows process.kill(pid, 0) probe can transiently report ESRCH
    // for a live process under load. Retry once so a live daemon is not mistaken
    // for stale/unowned, which would block reuse or trigger unsafe recovery.
    try {
      process.kill(pid as number, 0);
      return true;
    } catch (retryError) {
      return (retryError as NodeJS.ErrnoException).code !== "ESRCH";
    }
  }
}
