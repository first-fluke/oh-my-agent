import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import pc from "picocolors";
import { isWorkflowFolder } from "../../../../.agents/hooks/core/fs-utils.js";
import { findLinkTexts, linkTextsMessage } from "../../platform/link-texts.js";
import { oldEntryNotes } from "../../platform/old-host-entries.js";
import type { HostEntry } from "../../platform/skills-installer/host-entries.js";
import { readVendorsFromConfig } from "../../platform/skills-installer/vendor-config.js";
import { resolveWorkflowSource } from "../../platform/skills-installer/workflow-dependencies.js";
import { getInstalledWorkflowNames } from "../../platform/skills-installer/workflow-links.js";
import {
  findUnlistedRoleFiles,
  unlistedRoleFilesMessage,
} from "../../platform/unlisted-role-files.js";
import { parseFrontmatter } from "../../utils/frontmatter.js";
import { isFolder } from "../../utils/fs-utils.js";
import { installCommand } from "../../utils/install-mode-text.js";
import type { UpdateUI } from "./ui.js";

const listDir = (dir: string) =>
  isFolder(dir) ? readdirSync(dir, { withFileTypes: true }) : [];

/** Skill and workflow names installed under `root`, sorted. */
export function readArtifacts(root: string): {
  skills: string[];
  workflows: string[];
} {
  const skillsDir = join(root, ".agents", "skills");
  return {
    skills: listDir(skillsDir)
      .filter(
        (entry) =>
          entry.isDirectory() &&
          entry.name.startsWith("oma-") &&
          !isWorkflowFolder(skillsDir, entry.name),
      )
      .map((entry) => entry.name)
      .sort(),
    workflows: getInstalledWorkflowNames(root),
  };
}

/** `name: first sentence of its description`, for one line of a note. */
export function describeArtifact(
  root: string,
  kind: "skills" | "workflows",
  name: string,
): string {
  const file =
    kind === "skills"
      ? join(root, ".agents", "skills", name, "SKILL.md")
      : (resolveWorkflowSource(root, name)?.file ??
        join(root, ".agents", "workflows", `${name}.md`));
  const description = existsSync(file)
    ? parseFrontmatter(readFileSync(file, "utf-8")).frontmatter.description
    : undefined;
  if (typeof description !== "string" || !description.trim())
    return `  ${pc.cyan(name)}`;
  const sentence = description.trim().split(/(?<=[.!?])\s+/)[0] ?? "";
  return `  ${pc.cyan(name)}: ${pc.dim(sentence.length > 100 ? `${sentence.slice(0, 97)}...` : sentence)}`;
}

/** Render the "What's new" note comparing artifacts before/after the update. */
export function noteArtifactDiff(
  ui: UpdateUI,
  cwd: string,
  before: ReturnType<typeof readArtifacts>,
): void {
  const after = readArtifacts(cwd);
  const lines = (["skills", "workflows"] as const).flatMap((kind) => {
    const label = kind === "skills" ? "Skills" : "Workflows";
    const added = after[kind].filter((name) => !before[kind].includes(name));
    const removed = before[kind].filter((name) => !after[kind].includes(name));
    return [
      ...(added.length > 0
        ? [
            pc.green(`+ ${label}`),
            ...added.map((name) => describeArtifact(cwd, kind, name)),
          ]
        : []),
      ...(removed.length > 0
        ? [`${pc.red(`- ${label}`)} ${removed.join(", ")}`]
        : []),
    ];
  });
  if (lines.length > 0) ui.note(lines.join("\n"), "What's new");
}

/** Render the "New skills available" note for skills this update left out. */
export function noteNewSkills(ui: UpdateUI, newSkills: string[]): void {
  if (newSkills.length === 0) return;
  const one = newSkills.length === 1;
  ui.note(
    [
      pc.dim(
        `${newSkills.length} new skill${one ? "" : "s"} shipped in this release but ${one ? "was" : "were"} not installed:`,
      ),
      ...newSkills,
      pc.dim(
        `Run ${pc.cyan(installCommand("oma update --with-new-skills"))} to add ${one ? "it" : "them"}.`,
      ),
    ].join("\n"),
    "New skills available",
  );
}

/**
 * One note for role files of hosts that `vendors` does not list. No update
 * touches them, and they can name documents that the update deleted.
 */
export function noteUnlistedRoleFiles(
  ui: UpdateUI,
  root: string,
  nativeRoot: string,
  updatedHosts: readonly string[] = [],
): void {
  const message = unlistedRoleFilesMessage(
    findUnlistedRoleFiles(root, nativeRoot, { updatedHosts }),
  );
  if (message) ui.note(message, "Role files");
}

/** Name the links that Git wrote as text where a configured host reads. */
export function warnLinkTexts(ui: UpdateUI, root: string): void {
  const message = linkTextsMessage(
    findLinkTexts(root, readVendorsFromConfig(root)),
  );
  if (message) ui.warn(message);
}

/** Render the note for the old entries that were removed from the hosts. */
export function noteOldEntries(
  ui: UpdateUI,
  root: string,
  removed: HostEntry[],
): void {
  if (removed.length === 0) return;
  ui.note(
    oldEntryNotes(root, removed)
      .map(
        ({ label, reason }) =>
          `${pc.green("✓")} ${label} ${pc.dim(`(${reason})`)}`,
      )
      .join("\n"),
    "Removed old entries",
  );
}
