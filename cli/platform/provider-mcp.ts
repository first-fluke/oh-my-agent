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
import { loadProviders } from "../utils/providers.js";
import { isRecord } from "../utils/type-guards.js";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  type BrowserMcpTarget,
  piAgentDir,
  reconciliationMcpTargets,
} from "../vendors/browser-mcp-targets.js";
import { refreshSerenaEntry, serenaMcpEntry } from "../vendors/serena.js";

/** A stdio server in the form this host's config file uses. */
function nativeEntry(
  target: BrowserMcpTarget,
  server: { command: string; args: string[] },
): Record<string, unknown> {
  if (target.entry === "opencode")
    return {
      type: "local",
      command: [server.command, ...server.args],
      enabled: true,
    };
  if (target.entry === "copilot")
    return { type: "local", ...server, tools: ["*"] };
  return target.entry === "stdio" ? { type: "stdio", ...server } : server;
}

/** Only native projections are changed. The shipped .agents/mcp.json stays the default template. */
export function syncProviderMcp(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions & { prepare?: boolean } = {},
): string[] {
  const providers = loadProviders(root);
  const selected = providers.code_intelligence;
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
    if (saved !== undefined && !isRecord(saved))
      throw new Error(`Invalid provider MCP backup for ${target.path}`);
    const serenaKey = [...target.keys, "serena"];
    const gortexKey = [...target.keys, "gortex"];
    const serena = nativeEntry(target, serenaMcpEntry("ide", mode));
    let doc: ReturnType<typeof browserMcpDocument>;
    let current: unknown;
    try {
      doc = browserMcpDocument(target);
      current = doc.get(serenaKey);
    } catch (error) {
      if (refreshExisting) continue;
      throw error;
    }
    if (refreshExisting) {
      if (!isRecord(current)) continue;
      const updated = refreshSerenaEntry(current, serena, mode);
      if (updated === current) continue;
      for (const key of Object.keys(updated))
        doc.set([...serenaKey, key], updated[key]);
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
        isRecord(restored)
          ? refreshSerenaEntry(restored, serena, mode)
          : restored,
      );
      doc.set(gortexKey, isRecord(saved) ? saved.gortex : undefined);
      delete state[target.path];
    }
    const change = doc.result();
    if (change) changes.push(change);
  }
  if (selected === "gortex" && vendors.includes("pi")) {
    const path = options.global
      ? join(piAgentDir(options.home ?? homedir()), "settings.json")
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
  // Standalone Bun hooks cannot import the CLI's dependency tree. Keep their
  // raw-event path local when a different memory provider is selected.
  const selectionPath = join(
    root,
    ".agents",
    "state",
    "provider-selection.json",
  );
  const selection = `${JSON.stringify(providers)}\n`;
  if (
    (providers.semantic_memory !== "agentmemory" ||
      existsSync(selectionPath)) &&
    (!existsSync(selectionPath) ||
      readFileSync(selectionPath, "utf8") !== selection)
  ) {
    changes.push({ path: selectionPath, content: selection });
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
