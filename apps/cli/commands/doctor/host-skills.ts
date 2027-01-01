/** Whether each host finds oma's skills and workflows, and each one once. */
import { existsSync } from "node:fs";
import { join } from "node:path";
import pc from "picocolors";
import { linkedPath } from "../../../../.agents/hooks/core/fs-utils.js";
import { INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import {
  entryLabel,
  OLD_ENTRIES_FIX_COMMAND,
  oldEntryNotes,
} from "../../platform/old-host-entries.js";
import { getInstalledSkillNames } from "../../platform/skills-installer/skill-symlinks.js";
import { readVendorsFromConfig } from "../../platform/skills-installer/vendor-config.js";
import { hostSkillsDir } from "../../platform/skills-installer/vendor-dirs.js";
import { getAvailableWorkflowNames } from "../../platform/skills-installer/workflow-links.js";
import type { CliVendor } from "../../types/index.js";
import { loadOmaConfig } from "../../utils/config.js";
import { isLink } from "../../utils/fs-utils.js";
import { installCommand } from "../../utils/install-mode-text.js";
import { linkTextInTheWay } from "../../utils/link-text.js";
import type { DoctorReport } from "./types.js";

/** Lines shown before the rest is a number; `--json` carries them all. */
const PREVIEW_LIMIT = 10;

export interface HostSkillsGap {
  /** The folder that the hosts read. */
  folder: string;
  hosts: CliVendor[];
  /** The skills and workflows that they do not find there. */
  missing: string[];
}

/**
 * Whether a host lacks a skill for another reason than a link that Git wrote as
 * text. `linkTextsMessage` names those, and no `oma link` puts them right.
 */
function isMissing(file: string): boolean {
  const opens = existsSync(file) && (isLink(file) || !linkedPath(file));
  return !opens && !linkTextInTheWay(file);
}

/** Look into the folder that each selected host reads. */
export function collectHostSkills(root: string): HostSkillsGap[] {
  // Without a list nobody said which hosts are in use.
  if (!Array.isArray(loadOmaConfig(root)?.vendors)) return [];
  const names = [
    ...getInstalledSkillNames(root).filter((name) =>
      existsSync(join(root, INSTALLED_SKILLS_DIR, name, "SKILL.md")),
    ),
    ...getAvailableWorkflowNames(root),
  ];
  const folders = new Map<string, CliVendor[]>();
  for (const vendor of readVendorsFromConfig(root)) {
    const dir = hostSkillsDir(vendor, root);
    folders.set(dir, [...(folders.get(dir) ?? []), vendor]);
  }
  return [...folders].flatMap(([dir, hosts]) => {
    const missing = names.filter((name) =>
      isMissing(join(dir, name, "SKILL.md")),
    );
    return missing.length > 0
      ? [{ folder: entryLabel(root, dir), hosts, missing }]
      : [];
  });
}

/** The doctor note, or `undefined` when every host shows everything once. */
export function formatHostSkills({
  installRoot,
  hostSkills = [],
  oldEntries = [],
}: Pick<DoctorReport, "installRoot" | "hostSkills" | "oldEntries">):
  | string
  | undefined {
  const lines = [
    ...hostSkills.map(
      ({ folder, hosts, missing }) =>
        `${folder} (read by ${hosts.join(", ")}) lacks ${missing.length}: ${missing.join(", ")}`,
    ),
    ...oldEntryNotes(installRoot, oldEntries).map(
      ({ label, reason }) => `${label} is old: ${reason}`,
    ),
  ];
  if (lines.length === 0) return undefined;
  const hidden = lines.length - PREVIEW_LIMIT;
  return [
    ...lines
      .slice(0, PREVIEW_LIMIT)
      .map((line) => `${pc.yellow("⚠️")}  ${line}`),
    ...(hidden > 0 ? [pc.dim(`… and ${hidden} more`)] : []),
    `Run ${pc.cyan(installCommand(OLD_ENTRIES_FIX_COMMAND))} to put this right.`,
  ].join("\n");
}
