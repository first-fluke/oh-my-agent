import { findOmaCode } from "../../../.agents/hooks/core/oma-code.js";
import { ensureAgentMemory } from "../io/agentmemory/ensure.js";
import {
  hasBlockingGlobalHomeMigration,
  migrateGlobalHome,
} from "../io/global-home-migration.js";
import { ensureGortexProject } from "../io/gortex.js";
import { installOmaCode } from "../io/oma-code-install.js";
import {
  acquireLock,
  bindInstallLockRelease,
  DEAD_PID_GRACE_MS,
  lockPath,
} from "../utils/install-lock.js";
import { loadProviders } from "../utils/providers.js";
import { neededLinkProblem } from "./link-texts.js";
import { startOmaDetached } from "./oma-invocation.js";

/** Steps that `oma install` and `oma update` share. */

/** Move a global install to its current home, before the lock is taken there. */
export async function migrateInstallHome(installRoot: string): Promise<void> {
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
}

/** Take the install lock, or say why that is not possible. Returns its release. */
export function lockInstall(installRoot: string): () => void {
  const problem = neededLinkProblem(installRoot);
  if (problem) throw new Error(problem);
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

/** Install oma-code when it is missing; it needs nothing in the project. */
export async function setUpOmaCode(
  onProgress: (message: string) => void,
): Promise<CodeProviderSetup> {
  const own = process.env.OMA_CODE_BIN;
  try {
    if (!own) await installOmaCode(onProgress);
    else if (!findOmaCode())
      throw new Error(`OMA_CODE_BIN names ${own}, which does not exist.`);
    return { ready: true, notes: [] };
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    return {
      ready: false,
      notes: [reason, "Without oma-code, agents use their own search."],
    };
  }
}

/**
 * Install the oma-code of an OMA that was updated just now. It goes on after
 * this process, and when it fails the next `oma update` says why.
 */
export function installOmaCodeDetached(root: string): void {
  const child = startOmaDetached(["code", "install"], root);
  child.once("error", () => {});
  child.unref();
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
