import * as fs from "node:fs";
import { join } from "node:path";
import { CLI_SKILLS_DIR, INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import type { CliTool } from "../../types/index.js";
import { tildePath } from "../../utils/display-path.js";
import { safeGetInstallMode } from "../install-context.js";
import { canProjectSource } from "./persistent-source.js";
import {
  canLinkSkills,
  getVendorDisplayPath,
  readsThroughLink,
  sharedSkillsDir,
  vendorSkillsDir,
} from "./vendor-dirs.js";
import { lstat, readDir, VendorLinks } from "./vendor-links.js";
import { inspectWorkflowAvailability } from "./workflow-dependencies.js";

interface LinkOutcome {
  created: string[];
  skipped: string[];
}

/** Names of the workflows in `<installRoot>/.agents/workflows/*.md`. */
export function getInstalledWorkflowNames(installRoot: string): string[] {
  const dir = join(installRoot, ".agents", "workflows");
  if (!fs.existsSync(dir)) return [];
  return fs
    .readdirSync(dir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
    .map((entry) => entry.name.slice(0, -".md".length))
    .sort();
}

/** The workflows that can run, and why each other one cannot. */
function checkWorkflows(
  installRoot: string,
  names: readonly string[],
): { available: string[]; unavailable: string[] } {
  const available: string[] = [];
  const unavailable: string[] = [];
  for (const name of names) {
    const state = inspectWorkflowAvailability(installRoot, name);
    if (state.available) available.push(name);
    else
      unavailable.push(
        `${name} (disabled: ${state.issue ?? `missing required skills ${state.missingRequired.join(", ")}`})`,
      );
  }
  return { available, unavailable };
}

/** The workflows whose required skills are installed. */
export function getAvailableWorkflowNames(installRoot: string): string[] {
  return checkWorkflows(installRoot, getInstalledWorkflowNames(installRoot))
    .available;
}

/**
 * Make oma's workflow entries in `dir` equal to `names`: remove the ones of
 * other workflows, then link each name as `<name>/SKILL.md`. The workflow file
 * is its own manifest. `whole` is that of {@link VendorLinks.place}.
 */
function syncWorkflowLinks(
  links: VendorLinks,
  dir: string,
  label: string,
  names: readonly string[],
  whole = false,
): LinkOutcome {
  const outcome: LinkOutcome = { created: [], skipped: [] };
  const skills = join(links.agentsDir, "skills");

  for (const entry of readDir(dir)) {
    const { name } = entry;
    const folder = join(dir, name);
    const wanted = names.includes(name);
    if (entry.isDirectory()) {
      if (!wanted && links.isWorkflow(dir, name))
        links.remove(join(folder, "SKILL.md"), folder);
      continue;
    }
    // Older releases linked the whole folder. A link to a skill stays.
    const link = links.entry(folder);
    if (
      link?.live
        ? link.source === join(skills, name) && links.isWorkflow(skills, name)
        : link && wanted
    )
      links.remove(folder);
  }

  for (const name of names) {
    const folder = join(dir, name);
    const stat = lstat(folder);
    const reason =
      stat && !stat.isDirectory()
        ? "unexpected entry"
        : links.place(
            join(folder, "SKILL.md"),
            links.workflow(name),
            "file",
            whole,
          );
    if (reason) outcome.skipped.push(`${join(label, name)} (${reason})`);
    else outcome.created.push(join(label, name));
  }
  return outcome;
}

/**
 * Show each workflow once in the shared folder, to every host that reads it. A
 * skill of the user with the name of a workflow stays, and is shown instead.
 */
export function linkSharedWorkflows(installRoot: string): LinkOutcome {
  const global = safeGetInstallMode() === "global";
  const links = new VendorLinks(installRoot);
  const workflows = join(links.agentsDir, "workflows");
  // Without that folder the installation is broken, and no workflow is gone.
  if (!fs.existsSync(workflows)) return { created: [], skipped: [] };
  const dir = sharedSkillsDir(installRoot);
  const label = global ? tildePath(dir) : INSTALLED_SKILLS_DIR;
  if (!canProjectSource(installRoot, dir, workflows, global))
    return { created: [], skipped: [`${label} (transient source)`] };
  const { available, unavailable } = checkWorkflows(
    installRoot,
    getInstalledWorkflowNames(installRoot),
  );
  try {
    const outcome = syncWorkflowLinks(links, dir, label, available);
    outcome.skipped.push(...unavailable.map((reason) => join(label, reason)));
    return outcome;
  } finally {
    links.ledger.save();
  }
}

/**
 * Show each workflow in the folder of every host that does not read the shared
 * one.
 */
export function createVendorWorkflowSymlinks(
  installRoot: string,
  cliTools: CliTool[],
  workflowNames: string[],
): LinkOutcome {
  const created: string[] = [];
  const skipped: string[] = [];
  const links = new VendorLinks(installRoot);
  const { available, unavailable } = checkWorkflows(installRoot, workflowNames);

  try {
    for (const cli of cliTools) {
      if (CLI_SKILLS_DIR[cli].native) continue;
      const label = getVendorDisplayPath(cli);
      const sources = workflowNames.map((name) => links.workflow(name));
      if (
        !canLinkSkills(installRoot, cli, [
          join(links.agentsDir, "workflows"),
          ...sources,
        ])
      ) {
        skipped.push(`${label} (transient source; global links preserved)`);
        continue;
      }
      skipped.push(...unavailable.map((reason) => join(label, reason)));
      const outcome = syncWorkflowLinks(
        links,
        vendorSkillsDir(cli, installRoot),
        label,
        available,
        readsThroughLink(cli),
      );
      created.push(...outcome.created);
      skipped.push(...outcome.skipped);
    }
  } finally {
    links.ledger.save();
  }
  return { created, skipped };
}
