import { readAgentRun, runOfTask } from "../../state/agent-results.js";
import {
  changeSinceClaim,
  restoreDelivered,
} from "../../state/delivered-files.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";

/** Bring delivered files back as a run claimed them, when somebody asks for it. */
export function restoreFiles(
  runId: string,
  names: string[],
  { root, dryRun }: { root?: string; dryRun?: boolean },
): void {
  const run = readAgentRun(root ?? resolveProjectRoot(process.cwd()), runId);
  const files = restoreDelivered(run, names, dryRun);
  const open = files.filter(({ asClaimed, problem }) => !asClaimed && !problem);
  if (dryRun)
    process.stderr.write(
      changeSinceClaim(
        run,
        open.map(({ name }) => name),
      ),
    );
  for (const { name, problem, replaced } of files) {
    if (problem) console.error(`${name}: ${problem}`);
    if (replaced)
      console.error(`${name} is as claimed again. What was there: ${replaced}`);
  }
  if (names.length === 0)
    for (const { name, claimedBy } of open)
      if (claimedBy)
        console.error(
          `${name} ${dryRun ? "would stay" : "stays"} as it is, because ${runOfTask(claimedBy, run.sessionId)} has claimed what is there now. To bring the content of this claim back all the same, name the file.`,
        );
  console.log(JSON.stringify({ runId, files }, null, 2));
  if (files.some(({ problem }) => problem) || (!dryRun && open.length > 0))
    process.exitCode = 1;
}
