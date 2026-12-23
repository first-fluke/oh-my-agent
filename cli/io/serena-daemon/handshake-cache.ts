import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { parse } from "yaml";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import {
  OMA_SERENA_CONTEXT,
  serenaStartMcpArgs,
} from "../../vendors/serena.js";
import type { HandshakeCache } from "../mcp-bridge.js";
import { omaStateDir } from "./registry.js";

const FILE_PATTERN = /^serena-handshake-[0-9a-f]{16}\.json$/;
const UNUSED_MS = 30 * 24 * 60 * 60_000;
/** Serena answers after about 1.5 s; a cold start can take several times that. */
const ASK_TIMEOUT_MS = 15_000;

/** Every protocol version that starts with `initialize`. Later ones do not. */
const PROTOCOL_VERSIONS = [
  "2024-11-05",
  "2025-03-26",
  "2025-06-18",
  "2025-11-25",
];
const LISTS = [
  "prompts/list",
  "resources/list",
  "resources/templates/list",
  "tools/list",
];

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
const OVERRIDE_FOLDERS = ["modes", "prompt_templates"];

type Settings = Record<string, unknown>;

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

const contextFile = (home: string) =>
  join(home, "contexts", `${OMA_SERENA_CONTEXT}.yml`);

/** Everything Serena's answers depend on, besides its own code. */
function answerInputs(root: string) {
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

type AnswerInputs = ReturnType<typeof answerInputs>;

function storePath(inputs: AnswerInputs, adapterRevision: string): string {
  const { config, context, project, overrides } = inputs;
  const key = createHash("sha256")
    .update(
      JSON.stringify([adapterRevision, config, context, project, overrides]),
    )
    .digest("hex")
    .slice(0, 16);
  return join(omaStateDir(), `serena-handshake-${key}.json`);
}

function readAnswers(path: string): Settings {
  try {
    const answers: unknown = JSON.parse(readFileSync(path, "utf8"));
    return isRecord(answers) ? answers : {};
  } catch {
    return {};
  }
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
): HandshakeCache | undefined {
  let answers: Settings;
  try {
    const inputs = answerInputs(root);
    if (inputs.incomplete) return undefined;
    answers = readAnswers(storePath(inputs, adapterRevision));
  } catch {
    return undefined; // Unreadable settings are for Serena to report.
  }
  return {
    complete: "tools/list" in answers,
    get: (request) => answers[request],
  };
}

/**
 * Ask a Serena of its own, in a throwaway home and project. It sees only the
 * settings that are part of the key, starts no language server, and leaves the
 * user's Serena files, projects and running servers alone.
 */
async function askSerena(inputs: AnswerInputs): Promise<Settings> {
  const folder = mkdtempSync(join(tmpdir(), "oma-serena-handshake-"));
  try {
    const home = join(folder, "home");
    const project = join(folder, "project");
    mkdirSync(join(home, "contexts"), { recursive: true });
    mkdirSync(join(project, ".serena"), { recursive: true });
    cpSync(contextFile(inputs.home), contextFile(home));
    for (const name of OVERRIDE_FOLDERS)
      if (existsSync(join(inputs.home, name)))
        cpSync(join(inputs.home, name), join(home, name), { recursive: true });
    // JSON is YAML. The other dashboard interfaces open a tray icon or window.
    writeFileSync(
      join(home, "serena_config.yml"),
      JSON.stringify({
        ...inputs.config,
        projects: [],
        web_dashboard_interface: "browser",
      }),
    );
    writeFileSync(
      join(project, ".serena", "project.yml"),
      JSON.stringify({
        ...inputs.project,
        project_name: "handshake",
        language_servers: [],
      }),
    );
    return await askServer(project, home);
  } finally {
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  }
}

async function askServer(project: string, home: string): Promise<Settings> {
  const child = spawn("serena", serenaStartMcpArgs(OMA_SERENA_CONTEXT), {
    cwd: project,
    env: {
      ...process.env,
      SERENA_HOME: home,
      SERENA_USAGE_REPORTING: "false",
    },
    stdio: ["pipe", "pipe", "ignore"],
    windowsHide: true,
  });
  const ended = once(child, "close").catch(() => {});
  child.stdin.on("error", () => {});
  const timer = setTimeout(() => child.kill("SIGKILL"), ASK_TIMEOUT_MS);
  const send = (message: Settings) =>
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
  const requests: [string, string, Settings][] = [
    ...PROTOCOL_VERSIONS.map((protocolVersion): [string, string, Settings] => [
      `initialize@${protocolVersion}`,
      "initialize",
      {
        protocolVersion,
        capabilities: {},
        clientInfo: { name: "oma", version: "1" },
      },
    ]),
    ...LISTS.map((method): [string, string, Settings] => [method, method, {}]),
  ];
  const answers: Settings = {};
  try {
    const ask = () => {
      const [, method, params] = requests[0] ?? [];
      if (method === LISTS[0]) send({ method: "notifications/initialized" });
      if (method) send({ id: requests.length, method, params });
      else child.stdin.end();
    };
    ask();
    for await (const line of createInterface({ input: child.stdout })) {
      const message: unknown = JSON.parse(line);
      if (!isRecord(message) || message.id !== requests.length) continue;
      const [request = ""] = requests.shift() ?? [];
      if (!isRecord(message.result))
        throw new Error(`Serena did not answer ${request}`);
      answers[request] = message.result;
      ask();
    }
    if (requests.length > 0)
      throw new Error("Serena ended before it answered every request");
    return answers;
  } finally {
    child.stdin.end();
    await ended;
    clearTimeout(timer);
  }
}

/** Store the answers for `root`, unless they are there already. */
export async function storeSerenaHandshake(
  root: string,
  adapterRevision: string,
  ask: (inputs: AnswerInputs) => Promise<Settings> = askSerena,
): Promise<void> {
  const inputs = answerInputs(root);
  const path = storePath(inputs, adapterRevision);
  if (inputs.incomplete || existsSync(path)) return;
  const answers = await ask(inputs);
  mkdirSync(omaStateDir(), { recursive: true });
  atomicWriteFileSync(path, JSON.stringify(answers));
  for (const name of readdirSync(omaStateDir())) {
    const file = join(omaStateDir(), name);
    if (
      FILE_PATTERN.test(name) &&
      Date.now() - statSync(file).mtimeMs > UNUSED_MS
    )
      rmSync(file, { force: true });
  }
}
