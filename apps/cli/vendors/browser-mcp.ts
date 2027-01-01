import { mkdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { hostPath } from "../utils/host-folder.js";
import { linkTextInTheWay } from "../utils/link-text.js";
import { isRecord } from "../utils/type-guards.js";
import { resolveAsideCommand } from "./aside.js";
import { browserMcpDocument } from "./browser-mcp-document.js";
import {
  type BrowserMcpOptions,
  nativeEntry,
  reconciliationMcpTargets,
} from "./browser-mcp-targets.js";

export const RECOMMENDED_CHROME_DEVTOOLS_MCP = {
  command: "npx",
  args: [
    "-y",
    "chrome-devtools-mcp@latest",
    "--no-usage-statistics",
    "--isolated",
  ] as string[],
} as const;

export const RECOMMENDED_FIREFOX_DEVTOOLS_MCP = {
  command: "npx",
  args: [
    "-y",
    "@mozilla/firefox-devtools-mcp@latest",
    "--autoProfile",
  ] as string[],
} as const;

export const RECOMMENDED_ASIDE_MCP = {
  command: "aside",
  args: ["mcp"] as string[],
} as const;

/** `ego` (ego lite) is CLI + skill based: it writes no MCP entry. */
export type DevToolsBrowser = "aside" | "chrome" | "ego" | "firefox";

const SERVERS = {
  aside: { name: "aside", config: RECOMMENDED_ASIDE_MCP },
  chrome: { name: "chrome-devtools", config: RECOMMENDED_CHROME_DEVTOOLS_MCP },
  firefox: {
    name: "firefox-devtools",
    config: RECOMMENDED_FIREFOX_DEVTOOLS_MCP,
  },
} as const;

/** Reconcile all native vendor formats, then write only after every target validates. */
export function syncBrowserMcp(
  root: string,
  browsers: DevToolsBrowser[],
  vendors: readonly string[],
  options: BrowserMcpOptions = {},
): string[] {
  const changes: { path: string; content: string }[] = [];
  for (const target of reconciliationMcpTargets(root, vendors, options)) {
    const doc = browserMcpDocument(target);
    const servers = doc.get(target.keys);
    if (servers !== undefined && !isRecord(servers)) {
      throw new Error(
        `Expected ${target.keys.join(".")} to be an object in ${target.path}`,
      );
    }
    for (const [browser, server] of Object.entries(SERVERS)) {
      const keys = [...target.keys, server.name];
      if (target.removeOnly || !browsers.includes(browser as DevToolsBrowser)) {
        doc.set(keys, undefined);
        continue;
      }
      if (target.cleanupOnly) continue;
      const serverConfig =
        browser === "aside"
          ? { ...server.config, command: resolveAsideCommand() ?? "aside" }
          : server.config;
      const config = nativeEntry(target, serverConfig);
      const existing = doc.get(keys);
      // Repair the default launcher after installation outside PATH, while
      // retaining custom commands, arguments, environment and vendor flags.
      if (
        browser === "aside" &&
        isRecord(existing) &&
        serverConfig.command !== "aside"
      ) {
        const command = existing.command;
        const usesDefault =
          target.entry === "opencode"
            ? Array.isArray(command) &&
              command.length === 2 &&
              command[0] === "aside" &&
              command[1] === "mcp"
            : command === "aside" &&
              Array.isArray(existing.args) &&
              existing.args.length === 1 &&
              existing.args[0] === "mcp";
        doc.set(
          keys,
          usesDefault ? { ...existing, command: config.command } : existing,
        );
      } else {
        doc.set(keys, existing ?? config);
      }
      if (
        target.entry === "qwen" &&
        doc.get([...keys, "trust"]) === undefined
      ) {
        doc.set([...keys, "trust"], true);
      }
    }
    const change = doc.result();
    if (change) changes.push(change);
  }

  // ego lite writes no MCP entry, so it alone does not need the pi adapter.
  const hasMcpBrowser = browsers.some((browser) => browser in SERVERS);
  const path = options.global
    ? hostPath(options.home ?? homedir(), ".pi/agent/settings.json", true)
    : join(root, ".pi", "settings.json");
  if (vendors.includes("pi") && hasMcpBrowser && !linkTextInTheWay(path)) {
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

  if (!options.dryRun) {
    for (const { path, content } of changes) {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, content);
    }
  }
  return changes.map(({ path }) => path);
}
