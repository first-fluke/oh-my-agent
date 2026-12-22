import { isRecord } from "../../utils/type-guards.js";
/**
 * Recommended Qwen Code settings managed by oh-my-agent.
 * Applies to project-local `.qwen/settings.json`.
 */

// `privacy.usageStatisticsEnabled` (default true) controls anonymized usage
// stats sent to Alibaba. Gated on the `telemetry` flag from oma-config.yaml
// (default off → flag set to false). Qwen Code shares this schema with
// Gemini CLI (upstream fork).
export interface QwenSettingsOptions {
  /** When true, omit `privacy.usageStatisticsEnabled` opt-out. */
  telemetry?: boolean;
  /**
   * When true, the user-level `~/.qwen/settings.json` defines
   * `modelProviders`. Qwen Code seals provider model entries, so a
   * project-level `model.generationConfig.timeout` is ignored for them and
   * only produces a startup warning — oma leaves it unpinned instead.
   */
  userModelProviders?: boolean;
}

export interface QwenSettings {
  mcpServers?: Record<string, Record<string, unknown>>;
  memory?: {
    enableManagedAutoMemory?: boolean;
    enableManagedAutoDream?: boolean;
    [key: string]: unknown;
  };
  general?: {
    gitCoAuthor?: {
      commit?: boolean;
      [key: string]: unknown;
    };
    [key: string]: unknown;
  };
  model?: {
    generationConfig?: {
      timeout?: number;
    };
    [key: string]: unknown;
  };
  [key: string]: unknown;
}

const QWEN_ALLOWED_MCP_SERVER_KEYS = new Set([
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

export function sanitizeQwenSettings(rawSettings: unknown): QwenSettings {
  const qwenSettings = normalizeQwenSettings(rawSettings);
  if (qwenSettings.mcpServers) {
    qwenSettings.mcpServers = Object.fromEntries(
      Object.entries(qwenSettings.mcpServers).map(([name, server]) => [
        name,
        Object.fromEntries(
          Object.entries(server).filter(([key]) =>
            QWEN_ALLOWED_MCP_SERVER_KEYS.has(key),
          ),
        ),
      ]),
    );
  }
  return qwenSettings;
}

function normalizeQwenSettings(input: unknown): QwenSettings {
  if (!isRecord(input)) return {};
  const mcpServers = isRecord(input.mcpServers)
    ? (input.mcpServers as Record<string, Record<string, unknown>>)
    : undefined;
  return { ...input, mcpServers };
}

/**
 * Request timeout (ms) oma pins for Qwen model generation. Qwen Code's stock
 * default is short enough that long agent turns abort mid-stream, so oma
 * writes an explicit 5-minute ceiling.
 *
 * The pin is a floor: a missing or lower value (e.g. an older oma pin) is
 * raised, and a user's higher value is kept as-is.
 *
 * Where it lands depends on the settings shape: newer configs carry a
 * `modelProviders` map (per-provider entry lists) and the timeout belongs on
 * each provider entry; older configs have none, and the single top-level
 * `model.generationConfig` is the only slot. The two are mutually exclusive —
 * when `modelProviders` is present the top-level copy is removed so there is
 * exactly one source of truth. When the providers live in the user-level
 * settings instead (`userModelProviders`), the project file has no slot that
 * Qwen Code honors, so no top-level copy is written either.
 */
export const QWEN_REQUEST_TIMEOUT_MS = 300_000;

function updateModelProvidersTimeout(
  modelProviders: unknown,
  timeout: number,
): void {
  if (!isRecord(modelProviders)) return;
  for (const key of Object.keys(modelProviders)) {
    const list = modelProviders[key];
    if (!Array.isArray(list)) continue;
    for (const item of list) {
      if (!isRecord(item)) continue;
      const genConfig = isRecord(item.generationConfig)
        ? item.generationConfig
        : {};
      if (meetsTimeoutFloor(genConfig.timeout, timeout)) continue;
      item.generationConfig = { ...genConfig, timeout };
    }
  }
}

/** True when `value` is a number at or above the pinned floor. */
function meetsTimeoutFloor(value: unknown, floor: number): boolean {
  return typeof value === "number" && Number.isFinite(value) && value >= floor;
}

function hasModelProvidersTimeoutMismatch(
  modelProviders: unknown,
  targetTimeout: number,
): boolean {
  if (!isRecord(modelProviders)) return false;
  for (const key of Object.keys(modelProviders)) {
    const list = modelProviders[key];
    if (!Array.isArray(list)) continue;
    for (const item of list) {
      if (!isRecord(item)) continue;
      const genConfig = isRecord(item.generationConfig)
        ? item.generationConfig
        : {};
      if (!meetsTimeoutFloor(genConfig.timeout, targetTimeout)) return true;
    }
  }
  return false;
}

function hasTopLevelTimeout(settings: QwenSettings): boolean {
  return (
    isRecord(settings.model) &&
    isRecord(settings.model.generationConfig) &&
    "timeout" in settings.model.generationConfig
  );
}

/** Drops `model.generationConfig.timeout`, pruning containers it leaves empty. */
function removeTopLevelTimeout(settings: QwenSettings): void {
  if (!isRecord(settings.model)) return;
  const model = settings.model;
  if (!isRecord(model.generationConfig)) return;
  delete model.generationConfig.timeout;
  if (Object.keys(model.generationConfig).length === 0) {
    delete model.generationConfig;
  }
  if (Object.keys(model).length === 0) {
    delete settings.model;
  }
}

/**
 * Qwen appends `Co-authored-by: Qwen-Coder <qwen-coder@alibabacloud.com>` to
 * every commit and a Qwen Code attribution line to pull request descriptions.
 * OMA's commit-msg hook only permits the configured co-author, so both default
 * off; an explicit user boolean is preserved.
 */
function applyGitCoAuthorDefault(settings: QwenSettings): void {
  const general = isRecord(settings.general) ? settings.general : {};
  const gitCoAuthor = isRecord(general.gitCoAuthor) ? general.gitCoAuthor : {};
  const commit =
    typeof gitCoAuthor.commit === "boolean" ? gitCoAuthor.commit : false;
  const pr = typeof gitCoAuthor.pr === "boolean" ? gitCoAuthor.pr : false;
  if (commit === gitCoAuthor.commit && pr === gitCoAuthor.pr) return;
  settings.general = {
    ...general,
    gitCoAuthor: { ...gitCoAuthor, commit, pr },
  };
}

function needsGitCoAuthorDefault(settings: QwenSettings): boolean {
  const general = settings.general;
  const gitCoAuthor =
    isRecord(general) && isRecord(general.gitCoAuthor)
      ? general.gitCoAuthor
      : undefined;
  return (
    typeof gitCoAuthor?.commit !== "boolean" ||
    typeof gitCoAuthor?.pr !== "boolean"
  );
}

/**
 * True when `privacy.usageStatisticsEnabled` disagrees with the telemetry
 * preference: opt-in requires the override removed, opt-out requires it
 * pinned to false.
 */
function needsPrivacyTelemetryUpdate(
  settings: Record<string, unknown>,
  telemetry: boolean | undefined,
): boolean {
  const privacy = isRecord(settings.privacy) ? settings.privacy : undefined;
  if (telemetry === true) {
    return !!privacy && "usageStatisticsEnabled" in privacy;
  }
  return privacy?.usageStatisticsEnabled !== false;
}

/**
 * Write the telemetry preference into `settings.privacy`, dropping the
 * whole `privacy` block when it would otherwise be empty.
 */
function applyPrivacyTelemetry(
  settings: Record<string, unknown>,
  telemetry: boolean | undefined,
): void {
  const currentPrivacy = isRecord(settings.privacy)
    ? { ...settings.privacy }
    : {};
  if (telemetry === true) {
    delete currentPrivacy.usageStatisticsEnabled;
  } else {
    currentPrivacy.usageStatisticsEnabled = false;
  }
  if (Object.keys(currentPrivacy).length > 0) {
    settings.privacy = currentPrivacy;
  } else if ("privacy" in settings) {
    delete settings.privacy;
  }
}

export function needsQwenSettingsUpdate(
  rawSettings: unknown,
  options: QwenSettingsOptions = {},
): boolean {
  const normalized = normalizeQwenSettings(rawSettings);
  const sanitized = sanitizeQwenSettings(rawSettings);
  if (JSON.stringify(normalized) !== JSON.stringify(sanitized)) return true;

  // applyQwenSettings drops `contentGenerator` and the retired `hooksConfig`
  // block, and every call site gates that apply behind this function — without
  // reporting the leftover keys here the removal is unreachable for a config
  // that is otherwise already current.
  if ("contentGenerator" in sanitized) return true;
  if ("hooksConfig" in sanitized) return true;

  if (
    !isRecord(sanitized.memory) ||
    typeof sanitized.memory.enableManagedAutoMemory !== "boolean" ||
    typeof sanitized.memory.enableManagedAutoDream !== "boolean"
  ) {
    return true;
  }

  if (needsGitCoAuthorDefault(sanitized)) return true;

  if (isRecord(sanitized.modelProviders)) {
    if (
      hasModelProvidersTimeoutMismatch(
        sanitized.modelProviders,
        QWEN_REQUEST_TIMEOUT_MS,
      )
    ) {
      return true;
    }
    // A leftover top-level copy must be cleared once modelProviders owns it.
    if (hasTopLevelTimeout(sanitized)) return true;
  } else if (options.userModelProviders) {
    // User-level providers ignore the project top-level copy; clear it.
    if (hasTopLevelTimeout(sanitized)) return true;
  } else if (
    !meetsTimeoutFloor(
      sanitized.model?.generationConfig?.timeout,
      QWEN_REQUEST_TIMEOUT_MS,
    )
  ) {
    return true;
  }

  return needsPrivacyTelemetryUpdate(sanitized, options.telemetry);
}

export function applyQwenSettings(
  rawSettings: unknown,
  options: QwenSettingsOptions = {},
): QwenSettings {
  const qwenSettings = sanitizeQwenSettings(rawSettings);
  delete qwenSettings.contentGenerator;
  // Qwen Code 0.25.x reads the top-level `disableAllHooks` instead of the
  // Gemini-era `hooksConfig`; hooks are enabled unless that flag is set.
  delete qwenSettings.hooksConfig;

  applyGitCoAuthorDefault(qwenSettings);

  // Qwen enables background memory extraction and dream consolidation by
  // default. Install explicit opt-outs while preserving preferences set
  // through Qwen's /memory controls.
  const memory = isRecord(qwenSettings.memory) ? qwenSettings.memory : {};
  qwenSettings.memory = {
    ...memory,
    enableManagedAutoMemory:
      typeof memory.enableManagedAutoMemory === "boolean"
        ? memory.enableManagedAutoMemory
        : false,
    enableManagedAutoDream:
      typeof memory.enableManagedAutoDream === "boolean"
        ? memory.enableManagedAutoDream
        : false,
  };

  if (isRecord(qwenSettings.modelProviders)) {
    updateModelProvidersTimeout(
      qwenSettings.modelProviders,
      QWEN_REQUEST_TIMEOUT_MS,
    );
    removeTopLevelTimeout(qwenSettings);
  } else if (options.userModelProviders) {
    removeTopLevelTimeout(qwenSettings);
  } else {
    const existingModel = isRecord(qwenSettings.model)
      ? qwenSettings.model
      : {};
    const existingGenConfig = isRecord(existingModel.generationConfig)
      ? existingModel.generationConfig
      : {};

    if (
      !meetsTimeoutFloor(existingGenConfig.timeout, QWEN_REQUEST_TIMEOUT_MS)
    ) {
      qwenSettings.model = {
        ...existingModel,
        generationConfig: {
          ...existingGenConfig,
          timeout: QWEN_REQUEST_TIMEOUT_MS,
        },
      };
    }
  }

  applyPrivacyTelemetry(qwenSettings, options.telemetry);

  return qwenSettings;
}
