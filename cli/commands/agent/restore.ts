import { readAgentRun } from "../../state/agent-results.js";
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
  if (dryRun)
    process.stderr.write(
      changeSinceClaim(
        run,
        files
          .filter(({ asClaimed, problem }) => !asClaimed && !problem)
          .map(({ name }) => name),
      ),
    );
  for (const { name, problem, replaced } of files) {
    if (problem) console.error(`${name}: ${problem}`);
    if (replaced)
      console.error(`${name} is as claimed again. What was there: ${replaced}`);
  }
  console.log(JSON.stringify({ runId, files }, null, 2));
  if (files.some(({ problem }) => problem)) process.exitCode = 1;
}
