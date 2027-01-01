import { readFileSync, statSync } from "node:fs";
import { dirname, relative } from "node:path";
import { claimPath, readAgentRun, runOfTask } from "./agent-results.js";

/** Some file systems keep the time of a file only in steps of two seconds. */
const GRACE_MS = 2_000;

/**
 * Read the claim that an agent hands in for its run. What an earlier run has
 * left is refused, and the run stays open: a file that nobody has written since
 * this run began, and the claim path that `begin` gave to another run. A name
 * alone says nothing, because an agent may write one `claim.json` for each run.
 */
export function readClaimFile(
  root: string,
  runId: string,
  file: string,
): unknown {
  const run = readAgentRun(root, runId);
  const own = claimPath(root, runId);
  // A pipe has no time that counts.
  const found = statSync(file, { throwIfNoEntry: false });
  // A finished run keeps its claim. Its own path is always right: nobody else
  // gets it, and it is the way out when the clock of another folder is behind.
  if (run.status === "running" && found?.isFile() && relative(own, file)) {
    const ofAnotherRun = !relative(dirname(own), dirname(file));
    if (ofAnotherRun || found.mtimeMs < Date.parse(run.startedAt) - GRACE_MS) {
      const why = ofAnotherRun
        ? ""
        : `: it was written at ${found.mtime.toISOString()}, and the run began at ${run.startedAt}`;
      throw new Error(
        `${file} is not the claim of ${runOfTask(run, run.sessionId)}${why}. The run is still open: write its claim to ${own} and finish it with that file.`,
      );
    }
  }
  return JSON.parse(readFileSync(file, "utf8"));
}
