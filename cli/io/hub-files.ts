import { randomUUID } from "node:crypto";
import {
  closeSync,
  existsSync,
  fsyncSync,
  lstatSync,
  mkdirSync,
  openSync,
  readFileSync,
  realpathSync,
  renameSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { homedir, platform, userInfo } from "node:os";
import { dirname, join } from "node:path";
import { checkWindowsHubPath } from "./hub-win32.js";

export function accountHome() {
  // Node obtains the Windows profile from GetUserProfileDirectoryW for the
  // process token. Never select a policy or key using USERPROFILE or OMA_HOME.
  const home = userInfo().homedir;
  if (
    !home ||
    home !== homedir() ||
    (platform() === "win32" && !/^[a-z]:\\/i.test(home))
  )
    throw new Error("Hub requires the account home");
  return home;
}

export function checkHubProfile(path: string, slot: string) {
  const home = accountHome();
  if (path !== join(home, ".oma", "u", slot))
    throw new Error("Hub requires the default local profile store");
  if (platform() === "win32") {
    const file = join(path, "profile.json");
    checkWindowsHubPath(home, file, "profile-file");
    const stat = lstatSync(file);
    if (!stat.isFile() || stat.isSymbolicLink() || stat.nlink !== 1)
      throw new Error("Unsafe Windows profile file");
  }
  if (realpathSync(path) !== path) throw new Error("Unsafe local profile path");
}

function privateDirectory(path: string, root: boolean) {
  if (platform() === "win32")
    checkWindowsHubPath(accountHome(), path, root ? "root" : "directory");
  const stat = lstatSync(path);
  const uid = userInfo().uid;
  if (
    !stat.isDirectory() ||
    stat.isSymbolicLink() ||
    realpathSync(path) !== path ||
    (platform() !== "win32" &&
      (uid < 0 || stat.uid !== uid || (stat.mode & 0o077) !== 0))
  )
    throw new Error("Unsafe hub directory");
}

export function privateHubDir(): string {
  const root = join(accountHome(), ".oma-hub");
  privateDirectory(root, true);
  for (let dir = root; dir !== dirname(dir); dir = dirname(dir))
    if (existsSync(join(dir, ".git")))
      throw new Error("Hub storage inside a checkout");
  return root;
}

export function privateQueue(directory: string, create = false): boolean {
  if (dirname(directory) !== privateHubDir())
    throw new Error("Unexpected hub queue");
  if (!lstatSync(directory, { throwIfNoEntry: false })) {
    if (!create) return false;
    try {
      mkdirSync(directory, { mode: 0o700 });
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    }
  }
  privateDirectory(directory, false);
  return true;
}

// lstat also observes dangling symlinks. A permission error must never look
// like a missing cache, which would lose the high-water mark for a closure.
export function hasPrivateFile(path: string, limit: number): boolean {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat) return false;
  if (
    !stat.isFile() ||
    stat.isSymbolicLink() ||
    stat.nlink !== 1 ||
    stat.size > limit
  )
    throw new Error("Unsafe hub file");
  if (platform() === "win32") {
    checkWindowsHubPath(accountHome(), path, "file");
  } else {
    const uid = userInfo().uid;
    if (uid < 0 || stat.uid !== uid || (stat.mode & 0o077) !== 0)
      throw new Error("Unsafe hub permissions");
  }
  return true;
}

export function readPrivate(path: string, limit: number): string {
  if (!hasPrivateFile(path, limit)) throw new Error("Missing hub file");
  return readFileSync(path, "utf8");
}

export function prepareHubWrite(path: string) {
  const parent = dirname(path);
  if (parent !== privateHubDir()) privateQueue(parent, true);
  hasPrivateFile(path, Number.MAX_SAFE_INTEGER);
}

export function writeHubJson(path: string, value: unknown) {
  prepareHubWrite(path);
  // Open a new file exclusively. Verify the inherited DACL before writing
  // even the first byte, then publish the same file by atomic rename.
  const temp = `${path}.${randomUUID()}.tmp`;
  const fd = openSync(temp, "wx", 0o600);
  try {
    try {
      if (!hasPrivateFile(temp, 0)) throw new Error("Missing hub state");
      writeFileSync(fd, `${JSON.stringify(value)}\n`, "utf8");
      fsyncSync(fd);
    } finally {
      closeSync(fd);
    }
    renameSync(temp, path);
  } catch (error) {
    unlinkSync(temp);
    throw error;
  }
  if (platform() === "win32") return;
  const parent = openSync(dirname(path), "r");
  try {
    fsyncSync(parent);
  } catch (error) {
    if (
      !["EINVAL", "EPERM", "EISDIR"].includes(
        (error as NodeJS.ErrnoException).code ?? "",
      )
    )
      throw error;
  } finally {
    closeSync(parent);
  }
}
