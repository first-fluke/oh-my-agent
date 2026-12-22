/**
 * Recommended Codex CLI settings managed by oh-my-agent.
 * Applies to project-local `.codex/config.toml`.
 */

import { parse as parseToml, stringify as stringifyToml } from "smol-toml";
import { isRecord } from "../../utils/type-guards.js";

// Codex CLI experimental feature flags that default to false but oh-my-agent
// enables when the user has not set them (Codex 0.124.0, 2026-05). An explicit
// user value — including `false` — is kept. `multi_agent` is omitted because it
// already defaults to true upstream.
export const RECOMMENDED_CODEX_FEATURES = {
  goals: true,
} as const;

// Codex CLI feature flags that have been renamed/removed upstream and should
// be stripped from the user's `[features]` table on install/update.
// - `codex_hooks` → `hooks` (Codex 0.124+, 2026-05): hooks is now a stable,
//   default-on feature, so we no longer write it and drop the old alias key.
// - `child_agents_md` (removed by Codex 0.144.1): the flag no longer exists in
//   `codex features list`, and `--strict-config` rejects it as dead config that
//   oma previously wrote. We strip it so existing installs stop failing strict
//   validation.
export const DEPRECATED_CODEX_FEATURES = [
  "codex_hooks",
  "child_agents_md",
] as const;

// `analytics.enabled` (default true) sends anonymized usage data to OpenAI.
// `feedback.enabled` (default true) controls user feedback submission.
// Both are gated on the `telemetry` flag from oma-config.yaml.
export interface CodexSettingsOptions {
  /** When true, omit analytics/feedback opt-outs so Codex telemetry flows normally. */
  telemetry?: boolean;
}

export interface CodexSettings {
  features?: Record<string, unknown>;
  [key: string]: unknown;
}

export function parseCodexConfig(rawText: string): CodexSettings {
  if (!rawText.trim()) return {};
  try {
    const parsed = parseToml(rawText);
    return isRecord(parsed) ? (parsed as CodexSettings) : {};
  } catch {
    return {};
  }
}

export function serializeCodexConfig(settings: CodexSettings): string {
  return stringifyToml(settings as Record<string, unknown>);
}

function privacyKeysMatch(
  table: Record<string, unknown> | undefined,
  key: string,
  telemetryEnabled: boolean,
): boolean {
  if (telemetryEnabled) {
    return !(table && key in table);
  }
  return table?.[key] === false;
}

export function needsCodexSettingsUpdate(
  settings: unknown,
  options: CodexSettingsOptions = {},
): boolean {
  if (!isRecord(settings)) return true;
  const typed = settings as CodexSettings;
  const features = isRecord(typed.features) ? typed.features : undefined;
  for (const key of Object.keys(RECOMMENDED_CODEX_FEATURES)) {
    // An explicit user value (including `false`) is kept; only absent flags
    // are filled in.
    if (typeof features?.[key] !== "boolean") return true;
  }
  for (const key of DEPRECATED_CODEX_FEATURES) {
    if (features && key in features) return true;
  }

  const telemetryEnabled = options.telemetry === true;
  const analytics = isRecord(typed.analytics) ? typed.analytics : undefined;
  if (!privacyKeysMatch(analytics, "enabled", telemetryEnabled)) return true;
  const feedback = isRecord(typed.feedback) ? typed.feedback : undefined;
  if (!privacyKeysMatch(feedback, "enabled", telemetryEnabled)) return true;

  return false;
}

function applyPrivacyTable(
  base: CodexSettings,
  tableKey: "analytics" | "feedback",
  optOut: boolean,
): void {
  const current = isRecord(base[tableKey])
    ? { ...(base[tableKey] as Record<string, unknown>) }
    : {};
  if (optOut) {
    current.enabled = false;
  } else {
    delete current.enabled;
  }
  if (Object.keys(current).length > 0) {
    base[tableKey] = current;
  } else if (tableKey in base) {
    delete base[tableKey];
  }
}

export function applyCodexSettings(
  settings: unknown,
  options: CodexSettingsOptions = {},
): CodexSettings {
  const base: CodexSettings = isRecord(settings)
    ? (settings as CodexSettings)
    : {};
  const currentFeatures = isRecord(base.features) ? base.features : {};
  const nextFeatures: Record<string, unknown> = { ...currentFeatures };
  for (const [key, value] of Object.entries(RECOMMENDED_CODEX_FEATURES)) {
    if (typeof nextFeatures[key] !== "boolean") nextFeatures[key] = value;
  }
  for (const key of DEPRECATED_CODEX_FEATURES) {
    delete nextFeatures[key];
  }
  base.features = nextFeatures;

  const optOut = options.telemetry !== true;
  applyPrivacyTable(base, "analytics", optOut);
  applyPrivacyTable(base, "feedback", optOut);

  return base;
}
