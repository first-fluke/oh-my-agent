import * as fs from "node:fs";
import { join, relative } from "node:path";
import type { CliTool } from "../../types/index.js";
import { hostPath } from "../../utils/host-folder.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { safeGetInstallMode } from "../install-context.js";
import { canProjectSource } from "./persistent-source.js";
import {
  canLinkSkills,
  getVendorDisplayPath,
  readsThroughLink,
  vendorSkillsDir,
} from "./vendor-dirs.js";
import {
  lstat,
  readDir,
  VendorLinks,
  workflowDescription,
} from "./vendor-links.js";
import { inspectWorkflowAvailability } from "./workflow-dependencies.js";
import { stampWorkflowWrapper } from "./wrapper-ownership.js";

const GENERATED_MARKER = "<!-- oma:generated -->";

interface LinkOutcome {
  created: string[];
  skipped: string[];
}

/**
 * Names of workflows shipped under `<installRoot>/.agents/workflows/*.md`.
 * These are exposed to vendors via `createVendorWorkflowSymlinks`, NOT as
 * generated `.agents/skills/<name>` wrappers.
 */
export function getInstalledWorkflowNames(installRoot: string): string[] {
  const dir = join(installRoot, ".agents", "workflows");
  if (!fs.existsSync(dir)) return [];
  return fs
    .readdirSync(dir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
    .map((entry) => entry.name.slice(0, -".md".length))
    .sort();
}

function availableWorkflows(installRoot: string): string[] {
  return getInstalledWorkflowNames(installRoot).filter(
    (name) => inspectWorkflowAvailability(installRoot, name).available,
  );
}

/** A link to the wrapper oma once generated in `.agents/skills/<workflow>`. */
function isLegacyWrapperLink(links: VendorLinks, path: string): boolean {
  if (!links.entry(path)) return false;
  try {
    return fs
      .readFileSync(join(path, "SKILL.md"), "utf-8")
      .includes(GENERATED_MARKER);
  } catch {
    return false;
  }
}

/**
 * Make oma's workflow links in `dir` equal to `names`: remove its own links to
 * other workflows, then link each name as `<name>/SKILL.md` (`nested`, the
 * skill layout) or `<name>.md`. The workflow file is its own manifest.
 */
function syncWorkflowLinks(
  links: VendorLinks,
  dir: string,
  label: string,
  names: readonly string[],
  nested: boolean,
  whole = false,
): LinkOutcome {
  const outcome: LinkOutcome = { created: [], skipped: [] };
  const fileOf = (name: string) =>
    nested ? join(dir, name, "SKILL.md") : join(dir, `${name}.md`);

  for (const entry of readDir(dir)) {
    const name = nested ? entry.name : entry.name.replace(/\.md$/, "");
    if (names.includes(name)) continue;
    if (nested && entry.isSymbolicLink()) {
      if (isLegacyWrapperLink(links, join(dir, name)))
        links.remove(join(dir, name));
      continue;
    }
    if (nested ? !entry.isDirectory() : name === entry.name) continue;
    const source = links.entry(fileOf(name), name)?.source;
    if (source === links.workflow(name))
      links.remove(fileOf(name), nested ? join(dir, name) : undefined);
  }

  for (const name of names) {
    const folder = join(dir, name);
    const stat = nested ? lstat(folder) : undefined;
    // Legacy link to the wrapper oma once kept in `.agents/skills/<name>`.
    if (stat?.isSymbolicLink()) fs.unlinkSync(folder);
    const reason =
      stat && !stat.isSymbolicLink() && !stat.isDirectory()
        ? "unexpected entry"
        : links.place(fileOf(name), links.workflow(name), "file", whole);
    if (reason) outcome.skipped.push(`${join(label, name)} (${reason})`);
    else outcome.created.push(join(label, name));
  }
  return outcome;
}

/**
 * Expose each workflow to vendors as a slash-command skill by linking
 * `<vendor-skills-dir>/<name>/SKILL.md` directly at the workflow file.
 * Idempotent. Never touches a user-authored `SKILL.md`.
 */
export function createVendorWorkflowSymlinks(
  installRoot: string,
  cliTools: CliTool[],
  workflowNames: string[],
): LinkOutcome {
  const created: string[] = [];
  const skipped: string[] = [];
  const links = new VendorLinks(installRoot);
  const available: string[] = [];
  const unavailable: string[] = [];
  for (const name of workflowNames) {
    if (!fs.existsSync(links.workflow(name))) {
      unavailable.push(`${name} (workflow missing)`);
      continue;
    }
    const state = inspectWorkflowAvailability(installRoot, name);
    if (state.available) available.push(name);
    else
      unavailable.push(
        `${name} (disabled: ${state.issue ?? `missing required skills ${state.missingRequired.join(", ")}`})`,
      );
  }

  try {
    for (const cli of cliTools) {
      if (cli === "qoder") continue;
      const label = getVendorDisplayPath(cli);
      const dir = vendorSkillsDir(cli, installRoot);
      const whole = readsThroughLink(cli);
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
        dir,
        label,
        available,
        true,
        whole,
      );
      created.push(...outcome.created);
      skipped.push(...outcome.skipped);
    }
  } finally {
    links.ledger.save();
  }
  return { created, skipped };
}

/**
 * Expose each workflow to ZCode as a slash command. ZCode reads flat `.md`
 * files under `.zcode/commands/` (user-level: `~/.zcode/commands`).
 */
export function installZcodeWorkflowCommands(
  installRoot: string,
  targetRoot = installRoot,
): LinkOutcome {
  const label = join(".zcode", "commands");
  const dir = join(targetRoot, ".zcode", "commands");
  const links = new VendorLinks(installRoot);
  if (
    safeGetInstallMode() === "global" &&
    !canProjectSource(
      installRoot,
      dir,
      join(links.agentsDir, "workflows"),
      true,
    )
  )
    return { created: [], skipped: [`${label} (transient source)`] };
  try {
    return syncWorkflowLinks(
      links,
      dir,
      label,
      availableWorkflows(installRoot),
      false,
    );
  } finally {
    links.ledger.save();
  }
}

/**
 * Write a small generated prompt per workflow for hosts whose prompt files
 * need their own frontmatter or body, and remove the generated prompts of
 * workflows that are gone. Prompts the user wrote or edited stay.
 */
function installWorkflowPrompts(
  installRoot: string,
  dir: string,
  suffix: string,
  render: (name: string) => { frontmatter?: string; body: string },
): string[] {
  const links = new VendorLinks(installRoot);
  if (
    safeGetInstallMode() === "global" &&
    !canProjectSource(
      installRoot,
      dir,
      join(links.agentsDir, "workflows"),
      true,
    )
  )
    return [];
  const names = availableWorkflows(installRoot);
  const isOurs = (name: string): boolean => {
    const entry = links.entry(join(dir, `${name}${suffix}`), name);
    return entry?.kind === "generated" && entry.source === links.workflow(name);
  };

  for (const entry of readDir(dir)) {
    if (!entry.name.endsWith(suffix)) continue;
    const name = entry.name.slice(0, -suffix.length);
    if (!names.includes(name) && isOurs(name))
      fs.rmSync(join(dir, entry.name), { force: true });
  }
  if (names.length === 0) return [];

  // An old release linked the whole folder to `.agents/workflows`.
  if (links.entry(dir)) fs.unlinkSync(dir);
  fs.mkdirSync(dir, { recursive: true });
  const written: string[] = [];
  for (const name of names) {
    const file = join(dir, `${name}${suffix}`);
    if (lstat(file) && !isOurs(name)) continue;
    const description =
      workflowDescription(links.workflow(name)) ?? `Workflow: ${name}`;
    const { frontmatter = "", body } = render(name);
    atomicWriteFileSync(
      file,
      stampWorkflowWrapper(
        `---\ndescription: ${description}\n${frontmatter}---\n${GENERATED_MARKER}\n\nRead and follow ${body}\n`,
      ),
    );
    written.push(file);
  }
  return written;
}

/**
 * `.github/prompts/<name>.prompt.md` for GitHub Copilot Chat. Paths inside a
 * prompt file resolve relative to the file itself, hence `../../.agents/...`.
 * See https://github.com/microsoft/vscode-copilot-release/issues/7317
 */
export function installCopilotWorkflowPrompts(
  sourceDir: string,
  installRoot: string,
): void {
  installWorkflowPrompts(
    sourceDir,
    join(installRoot, ".github", "prompts"),
    ".prompt.md",
    (name) => ({
      frontmatter: "mode: agent\n",
      body: `[.agents/workflows/${name}.md](../../.agents/workflows/${name}.md) step by step.`,
    }),
  );
}

/**
 * pi prompt templates (`.pi/prompts/<name>.md`, or `prompts/` in pi's user
 * folder), exposed as slash commands.
 */
export function installPiPromptTemplates(
  sourceDir: string,
  targetDir: string,
): string[] {
  const global = safeGetInstallMode() === "global";
  const dir = global
    ? hostPath(targetDir, ".pi/agent/prompts", true)
    : join(targetDir, ".pi", "prompts");
  return installWorkflowPrompts(sourceDir, dir, ".md", (name) => ({
    body: `\`${global ? join(sourceDir, ".agents", "workflows", `${name}.md`) : `.agents/workflows/${name}.md`}\` step by step.\n\nUser request:\n$ARGUMENTS`,
  })).map((file) => relative(targetDir, file));
}
