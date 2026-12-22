import { createHash } from "node:crypto";
import { join } from "node:path";
import { acquireOwnedDirectoryLock } from "../../utils/owned-directory-lock.js";

/** Undefined while another run of the job is active, or cannot be ruled out. */
export function acquireRunLease(
  schedule: string,
  jobId: string,
): (() => void) | undefined {
  const name = createHash("sha256").update(jobId).digest("hex");
  const lock = acquireOwnedDirectoryLock(join(schedule, "running", name));
  return lock.ok ? lock.release : undefined;
}
