import { request } from "node:https";
import {
  digest,
  HUB_ROUTE,
  type HubReply,
  type HubRequest,
  opaque,
  originSchema,
  REQUEST_LIMIT,
  RESPONSE_LIMIT,
  replySchema,
  requestSchema,
  sameScope,
} from "../state/hub-protocol.js";
import type { HubTarget } from "../state/hub-target.js";
import { deviceKey } from "./hub-config.js";

export class HubRejected extends Error {}
export class HubConflict extends HubRejected {}

function responseError(status: number) {
  if (status === 429 || (status >= 500 && status !== 507))
    return new Error("Hub unavailable");
  return status === 409 ? new HubConflict() : new HubRejected();
}

export function parseHubReply(
  input: HubRequest,
  status: number,
  body: string,
): HubReply {
  if (status !== 200) throw responseError(status);
  if (Buffer.byteLength(body) > RESPONSE_LIMIT) throw new HubRejected();
  try {
    const reply = replySchema.parse(JSON.parse(body));
    const { ack, view } = reply;
    if (
      input.update &&
      !view.closed &&
      !view.entries.some((entry) => digest(entry) === digest(input.update))
    )
      throw new HubRejected();
    if (
      !sameScope(input.scope, view.scope) ||
      (ack !== (input.update?.id ?? null) && !(view.closed && ack === null))
    )
      throw new HubRejected();
    return reply;
  } catch {
    throw new HubRejected();
  }
}

// Use a direct, one-shot TLS connection. No ambient proxy, redirect handler,
// cookie jar or shared AgentMemory credentials participate in hub delivery.
export function exchangeHub(
  target: HubTarget,
  input: HubRequest,
): Promise<HubReply> {
  const { origin, device, scope } = target;
  const parsed = requestSchema.safeParse(input);
  if (
    !parsed.success ||
    !sameScope(scope, parsed.data.scope) ||
    !originSchema.safeParse(origin).success ||
    !opaque.safeParse(device).success ||
    (input.update && input.update.device !== device)
  )
    throw new HubRejected();
  const data = JSON.stringify(parsed.data);
  if (Buffer.byteLength(data) > REQUEST_LIMIT) throw new HubRejected();
  let token: string;
  try {
    token = deviceKey(origin, device);
  } catch {
    throw new HubRejected();
  }
  return new Promise((resolve, reject) => {
    const req = request(
      origin + HUB_ROUTE,
      {
        method: "POST",
        agent: false,
        rejectUnauthorized: true,
        signal: AbortSignal.timeout(3000),
        maxHeaderSize: 4096,
        headers: {
          "Content-Type": "application/json",
          "Content-Length": Buffer.byteLength(data),
          "X-OMA-Device": device,
          Authorization: `Bearer ${token}`,
        },
      },
      (res) => {
        const chunks: Buffer[] = [];
        let bytes = 0;
        res.on("error", reject);
        if (
          res.statusCode !== 200 ||
          res.headers["content-type"] !== "application/json" ||
          res.headers["content-encoding"]
        ) {
          reject(responseError(res.statusCode ?? 0));
          res.destroy();
          return;
        }
        res.on("data", (chunk: Buffer) => {
          bytes += chunk.length;
          if (bytes > RESPONSE_LIMIT) {
            reject(new HubRejected());
            res.destroy();
          } else chunks.push(chunk);
        });
        res.once("end", () => {
          try {
            const body = new TextDecoder("utf-8", { fatal: true }).decode(
              Buffer.concat(chunks),
            );
            resolve(parseHubReply(input, 200, body));
          } catch {
            reject(new HubRejected());
          }
        });
      },
    );
    req.once("error", (error: NodeJS.ErrnoException) => {
      reject(
        /CERT|TLS|SELF_SIGNED|UNABLE_TO_VERIFY/.test(error.code ?? "")
          ? new HubRejected()
          : error,
      );
    });
    req.end(data);
  });
}
