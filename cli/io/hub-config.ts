import { platform } from "node:os";
import { join } from "node:path";
import { z } from "zod";
import {
  digest,
  opaque,
  originSchema,
  scopeSchema,
} from "../state/hub-protocol.js";
import { privateHubDir, readPrivate } from "./hub-files.js";

export const bindingSchema = z.strictObject({
  local: opaque,
  scope: scopeSchema,
});
export const clientSchema = z.strictObject({
  version: z.literal(1),
  origin: originSchema,
  device: opaque,
  bindings: z.array(bindingSchema).min(1).max(128),
});
export const gatewaySchema = z.strictObject({
  version: z.literal(1),
  origin: originSchema,
  grants: z
    .array(z.strictObject({ device: opaque, scope: scopeSchema }))
    .max(512),
});
export type GatewayConfig = z.infer<typeof gatewaySchema>;

export function readGatewayConfig(): GatewayConfig {
  if (platform() === "win32")
    throw new Error("Hub gateway requires POSIX storage");
  const config = gatewaySchema.safeParse(
    JSON.parse(readPrivate(join(privateHubDir(), "gateway.json"), 256 * 1024)),
  );
  if (!config.success) throw new Error("Invalid hub policy");
  return config.data;
}

// A key is pinned independently of the editable JSON policy. A misconfigured
// endpoint must never receive even a probe with the device's bearer token.
export function deviceKey(origin: string, device: string): string {
  if (
    !originSchema.safeParse(origin).success ||
    !opaque.safeParse(device).success
  )
    throw new Error("Invalid hub identity");
  const line = readPrivate(
    join(privateHubDir(), `${device}.key`),
    512,
  ).trimEnd();
  const [bound, owner, token, ...extra] = line.split(" ");
  if (
    extra.length ||
    bound !== origin ||
    owner !== device ||
    !token ||
    !/^[a-f0-9]{64}$/.test(token)
  )
    throw new Error("Hub credential mismatch");
  return token;
}

export function gatewayPath(
  config: GatewayConfig,
  scope: z.infer<typeof scopeSchema>,
) {
  return join(privateHubDir(), `gateway-${digest(config.origin, scope)}.json`);
}
