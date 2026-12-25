import type { AxiosError, AxiosInstance, AxiosStatic } from "axios";

/**
 * Shared axios instance with IPv4-only, keep-alive agents.
 *
 * Node.js v24 enables Happy Eyeballs (autoSelectFamily) by default, which
 * tries IPv4 and IPv6 simultaneously. On networks where IPv6 is unreachable,
 * this causes all connections — including IPv4 — to time out. Forcing
 * `family: 4` on the agent bypasses the issue.
 *
 * `keepAlive: true` reuses TCP/TLS connections per host, and `maxSockets` caps
 * them to stay polite under burst load.
 *
 * axios and the network modules of Node are loaded at the first request. The
 * hooks import this file on every event of an agent and seldom send a request,
 * and loading these was a large part of the time of such a hook. Keep
 * `require`: it takes the CommonJS build of axios, which a bundle evaluates
 * only here. The ESM build imports Node's network modules, and a bundle moves
 * those imports to its top, where every hook would load them again.
 */
const agentOpts = {
  family: 4 as const,
  keepAlive: true,
  maxSockets: 24,
};

let loaded: { client: AxiosInstance; library: AxiosStatic } | undefined;

function load(): { client: AxiosInstance; library: AxiosStatic } {
  if (!loaded) {
    const node = {
      http: require("node:http") as typeof import("node:http"),
      https: require("node:https") as typeof import("node:https"),
    };
    const { default: library } = require("axios") as typeof import("axios");
    loaded = {
      library,
      client: library.create({
        httpAgent: new node.http.Agent(agentOpts),
        httpsAgent: new node.https.Agent(agentOpts),
      }),
    };
  }
  return loaded;
}

/** The method `name` of the client, which the first call creates. */
function method<K extends "get" | "post" | "delete">(
  name: K,
): AxiosInstance[K] {
  return ((...args: unknown[]) =>
    (load().client[name] as (...args: unknown[]) => unknown)(
      ...args,
    )) as AxiosInstance[K];
}

export const http = {
  get: method("get"),
  post: method("post"),
  delete: method("delete"),
  /** The settings of the client; reading them creates it. */
  get defaults() {
    return load().client.defaults;
  },
};

export function isAxiosError(error: unknown): error is AxiosError {
  return load().library.isAxiosError(error);
}
