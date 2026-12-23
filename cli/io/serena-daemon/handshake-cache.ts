import { createHash } from "node:crypto";
import {
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parse } from "yaml";
import { isProcessAlive } from "../../utils/process-alive.js";
import { isRecord } from "../../utils/type-guards.js";
import { OMA_SERENA_CONTEXT } from "../../vendors/serena.js";
import type { HandshakeCache } from "../mcp-bridge.js";
import { omaStateDir } from "./registry.js";

const FILE_PATTERN = /^serena-handshake-[0-9a-f]{16}\.(?:json|failed)$/;
const UNUSED_MS = 30 * 24 * 60 * 60_000;
/** `<store>.ask-<start time>-<process id>-<random>`, see `askFolders`. */
const ASK_PATTERN =
  /^(serena-handshake-[0-9a-f]{16})\.ask-(\d+)-(\d+)-[0-9a-f]+$/;
/** No process asks this long; an older folder names a reused process id. */
const ASK_ABANDONED_MS = 60_000;
/** How long a failure to ask Serena keeps sessions from waiting for it. */
const RETRY_AFTER_MS = 60 * 60_000;

/**
 * Settings that do not change an answer of a server started with
 * `--agent-interface repl`, checked against the Serena 2.1.0 source. Its tools
 * are fixed (`SerenaAgent._create_base_toolset`), so the tool lists do not
 * count. The description of `serena_repl` lists the operations left by the API
 * lists, the modes, `read_only`, the language backend and the dashboard switch
 * (`SerenaAgent.get_repl`). Keys not known here stay relevant.
 */
const UNRELATED_SETTINGS = new Set([
  "activation_command",
  "activation_command_timeout",
  "agent_interface",
  "auth_secret",
  "default_max_tool_answer_chars",
  "description",
  "encoding",
  "excluded_tools",
  "fixed_tools",
  "ignore_all_files_in_gitignore",
  "ignored_memory_patterns",
  "ignored_paths",
  "included_optional_tools",
  "initial_prompt",
  "jetbrains_launch_command",
  "jetbrains_plugin_server_address",
  "language_servers",
  "languages",
  "line_ending",
  "log_level",
  "ls_additional_workspace_folders",
  "ls_priorities",
  "ls_specific_settings",
  "ls_workspace_folders",
  "project_name",
  "project_serena_folder_location",
  "projects",
  "prompt",
  "read_only_memory_patterns",
  "record_tool_usage_stats",
  "symbol_info_budget",
  "token_count_estimator",
  "tool_timeout",
  "trace_lsp_communication",
  "trusted_project_path_patterns",
  "web_dashboard_interface",
  "web_dashboard_listen_address",
  "web_dashboard_open_on_launch",
  "web_dashboard_trusted_hosts",
]);

/** Folders in Serena's home whose files replace its own modes and prompts. */
export const OVERRIDE_FOLDERS = ["modes", "prompt_templates"];

export type Settings = Record<string, unknown>;

function readSettings(path: string): Settings {
  const parsed: unknown = existsSync(path)
    ? parse(readFileSync(path, "utf8"))
    : undefined;
  return isRecord(parsed) ? parsed : {};
}

function relevantSettings(settings: Settings): Settings {
  // A folder without settings must match one with Serena's untouched template,
  // which lists every key with its default. An empty list of modes is not the
  // default: it turns off the modes of the global configuration.
  const isDefault = (key: string, value: unknown): boolean =>
    value === null ||
    value === "" ||
    (Array.isArray(value) && value.length === 0 && !key.endsWith("_modes")) ||
    (key === "read_only" && value === false);
  return Object.fromEntries(
    Object.entries(settings)
      .filter(
        ([key, value]) =>
          !UNRELATED_SETTINGS.has(key) && !isDefault(key, value),
      )
      .sort(([a], [b]) => a.localeCompare(b)),
  );
}

function folderContents(folder: string): string[][] {
  if (!existsSync(folder)) return [];
  return readdirSync(folder, { recursive: true, encoding: "utf8" })
    .sort()
    .filter((name) => statSync(join(folder, name)).isFile())
    .map((name) => [name, readFileSync(join(folder, name), "utf8")]);
}

export const contextFile = (home: string) =>
  join(home, "contexts", `${OMA_SERENA_CONTEXT}.yml`);

/** Everything Serena's answers depend on, besides its own code. */
export function answerInputs(root: string) {
  const home = process.env.SERENA_HOME?.trim() || join(homedir(), ".serena");
  const config = readSettings(join(home, "serena_config.yml"));
  // Serena lets every key of the local file replace the one of the project.
  const project = {
    ...readSettings(join(root, ".serena", "project.yml")),
    ...readSettings(join(root, ".serena", "project.local.yml")),
  };
  const location = config.project_serena_folder_location;
  const modes = [config, project].flatMap((settings) =>
    Object.entries(settings)
      .filter(([key]) => key.endsWith("_modes"))
      .flatMap(([, names]) => names),
  );
  return {
    home,
    config: relevantSettings(config),
    context: relevantSettings(readSettings(contextFile(home))),
    project: relevantSettings(project),
    overrides: OVERRIDE_FOLDERS.map((name) => folderContents(join(home, name))),
    /** Serena reads some settings from files that are not looked at here. */
    incomplete:
      (typeof location === "string" && location !== "$projectDir/.serena") ||
      modes.some((mode) => /[\\/]|\.ya?ml$/i.test(String(mode))),
  };
}

export type AnswerInputs = ReturnType<typeof answerInputs>;

/** Path of the stored answers without its extension. */
export function storePath(
  inputs: AnswerInputs,
  adapterRevision: string,
): string {
  const { config, context, project, overrides } = inputs;
  const key = createHash("sha256")
    .update(
      JSON.stringify([adapterRevision, config, context, project, overrides]),
    )
    .digest("hex")
    .slice(0, 16);
  return join(omaStateDir(), `serena-handshake-${key}`);
}

function readAnswers(path: string): Settings {
  try {
    const answers: unknown = JSON.parse(readFileSync(path, "utf8"));
    return isRecord(answers) ? answers : {};
  } catch {
    return {};
  }
}

/** True when asking Serena failed a short time ago. */
export function askFailedRecently(store: string): boolean {
  try {
    return Date.now() - statSync(`${store}.failed`).mtimeMs < RETRY_AFTER_MS;
  } catch {
    return false;
  }
}

/**
 * The folders in which a process asks Serena for `store` now, oldest first.
 * Folders of processes that were killed are removed on the way, for any store.
 */
export function askFolders(store?: string): string[] {
  const folders: string[] = [];
  const directory = omaStateDir();
  if (!existsSync(directory)) return folders;
  for (const name of readdirSync(directory).sort()) {
    const [, owner, startedAt, pid] = ASK_PATTERN.exec(name) ?? [];
    if (!owner) continue;
    const folder = join(directory, name);
    if (
      isProcessAlive(Number(pid)) &&
      Date.now() - Number(startedAt) < ASK_ABANDONED_MS
    ) {
      if (join(directory, owner) === store) folders.push(folder);
      continue;
    }
    try {
      rmSync(folder, { recursive: true, force: true });
    } catch {
      // Its Serena may be about to end; the next call removes the rest.
    }
  }
  return folders;
}

/** Remove stores that belong to settings or versions of long ago. */
export function removeUnusedStores(): void {
  for (const name of readdirSync(omaStateDir())) {
    const file = join(omaStateDir(), name);
    if (
      FILE_PATTERN.test(name) &&
      Date.now() - statSync(file).mtimeMs > UNUSED_MS
    )
      rmSync(file, { force: true });
  }
}

export interface SerenaHandshakeCache extends HandshakeCache {
  /** Asking Serena failed a short time ago, so it is not worth waiting for. */
  failed: boolean;
}

/**
 * What Serena answers to the calls every MCP host makes when it connects. With
 * those answers a bridge can complete the handshake and leave Serena off until
 * a tool is called. They depend on the installed Serena and adapter
 * (`adapterRevision`) and on the settings that select operations, not on the
 * project, so folders share them.
 */
export function serenaHandshakeCache(
  root: string,
  adapterRevision: string,
): SerenaHandshakeCache | undefined {
  let answers: Settings;
  let failed: boolean;
  try {
    const inputs = answerInputs(root);
    if (inputs.incomplete) return undefined;
    const store = storePath(inputs, adapterRevision);
    answers = readAnswers(`${store}.json`);
    failed = askFailedRecently(store);
  } catch {
    return undefined; // Unreadable settings are for Serena to report.
  }
  return {
    complete: "tools/list" in answers,
    failed,
    get: (request) => answers[request],
  };
}
