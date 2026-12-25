import { randomUUID } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { serenaTransportMode } from "../utils/config.js";
import { hostPath } from "../utils/host-folder.js";
import { DEFAULT_CODE_PROVIDER, loadProviders } from "../utils/providers.js";
import { isRecord } from "../utils/type-guards.js";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  nativeEntry,
  reconciliationMcpTargets,
} from "../vendors/browser-mcp-targets.js";
import {
  isOmaCodeEntry,
  OMA_CODE_SERVER,
  omaCodeMcpEntry,
} from "../vendors/oma-code.js";
import {
  isOmaSerenaEntry,
  refreshSerenaEntry,
  serenaMcpEntry,
} from "../vendors/serena.js";

/** Whether the user switched a server on or off, in the words of its host. */
function switchOf(entry: Record<string, unknown>): Record<string, unknown> {
  const { enabled, disabled } = entry;
  return {
    ...(enabled === undefined ? {} : { enabled }),
    ...(disabled === undefined ? {} : { disabled }),
  };
}

/** Only native projections are changed. The shipped .agents/mcp.json stays the default template. */
export function syncProviderMcp(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions & { prepare?: boolean } = {},
): string[] {
  const providers = loadProviders(root);
  const selected = providers.code_intelligence;
  const serenaIsGone = DEFAULT_CODE_PROVIDER === "oma-code";
  // Refresh and restore after vendor writers finish, so custom backups survive.
  if (options.prepare && selected === "serena") return [];
  const statePath = join(root, ".agents", "state", "provider-mcp.json");
  const original = existsSync(statePath)
    ? readFileSync(statePath, "utf8")
    : "{}";
  const state: unknown = JSON.parse(original);
  if (!isRecord(state))
    throw new Error(`Invalid provider MCP state: ${statePath}`);
  const mode = serenaTransportMode(root);
  const changes: { path: string; content: string }[] = [];
  for (const target of reconciliationMcpTargets(root, vendors, options)) {
    if (target.path === join(root, ".agents", "mcp.json") || target.removeOnly)
      continue;
    const saved = state[target.path];
    const refreshExisting = selected === "serena" && saved === undefined;
    if (refreshExisting && (target.cleanupOnly || !existsSync(target.path)))
      continue;
    // While projects can choose Serena, a user-level file is theirs too: then
    // undo only what Gortex did.
    const inherited =
      selected === "oma-code" && target.cleanupOnly && saved === undefined;
    if (inherited && !serenaIsGone) continue;
    if (saved !== undefined && !isRecord(saved))
      throw new Error(`Invalid provider MCP backup for ${target.path}`);
    const serenaKey = [...target.keys, "serena"];
    const gortexKey = [...target.keys, "gortex"];
    const codeKey = [...target.keys, OMA_CODE_SERVER];
    const serena = nativeEntry(target, serenaMcpEntry("ide", mode));
    let doc: ReturnType<typeof browserMcpDocument>;
    let current: unknown;
    try {
      doc = browserMcpDocument(target);
      current = doc.get(serenaKey);
    } catch (error) {
      if (refreshExisting || inherited) continue;
      throw error;
    }
    const code = doc.get(codeKey);
    const leavesOmaCode =
      selected !== "oma-code" &&
      !target.cleanupOnly &&
      isRecord(code) &&
      isOmaCodeEntry(code);
    if (leavesOmaCode) doc.set(codeKey, undefined);
    if (refreshExisting) {
      // OMA's Serena comes back where oma-code was.
      const before = current ?? (leavesOmaCode ? serena : undefined);
      const updated = isRecord(before)
        ? refreshSerenaEntry(before, serena)
        : {};
      for (const key of Object.keys(updated))
        doc.set([...serenaKey, key], updated[key]);
    } else if (selected === "oma-code") {
      const before = (isRecord(saved) ? saved.serena : undefined) ?? current;
      // A Serena the user configured stays beside oma-code.
      const replaced =
        (!target.cleanupOnly || serenaIsGone) &&
        isRecord(before) &&
        isOmaSerenaEntry(before);
      doc.set(serenaKey, replaced ? undefined : before);
      if (isRecord(saved)) doc.set(gortexKey, saved.gortex);
      if ((!target.cleanupOnly || replaced) && code === undefined)
        doc.set(codeKey, {
          ...nativeEntry(target, omaCodeMcpEntry()),
          ...(replaced ? switchOf(before) : {}),
        });
      delete state[target.path];
    } else if (selected === "gortex") {
      if (target.cleanupOnly && saved === undefined && current === undefined)
        continue;
      if (saved === undefined)
        state[target.path] = {
          serena: current,
          gortex: doc.get(gortexKey),
        };
      const entry = nativeEntry(target, {
        command: "gortex",
        args: ["mcp", "--tools", "compact"],
      });
      doc.set(serenaKey, undefined);
      if (!target.cleanupOnly) doc.set(gortexKey, doc.get(gortexKey) ?? entry);
    } else {
      const restored =
        (isRecord(saved) ? saved.serena : undefined) ?? current ?? serena;
      doc.set(
        serenaKey,
        isRecord(restored) ? refreshSerenaEntry(restored, serena) : restored,
      );
      doc.set(gortexKey, isRecord(saved) ? saved.gortex : undefined);
      delete state[target.path];
    }
    const change = doc.result();
    if (change) changes.push(change);
  }
  if (selected !== "serena" && vendors.includes("pi")) {
    const path = options.global
      ? hostPath(options.home ?? homedir(), ".pi/agent/settings.json", true)
      : join(root, ".pi", "settings.json");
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
    if (!hasAdapter) doc.set(["packages"], [...packages, "npm:pi-mcp-adapter"]);
    const change = doc.result();
    if (change) changes.push(change);
  }
  const serialized = JSON.stringify(state, null, 2);
  if (JSON.stringify(JSON.parse(original)) !== JSON.stringify(state)) {
    changes.unshift({ path: statePath, content: `${serialized}\n` });
  }
  // Parse every target before making any writes; malformed config cannot partially switch providers.
  if (!options.dryRun)
    for (const change of changes) {
      mkdirSync(dirname(change.path), { recursive: true });
      // Rename onto the native path so a legacy symlink cannot mutate the SSOT template.
      const temporary = `${change.path}.${randomUUID()}.tmp`;
      try {
        writeFileSync(temporary, change.content, { mode: 0o600 });
        renameSync(temporary, change.path);
      } finally {
        rmSync(temporary, { force: true });
      }
    }
  return changes.map((change) => change.path);
}
