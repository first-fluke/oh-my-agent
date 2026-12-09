import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as p from "@clack/prompts";
import { isMap, parseDocument } from "yaml";
import { loadUserConfig } from "../io/runtime-dispatch/config-loader.js";
import { LOCAL_CONFIG_NAME } from "../utils/config-layers.js";
import {
  type InstallPresetName,
  isInstallPresetName,
} from "./install-presets.js";

/**
 * Shared config primitives for the named install preset. Kept in `platform/`
 * so both `install` and `update` can read/write `preset:` without a
 * command-to-command dependency.
 */

export function hasSharedConfig(targetDir: string): boolean {
  return existsSync(join(targetDir, ".agents", "oma-config.yaml"));
}

/**
 * Saved `preset:` bundle, from oma-config.yaml. Distinct from the model preset
 * (`model_preset`), which a different reader owns.
 */
export function getExistingInstallPreset(
  targetDir: string,
): InstallPresetName | null {
  if (!hasSharedConfig(targetDir)) return null;
  try {
    const preset = loadUserConfig(targetDir).preset;
    return isInstallPresetName(preset) ? preset : null;
  } catch {
    return null;
  }
}

/** Persist just the install bundle, preserving every other key and comment. */
export function saveInstallPreset(
  targetDir: string,
  preset: InstallPresetName,
): void {
  savePreferences(targetDir, [[["preset"], preset]]);
  reconcileLocalOverlay(targetDir, [["preset", preset]]);
}

/**
 * The local overlay outranks oma-config.yaml, so a `language` / `model_preset`
 * it still sets would hide the choice just written to the shared file. Update
 * it in place (comments and other keys kept).
 */
export function reconcileLocalOverlay(
  root: string,
  entries: readonly (readonly [string, string])[],
): void {
  const localYaml = join(root, ".agents", LOCAL_CONFIG_NAME);
  if (!existsSync(localYaml)) return;
  const doc = parseDocument(readFileSync(localYaml, "utf-8"));
  // An invalid overlay is reported by every config read; leave it alone.
  if (doc.errors.length || !isMap(doc.contents)) return;
  const stale = entries.filter(
    ([key, value]) => doc.hasIn([key]) && doc.getIn([key]) !== value,
  );
  if (!stale.length) return;
  for (const [key, value] of stale) doc.setIn([key], value);
  writeFileSync(localYaml, doc.toString());
  p.log.info(
    `${localYaml} (local, gitignored) also set ${stale
      .map(([key]) => key)
      .join(
        ", ",
      )}, which outranks the shared config; updated it so the choice takes effect.`,
  );
}

/** Write top-level scalar preferences to oma-config.yaml, and say where. */
export function savePreferences(
  root: string,
  entries: readonly (readonly [string[], string])[],
): void {
  if (!entries.length) return;
  const path = join(root, ".agents", "oma-config.yaml");
  const doc = parseDocument(
    existsSync(path) ? readFileSync(path, "utf-8") : "",
  );
  if (doc.errors.length || (doc.contents != null && !isMap(doc.contents)))
    throw new Error(`Invalid configuration in ${path}`);
  for (const [keys, value] of entries) doc.setIn(keys, value);
  writeFileSync(path, doc.toString());
  p.log.info(
    `Saved ${entries.map(([keys]) => keys.join(".")).join(", ")} to ${path}.`,
  );
}
