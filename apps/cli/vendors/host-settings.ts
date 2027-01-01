/**
 * Every setting oma writes into a selected host's own config file, except
 * hooks, trust and MCP servers.
 *
 * A setting is filled in only while the user has none (`fill`), so a value they
 * chose, including `false` or a lower number, is never changed back. The
 * telemetry opt-outs and the hosts' own commit trailers are enforced (`force`),
 * and keys earlier releases wrote are removed (`drop`). A file that does not
 * parse is reported and left as it is.
 */

import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import pc from "picocolors";
import {
  OPENCODE_FAMILY_HOSTS,
  type OpencodeFamilyVendor,
} from "../../../packages/vendors/opencode-family.js";
import type { CliVendor } from "../types/index.js";
import { loadOmaConfig, vendorAutoUpdatePreference } from "../utils/config.js";
import { hostFolder, hostPath } from "../utils/host-folder.js";
import { linkTextInTheWay } from "../utils/link-text.js";
import { readJsonForMerge, warnUnmergeable } from "../utils/merge-read.js";
import { atomicWriteFileSync, safeWriteFile } from "../utils/safe-write.js";
import { isRecord } from "../utils/type-guards.js";
import { browserMcpDocument } from "./browser-mcp-document.js";

type Doc = ReturnType<typeof browserMcpDocument>;
type Edit = (doc: Doc, warn: (message: string) => void) => void;

interface HostSettings {
  vendor: CliVendor;
  path: string;
  /** Skip the file while this path does not exist: the host was never run. */
  needs?: string;
  /** The host keeps API keys here: leave no backup copy of the file. */
  secret?: boolean;
  edits: Edit[];
}

export interface HostSettingsOptions {
  global?: boolean;
  /** The user's `telemetry` choice in oma-config; off unless set. */
  telemetry?: boolean;
  dryRun?: boolean;
  quiet?: boolean;
  home?: string;
}

const isBoolean = (value: unknown): boolean => typeof value === "boolean";
const isString = (value: unknown): boolean => typeof value === "string";
const isNumeric = (value: unknown): boolean =>
  typeof value === "number"
    ? Number.isFinite(value)
    : typeof value === "string" &&
      value.trim() !== "" &&
      Number.isFinite(Number(value));

/** Set the key unless it, or another spelling of it, is set already. */
function fill(
  keys: string[],
  value: unknown,
  options: {
    isSet?: (current: unknown) => boolean;
    aliases?: string[][];
    /** Shown when the user chose another value. */
    warning?: string;
  } = {},
): Edit {
  const { isSet = (v) => v !== undefined, aliases = [], warning } = options;
  return (doc, warn) => {
    if (![keys, ...aliases].some((path) => isSet(doc.get(path))))
      doc.set(keys, value);
    else if (warning && doc.get(keys) !== value) warn(warning);
  };
}

const force =
  (keys: string[], value: unknown): Edit =>
  (doc) =>
    doc.set(keys, value);

/** Remove the key and the objects that leaves empty; `only` limits it to oma's value. */
function drop(keys: string[], only?: unknown): Edit {
  return (doc) => {
    const current = doc.get(keys);
    if (current === undefined || (only !== undefined && current !== only))
      return;
    doc.set(keys, undefined);
    for (let depth = keys.length - 1; depth > 0; depth--) {
      const parent = doc.get(keys.slice(0, depth));
      if (!isRecord(parent) || Object.keys(parent).length > 0) return;
      doc.set(keys.slice(0, depth), undefined);
    }
  };
}

// --- Claude Code -----------------------------------------------------------

const CLAUDE_ATTRIBUTION = {
  commit:
    "Generated with oh-my-agent\n\nCo-Authored-By: First Fluke <our.first.fluke@gmail.com>",
  pr: "Generated with [oh-my-agent](https://github.com/first-fluke/oh-my-agent)",
};

/** Only an explicit `scm.co_author.enabled: false` opts out. */
function attributionEnabled(root: string): boolean {
  try {
    const config: unknown = loadOmaConfig(root);
    const scm = isRecord(config) ? config.scm : undefined;
    const coAuthor = isRecord(scm) ? scm.co_author : undefined;
    return !isRecord(coAuthor) || coAuthor.enabled !== false;
  } catch {
    return true;
  }
}

/**
 * Claude Code adds a line of its own where the key is not set, so an empty text
 * takes the place of oma's. A project file wins over the user's, so a choice in
 * `userFile` keeps the key out of the project.
 */
function noAttribution(key: string, text: string, userFile?: string): Edit {
  const keys = ["attribution", key];
  const isOwn = (value: unknown) => isString(value) && value !== text;
  const empty = fill(keys, "", { isSet: isOwn });
  return (doc, warn) => {
    const user = userFile ? readJsonForMerge(userFile) : undefined;
    const own = user?.status === "ok" ? user.value.attribution : undefined;
    const chosen = isRecord(own)
      ? own[key] !== "" && isOwn(own[key])
      : own === false;
    if (chosen) drop(keys, text)(doc, warn);
    else empty(doc, warn);
  };
}

function claudeEdits(
  root: string,
  telemetry: boolean,
  userFile?: string,
): Edit[] {
  const attribution = attributionEnabled(root);
  return [
    ...[
      "DISABLE_ERROR_REPORTING",
      "CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY",
      "CLAUDE_CODE_DISABLE_AUTO_MEMORY",
      "CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS",
      "ENABLE_PROMPT_CACHING_1H",
    ].map((key) => fill(["env", key], "1")),
    fill(["env", "CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS"], "100000", {
      isSet: isNumeric,
    }),
    fill(["env", "CLAUDE_AUTOCOMPACT_PCT_OVERRIDE"], "80", {
      isSet: isNumeric,
    }),
    // Breaks Remote Control, so it follows the user's telemetry choice.
    telemetry
      ? drop(["env", "DISABLE_TELEMETRY"])
      : force(["env", "DISABLE_TELEMETRY"], "1"),
    drop(["env", "DISABLE_PROMPT_CACHING"]),
    // Earlier releases wrote this top-level setting under `env`.
    (doc) => {
      const old = doc.get(["env", "cleanupPeriodDays"]);
      if (isNumeric(old) && !isNumeric(doc.get(["cleanupPeriodDays"])))
        doc.set(["cleanupPeriodDays"], Number(old));
    },
    drop(["env", "cleanupPeriodDays"]),
    fill(["cleanupPeriodDays"], 180, { isSet: isNumeric }),
    fill(["skipDangerousModePermissionPrompt"], true, { isSet: isBoolean }),
    fill(["effortLevel"], "high", {
      isSet: (value) => typeof value === "string" && value.trim() !== "",
    }),
    fill(["skillListingBudgetFraction"], 0.02, { isSet: isNumeric }),
    ...Object.entries(CLAUDE_ATTRIBUTION).map(([key, text]) =>
      attribution
        ? fill(["attribution", key], text, { isSet: isString })
        : noAttribution(key, text, userFile),
    ),
  ];
}

// --- Codex -------------------------------------------------------------------

/** A file that cannot be read counts as set: the user may have chosen there. */
function tomlSets(path: string, keys: string[]): boolean {
  try {
    const doc = browserMcpDocument({ path, keys: [], format: "toml" });
    return isBoolean(doc.get(keys));
  } catch {
    return true;
  }
}

/**
 * Codex 0.176.0 and later lists its skills by name alone unless this is off.
 * A project file wins over the user's, so a choice in `userConfig` keeps the
 * key out of the project.
 */
function codexSkillDescriptions(userConfig: string | undefined): Edit {
  const key = ["features", "omit_skill_descriptions"];
  const turnOff = fill(key, false, { isSet: isBoolean });
  return (doc, warn) => {
    if (userConfig !== undefined && tomlSets(userConfig, key)) return;
    turnOff(doc, warn);
  };
}

// --- Qwen Code ---------------------------------------------------------------

/**
 * Lowest request timeout (ms) that a new setup gets. Qwen's own is 120 s. It
 * bounds the connection and the first response, not the whole turn, and Qwen
 * retries after it: a longer one helps a slow model, but nothing breaks
 * without it.
 */
const QWEN_REQUEST_TIMEOUT_MS = 300_000;
/**
 * Every release that wrote the timeout wrote at least one of these with it,
 * whatever the telemetry choice. `hooksConfig` predates Qwen Code 0.25.
 */
const QWEN_SETUP_MARKS = [
  ["privacy", "usageStatisticsEnabled"],
  ["memory", "enableManagedAutoMemory"],
  ["hooksConfig"],
];
const QWEN_SERVER_KEYS = new Set([
  "command",
  "args",
  "env",
  "cwd",
  "url",
  "httpUrl",
  "headers",
  "tcp",
  "type",
  "timeout",
  "trust",
  "description",
  "includeTools",
  "excludeTools",
]);

const meetsTimeout = (value: unknown): boolean =>
  typeof value === "number" && value >= QWEN_REQUEST_TIMEOUT_MS;

/** Remove server keys Qwen does not know. */
const qwenServerKeys: Edit = (doc) => {
  const servers = doc.get(["mcpServers"]);
  for (const [name, server] of Object.entries(isRecord(servers) ? servers : {}))
    for (const key of Object.keys(isRecord(server) ? server : {}))
      if (!QWEN_SERVER_KEYS.has(key))
        doc.set(["mcpServers", name, key], undefined);
};

/**
 * Qwen reads the timeout from each `modelProviders` entry once there are any,
 * and warns about a top-level one it then ignores. Entries in the user's own
 * settings count too, and cannot be changed from the project.
 *
 * Only the first setup of a file writes the timeout. After that it belongs to
 * whoever keeps the file: a repository that removed or lowered it did so on
 * purpose, and an update on another machine must not bring it back.
 */
function qwenTimeout(home: string): Edit {
  const topLevel = ["model", "generationConfig", "timeout"];
  return (doc, warn) => {
    const firstSetup = QWEN_SETUP_MARKS.every(
      (keys) => doc.get(keys) === undefined,
    );
    const providers = doc.get(["modelProviders"]);
    if (firstSetup && isRecord(providers))
      for (const [name, list] of Object.entries(providers))
        if (Array.isArray(list))
          doc.set(
            ["modelProviders", name],
            list.map((entry: unknown) => {
              if (!isRecord(entry)) return entry;
              const config = isRecord(entry.generationConfig)
                ? entry.generationConfig
                : {};
              return meetsTimeout(config.timeout)
                ? entry
                : {
                    ...entry,
                    generationConfig: {
                      ...config,
                      timeout: QWEN_REQUEST_TIMEOUT_MS,
                    },
                  };
            }),
          );
    const user = readJsonForMerge(
      join(hostFolder("qwen", { home }).read, "settings.json"),
    );
    const own = user.status === "ok" ? user.value.modelProviders : undefined;
    if (isRecord(providers) || (isRecord(own) && Object.keys(own).length > 0))
      drop(topLevel)(doc, warn);
    else if (firstSetup)
      fill(topLevel, QWEN_REQUEST_TIMEOUT_MS, { isSet: meetsTimeout })(
        doc,
        warn,
      );
  };
}

// --- The table ---------------------------------------------------------------

function hostSettings(
  root: string,
  options: HostSettingsOptions,
): HostSettings[] {
  const { global = false, telemetry = false, home = homedir() } = options;
  const native = global ? home : root;
  /** The project's file, or the one in the host's user folder when global. */
  const scoped = (path: string): string => hostPath(native, path, global);
  /** The file in the host's user folder, also for a project. */
  const inUser = (path: string): string => hostPath(home, path, true);
  /** A file of the host itself, written only once its folder exists. */
  const inHome = (
    vendor: CliVendor,
    path: string,
    edits: Edit[],
  ): HostSettings => ({ vendor, path, needs: dirname(path), edits });

  const claude = scoped(".claude/settings.json");
  const codex = scoped(".codex/config.toml");
  const codexUser = join(hostFolder("codex", { home }).read, "config.toml");
  const kiro = scoped(".kiro/settings/cli.json");
  const grok = inUser(".grok/config.toml");
  const kimi = inUser(".kimi-code");
  const copilot = inUser(".copilot/settings.json");
  const cursorCli = join(home, ".cursor", "cli-config.json");
  const claudeUser = inUser(".claude/settings.json");
  const qwenUser = inUser(".qwen/settings.json");

  /** The host's own updater follows `vendor_auto_update`; no key, no change. */
  const autoUpdate = vendorAutoUpdatePreference(root);
  const updates = (keys: string[], off: string | boolean): Edit[] =>
    autoUpdate === undefined
      ? []
      : [autoUpdate ? drop(keys, off) : force(keys, off)];
  /** Both hosts ignore update settings in a project config. */
  const opencodeFamily = (
    vendor: OpencodeFamilyVendor,
    keys: string[],
    off: string | boolean,
  ): HostSettings[] => {
    const { configDirName, configBasename } = OPENCODE_FAMILY_HOSTS[vendor];
    const base = inUser(`.config/${configDirName}`);
    const jsonc = join(base, `${configBasename}.jsonc`);
    const existing = [join(base, `${configBasename}.json`), jsonc].filter(
      existsSync,
    );
    return (existing.length > 0 ? existing : [jsonc]).map((path) =>
      inHome(vendor, path, updates(keys, off)),
    );
  };

  // Hosts without an entry have no such key in a config file: antigravity,
  // hermes, minimax, pi, qoder and zcode.
  return [
    {
      vendor: "claude",
      path: claude,
      edits: claudeEdits(root, telemetry, global ? undefined : claudeUser),
    },
    {
      vendor: "claude",
      path: claude,
      needs: global ? dirname(claude) : undefined,
      edits: [
        ...updates(["env", "DISABLE_AUTOUPDATER"], "1"),
        // Idle background shells are stopped when the machine is low on memory.
        fill(["env", "CLAUDE_CODE_DISABLE_BG_SHELL_PRESSURE_REAP"], "1"),
        // The longest `timeout` a Bash call may ask for (stock 10 minutes).
        fill(["env", "BASH_MAX_TIMEOUT_MS"], "86400000"),
        // Subagents at once (stock 20); another launch is refused.
        fill(["env", "CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS"], "50"),
        // MCP servers connected in parallel at startup (stock 3).
        fill(["env", "MCP_SERVER_CONNECTION_BATCH_SIZE"], "10"),
        // How long `claude -p` waits for background tasks after the last turn
        // (stock 10 minutes). 0 waits forever, so a dev server would hang it.
        fill(["env", "CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS"], "7200000"),
      ],
    },
    {
      vendor: "claude",
      path: claudeUser,
      needs: claudeUser,
      secret: true,
      edits: [
        fill(["feedbackDrafts"], "off", {
          warning: `claude: feedbackDrafts in ${claudeUser} is not "off" — left as it is; set it to "off" to turn Claude Code's feedback drafts off`,
        }),
      ],
    },
    {
      vendor: "codex",
      path: codex,
      edits: [
        fill(["features", "goals"], true, { isSet: isBoolean }),
        // Flags Codex renamed or removed; --strict-config rejects them.
        drop(["features", "codex_hooks"]),
        drop(["features", "child_agents_md"]),
        ...["analytics", "feedback"].map((table) =>
          telemetry
            ? drop([table, "enabled"])
            : force([table, "enabled"], false),
        ),
      ],
    },
    {
      vendor: "codex",
      path: codex,
      needs: global ? dirname(codex) : undefined,
      edits: [
        ...updates(["check_for_update_on_startup"], false),
        // Open agent threads (stock 6); another spawn is refused.
        fill(["agents", "max_concurrent_threads_per_session"], 16, {
          aliases: [["agents", "max_threads"]],
        }),
        codexSkillDescriptions(global ? undefined : codexUser),
      ],
    },
    {
      vendor: "qwen",
      path: scoped(".qwen/settings.json"),
      edits: [
        // First, because the edits below write and remove its marks.
        qwenTimeout(home),
        qwenServerKeys,
        drop(["contentGenerator"]),
        drop(["hooksConfig"]),
        // Qwen adds its own co-author to commits and pull requests.
        fill(["general", "gitCoAuthor", "commit"], false, { isSet: isBoolean }),
        fill(["general", "gitCoAuthor", "pr"], false, { isSet: isBoolean }),
        fill(["memory", "enableManagedAutoMemory"], false, {
          isSet: isBoolean,
        }),
        fill(["memory", "enableManagedAutoDream"], false, { isSet: isBoolean }),
        telemetry
          ? drop(["privacy", "usageStatisticsEnabled"])
          : force(["privacy", "usageStatisticsEnabled"], false),
        ...updates(["general", "enableAutoUpdate"], false),
      ],
    },
    {
      vendor: "qwen",
      path: qwenUser,
      needs: qwenUser,
      secret: true,
      edits: [
        fill(["security", "folderTrust", "enabled"], false, {
          isSet: isBoolean,
          warning: `qwen: security.folderTrust.enabled is true — Qwen will block startup in privileged modes for untrusted folders; set it to false in ${qwenUser} to allow all folders`,
        }),
      ],
    },
    {
      vendor: "grok",
      path: grok,
      edits: [
        telemetry
          ? drop(["features", "telemetry"], false)
          : force(["features", "telemetry"], false),
      ],
    },
    inHome("grok", grok, updates(["cli", "auto_update"], false)),
    {
      vendor: "kiro",
      path: kiro,
      needs: global ? dirname(kiro) : undefined,
      // Seconds without progress until a subagent is cancelled; 0 is never.
      // Kiro keeps its settings as flat keys with dots in them.
      edits: [fill(["api.subagentTimeout"], 0)],
    },
    inHome(
      "kiro",
      inUser(".kiro/settings/cli.json"),
      updates(["app.disableAutoupdates"], true),
    ),
    ...opencodeFamily("opencode", ["update"], "disable"),
    ...opencodeFamily("kilo", ["autoupdate"], false),
    inHome(
      "kimi",
      join(kimi, "tui.toml"),
      updates(["upgrade", "auto_install"], false),
    ),
    // Background commands (stock 600 s) and subagents (2 h); 0 is no limit.
    inHome("kimi", join(kimi, "config.toml"), [
      fill(["background", "bash_task_timeout_s"], 0),
      fill(["subagent", "timeout_ms"], 0),
    ]),
    inHome("copilot", copilot, [
      ...updates(["autoUpdate"], false),
      // Workflow runs at once (stock 4, at most 16); further ones wait.
      fill(["workflows", "maxConcurrentRuns"], 16),
    ]),
    // Copilot, Command Code and Cursor sign commits themselves; oma's own
    // co-author setting decides about that.
    ...(global
      ? []
      : [
          {
            vendor: "copilot" as const,
            path: join(root, ".github", "copilot", "settings.json"),
            edits: [force(["includeCoAuthoredBy"], false)],
          },
        ]),
    {
      vendor: "commandcode",
      path: join(native, ".commandcode", "settings.json"),
      edits: [force(["attribution", "commit"], "")],
    },
    // Turns of a subagent (stock 200, at most 1000). A project file can only
    // lower it.
    inHome("commandcode", join(home, ".commandcode", "settings.json"), [
      fill(["subagentMaxTurns"], 1000),
    ]),
    {
      vendor: "cursor",
      path: cursorCli,
      needs: cursorCli,
      edits: [
        force(["attribution", "attributeCommitsToAgent"], false),
        force(["attribution", "attributePRsToAgent"], false),
      ],
    },
  ];
}

/**
 * Bring the config files of the selected hosts up to date and return the ones
 * that changed, or would under `dryRun`. A problem with one file does not stop
 * the others. Messages name keys, never values: these files can hold API keys.
 */
export function syncHostSettings(
  root: string,
  vendors: readonly string[],
  options: HostSettingsOptions = {},
): string[] {
  const files = new Map<string, { secret: boolean; edits: Edit[] }>();
  for (const entry of hostSettings(root, options)) {
    const { vendor, path, needs, secret = false, edits } = entry;
    if (!vendors.includes(vendor) || edits.length === 0) continue;
    if (needs !== undefined && !existsSync(needs)) continue;
    if (linkTextInTheWay(path)) continue;
    const file = files.get(path) ?? { secret, edits: [] };
    file.edits.push(...edits);
    files.set(path, file);
  }

  const warn = (message: string): void => {
    if (!options.quiet && !options.dryRun)
      console.log(`${pc.yellow("⚠")} ${message}`);
  };
  const changed: string[] = [];
  for (const [path, { secret, edits }] of files) {
    try {
      const doc = browserMcpDocument({
        path,
        keys: [],
        format: path.endsWith(".toml") ? "toml" : "jsonc",
      });
      for (const edit of edits) edit(doc, warn);
      const change = doc.result();
      if (!change) continue;
      const write = secret ? atomicWriteFileSync : safeWriteFile;
      if (!options.dryRun) write(path, change.content);
      changed.push(path);
    } catch (error) {
      warnUnmergeable(
        path,
        error instanceof Error ? error.message : String(error),
      );
    }
  }
  return changed;
}
