/**
 * Migration 040: Remove the retired `/orchestrate` and `/ralph` workflows.
 *
 * Both were deprecated aliases with no steps of their own: `/orchestrate` ran
 * `/work` and `/ralph` ran `/oma-mode`. `oma update` overwrites shipped
 * workflows but never prunes one that stopped shipping, so the files are
 * removed here; the vendor commands linked to them are pruned by the link step
 * once the source is gone.
 *
 * Only shipped files are removed. Every released version of either file
 * carried one of the descriptions below, so a project's own workflow that
 * reuses the file name is recognized by a different description and is left
 * alone.
 *
 * The link step prunes only the vendors it runs for, so a project whose
 * `vendors:` list omits a vendor keeps that vendor's `skills/<name>/SKILL.md`
 * wrapper forever. Once the workflow is gone, those wrappers are removed here
 * for every vendor, selected or not (no `allowsVendor` gate): each is a file
 * oma wrote that now points at nothing. A wrapper is recognized by its
 * generated body or by its link target, never by its name, so a skill the
 * user wrote under the same name is left alone.
 */
import {
  existsSync,
  lstatSync,
  readFileSync,
  readlinkSync,
  rmdirSync,
  rmSync,
  unlinkSync,
} from "node:fs";
import { join, resolve } from "node:path";
import type { Migration } from "./index.js";

const RETIRED: readonly {
  file: string;
  shipped: RegExp;
  replacement: string;
}[] = [
  {
    file: "orchestrate.md",
    shipped:
      /^description:.*(?:parallel agent execution|Deprecated alias of work\b)/m,
    replacement: "/work",
  },
  {
    file: "ralph.md",
    shipped:
      /^description:.*(?:Ralph - persistent self-referential execution loop|Deprecated alias of oma-mode\b)/m,
    replacement: "/oma-mode",
  },
];

/** Vendors whose `skills/<workflow>/SKILL.md` exposed a workflow as a command. */
const WRAPPER_VENDOR_DIRS = [".claude", ".codex", ".qwen"] as const;

const FRONTMATTER_RE = /^---\n[\s\S]*?\n---\n/;

/**
 * True for the wrapper bodies oma generated: the Claude router
 * (`# /<name>` heading) and the later marked wrapper. Both are one fixed
 * sentence after the frontmatter; the description in the frontmatter varied
 * by release and is not compared.
 */
function isGeneratedWrapper(content: string, name: string): boolean {
  const text = content.replace(/\r\n/g, "\n");
  const frontmatter = text.match(FRONTMATTER_RE)?.[0];
  if (!frontmatter || !new RegExp(`^name: ${name}$`, "m").test(frontmatter))
    return false;
  const instruction = `Read and follow \`.agents/workflows/${name}.md\` step by step.`;
  const body = text.slice(frontmatter.length).trim();
  return (
    body === `# /${name}\n\n${instruction}` ||
    body === `<!-- oma:generated -->\n\n${instruction}`
  );
}

/**
 * Remove one vendor's wrapper for a workflow that no longer exists. Returns
 * true when something was removed.
 */
function removeStaleWrapper(
  cwd: string,
  vendorDir: string,
  name: string,
): boolean {
  const skillDir = join(cwd, vendorDir, "skills", name);
  const dirStat = lstatSync(skillDir, { throwIfNoEntry: false });
  if (!dirStat) return false;

  if (dirStat.isSymbolicLink()) {
    // Legacy directory link to the wrapper oma kept in `.agents/skills/`.
    const target = resolve(join(skillDir, ".."), readlinkSync(skillDir));
    if (
      target !== resolve(cwd, ".agents", "skills", name) ||
      existsSync(target)
    )
      return false;
    // unlink, not rm: rmSync throws EISDIR on a Windows junction.
    unlinkSync(skillDir);
    return true;
  }
  if (!dirStat.isDirectory()) return false;

  const skillFile = join(skillDir, "SKILL.md");
  const fileStat = lstatSync(skillFile, { throwIfNoEntry: false });
  if (!fileStat) return false;
  if (fileStat.isSymbolicLink()) {
    const target = resolve(skillDir, readlinkSync(skillFile));
    if (target !== resolve(cwd, ".agents", "workflows", `${name}.md`))
      return false;
  } else if (
    !fileStat.isFile() ||
    !isGeneratedWrapper(readFileSync(skillFile, "utf-8"), name)
  ) {
    return false;
  }
  rmSync(skillFile, { force: true });
  try {
    // Fails when the user keeps other files here; those stay.
    rmdirSync(skillDir);
  } catch {}
  return true;
}

export const migrateRemoveAliasWorkflows: Migration = {
  name: "040-remove-alias-workflows",
  up(cwd: string): string[] {
    const actions: string[] = [];
    for (const { file, shipped, replacement } of RETIRED) {
      const workflowPath = join(cwd, ".agents", "workflows", file);
      if (existsSync(workflowPath)) {
        try {
          if (shipped.test(readFileSync(workflowPath, "utf-8"))) {
            rmSync(workflowPath, { force: true });
            actions.push(
              `workflows/${file} (removed retired workflow; use ${replacement})`,
            );
          }
        } catch {
          // Best-effort: leave an unreadable or protected file untouched.
        }
      }
      // A workflow still present is the project's own (or could not be
      // removed); wrappers that route to it keep working and stay.
      if (existsSync(workflowPath)) continue;

      const name = file.slice(0, -".md".length);
      for (const vendorDir of WRAPPER_VENDOR_DIRS) {
        try {
          if (removeStaleWrapper(cwd, vendorDir, name)) {
            actions.push(
              `${vendorDir}/skills/${name} (removed wrapper of retired workflow; use ${replacement})`,
            );
          }
        } catch {
          // Best-effort: leave an unreadable or protected entry untouched.
        }
      }
    }
    return actions;
  },
};
