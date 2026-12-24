import { findOmaCode } from "../../.agents/hooks/core/oma-code.js";
import { ensureAgentMemory } from "../io/agentmemory/ensure.js";
import {
  hasBlockingGlobalHomeMigration,
  migrateGlobalHome,
} from "../io/global-home-migration.js";
import { ensureGortexProject } from "../io/gortex.js";
import {
  acquireLock,
  bindInstallLockRelease,
  DEAD_PID_GRACE_MS,
  lockPath,
} from "../utils/install-lock.js";
import { loadProviders } from "../utils/providers.js";

/** Steps that `oma install` and `oma update` share. */

/**
 * Move a global install to its current home, before the lock is taken there.
 * Returns what is left for later; throws when it needs the user first.
 */
export async function migrateInstallHome(
  installRoot: string,
): Promise<string[]> {
  const migration = await migrateGlobalHome({
    env: { ...process.env, OMA_HOME: installRoot },
  });
  if (hasBlockingGlobalHomeMigration(migration))
    throw new Error(
      `Global home migration needs attention first: ${[
        ...migration.conflicts,
        ...migration.deferred,
      ].join("; ")}`,
    );
  return migration.deferred;
}

/** Take the install lock, or say who holds it. Returns its release. */
export function lockInstall(installRoot: string): () => void {
  const lock = acquireLock(installRoot);
  if (!lock.ok)
    throw new Error(
      `Another oma install/update is running (pid=${lock.held.pid}). If none is running it crashed — remove ${lockPath(installRoot)}, or wait ~${DEAD_PID_GRACE_MS / 1000}s for it to auto-clear.`,
    );
  return bindInstallLockRelease(lock.release);
}

/** Prepare AgentMemory when it is the selected provider; returns the outcome. */
export async function prepareSharedMemory(
  installRoot: string,
  onProgress: (message: string) => void,
): Promise<string | undefined> {
  if (loadProviders(installRoot).semantic_memory !== "agentmemory") return;
  const memory = await ensureAgentMemory({ onProgress });
  if (memory.state === "disabled")
    return "Shared memory disabled by OMA_NO_AGENTMEMORY.";
  if (memory.state === "degraded") return memory.warning;
  return "Shared memory ready.";
}

/** What a code provider needs. `ready` is false when the user must act. */
interface CodeProviderSetup {
  ready: boolean;
  notes: string[];
}

/** Check that oma-code is installed; it needs nothing in the project. */
export function setUpOmaCode(): CodeProviderSetup {
  return findOmaCode()
    ? { ready: true, notes: [] }
    : {
        ready: false,
        notes: [
          "oma-code is selected but not installed, so agents use their own search. This release does not bring the program yet; set OMA_CODE_BIN to one you built.",
        ],
      };
}

/** Register the project in Gortex. */
export function setUpGortex(root: string): CodeProviderSetup {
  const { excludes, binaryAvailable, tracked } = ensureGortexProject(root);
  const notes =
    excludes.added.length > 0
      ? [`Excludes configured for this project: ${excludes.added.join(", ")}`]
      : [];
  if (!binaryAvailable)
    notes.push(
      "gortex not found on PATH — install Gortex, then run `oma update` to track this project.",
    );
  else if (tracked === "tracked")
    notes.push(
      "Project registered in Gortex (initial indexing continues in the background).",
    );
  else if (tracked === "started")
    notes.push(
      "Gortex tracking requested; confirm with `gortex repos` once the daemon settles.",
    );
  else if (tracked === "failed")
    notes.push(
      `Could not register the project in Gortex — run \`gortex track ${root}\` manually.`,
    );
  else if (tracked === "unknown")
    notes.push(
      "Could not read Gortex's tracked repositories (daemon unresponsive?) — run `oma update` later to retry.",
    );
  return {
    ready: binaryAvailable && tracked !== "failed" && tracked !== "unknown",
    notes,
  };
}
