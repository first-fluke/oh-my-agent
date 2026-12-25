/**
 * The folders of a host that a global installation can have filled besides the
 * one it fills now.
 *
 * A variable such as CLAUDE_CONFIG_DIR can be set in one shell and not in the
 * next one, so the same host can have oma in two folders. The standard folder is
 * known. The ones that a variable named are recorded, so that they are found
 * again when it is not set.
 */
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { isAbsolute, join } from "node:path";
import {
  FOLDER_HOSTS,
  type FolderHost,
  type HostFolders,
  hostFolder,
  isMirror,
  sameFolder,
} from "../utils/host-folder.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { isRecord } from "../utils/type-guards.js";
import { hasMiniMaxHooks } from "../vendors/minimax/hooks.js";
import { hasQoderHooks } from "../vendors/qoder/hooks.js";
import { OMA_HOOK_WRAPPER_FILENAME } from "./hooks-composer/hook-command.js";
import { isOmaWrapperScript } from "./hooks-composer/oma-hook-wrapper.js";
import { findHostWiring } from "./host-wiring.js";
import { safeGetInstallMode } from "./install-context.js";
import { findHostEntries } from "./skills-installer/host-entries.js";
import { inside } from "./skills-installer/persistent-source.js";

export const HOST_FOLDERS_PATH = ".agents/state/host-folders.json";

export interface OtherHostFolder {
  host: FolderHost;
  folder: string;
  /** That folder for `host`; for the other hosts the ones they have now. */
  folders: HostFolders;
}

/** The recorded folders. A record that cannot be read names none. */
function readFolderRecord(
  installRoot: string,
): Partial<Record<FolderHost, string[]>> {
  try {
    const value: unknown = JSON.parse(
      readFileSync(join(installRoot, HOST_FOLDERS_PATH), "utf8"),
    );
    if (!isRecord(value) || !isRecord(value.folders)) return {};
    const { folders } = value;
    return Object.fromEntries(
      FOLDER_HOSTS.map((host) => [
        host,
        [folders[host]]
          .flat()
          .filter(
            (path): path is string =>
              typeof path === "string" && isAbsolute(path),
          ),
      ]),
    );
  } catch {
    return {};
  }
}

/** Remember the folders that the variables name now. */
export function recordHostFolders(installRoot: string): void {
  const record = readFolderRecord(installRoot);
  let changed = false;
  for (const host of FOLDER_HOSTS) {
    const { install, standard } = hostFolder(host);
    const known = record[host] ?? [];
    if (install === standard || known.includes(install)) continue;
    record[host] = [...known, install];
    changed = true;
  }
  if (!changed) return;
  const folders = Object.fromEntries(
    Object.entries(record).filter(([, paths]) => paths.length > 0),
  );
  atomicWriteFileSync(
    join(installRoot, HOST_FOLDERS_PATH),
    `${JSON.stringify({ schemaVersion: 1, folders }, null, 2)}\n`,
  );
}

/** Every such folder that exists, with or without oma in it. */
export function otherHostFolders(installRoot: string): OtherHostFolder[] {
  const record = readFolderRecord(installRoot);
  return FOLDER_HOSTS.flatMap((host) => {
    const { install, standard } = hostFolder(host);
    const seen = [install];
    for (const folder of [standard, ...(record[host] ?? [])]) {
      if (!existsSync(folder) || seen.some((one) => sameFolder(one, folder)))
        continue;
      // What opens in a mirror lies in the standard folder.
      if (folder !== standard && isMirror(folder, standard)) continue;
      seen.push(folder);
    }
    return seen.slice(1).map((folder) => ({
      host,
      folder,
      folders: (other: FolderHost) =>
        other === host ? folder : hostFolder(other).install,
    }));
  });
}

/** The ones of them that hold files of oma, found the way uninstall does it. */
export function otherInstallations(installRoot: string): string[] {
  const home = homedir();
  return otherHostFolders(installRoot)
    .filter(({ host, folder, folders }) => {
      // Qoder and MiniMax Code have an uninstaller of their own; check both
      // their hook registrations and any legacy local oma-hook.sh copy.
      if (host === "qoder" && hasQoderHooks(installRoot, true, folder))
        return true;
      if (host === "minimax" && hasMiniMaxHooks(folder, true)) return true;
      if (
        ["", "hooks"].some((dir) =>
          isOmaWrapperScript(join(folder, dir, OMA_HOOK_WRAPPER_FILENAME)),
        )
      )
        return true;
      return [
        ...findHostEntries(installRoot, folders),
        ...findHostWiring(installRoot, home, true, folders).found.filter(
          (entry) => !entry.removeIfEmpty,
        ),
      ].some(({ path }) => inside(folder, path));
    })
    .map(({ folder }) => folder);
}

/**
 * Every set of user folders in which an installation can have written: the ones
 * that the hosts have now (`undefined`), and for a global installation the ones
 * with each other folder.
 */
export function hostLayouts(installRoot: string): (HostFolders | undefined)[] {
  return safeGetInstallMode() === "global"
    ? [undefined, ...otherHostFolders(installRoot).map((it) => it.folders)]
    : [undefined];
}
