import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { atomicWriteJson } from "../../../.agents/hooks/core/state-core.ts";
import { isProcessAlive } from "../utils/process-alive.js";
import { retryObservePath } from "./memory-retry-queue.js";

interface Claim {
  pid: number;
  token: string;
  ids: string[];
}

function liveClaims(path: string): Claim[] {
  try {
    const claims: Claim[] = JSON.parse(readFileSync(path, "utf8"));
    return claims.filter(({ pid }) => isProcessAlive(pid));
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return [];
    throw error;
  }
}

/**
 * Both claim and release run under the short queue lock. A claim reserves
 * only this batch's IDs, leaving new work available to other drainers.
 * A crashed process leaves the append-only queue and its ACKs intact.
 */
export function claimMemoryRetries(
  projectDir: string,
  requested: Iterable<string>,
) {
  const ids = new Set(requested);
  if (!ids.size) return;
  const path = `${retryObservePath(projectDir)}.inflight.json`;
  const active = liveClaims(path);
  for (const claim of active) {
    for (const id of claim.ids) ids.delete(id);
  }
  if (!ids.size) return;
  const token = randomUUID();
  atomicWriteJson(path, [
    ...active,
    { pid: process.pid, token, ids: [...ids] },
  ]);
  return {
    ids,
    release: () =>
      atomicWriteJson(
        path,
        liveClaims(path).filter((claim) => claim.token !== token),
      ),
  };
}
