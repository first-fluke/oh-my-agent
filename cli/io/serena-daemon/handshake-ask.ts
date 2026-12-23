import { spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { once } from "node:events";
import { cpSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import {
  OMA_SERENA_CONTEXT,
  serenaStartMcpArgs,
  serenaUsageEnv,
} from "../../vendors/serena.js";
import { terminateDaemonTree } from "../serena-daemon.js";
import {
  type AnswerInputs,
  answerInputs,
  askFailedRecently,
  contextFile,
  OVERRIDE_FOLDERS,
  removeUnusedStores,
  type Settings,
  storePath,
} from "./handshake-cache.js";
import { claimAsk, releaseAsk } from "./handshake-claim.js";

/** Serena answers after about 1.5 s; a cold start can take several times that. */
const ASK_TIMEOUT_MS = 15_000;
const WAIT_POLL_MS = 100;
/**
 * Long enough for two attempts. A process that then asks itself still ends
 * before others take its claim for an abandoned one (`handshake-claim.ts`).
 */
const WAIT_LIMIT_MS = 2 * ASK_TIMEOUT_MS;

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
 * Ask a Serena of its own, with a home and a project below `folder`. It sees
 * only the settings that are part of the key, starts no language server, and
 * leaves the user's Serena files, projects and running servers alone.
 */
async function askSerena(
  inputs: AnswerInputs,
  folder: string,
  timeoutMs: number,
): Promise<Settings> {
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

  // Serena ends when its input closes, so also when this process is killed.
  const child = spawn("serena", serenaStartMcpArgs(OMA_SERENA_CONTEXT), {
    cwd: project,
    env: {
      ...process.env,
      ...serenaUsageEnv(),
      SERENA_HOME: home,
    },
    stdio: ["pipe", "pipe", "ignore"],
    windowsHide: true,
  });
  const ended = once(child, "close").catch(() => {});
  child.stdin.on("error", () => {});
  const timer = setTimeout(() => {
    try {
      // On Windows `serena.exe` is a launcher; the server is a child of it.
      if (child.pid)
        terminateDaemonTree(child.pid, process.platform, "SIGKILL");
    } catch {
      // It ended by itself in the meantime.
    }
  }, timeoutMs);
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

/**
 * Store the answers for `root`, unless they are there already. Of several
 * processes only the one with the claim asks Serena; the others wait for what
 * it stores.
 */
export async function storeSerenaHandshake(
  root: string,
  adapterRevision: string,
  { ask = askSerena, timeoutMs = ASK_TIMEOUT_MS } = {},
): Promise<void> {
  const inputs = answerInputs(root);
  const store = storePath(inputs, adapterRevision);
  if (inputs.incomplete || existsSync(`${store}.json`)) return;

  // The name tells others whose folder and claim it is, so that they can remove
  // them when this process is killed.
  const startedAt = Date.now();
  const folder = `${store}.ask-${startedAt}-${process.pid}-${randomBytes(4).toString("hex")}`;
  mkdirSync(folder, { recursive: true });
  try {
    let waited = false;
    while (!claimAsk(store, folder)) {
      if (Date.now() - startedAt > WAIT_LIMIT_MS) return;
      waited = true;
      await new Promise((resolve) => setTimeout(resolve, WAIT_POLL_MS));
    }
    if (existsSync(`${store}.json`)) return;
    if (waited && askFailedRecently(store)) return;
    atomicWriteFileSync(
      `${store}.json`,
      JSON.stringify(await ask(inputs, folder, timeoutMs)),
    );
    rmSync(`${store}.failed`, { force: true });
    removeUnusedStores();
  } catch (error) {
    writeFileSync(`${store}.failed`, String(error));
    throw error;
  } finally {
    releaseAsk(store, folder);
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  }
}
