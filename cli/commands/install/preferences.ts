import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as p from "@clack/prompts";
import { isMap, parseDocument } from "yaml";
import { loadUserConfig } from "../../io/runtime-dispatch/config-loader.js";
import {
  type InstallPresetName,
  isInstallPresetName,
} from "../../platform/install-presets.js";
import { writeVendorsToConfig } from "../../platform/skills-installer.js";
import type { CliVendor } from "../../types/index.js";
import {
  LOCAL_CONFIG_NAME,
  loadConfigLayers,
} from "../../utils/config-layers.js";

const LANGUAGE_NAMES: Record<string, string> = {
  en: "English",
  ko: "한국어",
  ja: "日本語",
  zh: "中文",
  vi: "Tiếng Việt",
  de: "Deutsch",
  es: "Español",
  fr: "Français",
  nl: "Nederlands",
  pl: "Polski",
  pt: "Português",
  ru: "Русский",
  th: "ไทย",
};

/**
 * Languages with a translated README under the repository's `docs/`. The
 * release asset ships `.agents/` only, so this list also provides the
 * supported language codes for system-locale mapping. install.test.ts keeps
 * it in sync with `docs/README.*.md`.
 */
export const README_LANGUAGES = [
  "en",
  "de",
  "es",
  "fr",
  "ja",
  "ko",
  "nl",
  "pl",
  "pt",
  "ru",
  "th",
  "vi",
  "zh",
] as const;

/** Map the host's message locale to a supported response language. */
export function detectSystemLanguage(
  env: NodeJS.ProcessEnv = process.env,
  runtimeLocale: () => string = () =>
    Intl.DateTimeFormat().resolvedOptions().locale,
): string {
  const locale =
    [env.LC_ALL, env.LC_MESSAGES, env.LANG].find((value) => value?.trim()) ??
    runtimeLocale();
  const language = locale
    .trim()
    .toLowerCase()
    .split(/[-_.@]/)[0];
  return README_LANGUAGES.find((code) => code === language) ?? "en";
}

/** Re-install keeps the saved choice; a fresh install follows the host. */
export function resolveInstallLanguage(installRoot: string): string {
  return getExistingLanguage(installRoot) ?? detectSystemLanguage();
}

export function scanLanguages(
  repoDir: string,
): { value: string; label: string }[] {
  const docsDir = join(repoDir, "docs");
  let codes: string[];

  if (existsSync(docsDir)) {
    codes = ["en"];
    for (const file of readdirSync(docsDir)) {
      const match = file.match(/^README\.(.+)\.md$/);
      if (match?.[1]) codes.push(match[1]);
    }
  } else {
    codes = [...README_LANGUAGES];
  }

  return codes.map((code) => ({
    value: code,
    label: LANGUAGE_NAMES[code] ?? code,
  }));
}

function hasSharedConfig(targetDir: string): boolean {
  return existsSync(join(targetDir, ".agents", "oma-config.yaml"));
}

/** Saved `language`, from oma-config.yaml. */
export function getExistingLanguage(targetDir: string): string | null {
  if (!hasSharedConfig(targetDir)) return null;
  try {
    // Not loadUserConfig: a legacy preset name must not hide the language.
    const language = loadConfigLayers(targetDir).config.language;
    return typeof language === "string" && /^[A-Za-z-]+$/.test(language)
      ? language
      : null;
  } catch {
    return null;
  }
}

export function getExistingPreset(targetDir: string): string | null {
  if (!hasSharedConfig(targetDir)) return null;
  try {
    return loadUserConfig(targetDir).model_preset ?? null;
  } catch {
    return null;
  }
}

/**
 * Saved `preset:` bundle, from oma-config.yaml. Distinct from
 * {@link getExistingPreset}, which reads the model preset (`model_preset`).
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

/**
 * Patch oma-config.yaml with selected language, model_preset, vendors, and the
 * optional install preset. Preserve comments and settings outside the selected
 * keys.
 */
export function patchUserConfig(
  installRoot: string,
  language: string,
  modelPreset: string,
  vendors: CliVendor[],
  installPreset?: InstallPresetName | null,
): void {
  const patched: [string, string][] = [
    ["language", language],
    ["model_preset", modelPreset],
  ];
  if (installPreset) patched.push(["preset", installPreset]);

  savePreferences(
    installRoot,
    patched.map(([key, value]) => [[key], value]),
  );
  reconcileLocalOverlay(installRoot, patched);
  writeVendorsToConfig(installRoot, vendors);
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
function reconcileLocalOverlay(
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
function savePreferences(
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
