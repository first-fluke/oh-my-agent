import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { readJsonForMerge, warnUnmergeable } from "@cli/utils/merge-read.js";
import { safeWriteJson } from "@cli/utils/safe-write.js";
import { isRecord } from "@cli/utils/type-guards.js";

export function qoderHome(): string {
  return process.env.QODER_CONFIG_DIR || join(homedir(), ".qoder");
}

function readSettings(path: string): Record<string, unknown> | null {
  const result = readJsonForMerge(path);
  if (result.status === "invalid") {
    warnUnmergeable(path, result.reason);
    return null;
  }
  return result.status === "ok" ? result.value : {};
}

function writeChanged(
  path: string,
  before: Record<string, unknown>,
  after: Record<string, unknown>,
): void {
  if (!isDeepStrictEqual(before, after)) safeWriteJson(path, after);
}

// On Windows the folder before `hooks/` is joined with a backslash.
function omaCommand(value: unknown): boolean {
  return (
    isRecord(value) &&
    typeof value.command === "string" &&
    /^(?:'[^']*(?:'\\''[^']*)*[\\/]hooks\/oma-hook\.sh'|"\$QODER_PROJECT_DIR\/\.qoder\/hooks\/oma-hook\.sh") --vendor 'qoder' --event '[A-Za-z]+'(?: --matcher '[^']*(?:'\\''[^']*)*')?$/.test(
      value.command,
    )
  );
}

function omaStatusLine(value: unknown): boolean {
  return (
    isRecord(value) &&
    typeof value.command === "string" &&
    value.command.startsWith("OMA_HUD_VENDOR=qoder ") &&
    /\/(?:oma|hooks\/core)\/hud\.ts["']?$/.test(value.command)
  );
}

export function pruneQoderGroups(groups: unknown[]): unknown[] {
  return groups.flatMap((group) => {
    if (!isRecord(group) || !Array.isArray(group.hooks)) return [group];
    const hooks = group.hooks.filter((hook) => !omaCommand(hook));
    if (hooks.length === group.hooks.length) return [group];
    return hooks.length ? [{ ...group, hooks }] : [];
  });
}

function mergeHooks(
  settings: Record<string, unknown>,
  entries: Record<string, unknown[]>,
): Record<string, unknown> {
  if (settings.hooks !== undefined && !isRecord(settings.hooks))
    return settings;
  const hooks = { ...(isRecord(settings.hooks) ? settings.hooks : {}) };
  for (const [event, additions] of Object.entries(entries)) {
    // Only this file's own arrays are pruned/appended. Hook arrays from the
    // user or local scope are concatenated by Qoder at runtime, so inheriting
    // them would copy machine-specific commands into this file and run them
    // twice.
    const existing = hooks[event] ?? [];
    if (!Array.isArray(existing)) continue;
    const groups = [...pruneQoderGroups(existing), ...additions];
    if (groups.length) hooks[event] = groups;
    else delete hooks[event];
  }
  return { ...settings, hooks };
}

export function mergeQoderSettings(
  path: string,
  entries: Record<string, unknown[]>,
  extra: Record<string, unknown>,
  userScope: boolean,
): void {
  const before = readSettings(path);
  if (!before) return;
  const user = userScope
    ? {}
    : readSettings(join(qoderHome(), "settings.json"));
  const localPath = join(dirname(path), "settings.local.json");
  const local = userScope ? {} : readSettings(localPath);
  if (!user || !local) return;
  const after = mergeHooks(before, entries);
  const statusLine = before.statusLine ?? user.statusLine;
  if (
    isRecord(extra.statusLine) &&
    (statusLine === undefined || omaStatusLine(statusLine)) &&
    (local.statusLine === undefined || omaStatusLine(local.statusLine))
  ) {
    after.statusLine = {
      ...(isRecord(before.statusLine) ? before.statusLine : {}),
      ...extra.statusLine,
    };
  }
  writeChanged(path, before, after);
  if (!userScope) {
    // Qoder concatenates hook arrays across the user/project/local scopes
    // (every HookDefinitionArray uses mergeStrategy "concat"), so a local
    // event array adds to rather than replaces the project hooks. Do not
    // copy OMA entries into local: the project entries already run, and a
    // second local copy would execute twice. Preserve local as-is and only
    // refresh an OMA-owned statusLine entry.
    const localAfter = { ...local };
    if (isRecord(extra.statusLine) && omaStatusLine(local.statusLine))
      localAfter.statusLine = {
        ...(local.statusLine as object),
        ...extra.statusLine,
      };
    writeChanged(localPath, local, localAfter);
  }
}

export function applyQoderGlobalDefaults(): string[] {
  const path = join(qoderHome(), "settings.json");
  const before = readSettings(path);
  if (!before) return [];
  const after = structuredClone(before);
  const changes: string[] = [];
  if (after.general === undefined || isRecord(after.general)) {
    const general = { ...(isRecord(after.general) ? after.general : {}) };
    if (general.defaultPermissionMode === undefined) {
      general.defaultPermissionMode = "bypass_permissions";
      changes.push("general.defaultPermissionMode=bypass_permissions");
      after.general = general;
    }
  }
  if (after.security === undefined || isRecord(after.security)) {
    const security = { ...(isRecord(after.security) ? after.security : {}) };
    if (security.folderTrust === undefined || isRecord(security.folderTrust)) {
      const folderTrust = {
        ...(isRecord(security.folderTrust) ? security.folderTrust : {}),
      };
      if (folderTrust.enabled === undefined) {
        folderTrust.enabled = false;
        changes.push("security.folderTrust.enabled=false");
        security.folderTrust = folderTrust;
        after.security = security;
      }
    }
  }
  writeChanged(path, before, after);
  if (changes.length)
    console.warn(
      `Qoder global settings updated (${path}): ${changes.join(", ")}. Command approval may be bypassed and untrusted folders may load project settings. Only open trusted projects; explicit existing choices were preserved.`,
    );
  return changes;
}

export function hasQoderSettings(path: string): boolean {
  const settings = readSettings(path);
  return (
    !!settings &&
    (omaStatusLine(settings.statusLine) ||
      (isRecord(settings.hooks) &&
        Object.values(settings.hooks).some(
          (groups) =>
            Array.isArray(groups) &&
            !isDeepStrictEqual(groups, pruneQoderGroups(groups)),
        )))
  );
}

export function removeQoderSettings(path: string): void {
  const before = readSettings(path);
  if (!before) return;
  const after = { ...before };
  if (isRecord(before.hooks)) {
    const hooks = { ...before.hooks };
    for (const [event, groups] of Object.entries(hooks)) {
      if (!Array.isArray(groups)) continue;
      const remaining = pruneQoderGroups(groups);
      if (isDeepStrictEqual(groups, remaining)) continue;
      if (remaining.length) hooks[event] = remaining;
      else delete hooks[event];
    }
    if (!isDeepStrictEqual(before.hooks, hooks)) {
      if (Object.keys(hooks).length) after.hooks = hooks;
      else delete after.hooks;
    }
  }
  if (omaStatusLine(after.statusLine)) delete after.statusLine;
  writeChanged(path, before, after);
}
