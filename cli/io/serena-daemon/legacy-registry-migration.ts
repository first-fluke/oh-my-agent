import {
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { omaPaths } from "../../utils/oma-home.js";
import { migrateGlobalServices } from "../global-home-service-migration.js";
import { SERENA_LOCK_STALE_MS } from "../serena-lock.js";
import { omaStateDir, serenaRegistryDirectories } from "./registry.js";

/**
 * `atomicWriteFileSync` writes `.<name>.tmp-<stamp>` next to its target and
 * renames it into place. A process that dies between the two leaves the temp
 * file behind; past the lock-stale window nothing can still be writing it.
 */
const REGISTRY_TEMP_PATTERN = /^\.serena-daemons\.json\.tmp-/;

let dirsOverride: { legacy: string; canonical: string } | null = null;

/** @internal test-only: point the move at a temporary home layout. */
export function _setLegacySerenaMigrationDirsForTests(
  dirs: { legacy: string; canonical: string } | null,
): void {
  dirsOverride = dirs;
}

function isAlive(pid: unknown): boolean {
  if (!Number.isSafeInteger(pid) || (pid as number) <= 0) return false;
  try {
    process.kill(pid as number, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

/**
 * The legacy/canonical pair the move may act on.
 *
 * Only the real home layout qualifies: a test that overrides one directory
 * must never publish receipts into a real OMA home.
 */
function migrationDirs(): { legacy: string; canonical: string } | undefined {
  if (dirsOverride) return dirsOverride;
  const { canonical, legacy } = serenaRegistryDirectories();
  if (!legacy) return undefined;
  if (resolve(legacy) !== resolve(join(homedir(), ".config", "oma")))
    return undefined;
  if (resolve(canonical) !== resolve(omaPaths().serena)) return undefined;
  return { legacy, canonical };
}

/**
 * True when nothing in the legacy registry is alive: no live daemon and no
 * live client. An unreadable or malformed registry counts as busy, so a
 * registry is never moved out from under entries that cannot be inspected.
 */
export function legacySerenaRegistryIsIdle(): boolean {
  const dirs = migrationDirs();
  if (!dirs) return true;
  const registry = join(dirs.legacy, "serena-daemons.json");
  if (!existsSync(registry)) return true;
  let records: unknown;
  try {
    records = JSON.parse(readFileSync(registry, "utf8"));
  } catch {
    return false;
  }
  if (!records || typeof records !== "object" || Array.isArray(records))
    return false;
  for (const record of Object.values(records as Record<string, unknown>)) {
    if (!record || typeof record !== "object" || Array.isArray(record))
      return false;
    const owner = record as { pid?: unknown; clients?: unknown };
    if (isAlive(owner.pid)) return false;
    if (owner.clients === undefined) continue;
    if (!Array.isArray(owner.clients)) return false;
    if (owner.clients.some(isAlive)) return false;
  }
  return true;
}

/**
 * Finish the legacy -> canonical Serena registry move once nothing in the
 * legacy registry is alive.
 *
 * The daemon GC sweep calls this after releasing the registry lock, because
 * the migration takes that same legacy lock itself. Liveness is re-checked
 * here and again by the migration under its own lock, so a daemon that
 * registers in between keeps the registry where it is. Best effort: any
 * failure leaves the legacy files in place and the next sweep retries.
 */
export function migrateLegacySerenaRegistryIfIdle(): void {
  const dirs = migrationDirs();
  if (!dirs || !existsSync(dirs.legacy)) return;
  if (!legacySerenaRegistryIsIdle()) return;
  const homeDir = dirname(dirname(resolve(dirs.legacy)));
  const destinationHome = dirname(dirname(resolve(dirs.canonical)));
  if (resolve(homeDir) === resolve(destinationHome)) return;
  // The body of migrateGlobalServices is synchronous, so the move completes
  // before this returns; the promise only carries the result.
  void migrateGlobalServices({
    homeDir,
    destinationHome,
    areas: ["serena"],
    serenaRegistryVerifiedIdle: true,
  }).catch(() => {
    // Conflicts and deferrals are reported through the migration result; a
    // rejected promise must never surface from a cleanup sweep.
  });
}

/**
 * Remove abandoned registry temp files next to the registries in use. A temp
 * file younger than the lock-stale window belongs to a writer mid-write.
 */
export function sweepStaleRegistryTempFiles(nowMs: number): void {
  const { legacy } = serenaRegistryDirectories();
  const directories = new Set([omaStateDir(), ...(legacy ? [legacy] : [])]);
  for (const directory of directories) {
    let names: string[];
    try {
      names = readdirSync(directory);
    } catch {
      continue;
    }
    for (const name of names) {
      if (!REGISTRY_TEMP_PATTERN.test(name)) continue;
      const file = join(directory, name);
      try {
        if (nowMs - statSync(file).mtimeMs > SERENA_LOCK_STALE_MS)
          rmSync(file, { force: true });
      } catch {
        // Removed concurrently, or unreadable: leave it for the next sweep.
      }
    }
  }
}
