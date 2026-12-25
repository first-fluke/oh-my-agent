import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { basename, dirname, join, relative, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { Document, isMap, parseDocument } from "yaml";
import { backupPathFromRoot } from "../../io/backup.js";
import { ensureGitignored } from "../../io/gitignore.js";
import { overlayConfig } from "../../utils/config-layers.js";
import { installCommand } from "../../utils/install-mode-text.js";
import { omaPaths } from "../../utils/oma-home.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import type { Migration, MigrationContext } from "./index.js";
import {
  isShippedCueTemplate,
  normalizeSharedConfigText,
  readInstallerValues,
} from "./legacy-cue-template.js";

function exportCue(file: string): Record<string, unknown> {
  const result = spawnSync("cue", ["export", "--out", "json", file], {
    encoding: "utf-8",
    maxBuffer: 10 * 1024 * 1024,
    timeout: 10_000,
  });
  if ((result.error as NodeJS.ErrnoException | undefined)?.code === "ENOENT") {
    throw new Error("cue is unavailable");
  }
  if (result.error || result.status !== 0) throw new Error("cue export failed");
  const value: unknown = JSON.parse(result.stdout);
  if (!isRecord(value)) throw new Error("cue export did not return a map");
  return value;
}

/** Patch changed values without re-creating the YAML nodes that already match. */
function patchMapping(
  doc: Document,
  current: Record<string, unknown>,
  merged: Record<string, unknown>,
  parent: string[] = [],
): void {
  for (const [key, value] of Object.entries(merged)) {
    if (isDeepStrictEqual(current[key], value)) continue;
    const path = [...parent, key];
    const previous = current[key];
    if (isRecord(previous) && isRecord(value) && isMap(doc.getIn(path, true))) {
      patchMapping(doc, previous, value, path);
    } else {
      doc.setIn(path, value);
    }
  }
}

function migrateFile(
  root: string,
  name: string,
  local: boolean,
  reportDeferred: NonNullable<MigrationContext["reportDeferred"]>,
): string | undefined {
  const cuePath = join(root, ".agents", `${name}.cue`);
  if (!existsSync(cuePath)) return;
  const yamlPath = join(root, ".agents", `${name}.yaml`);
  const hasYaml = existsSync(yamlPath);
  const label = relative(root, cuePath);
  const target = relative(root, yamlPath);
  const kept = (reason: string): undefined => {
    reportDeferred(`Kept ${cuePath}. ${reason}`);
    return undefined;
  };

  let doc: Document;
  let existing: Record<string, unknown> = {};
  if (hasYaml) {
    try {
      doc = parseDocument(readFileSync(yamlPath, "utf-8"));
      if (doc.errors.length > 0)
        return kept(
          `Fix the invalid YAML in ${target} and rerun '${installCommand("oma update")}'.`,
        );
      const value: unknown = doc.toJS({ maxAliasCount: 100 });
      if (isRecord(value)) existing = value;
      else if (doc.contents !== null)
        return kept(
          `Change ${target} to a map and rerun '${installCommand("oma update")}'.`,
        );
    } catch {
      return kept(
        `Make ${target} readable and rerun '${installCommand("oma update")}'.`,
      );
    }
  } else {
    doc = new Document();
  }

  const cueText = readFileSync(cuePath, "utf-8");
  const template =
    !local && isShippedCueTemplate(cueText, hasYaml ? existing : null);
  let settings: Record<string, unknown> = {};
  if (template) {
    if (!hasYaml) {
      const values = readInstallerValues(normalizeSharedConfigText(cueText));
      settings = {
        language: values.language ?? "en",
        model_preset: values.model_preset ?? "auto",
      };
    }
  } else {
    try {
      settings = exportCue(cuePath);
    } catch (error) {
      // The evaluator or JSON parser may include private source values in errors.
      const reason =
        error instanceof SyntaxError
          ? "invalid cue export output"
          : error instanceof Error
            ? error.message
            : "cue export failed";
      return kept(
        `${reason}. Rerun '${installCommand("oma update")}' with a working cue CLI, or move your settings into ${target} manually.`,
      );
    }
  }

  const merged = overlayConfig(existing, settings);
  let yamlText: string | undefined;
  if (!hasYaml || !isDeepStrictEqual(existing, merged)) {
    const roundTripError = `Could not preserve all settings in ${target}. Resolve its YAML aliases or merge the files manually.`;
    try {
      if (doc.contents === null) doc.contents = doc.createNode(merged);
      else patchMapping(doc, existing, merged);

      // Changes to anchors can propagate to aliases that CUE did not change.
      // Restore just those values before checking the serialized result.
      const patched: unknown = doc.toJS({ maxAliasCount: 100 });
      if (isRecord(patched) && !isDeepStrictEqual(patched, merged)) {
        patchMapping(doc, patched, merged);
      }
      const serialized = doc.toString();
      const reparsed = parseDocument(serialized);
      if (
        reparsed.errors.length > 0 ||
        !isDeepStrictEqual(reparsed.toJS({ maxAliasCount: 100 }), merged)
      )
        return kept(roundTripError);
      yamlText = serialized;
    } catch {
      return kept(roundTripError);
    }
  }

  ensureGitignored(
    root,
    local ? [".agents/backup/", target] : [".agents/backup/"],
  );
  const prefix = backupPathFromRoot(root, "remove-cue-config", "migration-");
  mkdirSync(dirname(prefix), { recursive: true });
  const backup = mkdtempSync(prefix);
  copyFileSync(cuePath, join(backup, basename(cuePath)));
  if (yamlText !== undefined && hasYaml)
    copyFileSync(yamlPath, join(backup, basename(yamlPath)));

  if (yamlText !== undefined) {
    const mode = hasYaml
      ? statSync(yamlPath).mode & 0o777
      : local
        ? 0o600
        : undefined;
    atomicWriteFileSync(yamlPath, yamlText, { mode });
  }
  rmSync(cuePath, { force: true });

  const description =
    template && hasYaml
      ? `removed template ${label}`
      : `migrated ${label} to ${target}`;
  return `${description} (backup: ${relative(root, backup)})`;
}

function migrateRoot(
  root: string,
  reportDeferred: NonNullable<MigrationContext["reportDeferred"]>,
): string[] {
  const actions: string[] = [];
  for (const [name, local] of [
    ["oma-config", false],
    ["oma-config.local", true],
  ] as const) {
    try {
      const action = migrateFile(root, name, local, reportDeferred);
      if (action) actions.push(action);
    } catch (error) {
      const code = (error as NodeJS.ErrnoException).code;
      const status = code ? ` (${code})` : "";
      reportDeferred(
        `Could not migrate ${join(root, ".agents", `${name}.cue`)}${status}. Rerun '${installCommand("oma update")}'.`,
      );
    }
  }
  return actions;
}

export const migrateRemoveCueConfig: Migration = {
  name: "039-remove-cue-config",
  up(cwd: string, ctx?: MigrationContext): string[] {
    const global = resolve(omaPaths().home);
    const project = resolve(cwd);
    const reportDeferred =
      ctx?.reportDeferred ?? ((message) => console.warn(`[config] ${message}`));
    return [
      ...migrateRoot(project, reportDeferred),
      ...(global === project ? [] : migrateRoot(global, reportDeferred)),
    ];
  },
};
