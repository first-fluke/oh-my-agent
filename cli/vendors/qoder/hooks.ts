import {
  existsSync,
  lstatSync,
  readdirSync,
  readFileSync,
  rmdirSync,
  unlinkSync,
} from "node:fs";
import { join } from "node:path";
import { generateOmaHookWrapper } from "@cli/platform/hooks-composer/oma-hook-wrapper.js";
import { HOOK_FILES_MANIFEST } from "@cli/platform/hooks-composer/script-copy.js";
import { installHooksFromVariant } from "@cli/platform/hooks-composer.js";
import { contentMatchesHash } from "@cli/utils/hash.js";
import { atomicWriteFileSync } from "@cli/utils/safe-write.js";
import { isRecord } from "@cli/utils/type-guards.js";
import variant from "../../../.agents/hooks/variants/qoder.json" with {
  type: "json",
};
import {
  hasQoderSettings,
  qoderHome,
  removeQoderSettings,
} from "./settings.js";

export function installQoderHooks(
  sourceDir: string,
  nativeRoot: string,
  userScope: boolean,
): void {
  if (userScope) {
    installHooksFromVariant(sourceDir, qoderHome(), {
      ...variant,
      hookDir: "hooks",
      settingsFile: "settings.json",
      projectDirEnv: null,
    });
  } else {
    installHooksFromVariant(sourceDir, nativeRoot, variant);
  }
}

export function hasQoderHooks(nativeRoot: string, userScope: boolean): boolean {
  const dir = userScope ? qoderHome() : join(nativeRoot, ".qoder");
  if (
    hasQoderSettings(join(dir, "settings.json")) ||
    (!userScope && hasQoderSettings(join(dir, "settings.local.json")))
  )
    return true;
  const wrapper = join(dir, "hooks/oma-hook.sh");
  try {
    if (!lstatSync(wrapper).isFile()) return false;
    const content = readFileSync(wrapper, "utf8");
    return (
      content === generateOmaHookWrapper() ||
      content === generateOmaHookWrapper(nativeRoot)
    );
  } catch {
    return false;
  }
}

export function removeQoderHooks(nativeRoot: string, userScope: boolean): void {
  const dir = userScope ? qoderHome() : join(nativeRoot, ".qoder");
  removeQoderSettings(join(dir, "settings.json"));
  if (!userScope) removeQoderSettings(join(dir, "settings.local.json"));
  const hooksDir = join(dir, "hooks");
  const wrapper = join(hooksDir, "oma-hook.sh");
  if (existsSync(wrapper) && lstatSync(wrapper).isFile()) {
    const content = readFileSync(wrapper, "utf8");
    if (
      content === generateOmaHookWrapper() ||
      content === generateOmaHookWrapper(nativeRoot)
    )
      unlinkSync(wrapper);
  }
  const scriptsDir = join(hooksDir, "oma");
  const manifestPath = join(scriptsDir, HOOK_FILES_MANIFEST);
  if (!existsSync(manifestPath) || !lstatSync(manifestPath).isFile()) return;
  let manifest: unknown;
  try {
    manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
  } catch {
    return;
  }
  if (
    !isRecord(manifest) ||
    manifest.schemaVersion !== 1 ||
    !isRecord(manifest.files)
  )
    return;
  const remaining = { ...manifest.files };
  for (const [name, hash] of Object.entries(remaining)) {
    if (!/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(name) || typeof hash !== "string")
      continue;
    const path = join(scriptsDir, name);
    if (!existsSync(path)) {
      delete remaining[name];
      continue;
    }
    if (
      lstatSync(path).isFile() &&
      contentMatchesHash(readFileSync(path), hash)
    ) {
      unlinkSync(path);
      delete remaining[name];
    }
  }
  if (Object.keys(remaining).length)
    atomicWriteFileSync(
      manifestPath,
      `${JSON.stringify({ ...manifest, files: remaining }, null, 2)}\n`,
    );
  else unlinkSync(manifestPath);
  if (readdirSync(scriptsDir).length === 0) rmdirSync(scriptsDir);
}
