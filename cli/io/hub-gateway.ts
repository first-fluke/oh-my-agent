import { timingSafeEqual } from "node:crypto";
import { existsSync } from "node:fs";
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from "node:http";
import { z } from "zod";
import { atomicWriteJson } from "../../.agents/hooks/core/state-core.ts";
import {
  digest,
  HUB_ROUTE,
  type HubReply,
  type HubScope,
  MAX_EVENTS,
  MAX_WRITERS,
  opaque,
  REQUEST_LIMIT,
  RESPONSE_LIMIT,
  requestSchema,
  sameScope,
  snapshotSchema,
  stream,
} from "../state/hub-protocol.js";
import {
  deviceKey,
  type GatewayConfig,
  gatewayPath,
  readGatewayConfig,
  readPrivate,
} from "./hub-config.js";

const ledgerSchema = z
  .strictObject({
    view: snapshotSchema,
    receipts: z
      .array(z.strictObject({ id: opaque, fingerprint: opaque }))
      .max(MAX_EVENTS),
  })
  .refine((record) => record.receipts.length === record.view.revision);
type Ledger = z.infer<typeof ledgerSchema>;
interface Storage {
  load(scope: HubScope): Ledger | undefined;
  save(value: Ledger): void;
}
interface Request {
  method?: string;
  path?: string;
  device?: string;
  authorization?: string;
  body: string;
}
interface Result {
  status: number;
  reply?: HubReply;
}

// All requests on the single loopback listener reach this synchronous
// read/compare/publish step after the entire bounded body has arrived.
export function handleHubRequest(
  input: Request,
  policy: GatewayConfig,
  key: typeof deviceKey,
  storage: Storage,
): Result {
  if (input.method !== "POST" || input.path !== HUB_ROUTE)
    return { status: 404 };
  if (Buffer.byteLength(input.body) > REQUEST_LIMIT) return { status: 413 };
  const device = input.device;
  const auth = input.authorization;
  if (
    !device ||
    !opaque.safeParse(device).success ||
    !auth ||
    !/^Bearer [a-f0-9]{64}$/.test(auth) ||
    !policy.grants.some((g) => g.device === device)
  )
    return { status: 401 };
  try {
    if (
      !timingSafeEqual(
        Buffer.from(auth.slice(7)),
        Buffer.from(key(policy.origin, device)),
      )
    )
      return { status: 401 };
  } catch {
    return { status: 401 };
  }
  let parsed: ReturnType<typeof requestSchema.safeParse>;
  try {
    parsed = requestSchema.safeParse(JSON.parse(input.body));
  } catch {
    return { status: 400 };
  }
  if (!parsed.success) return { status: 400 };
  const { scope, update } = parsed.data;
  if (
    !policy.grants.some(
      (g) => g.device === device && sameScope(g.scope, scope),
    ) ||
    (update && update.device !== device)
  )
    return { status: 403 };
  const record = storage.load(scope) ?? {
    view: { scope, revision: 0, closed: false, entries: [] },
    receipts: [],
  };
  const { view, receipts } = record;
  if (!sameScope(view.scope, scope)) return { status: 500 };
  if (!update) return { status: 200, reply: { view, ack: null } };
  const fingerprint = digest(update);
  const prior = receipts.find((r) => r.id === update.id);
  if (prior)
    return prior.fingerprint === fingerprint
      ? { status: 200, reply: { view, ack: update.id } }
      : { status: 409 };
  if (view.closed) return { status: 200, reply: { view, ack: null } };
  const writer = stream(update);
  const head = view.entries.find((e) => stream(e) === writer);
  if (update.seq !== (head?.seq ?? 0) + 1 || update.prev !== (head?.id ?? null))
    return { status: 409 };
  const closed = "closed" in update.summary;
  if (closed && parsed.data.ifRevision !== view.revision)
    return { status: 409 };
  if (receipts.length >= MAX_EVENTS - 1 && !closed) return { status: 507 };
  if (!closed && !head && new Set(view.entries.map(stream)).size >= MAX_WRITERS)
    return { status: 507 };
  // The newest entry per writer is always first for that writer, irrespective
  // of wall clock. A terminal checkpoint erases all text across all writers.
  const next = {
    scope,
    revision: view.revision + 1,
    closed,
    entries: closed
      ? []
      : [
          update,
          ...view.entries.filter(
            (e) =>
              stream(e) !== writer || e.summary.kind !== update.summary.kind,
          ),
        ],
  };
  if (Buffer.byteLength(JSON.stringify(next)) > RESPONSE_LIMIT - 256)
    return { status: 507 };
  storage.save({
    view: next,
    receipts: [...receipts, { id: update.id, fingerprint }],
  });
  return { status: 200, reply: { view: next, ack: update.id } };
}

function storageFor(policy: GatewayConfig): Storage {
  return {
    load(scope) {
      const path = gatewayPath(policy, scope);
      if (!existsSync(path)) return;
      return ledgerSchema.parse(JSON.parse(readPrivate(path, 2 * 1024 * 1024)));
    },
    save(record) {
      atomicWriteJson(gatewayPath(policy, record.view.scope), record);
    },
  };
}

async function respond(req: IncomingMessage, res: ServerResponse) {
  const finish = (status: number, reply?: HubReply) => {
    res.writeHead(status, {
      "content-type": "application/json",
      "cache-control": "no-store",
      connection: "close",
    });
    res.end(JSON.stringify(reply ?? {}));
  };
  if (req.method !== "POST" || req.url !== HUB_ROUTE) return finish(404);
  const device = req.headers["x-oma-device"];
  if (
    req.headers.origin !== undefined ||
    req.headers["content-type"] !== "application/json" ||
    req.headers["content-encoding"] ||
    typeof device !== "string" ||
    req.headersDistinct.authorization?.length !== 1
  )
    return finish(400);
  const chunks: Buffer[] = [];
  let bytes = 0;
  for await (const chunk of req) {
    bytes += chunk.length;
    if (bytes > REQUEST_LIMIT) return finish(413);
    chunks.push(chunk);
  }
  // Revocation applies on the next request, including on an open connection.
  const policy = readGatewayConfig();
  const result = handleHubRequest(
    {
      method: req.method,
      path: req.url,
      device,
      authorization: req.headers.authorization,
      body: new TextDecoder("utf-8", { fatal: true }).decode(
        Buffer.concat(chunks),
      ),
    },
    policy,
    deviceKey,
    storageFor(policy),
  );
  finish(result.status, result.reply);
}

export function serveHub(): Promise<void> {
  try {
    readGatewayConfig();
  } catch {
    throw new Error(
      "A private hub directory and valid gateway.json are required",
    );
  }
  const server = createServer(
    {
      maxHeaderSize: 4096,
      requestTimeout: 5000,
      headersTimeout: 5000,
      connectionsCheckingInterval: 1000,
    },
    (req, res) => {
      void respond(req, res).catch(() => {
        if (!res.headersSent) res.writeHead(503);
        res.end();
      });
    },
  );
  server.maxConnections = 32;
  return new Promise((resolve, reject) => {
    server.on("error", () => reject(new Error("Hub listener unavailable")));
    server.on("close", () => resolve());
    server.listen(43117, "127.0.0.1");
  });
}
