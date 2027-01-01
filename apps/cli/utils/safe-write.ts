import { randomUUID } from "node:crypto";
import * as fs from "node:fs";
import * as path from "node:path";
import { resolveSafeWriteBackup } from "../io/backup.js";
import { safeGetInstallRoot } from "../platform/install-context.js";
import { isDefinition } from "./definition-link.js";
import { linkTextInTheWay } from "./link-text.js";

const BACKUP_RETENTION = 3;

/**
 * Files owned by a vendor CLI that oma must never overwrite, by basename.
 * `.claude.json` holds Claude Code's sign-in, settings and session data.
 */
export const FORBIDDEN_VENDOR_FILES: ReadonlySet<string> = new Set([
  ".claude.json",
]);

/** {@link safeWriteFile} for a JSON value: 2-space indent, trailing newline. */
export function safeWriteJson(targetPath: string, value: unknown): void {
  safeWriteFile(targetPath, `${JSON.stringify(value, null, 2)}\n`);
}

export interface AtomicWriteOptions {
  /** Mode for the file, e.g. `0o755`; by default an existing file keeps its own. */
  mode?: number;
}

/**
 * Follow a symlinked target to the file it points at. A rename would replace
 * the link, and users link vendor docs together (`AGENTS.md` → `CLAUDE.md`).
 */
function resolveWriteTarget(targetPath: string): string {
  try {
    if (!fs.lstatSync(targetPath).isSymbolicLink()) return targetPath;
    return fs.existsSync(targetPath)
      ? fs.realpathSync(targetPath)
      : path.resolve(path.dirname(targetPath), fs.readlinkSync(targetPath));
  } catch {
    return targetPath; // Nothing there yet.
  }
}

/** What Windows answers while another process has one of the files open. */
const IN_USE_ON_WINDOWS = ["EPERM", "EACCES", "EBUSY"];
const IN_USE_MS = 500;
const sleeper = new Int32Array(new SharedArrayBuffer(4));

/**
 * Windows does not replace a file at the moment another process reads it, such
 * as a hook that polls it or a virus scanner. That is over in milliseconds.
 */
function replaceFile(tmpPath: string, finalPath: string): void {
  const deadline = performance.now() + IN_USE_MS;
  for (;;) {
    try {
      fs.renameSync(tmpPath, finalPath);
      return;
    } catch (err) {
      const inUse =
        process.platform === "win32" &&
        IN_USE_ON_WINDOWS.includes((err as NodeJS.ErrnoException).code ?? "");
      if (!inUse || performance.now() >= deadline) throw err;
      Atomics.wait(sleeper, 0, 0, 10);
    }
  }
}

/**
 * Atomically write a file through a sibling temp file and a rename, without a
 * backup. For files oma can regenerate; use `safeWriteFile` for config that a
 * user or vendor owns. Where Git wrote a link as text, at the path or above it,
 * nothing is written: `linkTextsMessage` tells the user at the end.
 */
export function atomicWriteFileSync(
  targetPath: string,
  content: string | Buffer,
  options: AtomicWriteOptions = {},
): void {
  const finalPath = resolveWriteTarget(targetPath);
  if (linkTextInTheWay(finalPath)) return;
  // A single host settings file or wrapper can itself be a link. Keep writes
  // to OMA's own configuration (including a linked config) working.
  if (finalPath !== targetPath) {
    const root = safeGetInstallRoot();
    if (
      !path
        .resolve(targetPath)
        .startsWith(path.resolve(root, ".agents") + path.sep) &&
      isDefinition(root, finalPath)
    )
      return;
  }
  const { dir, base } = path.parse(finalPath);
  const tmpPath = path.join(dir, `.${base}.tmp-${randomUUID()}`);
  // The swap creates a new file. A settings file the user locked down (0600)
  // must not come back readable by everyone.
  const existing = fs.statSync(finalPath, { throwIfNoEntry: false });
  const mode = options.mode ?? (existing && existing.mode & 0o777);
  fs.mkdirSync(dir, { recursive: true });
  try {
    fs.writeFileSync(tmpPath, content, { encoding: "utf-8", mode });
    // A restrictive umask would drop the executable bit off hook wrappers.
    if (mode !== undefined) fs.chmodSync(tmpPath, mode);
    replaceFile(tmpPath, finalPath);
  } catch (err) {
    fs.rmSync(tmpPath, { force: true });
    throw err;
  }
}

/** Preserve distinct snapshots even when the clock does not advance. */
let lastBackupTimestamp = 0;

/** Existing backups of a file, newest first. */
export function listBackups(targetPath: string): string[] {
  const { dir, prefix } = resolveSafeWriteBackup(targetPath);
  return (fs.existsSync(dir) ? fs.readdirSync(dir) : [])
    .filter((name) => name.startsWith(prefix))
    .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }))
    .map((name) => path.join(dir, name));
}

/** Copy to a new backup name; one that another process took is left alone. */
function copyBackup(targetPath: string, dir: string, prefix: string): void {
  lastBackupTimestamp = Math.max(Date.now(), lastBackupTimestamp + 1);
  const name = `${prefix}${lastBackupTimestamp}-${process.pid}`;
  try {
    fs.copyFileSync(
      targetPath,
      path.join(dir, name),
      fs.constants.COPYFILE_EXCL,
    );
  } catch (err) {
    // A prior process with a reused PID may already own this filename.
    if ((err as NodeJS.ErrnoException).code !== "EEXIST") throw err;
    copyBackup(targetPath, dir, prefix);
  }
}

/** Keep the first copy ever taken and the last few states of `targetPath`. */
function backUp(targetPath: string): void {
  const { dir, prefix, original } = resolveSafeWriteBackup(targetPath);
  fs.mkdirSync(dir, { recursive: true });
  if (!fs.existsSync(original)) fs.copyFileSync(targetPath, original);
  copyBackup(targetPath, dir, prefix);
}

function pruneBackups(targetPath: string): void {
  for (const old of listBackups(targetPath).slice(BACKUP_RETENTION)) {
    try {
      fs.unlinkSync(old);
    } catch {
      // Best-effort: another process may hold or have removed it.
    }
  }
}

/** Atomic write for config that a user or vendor owns, with a backup trail. */
export function safeWriteFile(targetPath: string, content: string): void {
  const basename = path.basename(targetPath);
  if (FORBIDDEN_VENDOR_FILES.has(basename)) {
    throw new Error(
      `safeWriteFile: refusing to write ${basename} — vendor-owned file (FORBIDDEN_VENDOR_FILES). targetPath=${targetPath}`,
    );
  }
  if (linkTextInTheWay(targetPath)) return;
  if (fs.existsSync(targetPath)) backUp(targetPath);
  atomicWriteFileSync(targetPath, content);
  pruneBackups(targetPath);
}
