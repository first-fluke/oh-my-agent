import { createHash } from "node:crypto";
import { existsSync, realpathSync, unlinkSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { toPosixPath } from "../utils/fs-utils.js";
import { warnUnmergeable } from "../utils/merge-read.js";
import { safeReadJson } from "../utils/safe-json.js";
import { atomicWriteFileSync, safeWriteFile } from "../utils/safe-write.js";
import { isRecord } from "../utils/type-guards.js";
import { RECOMMENDED_CHROME_DEVTOOLS_MCP } from "../vendors/browser-mcp.js";
import { browserMcpDocument } from "../vendors/browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  type BrowserMcpTarget,
  browserMcpTargets,
  nativeEntry,
} from "../vendors/browser-mcp-targets.js";
import { OMA_CODE_SERVER } from "../vendors/oma-code.js";
import { holdsKeyOrReference, remoteEntry } from "../vendors/remote-mcp.js";
import { isOmaSerenaEntry } from "../vendors/serena.js";

const TRANSPORT_KEYS = ["command", "url", "httpUrl", "tcp", "serverUrl"];

const hasTransport = (server: unknown): server is Record<string, unknown> =>
  isRecord(server) &&
  TRANSPORT_KEYS.some((key) => typeof server[key] === "string");

/** SHA-256 of the JSON text of an entry, so that no key is written down. */
function hash(text: string): string {
  return createHash("sha256").update(text).digest("hex");
}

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

/** Servers that provider-mcp.ts registers. Older templates name Serena. */
const CODE_SERVERS = [OMA_CODE_SERVER, "serena", "gortex"];

/**
 * Old releases linked Cursor's file to the template. Such a link goes away
 * before a write, so that the template stays as it is.
 */
export function unlinkFromTemplate(root: string, path: string): void {
  const template = join(root, ".agents", "mcp.json");
  if (
    path !== template &&
    existsSync(path) &&
    existsSync(template) &&
    realpathSync(path) === realpathSync(template)
  )
    unlinkSync(path);
}

/** Normalize saved ledger keys to POSIX separators (migrating Windows `\` keys). */
const normalizeLedgerKey = (key: string): string =>
  toPosixPath(key).replaceAll("\\", "/");

/**
 * Register what the selected hosts get beside the code server: chrome-devtools
 * and, for some hosts, the servers of `.agents/mcp.json`. A server the user
 * configured stays. A server oma copied is taken out when it leaves
 * `.agents/mcp.json`, unless the user changed its entry or the file cannot be
 * read. Returns the files that changed.
 */
export function seedHostMcp(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions = {},
): string[] {
  const template = safeReadJson<Record<string, unknown>>(
    join(root, ".agents", "mcp.json"),
  );
  // A template that is missing or broken takes nothing out.
  const readable = isRecord(template);
  const catalog = isRecord(template?.mcpServers) ? template.mcpServers : {};
  const targets = browserMcpTargets(root, vendors, options);
  const written: string[] = [];
  // SHA-256 of what oma copied into each host file, by path relative to the
  // project.
  const ledgerPath = join(root, ".agents", "state", "host-mcp.json");
  const saved: unknown = safeReadJson(ledgerPath);
  const copied: Record<string, Record<string, unknown>> = {};
  if (isRecord(saved)) {
    // Load legacy backslash keys first so newer POSIX keys take precedence.
    const entries = Object.entries(saved).sort(
      ([a], [b]) =>
        Number(a === normalizeLedgerKey(a)) -
        Number(b === normalizeLedgerKey(b)),
    );
    for (const [key, value] of entries) {
      if (!isRecord(value)) continue;
      const file = normalizeLedgerKey(key);
      copied[file] = { ...copied[file], ...value };
    }
  }

  for (const target of targets) {
    const { seed } = target;
    if (!seed) continue;
    if (!options.dryRun) unlinkFromTemplate(root, target.path);
    const doc = openConfig(target);
    if (!doc) continue;

    const file = toPosixPath(relative(root, target.path));
    const mine: Record<string, unknown> = {};
    for (const [name, entry] of Object.entries(
      readable && isRecord(copied[file]) ? copied[file] : {},
    )) {
      const key = [...target.keys, name];
      const current = doc.get(key);
      // The user changed it: it stays, and oma forgets it.
      if (current === undefined || hash(JSON.stringify(current)) !== entry)
        continue;
      if (Object.hasOwn(catalog, name)) mine[name] = entry;
      else doc.set(key, undefined);
    }

    for (const [name, server] of Object.entries(seed.catalog ? catalog : {})) {
      const key = [...target.keys, name];
      // A Context7 entry in the host's file is the user's.
      const keep = seed.catalog === "missing" || name === "context7";
      if (
        !CODE_SERVERS.includes(name) &&
        !(keep && doc.get(key) !== undefined)
      ) {
        doc.set(key, catalogEntry(target, server));
        mine[name] = hash(JSON.stringify(doc.get(key)));
      }
    }

    // Entries earlier releases wrote to a file the host does not read (Kiro).
    const legacy = targets.find(
      ({ path, removeOnly }) =>
        removeOnly && dirname(path) === dirname(target.path),
    );
    const legacyDoc = legacy && openConfig(legacy);
    if (seed.chrome) {
      const key = [...target.keys, "chrome-devtools"];
      const existing = doc.get(key) ?? legacyDoc?.get(key);
      doc.set(
        key,
        hasTransport(existing)
          ? existing
          : {
              ...(isRecord(existing) ? existing : {}),
              ...nativeEntry(target, RECOMMENDED_CHROME_DEVTOOLS_MCP),
            },
      );
      for (const [field, value] of Object.entries(seed.chrome))
        if (doc.get([...key, field]) === undefined)
          doc.set([...key, field], value);
      if (Object.hasOwn(mine, "chrome-devtools"))
        mine["chrome-devtools"] = hash(JSON.stringify(doc.get(key)));
      legacyDoc?.set(key, undefined);
    }
    if (legacy && legacyDoc) {
      const serena = legacyDoc.get([...legacy.keys, "serena"]);
      if (isRecord(serena) && isOmaSerenaEntry(serena))
        legacyDoc.set([...legacy.keys, "serena"], undefined);
      const left = legacyDoc.get(legacy.keys);
      if (isRecord(left) && Object.keys(left).length === 0)
        legacyDoc.set(legacy.keys, undefined);
    }

    for (const change of [doc.result(), legacyDoc?.result()]) {
      if (!change) continue;
      if (!options.dryRun) safeWriteFile(change.path, change.content);
      written.push(change.path);
    }
    if (Object.keys(mine).length > 0) copied[file] = mine;
    else delete copied[file];
  }
  if (
    readable &&
    !options.dryRun &&
    JSON.stringify(copied) !== JSON.stringify(isRecord(saved) ? saved : {})
  )
    atomicWriteFileSync(ledgerPath, `${JSON.stringify(copied, null, 2)}\n`);
  return written;
}
