import { existsSync, lstatSync, readFileSync, realpathSync } from "node:fs";
import { homedir as currentHome, userInfo } from "node:os";
import { dirname, join } from "node:path";
import { z } from "zod";
import {
  digest,
  opaque,
  originSchema,
  scopeSchema,
} from "../state/hub-protocol.js";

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

// Neither cwd nor HOME, OMA_HOME, project config, or a config-supplied
// filename may choose a credential store. POSIX ownership is required.
export function privateHubDir(): string {
  const { homedir, uid } = userInfo();
  if (homedir !== currentHome())
    throw new Error("Hub requires the account home");
  const root = join(homedir, ".oma-hub");
  const stat = lstatSync(root);
  if (
    uid < 0 ||
    !stat.isDirectory() ||
    stat.uid !== uid ||
    (stat.mode & 0o077) !== 0 ||
    realpathSync(root) !== root
  )
    throw new Error("Unsafe hub directory");
  for (let dir = root; dir !== dirname(dir); dir = dirname(dir))
    if (existsSync(join(dir, ".git")))
      throw new Error("Hub storage inside a checkout");
  return root;
}

export function readPrivate(path: string, limit: number): string {
  const stat = lstatSync(path);
  if (
    !stat.isFile() ||
    stat.nlink !== 1 ||
    stat.uid !== userInfo().uid ||
    (stat.mode & 0o077) !== 0 ||
    stat.size > limit
  )
    throw new Error("Unsafe hub file");
  return readFileSync(path, "utf8");
}

export function readGatewayConfig(): GatewayConfig {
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
