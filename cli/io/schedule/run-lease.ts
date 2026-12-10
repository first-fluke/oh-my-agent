import { createHash, randomUUID } from "node:crypto";
import {
  mkdirSync,
  readFileSync,
  renameSync,
  rmSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import { withScheduleLock } from "./lock.js";

/** Serialize only ownership changes, never the job itself. */
export function acquireRunLease(
  schedule: string,
  jobId: string,
): (() => void) | undefined {
  const running = join(schedule, "running");
  const file = join(
    running,
    `${createHash("sha256").update(jobId).digest("hex")}.json`,
  );
  const token = randomUUID();
  return withScheduleLock(schedule, () => {
    mkdirSync(running, { recursive: true, mode: 0o700 });
    let existing: string | undefined;
    try {
      existing = readFileSync(file, "utf8");
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
    if (existing !== undefined) {
      const owner = JSON.parse(existing);
      if (
        owner.hostname !== hostname() ||
        !Number.isSafeInteger(owner.pid) ||
        owner.pid <= 0
      )
        throw new Error(`Cannot verify scheduled run owner: ${file}`);
      try {
        process.kill(owner.pid, 0);
        return undefined;
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ESRCH") throw error;
      }
    }
    const temp = join(schedule, `run-lease-${token}.tmp`);
    try {
      writeFileSync(
        temp,
        JSON.stringify({
          hostname: hostname(),
          pid: process.pid,
          jobId,
          token,
        }),
        { flag: "wx", mode: 0o600 },
      );
      renameSync(temp, file);
    } finally {
      rmSync(temp, { force: true });
    }
    let released = false;
    return () => {
      if (released) return;
      withScheduleLock(schedule, () => {
        if (JSON.parse(readFileSync(file, "utf8")).token === token)
          unlinkSync(file);
        released = true;
      });
    };
  });
}
