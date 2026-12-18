import { canonicalPath } from "../../utils/persistent-path.js";
import { resolveScheduleInvocation } from "./invocation.js";
import {
  describeManifestEntry,
  isWellFormedScheduleJob,
  readManifest,
  writeManifest,
} from "./manifest.js";
import {
  expectedScheduleCommand,
  isScheduleJobLabel,
  isStaleScheduleCommand,
  type SchedulerPort,
  selectAdapter,
} from "./port.js";

export interface SyncSchedulesResult {
  /** Manifest jobs that were absent from the OS scheduler and re-registered. */
  synced: number;
  /** Registered jobs whose OS command was stale and got rewritten. */
  resynced: number;
  /** Orphan OS jobs removed (only with `prune`). */
  pruned: number;
  /**
   * Manifest entries missing a required field, dropped from the manifest.
   * They carry no cron to register and no label to look up, so nothing is lost.
   */
  malformed: number;
}

/**
 * Labels whose OS registration exists but carries a command the current CLI
 * no longer accepts. Unreadable registrations are renewed conservatively.
 */
export async function findStaleLabels(
  port: SchedulerPort,
  jobs: ReadonlyArray<{ id: string; osJobLabel: string }>,
  osLabelSet: ReadonlySet<string>,
): Promise<Set<string>> {
  const stale = new Set<string>();
  if (!port.readCommand)
    return new Set(
      jobs
        .filter((job) => osLabelSet.has(job.osJobLabel))
        .map((job) => job.osJobLabel),
    );
  for (const job of jobs) {
    if (!osLabelSet.has(job.osJobLabel)) continue;
    try {
      const registered = await port.readCommand(job.osJobLabel);
      if (isStaleScheduleCommand(registered, job.id)) stale.add(job.osJobLabel);
    } catch {
      stale.add(job.osJobLabel);
    }
  }
  return stale;
}

export async function syncSchedules(
  options: {
    prune?: boolean;
    workspace?: string;
    /**
     * With `workspace`, also renew registered jobs of other workspaces whose
     * launcher points into a per-patch Node/OMA folder (and, where the OS
     * scheduler cannot be read back, every registered job). Those jobs break
     * on the next Node or OMA upgrade regardless of workspace.
     */
    repairLaunchers?: boolean;
    log?: (line: string) => void;
  } = {},
): Promise<SyncSchedulesResult> {
  const log = options.log ?? (() => {});
  const result: SyncSchedulesResult = {
    synced: 0,
    resynced: 0,
    pruned: 0,
    malformed: 0,
  };
  const manifest = readManifest();
  // A malformed entry has no cron to register and no label to look up, so it
  // is dropped here rather than left to crash every later sync. This is not
  // tied to `prune`: that flag also boots out OS jobs, which is far heavier
  // than removing a row that could never have run.
  const allJobs = manifest.jobs.filter(isWellFormedScheduleJob);
  let jobs = options.workspace
    ? allJobs.filter(
        (job) =>
          canonicalPath(job.workspace) ===
          canonicalPath(options.workspace as string),
      )
    : allJobs;
  const malformed = manifest.jobs.filter(
    (job) => !isWellFormedScheduleJob(job),
  );
  result.malformed = options.workspace ? 0 : malformed.length;
  if (malformed.length > 0 && !options.workspace) {
    writeManifest({ ...manifest, jobs });
    for (const job of malformed) {
      log(
        `  dropped (malformed manifest entry): ${describeManifestEntry(job)}`,
      );
    }
  }
  if (jobs.length === 0 && !options.prune && !options.repairLaunchers)
    return result;

  const port = await selectAdapter();
  const osLabels = await port.listLabels();
  const osLabelSet = new Set(osLabels);
  if (options.workspace && options.repairLaunchers) {
    const inScope = new Set(jobs);
    jobs = [
      ...jobs,
      ...allJobs.filter(
        (job) => !inScope.has(job) && osLabelSet.has(job.osJobLabel),
      ),
    ];
  }
  const staleLabels = await findStaleLabels(port, jobs, osLabelSet);

  for (const job of jobs) {
    const missing = !osLabelSet.has(job.osJobLabel);
    const stale = staleLabels.has(job.osJobLabel);
    if (!missing && !stale) continue;
    const registered = missing
      ? null
      : await port.readCommand?.(job.osJobLabel).catch(() => null);
    const invocation = resolveScheduleInvocation(registered);
    if (!invocation) {
      log(
        `  skipped: ${job.id} (no stable OMA launcher; registration preserved)`,
      );
      continue;
    }
    await port.upsert({
      id: job.id,
      cron: job.cron,
      command: expectedScheduleCommand(job.id, invocation),
      label: job.osJobLabel,
      workspace: job.workspace,
    });
    if (missing) {
      result.synced++;
      log(`  synced: ${job.id} → ${job.osJobLabel}`);
    } else {
      result.resynced++;
      log(`  resynced (stale command): ${job.id} → ${job.osJobLabel}`);
    }
  }

  if (options.prune && !options.workspace) {
    const manifestLabelSet = new Set(jobs.map((job) => job.osJobLabel));
    for (const label of osLabels) {
      if (isScheduleJobLabel(label) && !manifestLabelSet.has(label)) {
        await port.remove(label);
        result.pruned++;
        log(`  pruned: ${label}`);
      }
    }
  }

  return result;
}
