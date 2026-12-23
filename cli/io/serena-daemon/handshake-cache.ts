import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parse } from "yaml";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import type { HandshakeCache } from "../mcp-bridge.js";
import { omaStateDir } from "./registry.js";

const FILE_PATTERN = /^serena-handshake-[0-9a-f]{16}\.json$/;
const UNUSED_MS = 30 * 24 * 60 * 60_000;

/**
 * Settings that differ between projects without changing which tools Serena
 * offers. Everything else is part of the key, including keys not known here.
 */
const UNRELATED_SETTINGS = new Set([
  "activation_command",
  "activation_command_timeout",
  "encoding",
  "ignore_all_files_in_gitignore",
  "ignored_paths",
  "initial_prompt",
  "language_servers",
  "languages",
  "line_ending",
  "ls_additional_workspace_folders",
  "ls_specific_settings",
  "ls_workspace_folders",
  "project_name",
  // The global list grows with every folder a session is opened in.
  "projects",
  "symbol_info_budget",
  // Only servers started with `--agent-interface repl` use this store. Their
  // tool set is fixed: Serena ignores these lists and offers what the API
  // lists (`excluded_apis`, `included_apis`) and `read_only` leave. OMA writes
  // them into the projects it sets up, so with them in the key a folder it did
  // not set up could not use the answers of one it did.
  "agent_interface",
  "excluded_tools",
  "fixed_tools",
  "included_optional_tools",
]);

function relevantSettings(path: string): string {
  const parsed: unknown = existsSync(path)
    ? parse(readFileSync(path, "utf8"))
    : undefined;
  // A folder without settings must match one with Serena's untouched template,
  // which lists every key with its default.
  const isDefault = (key: string, value: unknown): boolean =>
    value === null ||
    value === "" ||
    (Array.isArray(value) && value.length === 0) ||
    (key === "read_only" && value === false);
  return JSON.stringify(
    Object.entries(isRecord(parsed) ? parsed : {})
      .filter(
        ([key, value]) =>
          !UNRELATED_SETTINGS.has(key) && !isDefault(key, value),
      )
      .sort(([a], [b]) => a.localeCompare(b)),
  );
}

/**
 * What Serena answered to the calls every MCP host makes when it connects.
 * With those answers a bridge can complete the handshake and leave Serena off
 * until a tool is called. They depend on the installed Serena and adapter
 * (`adapterRevision`) and on the settings that select tools, not on the
 * project, so a new folder can use what another one stored.
 */
export function serenaHandshakeCache(
  root: string,
  adapterRevision: string,
): HandshakeCache {
  const serenaHome =
    process.env.SERENA_HOME?.trim() || join(homedir(), ".serena");
  const key = createHash("sha256")
    .update(
      [
        adapterRevision,
        ...[
          join(serenaHome, "serena_config.yml"),
          join(serenaHome, "contexts", "oma.yml"),
          join(root, ".serena", "project.yml"),
          join(root, ".serena", "project.local.yml"),
        ].map(relevantSettings),
      ].join("\n"),
    )
    .digest("hex")
    .slice(0, 16);
  const path = join(omaStateDir(), `serena-handshake-${key}.json`);

  const load = (): Record<string, unknown> => {
    try {
      const entries: unknown = JSON.parse(readFileSync(path, "utf8"));
      return isRecord(entries) ? entries : {};
    } catch {
      return {};
    }
  };
  const entries = load();

  return {
    complete:
      "tools/list" in entries &&
      Object.keys(entries).some((request) => request.startsWith("initialize@")),
    get: (request) => entries[request],
    set: (request, result) => {
      if (JSON.stringify(entries[request]) === JSON.stringify(result)) return;
      entries[request] = result;
      try {
        mkdirSync(omaStateDir(), { recursive: true });
        // Another bridge may have stored other answers since this one started.
        atomicWriteFileSync(path, JSON.stringify({ ...load(), ...entries }));
        for (const name of readdirSync(omaStateDir())) {
          const file = join(omaStateDir(), name);
          if (
            FILE_PATTERN.test(name) &&
            Date.now() - statSync(file).mtimeMs > UNUSED_MS
          )
            rmSync(file, { force: true });
        }
      } catch {
        // Without the cache the next bridge starts Serena right away.
      }
    },
  };
}
