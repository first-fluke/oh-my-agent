import { existsSync, realpathSync, unlinkSync } from "node:fs";
import { dirname, join } from "node:path";
import { serenaTransportMode } from "../utils/config.js";
import { warnUnmergeable } from "../utils/merge-read.js";
import { loadProviders } from "../utils/providers.js";
import { safeReadJson } from "../utils/safe-json.js";
import { safeWriteFile } from "../utils/safe-write.js";
import { isRecord } from "../utils/type-guards.js";
import { RECOMMENDED_CHROME_DEVTOOLS_MCP } from "../vendors/browser-mcp.js";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  type BrowserMcpTarget,
  browserMcpTargets,
  nativeEntry,
} from "../vendors/browser-mcp-targets.js";
import { OMA_CODE_SERVER, omaCodeMcpEntry } from "../vendors/oma-code.js";
import { holdsKeyOrReference, remoteEntry } from "../vendors/remote-mcp.js";
import { refreshSerenaEntry, serenaMcpEntry } from "../vendors/serena.js";

const TRANSPORT_KEYS = ["command", "url", "httpUrl", "tcp", "serverUrl"];

const hasTransport = (server: unknown): server is Record<string, unknown> =>
  isRecord(server) &&
  TRANSPORT_KEYS.some((key) => typeof server[key] === "string");

/** Null when the file is broken: user servers live there, so it is left alone. */
function openConfig(
  target: BrowserMcpTarget,
): ReturnType<typeof browserMcpDocument> | null {
  try {
    const doc = browserMcpDocument(target);
    const servers = doc.get(target.keys);
    if (servers !== undefined && !isRecord(servers))
      throw new Error(`${target.keys.join(".")} is not an object`);
    return doc;
  } catch (error) {
    warnUnmergeable(
      target.path,
      error instanceof Error ? error.message : String(error),
    );
    return null;
  }
}

/**
 * The host's own form of an address. agy takes few other fields, and no headers
 * that hold a key or a reference.
 */
function catalogEntry(target: BrowserMcpTarget, server: unknown): unknown {
  if (!isRecord(server)) return server;
  const remote = remoteEntry(target, server);
  if (target.entry !== "antigravity") return { ...server, ...remote };
  const { command, args, env } = server;
  const headers = holdsKeyOrReference(server) ? undefined : remote?.headers;
  return Object.fromEntries(
    Object.entries({ command, args, env, ...remote, headers }).filter(
      ([, value]) => value !== undefined,
    ),
  );
}

/**
 * Register oma's MCP servers with the selected hosts: the code server,
 * chrome-devtools and, for some hosts, the servers of `.agents/mcp.json`. A
 * server the user configured stays; only a Serena launcher oma wrote is brought
 * up to date. Returns the files that changed.
 */
export function seedHostMcp(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions = {},
): string[] {
  const templatePath = join(root, ".agents", "mcp.json");
  const template = safeReadJson<Record<string, unknown>>(templatePath);
  const catalog = isRecord(template?.mcpServers) ? template.mcpServers : {};
  const usesOmaCode = loadProviders(root).code_intelligence === "oma-code";
  const serena = serenaMcpEntry("ide", serenaTransportMode(root));
  const targets = browserMcpTargets(root, vendors, options);
  const written: string[] = [];

  for (const target of targets) {
    const { seed } = target;
    if (!seed) continue;
    // Old releases linked Cursor's file to the template; do not write to that.
    if (
      !options.dryRun &&
      existsSync(target.path) &&
      existsSync(templatePath) &&
      realpathSync(target.path) === realpathSync(templatePath)
    )
      unlinkSync(target.path);
    const doc = openConfig(target);
    if (!doc) continue;
    // Entries earlier releases wrote to a file the host does not read (Kiro).
    const legacy = targets.find(
      ({ path, removeOnly }) =>
        removeOnly && dirname(path) === dirname(target.path),
    );
    const legacyDoc = legacy && openConfig(legacy);

    for (const [name, server] of Object.entries(seed.catalog ? catalog : {})) {
      const key = [...target.keys, name];
      // A Context7 entry in the host's file is the user's.
      const keep = seed.catalog === "missing" || name === "context7";
      if (name !== "serena" && !(keep && doc.get(key) !== undefined))
        doc.set(key, catalogEntry(target, server));
    }
    const servers = [
      usesOmaCode
        ? {
            name: OMA_CODE_SERVER,
            launcher: omaCodeMcpEntry(),
            extra: seed.code ?? {},
          }
        : { name: "serena", launcher: serena, extra: seed.serena },
      {
        name: "chrome-devtools",
        launcher: RECOMMENDED_CHROME_DEVTOOLS_MCP,
        extra: seed.chrome,
      },
    ];
    for (const { name, launcher, extra } of servers) {
      if (!extra) continue;
      const key = [...target.keys, name];
      const entry = nativeEntry(target, launcher);
      const existing = doc.get(key) ?? legacyDoc?.get(key);
      doc.set(
        key,
        hasTransport(existing)
          ? refreshSerenaEntry(existing, entry)
          : { ...(isRecord(existing) ? existing : {}), ...entry },
      );
      for (const [field, value] of Object.entries(extra))
        if (doc.get([...key, field]) === undefined)
          doc.set([...key, field], value);
      legacyDoc?.set(key, undefined);
    }
    if (legacy && legacyDoc) {
      const left = legacyDoc.get(legacy.keys);
      if (isRecord(left) && Object.keys(left).length === 0)
        legacyDoc.set(legacy.keys, undefined);
    }

    for (const change of [doc.result(), legacyDoc?.result()]) {
      if (!change) continue;
      if (!options.dryRun) safeWriteFile(change.path, change.content);
      written.push(change.path);
    }
  }
  return written;
}
