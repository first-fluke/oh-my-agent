/**
 * The links that Git wrote as text where OMA fills something for a host. OMA
 * leaves each one as it is (`utils/link-text.ts`), and says at the end of a
 * command which ones there are and what helps.
 */
import { homedir } from "node:os";
import { basename, dirname, join, relative, resolve } from "node:path";
import { isOpencodeFamily } from "../../../packages/vendors/opencode-family.js";
import {
  AGENTS_BACKUP_DIR,
  AGENTS_DIR,
  AGENTS_SKILLS_DIR,
  AGENTS_STATE_DIR,
} from "../constants/paths.js";
import { hookAndRoleHosts } from "../constants/vendors.js";
import { OMA_HOOKS_DIR } from "../io/git-hooks.js";
import type { CliVendor } from "../types/index.js";
import { hostPath } from "../utils/host-folder.js";
import { joinNames } from "../utils/join-names.js";
import {
  linksInGit,
  linkTextAtFolder,
  linkTextInTheWay,
  linkTextTarget,
} from "../utils/link-text.js";
import { browserMcpTargets } from "../vendors/browser-mcp-targets.js";
import { vendorAgentsTarget } from "./agent-composer.js";
import { HOOK_VARIANTS } from "./hooks-composer/variants.js";
import { safeGetInstallMode } from "./install-context.js";
import { entryLabel } from "./old-host-entries.js";
import {
  opencodeFamilyConfigDir,
  opencodeFamilyConfigPath,
} from "./opencode-plugin-composer.js";
import { vendorDocFile } from "./rules.js";
import { inside } from "./skills-installer/persistent-source.js";
import { hostSkillsDir, isHookVendor } from "./skills-installer/vendor-dirs.js";

export interface LinkText {
  /** Below the project with `/`, any other path with `~`. */
  path: string;
  /** Where the link leads, written the same way. */
  target: string;
  /** Who does not see what is there. */
  readers: string[];
  /** Whether OMA fills what the link leads to. */
  filled: boolean;
}

interface Places {
  folders: string[];
  files: string[];
}

/** OMA's own folders that a host's files are made from. */
const DEFINITION_DIRS = [
  `${AGENTS_DIR}/agents`,
  `${AGENTS_DIR}/hooks`,
  `${AGENTS_DIR}/rules`,
  `${AGENTS_DIR}/workflows`,
];
/** OMA's own folders without which it does not work, and its settings. */
const NEEDED_DIRS = [AGENTS_SKILLS_DIR, AGENTS_STATE_DIR, AGENTS_BACKUP_DIR];
const SETTINGS = `${AGENTS_DIR}/oma-config.yaml`;

/** What no other list names, as paths in a project. */
const OTHER_PLACES: Partial<Record<CliVendor, Partial<Places>>> = {
  claude: { folders: [".claude/rules"], files: ["CLAUDE.md"] },
  copilot: { folders: [".github/copilot"] },
  cursor: { folders: [".cursor/rules"] },
  minimax: { folders: [".minimax"] },
  pi: { folders: [".pi/extensions/oma"], files: [".pi/settings.json"] },
};

/** Where OMA writes for one host. */
function hostPlaces(root: string, host: CliVendor): Places {
  const global = safeGetInstallMode() === "global";
  const nativeRoot = global ? homedir() : root;
  const at = (path: string) => hostPath(nativeRoot, path, global);
  const folders = [hostSkillsDir(host, root)];
  const files = browserMcpTargets(root, [host], { global, linkTexts: true })
    .filter(({ vendor }) => vendor !== undefined)
    .map(({ path }) => path);

  const roles = vendorAgentsTarget(root, nativeRoot, host);
  if (roles) folders.push(roles.dir);
  const hooks = isHookVendor(host) ? HOOK_VARIANTS[host] : undefined;
  if (hooks && !hooks.homeOnly) {
    folders.push(at(hooks.hookDir));
    files.push(at(hooks.settingsFile));
  }
  if (isOpencodeFamily(host)) {
    const dir = opencodeFamilyConfigDir(nativeRoot, host);
    folders.push(join(dir, "plugins", "oma"));
    files.push(opencodeFamilyConfigPath(dir, host));
  }
  const document = vendorDocFile(host);
  if (document) files.push(join(nativeRoot, document));
  const other = OTHER_PLACES[host];
  folders.push(...(other?.folders ?? []).map(at));
  files.push(...(other?.files ?? []).map(at));
  return { folders, files };
}

/** The texts in the places of OMA itself and of the selected `hosts`. */
export function findLinkTexts(
  root: string,
  hosts: readonly CliVendor[],
): LinkText[] {
  const global = safeGetInstallMode() === "global";
  const nativeRoot = global ? homedir() : root;
  const readers = new Map<string, Set<string>>();
  const found = new Map<string, Set<string>>();
  const add = (
    map: Map<string, Set<string>>,
    path: string,
    names: Iterable<string>,
  ) => map.set(path, new Set([...(map.get(path) ?? []), ...names]));
  const addPlaces = (reader: string, { folders, files }: Places): void => {
    for (const path of [...folders, ...files]) add(readers, path, [reader]);
    // A file is in the place of a folder, so this holds without Git, too.
    for (const folder of [...folders, ...files.map((file) => dirname(file))]) {
      const text = linkTextAtFolder(folder);
      if (text) add(found, text, [reader]);
    }
  };

  const inRoot = (path: string) => join(root, path);
  addPlaces("OMA", {
    folders: [...NEEDED_DIRS, ...DEFINITION_DIRS].map(inRoot),
    files: [SETTINGS, `${AGENTS_DIR}/mcp.json`].map(inRoot),
  });
  for (const host of hookAndRoleHosts(hosts))
    addPlaces(host, hostPlaces(root, host));
  if (!global)
    addPlaces("Git", {
      folders: [inRoot(OMA_HOOKS_DIR)],
      files: [inRoot(".gitignore")],
    });

  // Git may know the project by another path, so it gets relative ones.
  const places = [...readers.keys()]
    .filter((path) => inside(nativeRoot, path))
    .map((path) => relative(nativeRoot, path));
  for (const name of linksInGit(nativeRoot, places)) {
    const path = resolve(nativeRoot, name);
    if (linkTextTarget(path) === undefined) continue;
    for (const [place, names] of readers)
      if (inside(place, path)) add(found, path, names);
  }

  return [...found].map(([path, names]) => {
    const target = linkTextTarget(path) ?? path;
    // OMA writes a document where the text leads.
    const isDocument = [...hosts.map(vendorDocFile), "CLAUDE.md"].includes(
      basename(path),
    );
    return {
      path: entryLabel(root, path),
      target: entryLabel(root, target),
      readers: [...names],
      filled: isDocument || inside(join(root, AGENTS_DIR), target),
    };
  });
}

/** The commands that make real links of the texts, and what comes after them. */
function realLinksHelp(then: string): string[] {
  return [
    process.platform === "win32"
      ? "To get real links, first turn on Developer Mode in the settings of Windows. Then run in the repository:"
      : "To get real links, run in the repository:",
    "  git config core.symlinks true",
    "  git diff --name-only --relative --diff-filter=T | git checkout --pathspec-from-file=-",
    ...(then ? [`  ${then}`] : []),
    "The second command also undoes what somebody has written into these files, so save that first.",
  ];
}

/** The paths; many of them in one folder become one name. */
function shorten(
  paths: readonly string[],
  many: (count: number, folder: string) => string,
): string {
  const byFolder = new Map<string, string[]>();
  for (const path of new Set(paths)) {
    const folder = path.replace(/[\\/][^\\/]*$/, "");
    byFolder.set(folder, [...(byFolder.get(folder) ?? []), path]);
  }
  return joinNames(
    [...byFolder].flatMap(([folder, names]) =>
      names.length > 5 ? [many(names.length, folder)] : names,
    ),
  );
}

/** The one note for all of them: what is missing, why, and what helps. */
export function linkTextsMessage(
  items: readonly LinkText[],
): string | undefined {
  if (items.length === 0) return undefined;
  const one = items.length === 1;
  const names = [...new Set(items.flatMap(({ readers }) => readers))];
  const paths = shorten(
    items.map(({ path }) => path),
    (count, folder) => `${count} entries in ${folder}`,
  );
  const targets = shorten(
    items.map(({ target }) => target),
    (_count, folder) => folder,
  );
  const filled = items.every((item) => item.filled);
  const ownFolder = items.some(({ path }) =>
    [AGENTS_DIR, ...NEEDED_DIRS, ...DEFINITION_DIRS].includes(path),
  );
  return [
    `Git wrote ${paths} as ${one ? "a text file instead of a link" : "text files instead of links"}, ` +
      `so ${names.length > 4 ? "the hosts" : joinNames(names)} ${names.length === 1 ? "does" : "do"} not see what ${one ? "it leads" : "they lead"} to. ` +
      `OMA left ${one ? "it as it is" : "them as they are"}.`,
    ...(filled
      ? [
          `${one ? "It leads" : "They lead"} to ${targets}, which OMA fills: only the real ${one ? "link is" : "links are"} missing.`,
        ]
      : []),
    ...realLinksHelp(ownFolder ? "oma install" : filled ? "" : "oma link"),
  ].join("\n");
}

/** Why OMA cannot work in `root`: a link that it needs is there as text. */
export function neededLinkProblem(root: string): string | undefined {
  const text =
    NEEDED_DIRS.map((dir) => linkTextAtFolder(join(root, dir))).find(Boolean) ??
    linkTextInTheWay(join(root, SETTINGS));
  if (!text) return undefined;
  return [
    `Git wrote ${entryLabel(root, text)} as a text file instead of a link, and OMA does not work without this link. Nothing was changed.`,
    ...realLinksHelp(""),
    "Then run this command again.",
  ].join("\n");
}
