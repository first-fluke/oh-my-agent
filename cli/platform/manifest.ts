import { existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { safeReadJson } from "../utils/safe-json.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { INSTALLED_SKILLS_DIR } from "./skills-installer.js";

const versionFilePath = (targetDir: string) =>
  join(targetDir, INSTALLED_SKILLS_DIR, "_version.json");

const readVersionFile = (targetDir: string) =>
  safeReadJson<Record<string, unknown>>(versionFilePath(targetDir));

export async function getLocalVersion(
  targetDir: string,
): Promise<string | null> {
  const version = readVersionFile(targetDir)?.version;
  return typeof version === "string" ? version : null;
}

/**
 * Read the install mode ("project" | "global") stamped into `_version.json`.
 * Returns null if `_version.json` is absent or pre-dates schemaVersion=2
 * (in which case the install is implicitly project mode — backfilled by
 * migration 012 on next install/update).
 */
export function readVersionInstallMode(
  targetDir: string,
): "project" | "global" | null {
  const mode = readVersionFile(targetDir)?.mode;
  return mode === "project" || mode === "global" ? mode : null;
}

/**
 * Read the schemaVersion of the local `_version.json`. Returns 0 when the
 * file is missing, 1 when the legacy shape (only `version`) is present,
 * and 2+ for current installs that include `mode`/`installedAt`.
 */
export function readVersionSchemaVersion(targetDir: string): number {
  const file = readVersionFile(targetDir);
  if (!file) return 0;
  return typeof file.schemaVersion === "number" ? file.schemaVersion : 1;
}

export function getNeedsReconcile(targetDir: string): boolean {
  return readVersionFile(targetDir)?.needsReconcile === true;
}

/** Best-effort: without a readable record there is nothing to flag. */
export function setNeedsReconcile(targetDir: string, value: boolean): void {
  const file = readVersionFile(targetDir);
  if (!file) return;
  if (value) file.needsReconcile = true;
  else delete file.needsReconcile;
  atomicWriteFileSync(
    versionFilePath(targetDir),
    JSON.stringify(file, null, 2),
  );
}

export function hasInstalledProject(targetDir: string): boolean {
  const skillsDir = join(targetDir, INSTALLED_SKILLS_DIR);
  if (!existsSync(skillsDir)) return false;

  const installationMarkers = [
    join(targetDir, ".agents", "oma-config.yaml"),
    join(targetDir, ".agents", "mcp.json"),
    join(targetDir, ".agents", "workflows"),
    join(targetDir, ".agents", "skills", "_version.json"),
  ];

  return installationMarkers.some((path) => existsSync(path));
}

export const VERSION_FILE_SCHEMA_VERSION = 2 as const;

export type VersionFile = {
  schemaVersion: number;
  version: string;
  mode?: "project" | "global";
  installedAt?: string;
  needsReconcile?: boolean;
};

/**
 * Save `_version.json` with the version and (optionally) the install mode +
 * timestamp. Preserves any unrelated fields already in the file
 * (e.g., `needsReconcile`).
 *
 * @param mode — when supplied, stamps `schemaVersion: 2` + `mode` + `installedAt`.
 *               When omitted, leaves existing `mode`/`installedAt` intact
 *               (used by code paths that only know the version, not the mode).
 */
export async function saveLocalVersion(
  targetDir: string,
  version: string,
  mode?: "project" | "global",
): Promise<void> {
  const versionFile = versionFilePath(targetDir);
  mkdirSync(dirname(versionFile), { recursive: true });

  const next: VersionFile = {
    ...(readVersionFile(targetDir) as Partial<VersionFile> | null),
    schemaVersion: VERSION_FILE_SCHEMA_VERSION,
    version,
  };
  if (mode !== undefined) {
    next.mode = mode;
    next.installedAt = new Date().toISOString();
  }

  atomicWriteFileSync(versionFile, `${JSON.stringify(next, null, 2)}\n`);
}
