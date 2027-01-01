import { sep } from "node:path";
import { vi } from "vitest";

/** All files by path. Their folders are there, too. */
export const files = new Map<string, string>();

/** Where links lead, by path. Only the end of a path may be one. */
export const links = new Map<string, string>();

/** Every call that would change something; nothing changes. */
export const written = vi.fn();

const below = (folder: string) =>
  [...files.keys(), ...links.keys()].filter((path) =>
    path.startsWith(folder + sep),
  );

function lstat(path: string, options?: { throwIfNoEntry?: boolean }) {
  const isLink = links.has(path);
  const text = files.get(path);
  if (!isLink && text === undefined && below(path).length === 0) {
    if (options?.throwIfNoEntry === false) return undefined;
    throw Object.assign(new Error(`ENOENT: ${path}`), { code: "ENOENT" });
  }
  return {
    isFile: () => text !== undefined,
    isDirectory: () => !isLink && text === undefined,
    isSymbolicLink: () => isLink,
    size: text?.length ?? 0,
    // Two files are never the same one.
    ino: path,
    mode: 0o644,
  };
}

const stat: typeof lstat = (path, options) =>
  lstat(links.get(path) ?? path, options);

const existsSync = (path: string) =>
  stat(path, { throwIfNoEntry: false }) !== undefined;

/** For `vi.mock("node:fs", …)`: the `files` and `links`. */
export const fsInMemory = {
  constants: { COPYFILE_EXCL: 1 },
  lstatSync: lstat,
  statSync: stat,
  existsSync,
  readFileSync: (path: string) => {
    if (!stat(path)?.isFile()) throw new Error(`EISDIR: ${path}`);
    return files.get(path);
  },
  readdirSync: (path: string, options?: { withFileTypes?: boolean }) => {
    if (!stat(path)?.isDirectory()) throw new Error(`ENOTDIR: ${path}`);
    const names = below(path).map(
      (file) => file.slice(path.length + 1).split(sep)[0] ?? "",
    );
    return [...new Set(names)].map((name) =>
      options?.withFileTypes ? { name, ...lstat(path + sep + name) } : name,
    );
  },
  realpathSync: (path: string) => {
    stat(path);
    return path;
  },
  readlinkSync: (path: string) => {
    if (!links.has(path)) throw new Error(`EINVAL: ${path}`);
    return links.get(path);
  },
  mkdirSync: written,
  writeFileSync: written,
  appendFileSync: written,
  copyFileSync: written,
  cpSync: written,
  symlinkSync: written,
  linkSync: written,
  renameSync: written,
  chmodSync: written,
  rmSync: written,
  rmdirSync: written,
  unlinkSync: written,
};
