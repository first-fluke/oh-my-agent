import { lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { INSTALLED_SKILLS_DIR, SKILLS } from "../../constants/index.js";
import { resolveReleaseVersion } from "../../io/tarball.js";
import { readManagedSkills } from "../../platform/managed-skill-ownership.js";
import { installCommand } from "../../utils/install-mode-text.js";

export interface RetiredSkillNotice {
  name: string;
  /** Skill directory relative to the install root, with forward slashes. */
  path: string;
  message: string;
}

function installedVersion(root: string): string | undefined {
  try {
    const parsed = JSON.parse(
      readFileSync(join(root, INSTALLED_SKILLS_DIR, "_version.json"), "utf-8"),
    ) as { version?: unknown };
    return typeof parsed.version === "string" ? parsed.version : undefined;
  } catch {
    return undefined;
  }
}

/**
 * Name every skill oma installed that this release no longer ships.
 *
 * `oma update` overwrites shipped skills but does not delete one that stopped
 * shipping: the ownership record (`.agents/state/managed-skills.json`) holds
 * names only, so nothing on disk proves the directory is still what oma wrote
 * and not something the user has since edited. The skill is therefore kept
 * and named here with the commands that remove it. Advisory only: a retired
 * skill still loads, so it is not counted in `totalIssues`.
 *
 * Reported only when the installed assets match this CLI's release; an older
 * CLI does not know the skills a newer payload added.
 */
export function collectRetiredSkills(
  root: string,
  options: { cliVersion?: string } = {},
): RetiredSkillNotice[] {
  try {
    const cliVersion = options.cliVersion ?? resolveReleaseVersion();
    if (installedVersion(root) !== cliVersion) return [];
    const shipped = new Set(
      Object.values(SKILLS)
        .flat()
        .map((skill) => skill.name),
    );
    const notices: RetiredSkillNotice[] = [];
    for (const name of [...readManagedSkills(root)].sort()) {
      if (name === "_shared" || shipped.has(name)) continue;
      const path = `${INSTALLED_SKILLS_DIR}/${name}`;
      if (
        !lstatSync(join(root, INSTALLED_SKILLS_DIR, name), {
          throwIfNoEntry: false,
        })?.isDirectory()
      )
        continue;
      notices.push({
        name,
        path,
        message: `${name} is no longer shipped by oma and is not updated any more. It is kept because oma cannot tell whether you changed it. To remove it: rm -r ${path} && ${installCommand("oma link")}`,
      });
    }
    return notices;
  } catch {
    return [];
  }
}
