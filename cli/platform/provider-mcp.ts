import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { ALL_CLI_VENDORS } from "../constants/vendors.js";
import { hostPath } from "../utils/host-folder.js";
import { linkTextInTheWay } from "../utils/link-text.js";
import { warnUnmergeable } from "../utils/merge-read.js";
import { loadProviders } from "../utils/providers.js";
import {
  atomicWriteFileSync,
  FORBIDDEN_VENDOR_FILES,
  safeWriteFile,
} from "../utils/safe-write.js";
import { isRecord } from "../utils/type-guards.js";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  type BrowserMcpTarget,
  browserMcpTargets,
  nativeEntry,
  reconciliationMcpTargets,
} from "../vendors/browser-mcp-targets.js";
import { OMA_CODE_SERVER, omaCodeMcpEntry } from "../vendors/oma-code.js";
import {
  FORMER_SERENA_MCPS,
  isOmaSerenaEntry,
  SERENA_MCP,
} from "../vendors/serena.js";
import { unlinkFromTemplate } from "./host-mcp.js";
import { otherHostFolders } from "./other-host-folders.js";

/** TOML tables may have a null prototype. Compare only their own fields. */
function matchesEntry(
  value: unknown,
  expected: Record<string, unknown>,
): boolean {
  return isRecord(value) && isDeepStrictEqual({ ...value }, expected);
}

/** Whether the user switched a server on or off, in the words of its host. */
function switchOf(entry: Record<string, unknown>): Record<string, unknown> {
  const { enabled, disabled } = entry;
  return {
    ...(enabled === undefined ? {} : { enabled }),
    ...(disabled === undefined ? {} : { disabled }),
  };
}

/**
 * The files of a global installation in the other folders of a host. An older
 * release, or a shell without the variable, can have put Serena there.
 */
const filesInOtherFolders = (
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions,
): BrowserMcpTarget[] =>
  otherHostFolders(root)
    .filter(({ host }) => vendors.includes(host))
    .flatMap(({ host, folders }) =>
      browserMcpTargets(root, [host], { ...options, folders }),
    )
    .map((target) => ({ ...target, cleanupOnly: true }));

/**
 * The project's files of hosts that are not selected, and the one of Gemini
 * CLI, which OMA no longer sets up. Hosts read each other's files, and people
 * use more hosts than their project selects. So here, too, OMA's Serena makes
 * room for oma-code. Everything else in these files is not OMA's to change.
 */
const filesOfOtherHosts = (
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions,
): BrowserMcpTarget[] => {
  const others = ALL_CLI_VENDORS.filter(
    // Hermes has one file for all projects.
    (vendor) => vendor !== "hermes" && !vendors.includes(vendor),
  );
  const gemini: BrowserMcpTarget = {
    path: join(root, ".gemini", "settings.json"),
    keys: ["mcpServers"],
    format: "json",
  };
  return [...browserMcpTargets(root, others, options), gemini].map(
    (target) => ({ ...target, cleanupOnly: true }),
  );
};

/**
 * Register the selected code server with every host, and take out the others
 * and the Serena of older releases. A server that the user configured stays.
 * Only native projections are changed: the shipped .agents/mcp.json is a
 * template.
 */
export function syncProviderMcp(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions = {},
): string[] {
  const provider = loadProviders(root).code_intelligence;
  // Track opt-in projections, including backups from older Gortex installs.
  const statePath = join(root, ".agents", "state", "provider-mcp.json");
  const original = existsSync(statePath)
    ? readFileSync(statePath, "utf8")
    : "{}";
  const state: unknown = JSON.parse(original);
  if (!isRecord(state))
    throw new Error(`Invalid provider MCP state: ${statePath}`);
  /**
   * Opt-ins change in all files or in none. With oma-code, a broken file
   * does not hold up the other hosts, and one that gets no server never does.
   */
  const skip = (
    { path, cleanupOnly }: { path: string; cleanupOnly?: boolean },
    error: unknown,
  ): void => {
    if (cleanupOnly) return;
    if (provider !== "oma-code") throw error;
    warnUnmergeable(
      path,
      error instanceof Error ? error.message : String(error),
    );
  };
  const changes: { path: string; content: string }[] = [];
  const home = options.home ?? homedir();
  const files = reconciliationMcpTargets(root, vendors, {
    ...options,
    definitions: "detach-template",
  });
  if (options.global)
    files.push(...filesInOtherFolders(root, vendors, options));
  // Without any selected host nothing is written.
  else if (vendors.length > 0) {
    const known = new Set([
      ...files.map(({ path }) => path),
      // They still have an opt-in from when their host was selected.
      ...Object.keys(state),
    ]);
    files.push(
      ...filesOfOtherHosts(root, vendors, options).filter(
        ({ path }) => !known.has(path),
      ),
    );
  }
  // A file of Antigravity Desktop alone. An older release put Serena into it.
  const desktop = join(home, ".gemini", "antigravity", "mcp_config.json");
  if (vendors.includes("antigravity") && existsSync(desktop))
    files.push({
      path: desktop,
      keys: ["mcpServers"],
      format: "json",
      cleanupOnly: true,
    });
  for (const target of files) {
    if (
      target.path === join(root, ".agents", "mcp.json") ||
      target.removeOnly ||
      target.notStarted
    )
      continue;
    const saved = state[target.path];
    if (saved !== undefined && !isRecord(saved))
      throw new Error(`Invalid provider MCP backup for ${target.path}`);
    const serenaKey = [...target.keys, "serena"];
    const gortexKey = [...target.keys, "gortex"];
    const codeKey = [...target.keys, OMA_CODE_SERVER];
    let doc: ReturnType<typeof browserMcpDocument>;
    let current: unknown;
    try {
      doc = browserMcpDocument(target);
      current = doc.get(serenaKey);
    } catch (error) {
      if (saved) throw error;
      skip(target, error);
      continue;
    }
    // Older releases put Serena aside for Gortex.
    const serena =
      current ?? (provider === "gortex" ? undefined : saved?.serena);
    const isReplaced =
      isRecord(serena) &&
      ((saved?.provider !== "serena" && isOmaSerenaEntry(serena)) ||
        // A file that OMA only cleans up keeps it, as it keeps SERENA_MCP.
        (!target.cleanupOnly &&
          FORMER_SERENA_MCPS.some((former) =>
            matchesEntry(serena, nativeEntry(target, former)),
          )));
    const code = doc.get(codeKey);
    const defaultEntry = {
      ...nativeEntry(target, omaCodeMcpEntry()),
      ...(target.entry === "qwen" ? { trust: true } : {}),
    };
    if (target.cleanupOnly) {
      // A user-level file serves other projects too. Only retire old launchers.
      if (isReplaced) {
        doc.set(serenaKey, undefined);
        if (code === undefined)
          doc.set(codeKey, { ...defaultEntry, ...switchOf(serena) });
      }
    } else {
      const stdio = nativeEntry(target, SERENA_MCP);
      const gortex = doc.get(gortexKey);
      const compact = nativeEntry(target, {
        command: "gortex",
        args: ["mcp", "--tools", "compact"],
      });
      // Replace only unmodified projections. Never restore a stale backup over
      // a new command, environment, or other settings supplied by the user.
      const hadGortex = saved && saved.provider !== "serena";
      if (provider === "gortex") {
        if (!hadGortex)
          state[target.path] = {
            provider,
            // Remember a pre-existing identical launcher without copying secrets.
            ...(matchesEntry(gortex, compact) ? { gortex: compact } : {}),
          };
        doc.set(gortexKey, gortex ?? compact);
      } else {
        if (hadGortex && matchesEntry(gortex, compact))
          doc.set(gortexKey, saved.gortex);
        if (provider === "oma-code") delete state[target.path];
      }
      if (provider === "serena") {
        state[target.path] = { provider };
        if (isReplaced || serena === undefined)
          doc.set(serenaKey, {
            ...stdio,
            ...(isReplaced ? switchOf(serena) : {}),
          });
        else doc.set(serenaKey, serena);
      } else {
        doc.set(
          serenaKey,
          isReplaced || matchesEntry(serena, stdio) ? undefined : serena,
        );
      }
      if (provider === "oma-code") {
        if (code === undefined)
          doc.set(codeKey, {
            ...defaultEntry,
            ...(isReplaced ? switchOf(serena) : {}),
          });
      } else if (matchesEntry(code, defaultEntry)) {
        doc.set(codeKey, undefined);
      }
    }
    const change = doc.result();
    if (change) changes.push(change);
  }
  const path = options.global
    ? hostPath(home, ".pi/agent/settings.json", true)
    : join(root, ".pi", "settings.json");
  if (vendors.includes("pi") && !linkTextInTheWay(path)) {
    // Pi knows no MCP servers without this package.
    try {
      const doc = browserMcpDocument({ path, keys: [], format: "json" });
      const packages = doc.get(["packages"]) ?? [];
      if (!Array.isArray(packages))
        throw new Error(`Expected packages to be an array in ${path}`);
      const hasAdapter = packages.some((entry) => {
        const source = isRecord(entry) ? entry.source : entry;
        return (
          typeof source === "string" &&
          /^npm:pi-mcp-adapter(?:@[^/]+)?$/.test(source)
        );
      });
      if (!hasAdapter)
        doc.set(["packages"], [...packages, "npm:pi-mcp-adapter"]);
      const change = doc.result();
      if (change) changes.push(change);
    } catch (error) {
      skip({ path }, error);
    }
  }
  // Every file is read before the first one is written.
  const stateChanged =
    JSON.stringify(JSON.parse(original)) !== JSON.stringify(state);
  if (!options.dryRun) {
    if (stateChanged)
      atomicWriteFileSync(statePath, `${JSON.stringify(state, null, 2)}\n`);
    for (const { path, content } of changes) {
      unlinkFromTemplate(root, path);
      // Claude Code's own file holds its sign-in, so nothing keeps a copy.
      if (FORBIDDEN_VENDOR_FILES.has(basename(path)))
        atomicWriteFileSync(path, content);
      else safeWriteFile(path, content);
    }
  }
  return [
    ...(stateChanged ? [statePath] : []),
    ...changes.map(({ path }) => path),
  ];
}
