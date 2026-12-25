/**
 * Migration 045: Retire what the skill lab left registered.
 *
 * 28.0.0 removed `oma skill optimize` with its companions and the whole
 * `oma harness` group. Three things outlive the commands:
 *
 * - The nightly `oma harness evolution` job stays in the OS scheduler and in
 *   `schedules.json`. It is deleted through `oma schedule delete`, whichever
 *   project registered it: the command is gone for all of them.
 * - A vendor skill link may still point at a project overlay, which would pin
 *   that skill to an old body. The link is moved back to `.agents/skills/`.
 * - `oma update` never prunes a hook file that stopped shipping.
 *
 * Overlay bodies, evaluation fixtures, incidents, and run records stay on disk.
 */
import { spawnSync } from "node:child_process";
import {
  existsSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
} from "node:fs";
import { join, resolve, sep } from "node:path";
import { getManifestPath, readManifest } from "../../io/schedule/manifest.js";
import {
  createVendorSymlinks,
  detectExistingCliSymlinkDirs,
  isProjectLocalSkillPath,
  SKILL_OVERLAYS_DIR,
} from "../../platform/skills-installer/skill-symlinks.js";
import { vendorSkillsDir } from "../../platform/skills-installer/vendor-dirs.js";
import { resolveOmaInvocation } from "../../utils/oma-invocation.js";
import type { Migration } from "./index.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

/** The overlay folder as a line that already uses `sep` shows it. */
const OVERLAYS_LABEL = SKILL_OVERLAYS_DIR.replaceAll("/", sep);

/** A failure is not reported: the job also removes itself when it next fires. */
function deleteScheduledJob(id: string): boolean {
  const { command, prefixArgs } = resolveOmaInvocation();
  return (
    spawnSync(command, [...prefixArgs, "schedule", "delete", id], {
      stdio: "ignore",
      timeout: 30_000,
    }).status === 0
  );
}

export function removeEvolutionJobs(
  deleteJob: (id: string) => boolean = deleteScheduledJob,
): string[] {
  if (!existsSync(getManifestPath())) return [];
  return readManifest()
    .jobs.filter((job) => job?.builtin === "harness-evolution")
    .filter((job) => deleteJob(job.id))
    .map(
      (job) =>
        `schedule ${job.id} (removed the nightly \`oma harness evolution\` job of ${job.workspace})`,
    );
}

function linksToOverlay(link: string, dir: string, overlay: string): boolean {
  try {
    return resolve(dir, readlinkSync(link)).startsWith(overlay + sep);
  } catch {
    return false;
  }
}

function relinkOverlaidSkills(cwd: string, ctx?: MigrationContext): string[] {
  const overlays = resolve(cwd, SKILL_OVERLAYS_DIR);
  if (!existsSync(overlays)) return [];
  const skills = readdirSync(overlays);
  return detectExistingCliSymlinkDirs(cwd).flatMap((cli) => {
    const dir = vendorSkillsDir(cli, cwd);
    if (!allowsVendor(ctx, cli) || !isProjectLocalSkillPath(dir, cwd))
      return [];
    const linked = skills.filter((name) =>
      linksToOverlay(join(dir, name), dir, join(overlays, name)),
    );
    if (linked.length === 0) return [];
    const { created, removed } = createVendorSymlinks(cwd, [cli], linked);
    return [...created, ...removed].map(
      (link) =>
        `${link} (loads the installed skill again; the overlay text stays in ${OVERLAYS_LABEL}${sep})`,
    );
  });
}

function removeNoticeHook(cwd: string): string[] {
  const core = join(cwd, ".agents", "hooks", "core");
  const notice = join(core, "evolution-notice.ts");
  try {
    if (
      !readFileSync(notice, "utf-8").includes(
        "Session-start notice for the self-improvement loop",
      ) ||
      // Before the new hooks are copied, the installed one still imports it.
      readFileSync(join(core, "state-boundary.ts"), "utf-8").includes(
        "evolution-notice",
      )
    )
      return [];
    rmSync(notice);
    return ["hooks/core/evolution-notice.ts (removed retired hook file)"];
  } catch {
    return [];
  }
}

export const migrateRemoveSkillLab: Migration = {
  name: "045-remove-skill-lab",
  // The links are repaired here; nothing else projects these files.
  requiresReconcile: false,
  up(cwd: string, ctx?: MigrationContext): string[] {
    return [
      ...removeEvolutionJobs(),
      ...relinkOverlaidSkills(cwd, ctx),
      ...removeNoticeHook(cwd),
    ];
  },
};
