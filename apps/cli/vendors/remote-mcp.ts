import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { basename, join } from "node:path";
import type { CliVendor } from "../types/index.js";
import { warnUnmergeable } from "../utils/merge-read.js";
import { safeReadJson } from "../utils/safe-json.js";
import {
  atomicWriteFileSync,
  FORBIDDEN_VENDOR_FILES,
  safeWriteFile,
} from "../utils/safe-write.js";
import { isRecord } from "../utils/type-guards.js";
import { browserMcpDocument } from "./browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  type BrowserMcpTarget,
  browserMcpTargets,
} from "./browser-mcp-targets.js";

/** A server that hosts reach at an address instead of starting it. */
type RemoteServer = { url: string; sse: boolean; headers?: unknown };
type Fields = Record<string, unknown>;

const plain = ({ url, headers }: RemoteServer): Fields => ({ url, headers });
const typed = (server: RemoteServer): Fields => ({
  type: server.sse ? "sse" : "http",
  ...plain(server),
});
const opencode = (server: RemoteServer): Fields => ({
  type: "remote",
  ...plain(server),
  enabled: true,
});

/**
 * How each host writes a remote server in its config, and where its user signs
 * in to one. docs/browser-mcp.md names the documentation behind each line.
 */
const HOSTS: Record<
  CliVendor,
  { form: (server: RemoteServer) => Fields; signIn: (name: string) => string }
> = {
  claude: { form: typed, signIn: () => "/mcp" },
  cursor: { form: plain, signIn: () => "the Customize page" },
  codex: {
    form: ({ url, headers }) => ({ url, http_headers: headers }),
    signIn: (name) => `codex mcp login ${name}`,
  },
  qwen: {
    // A plain `url` means SSE here.
    form: ({ url, headers, sse }) =>
      sse ? { url, headers } : { httpUrl: url, headers },
    signIn: () => "/mcp",
  },
  grok: { form: plain, signIn: () => "/mcps" },
  kiro: { form: plain, signIn: () => "/mcp" },
  kimi: {
    form: (server) => ({
      ...plain(server),
      transport: server.sse ? "sse" : undefined,
    }),
    signIn: (name) => `/mcp-config login ${name}`,
  },
  antigravity: {
    form: ({ url, headers }) => ({ serverUrl: url, headers }),
    signIn: () => "/mcp",
  },
  commandcode: { form: typed, signIn: () => "/mcp" },
  // oma knows no file for MiniMax; see browser-mcp-targets.ts.
  minimax: { form: plain, signIn: () => "" },
  qoder: { form: typed, signIn: () => "/mcp" },
  copilot: {
    form: (server) => ({ ...typed(server), tools: ["*"] }),
    signIn: () => "/mcp",
  },
  opencode: {
    form: opencode,
    signIn: (name) => `opencode mcp auth ${name}`,
  },
  kilo: { form: opencode, signIn: (name) => `kilo mcp auth ${name}` },
  pi: { form: plain, signIn: (name) => `/mcp-auth ${name}` },
  hermes: { form: plain, signIn: (name) => `hermes mcp login ${name}` },
  zcode: { form: typed, signIn: () => "Settings → MCP Servers" },
};

/** The address of a server entry, whichever host's word it uses. */
function remoteAddress(entry: unknown): string | undefined {
  if (!isRecord(entry) || entry.command !== undefined) return undefined;
  const address = entry.url ?? entry.httpUrl ?? entry.serverUrl;
  return typeof address === "string" ? address : undefined;
}

/** Each host writes `${NAME}` in its own way and sends another's as it stands. */
const REFERENCE = /\$\{?\w|\{(?:env|file):/;
const SECRET_NAME =
  /auth|token|key|secret|passw|credential|cookie|session|signature/i;
/** A scheme with a value, or a long run that mixes letters and digits. */
const SECRET_VALUE =
  /^(?:basic|bearer|token)\s|(?=[\w+=.~-]*\d)(?=[\w+=.~-]*[a-z])[\w+=.~-]{20,}/i;

/**
 * Whether the headers or the address hold a key or a reference. Such an entry
 * goes to no further file: people commit some of them, and a reference works
 * in the host it was written for only.
 */
export function holdsKeyOrReference(entry: unknown): boolean {
  const address = remoteAddress(entry);
  if (address === undefined || !isRecord(entry)) return false;
  const headers = isRecord(entry.headers) ? Object.entries(entry.headers) : [];
  const { username, password, pathname, searchParams } = URL.canParse(address)
    ? new URL(address)
    : new URL("http://unknown");
  return (
    REFERENCE.test(address) ||
    Boolean(username || password) ||
    pathname.split("/").some((part) => SECRET_VALUE.test(part)) ||
    [...headers, ...searchParams].some(
      ([name, value]) =>
        SECRET_NAME.test(name) ||
        REFERENCE.test(String(value)) ||
        SECRET_VALUE.test(String(value)),
    )
  );
}

/** An entry of `.agents/mcp.json` in the form of the target's host. */
export function remoteEntry(
  target: BrowserMcpTarget,
  entry: unknown,
): Fields | undefined {
  const url = remoteAddress(entry);
  if (!target.vendor || !isRecord(entry) || url === undefined) return undefined;
  const sse = entry.type === "sse" || entry.transport === "sse";
  const fields = HOSTS[target.vendor].form({
    url,
    sse,
    headers: entry.headers,
  });
  return Object.fromEntries(
    Object.entries(fields).filter(([, value]) => value !== undefined),
  );
}

/** The servers with an address in `.agents/mcp.json` that are switched on. */
function remoteServers(root: string): [name: string, entry: unknown][] {
  const template = safeReadJson<Fields>(join(root, ".agents", "mcp.json"));
  const servers = isRecord(template?.mcpServers) ? template.mcpServers : {};
  return Object.entries(servers).filter(
    ([, entry]) =>
      remoteAddress(entry) !== undefined &&
      isRecord(entry) &&
      entry.disabled !== true &&
      entry.enabled !== false,
  );
}

/**
 * Write the servers with an address from `.agents/mcp.json` to every selected
 * host, each in its own form. An entry the host already has stays; one with the
 * same address only gets the field without which the host does not connect.
 * Returns the files that changed, and for each server a line for the user.
 */
export function syncRemoteMcp(
  root: string,
  vendors: readonly string[],
  options: BrowserMcpOptions = {},
): { written: string[]; notes: string[] } {
  const remotes = remoteServers(root).map(([name, server]) => ({
    name,
    server,
    held: holdsKeyOrReference(server),
    reached: new Set<CliVendor>(),
    missing: new Set<CliVendor>(),
  }));
  if (remotes.length === 0) return { written: [], notes: [] };
  const written: string[] = [];
  for (const target of browserMcpTargets(root, vendors, options)) {
    if (!target.vendor || target.removeOnly) continue;
    let doc: ReturnType<typeof browserMcpDocument>;
    let present: unknown;
    try {
      doc = browserMcpDocument(target);
      present = doc.get(target.keys) ?? {};
      if (!isRecord(present))
        throw new Error(`${target.keys.join(".")} is not an object`);
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      warnUnmergeable(target.path, reason);
      continue;
    }
    // ZCode reads the shared `.agents/mcp.json` itself, and stops doing so
    // once its own file names a server.
    const shared = options.global ? (options.home ?? homedir()) : root;
    if (
      target.vendor === "zcode" &&
      Object.keys(present).length === 0 &&
      existsSync(join(shared, ".agents", "mcp.json"))
    ) {
      for (const { reached } of remotes) reached.add(target.vendor);
      continue;
    }

    for (const { name, server, held, reached, missing } of remotes) {
      const key = [...target.keys, name];
      const entry = remoteEntry(target, server);
      const existing = doc.get(key);
      if (held && existing === undefined) {
        missing.add(target.vendor);
        continue;
      }
      reached.add(target.vendor);
      if (existing === undefined) doc.set(key, entry);
      else if (
        isRecord(existing) &&
        existing.transport === undefined &&
        remoteAddress(existing) === remoteAddress(server)
      )
        for (const field of ["type", "httpUrl"])
          if (existing[field] === undefined && entry?.[field] !== undefined)
            doc.set([...key, field], entry[field]);
    }

    const change = doc.result();
    if (!change) continue;
    // No backup of a file that holds a vendor's sign-in.
    if (!options.dryRun)
      (FORBIDDEN_VENDOR_FILES.has(basename(change.path))
        ? atomicWriteFileSync
        : safeWriteFile)(change.path, change.content);
    written.push(change.path);
  }

  const notes = remotes.flatMap(({ name, held, reached, missing }) => {
    const without = [...missing].filter((host) => !reached.has(host));
    if (without.length > 0)
      return `${name}: not written for ${without.join(", ")}, because its headers or address hold a key or a reference. Add it there in the host's own way.`;
    if (held || reached.size === 0) return [];
    const signIns = [...reached].map(
      (host) => `${HOSTS[host].signIn(name)} (${host})`,
    );
    return `${name}: if it needs a sign-in, use ${signIns.join(", ")}`;
  });
  return { written, notes };
}
