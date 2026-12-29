import { sep } from "node:path";
import { vi } from "vitest";

/** All files by path. Their folders are there, too. */
export const files = new Map<string, string>();

/** Every call that would change something; nothing changes. */
export const written = vi.fn();

const below = (folder: string) =>
  [...files.keys()].filter((file) => file.startsWith(folder + sep));

function stat(path: string, options?: { throwIfNoEntry?: boolean }) {
  const text = files.get(path);
  if (text === undefined && below(path).length === 0) {
    if (options?.throwIfNoEntry === false) return undefined;
    throw Object.assign(new Error(`ENOENT: ${path}`), { code: "ENOENT" });
  }
  return {
    isFile: () => text !== undefined,
    isDirectory: () => text === undefined,
    isSymbolicLink: () => false,
    size: text?.length ?? 0,
    mode: 0o644,
  };
}

const existsSync = (path: string) =>
  stat(path, { throwIfNoEntry: false }) !== undefined;

/** For `vi.mock("node:fs", …)`: the `files`, without links. */
export const fsInMemory = {
  constants: { COPYFILE_EXCL: 1 },
  lstatSync: stat,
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
      options?.withFileTypes ? { name, ...stat(path + sep + name) } : name,
    );
  },
  realpathSync: (path: string) => {
    stat(path);
    return path;
  },
  readlinkSync: (path: string) => {
    throw new Error(`EINVAL: ${path}`);
  },
  mkdirSync: written,
  writeFileSync: written,
  appendFileSync: written,
  copyFileSync: written,
  cpSync: written,
  symlinkSync: written,
  renameSync: written,
  chmodSync: written,
  rmSync: written,
  rmdirSync: written,
  unlinkSync: written,
};
