import {
  existsSync,
  mkdirSync,
  readdirSync,
  renameSync,
  rmdirSync,
  rmSync,
} from "node:fs";
import { basename, join } from "node:path";
import { isProcessAlive } from "../../utils/process-alive.js";
import { omaStateDir } from "./registry.js";

/** `<store>.ask-<start time>-<process id>-<random>`, the folder of a process. */
const ASK_PATTERN =
  /^serena-handshake-[0-9a-f]{16}\.ask-(\d+)-(\d+)-[0-9a-f]+$/;
/** `<store>.asking` holds one entry, named like the folder of its owner. */
const CLAIM_PATTERN = /^serena-handshake-[0-9a-f]{16}\.asking$/;
/** No process takes this long; an older name has a reused process id. */
const ABANDONED_MS = 60_000;
/**
 * What a rename to a folder that is not empty fails with, by platform. Windows
 * also reports the last three while another program has one of the folders open.
 */
const CLAIMED_CODES = new Set([
  "EEXIST",
  "ENOTEMPTY",
  "EPERM",
  "EACCES",
  "EBUSY",
]);

const claimPath = (store: string) => `${store}.asking`;

function isAbandoned(name: string): boolean {
  const [, startedAt, pid] = ASK_PATTERN.exec(name) ?? [];
  return (
    !isProcessAlive(Number(pid)) ||
    Date.now() - Number(startedAt) >= ABANDONED_MS
  );
}

/**
 * Take `owner` out of a claim. Its name is unique and a folder that is not
 * empty stays, so this never removes the claim of another process.
 */
function removeOwner(claim: string, owner: string): void {
  try {
    rmSync(join(claim, owner), { recursive: true, force: true, maxRetries: 5 });
    rmdirSync(claim);
  } catch {
    // Gone, or claimed again in the meantime.
  }
}

/** Remove the folders and claims of killed processes, for any store. */
export function removeAbandonedAsks(): void {
  const directory = omaStateDir();
  if (!existsSync(directory)) return;
  for (const name of readdirSync(directory)) {
    const path = join(directory, name);
    try {
      if (CLAIM_PATTERN.test(name)) {
        const owners = readdirSync(path);
        // Windows does not replace a folder, not even an empty one.
        if (owners.length === 0) rmdirSync(path);
        for (const owner of owners)
          if (isAbandoned(owner)) removeOwner(path, owner);
      } else if (ASK_PATTERN.test(name) && isAbandoned(name)) {
        rmSync(path, { recursive: true, force: true });
      }
    } catch {
      // Another process removed it, or its Serena is about to end; the next
      // call removes the rest.
    }
  }
}

/**
 * Try to become the one process that asks Serena for `store`. `folder` is the
 * caller's own, named by `ASK_PATTERN`. The rename decides: it puts the claim
 * there together with its owner, and fails while another owner is in it.
 */
export function claimAsk(store: string, folder: string): boolean {
  removeAbandonedAsks();
  const candidate = join(folder, "claim");
  mkdirSync(join(candidate, basename(folder)), { recursive: true });
  try {
    renameSync(candidate, claimPath(store));
    return true;
  } catch (error) {
    if (CLAIMED_CODES.has((error as NodeJS.ErrnoException).code ?? ""))
      return false;
    throw error;
  }
}

/** Let the next process claim `store`. Does nothing without a claim. */
export function releaseAsk(store: string, folder: string): void {
  removeOwner(claimPath(store), basename(folder));
}
