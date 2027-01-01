import * as fs from "node:fs";
import { join } from "node:path";
import { INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import { clearNonDirectory } from "../../utils/fs-utils.js";
import { isLinkText, leavesLinkText } from "../../utils/link-text.js";
import { recordManagedSkills } from "../managed-skill-ownership.js";
import { seededStackManifest } from "./stack-manifest.js";
import {
  clearLegacyWorkflowLinks,
  getNativeWorkflowNames,
} from "./workflow-links.js";

/**
 * Copy one folder of `.agents/`; false when the release does not hold it, or
 * when Git wrote a link as text there.
 */
function copyDefinitions(
  sourceDir: string,
  installRoot: string,
  folder: string,
): boolean {
  const src = join(sourceDir, ".agents", folder);
  if (!fs.existsSync(src)) return false;
  const dest = join(installRoot, ".agents", folder);
  if (!leavesLinkText(src, dest)) return false;
  clearNonDirectory(dest);
  fs.mkdirSync(dest, { recursive: true });
  fs.cpSync(src, dest, {
    recursive: true,
    force: true,
    filter: leavesLinkText,
  });
  return true;
}

export function installSkill(
  sourceDir: string,
  skillName: string,
  installRoot: string,
  variant?: string,
): boolean {
  if (!copyDefinitions(sourceDir, installRoot, join("skills", skillName)))
    return false;
  const dest = join(installRoot, INSTALLED_SKILLS_DIR, skillName);
  const variantSrcDir = join(
    sourceDir,
    ".agents",
    "skills",
    skillName,
    "variants",
  );
  const stackDir = join(dest, "stack");

  if (
    variant &&
    fs.existsSync(join(variantSrcDir, variant)) &&
    leavesLinkText(join(variantSrcDir, variant), stackDir)
  ) {
    fs.mkdirSync(stackDir, { recursive: true });
    fs.cpSync(join(variantSrcDir, variant), stackDir, {
      recursive: true,
      force: true,
    });
    // Keep the variant's manifest: its `verify:` block is what
    // `oma verify agent` runs. Only `source` is re-stamped.
    fs.writeFileSync(
      join(stackDir, "stack.yaml"),
      seededStackManifest(join(variantSrcDir, variant), variant, "preset"),
    );

    // The chosen variant now lives in stack/, so the starter set is redundant.
    // A skill installed without a variant keeps variants/: its SKILL.md reads
    // them directly (oma-mobile), and nothing has replaced them.
    const destVariantsDir = join(dest, "variants");
    if (fs.existsSync(destVariantsDir)) {
      fs.rmSync(destVariantsDir, { recursive: true, force: true });
    }
  }

  recordManagedSkills(installRoot, [skillName]);
  return true;
}

export function installShared(sourceDir: string, installRoot: string): void {
  if (copyDefinitions(sourceDir, installRoot, join("skills", "_shared")))
    recordManagedSkills(installRoot, ["_shared"]);
}

export function installWorkflows(
  sourceDir: string,
  installRoot: string,
  retiredFiles?: Record<string, readonly string[]>,
): void {
  copyDefinitions(sourceDir, installRoot, "workflows");
  const nativeWorkflows = getNativeWorkflowNames(sourceDir);
  if (nativeWorkflows.length === 0) return;
  const collisions = new Set(
    clearLegacyWorkflowLinks(installRoot, nativeWorkflows, retiredFiles),
  );
  for (const name of nativeWorkflows) {
    if (collisions.has(name)) continue;
    copyDefinitions(sourceDir, installRoot, join("skills", name));
  }
}

/**
 * Hooks and agents go into the project because `link()` reads
 * `.agents/hooks/variants/<vendor>.json` and `.agents/agents/*.md` there, not
 * in the release: without them a fresh install wires no hooks, HUD or vendor
 * subagents.
 */
export function installHooks(sourceDir: string, installRoot: string): void {
  copyDefinitions(sourceDir, installRoot, "hooks");
}

export function installAgents(sourceDir: string, installRoot: string): void {
  copyDefinitions(sourceDir, installRoot, "agents");
}

export function installRules(sourceDir: string, installRoot: string): void {
  copyDefinitions(sourceDir, installRoot, "rules");
}

/**
 * Place the settings the user owns: the shipped template when a file is
 * missing, never over an existing one unless `force` resets it.
 */
export function installConfigs(
  sourceDir: string,
  installRoot: string,
  force = false,
): void {
  for (const name of ["mcp.json", "oma-config.yaml"]) {
    const src = join(sourceDir, ".agents", name);
    const dest = join(installRoot, ".agents", name);
    if (!fs.existsSync(src) || (!force && fs.existsSync(dest))) continue;
    if (isLinkText(dest)) continue;
    fs.mkdirSync(join(installRoot, ".agents"), { recursive: true });
    fs.cpSync(src, dest);
  }
}
