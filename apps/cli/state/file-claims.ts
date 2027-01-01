/**
 * Who stands for the content of a file. A run is bound to the files that it
 * delivers. But several tasks can write the same one, such as a changelog. Once
 * OMA has accepted a later claim that names the file as it is now, nobody has to
 * decide about the change any more. Only the records count for this: whether
 * that other claim still holds is a matter of its own run.
 */
import { lstatSync, readFileSync } from "node:fs";
import { basename, relative, resolve } from "node:path";
import { sha256Hex } from "../utils/hash.js";
import { isPathWithin } from "../utils/run-dir.js";
import { type AgentRun, goalRuns, lastRuns } from "./agent-results.js";
import { isGeneratedEvidencePath } from "./tree-snapshot.js";

/** SHA-256 of a file, or null when there is none. */
export type Content = string | null;

/** What a file is like now. Undefined for what is no file of the project. */
export function contentNow(root: string, name: string): Content | undefined {
  const file = resolve(root, name);
  if (!isPathWithin(file, root)) return undefined;
  const stat = lstatSync(file, { throwIfNoEntry: false });
  if (!stat) return null;
  return stat.isFile() ? sha256Hex(readFileSync(file)) : undefined;
}

/** Note what changed files are like at the claim that names them. */
export function noteChanged(run: AgentRun, names: string[]): void {
  for (const name of names.map((one) => one.replaceAll("\\", "/")))
    try {
      const content = contentNow(run.artifactRoot, name);
      if (content !== undefined)
        run.changedHashes = { ...run.changedHashes, [name]: content };
    } catch {
      // Nobody can read it, so this claim does not stand for its content.
    }
}

export interface ChangedDelivery {
  name: string;
  /** SHA-256 at the claim. */
  claimed: string;
  /** What is there now. Null also for what is no regular file any more. */
  current: Content;
}

/** Delivered files that are not, byte for byte, what the claim named. */
export function changedDeliveries(run: AgentRun): ChangedDelivery[] {
  return Object.entries(run.artifacts).flatMap(([name, claimed]) => {
    let current: Content = null;
    try {
      current = contentNow(run.artifactRoot, name) ?? null;
    } catch {
      // Nobody can read it.
    }
    return current === claimed ? [] : [{ name, claimed, current }];
  });
}

function contentIn(
  run: AgentRun,
  name: string,
  files: Record<string, Content> = {},
): Content | undefined {
  const place = resolve(run.artifactRoot, name);
  return Object.entries(files).find(
    ([one]) =>
      one.endsWith(basename(place)) && resolve(run.artifactRoot, one) === place,
  )?.[1];
}

/** The content of a file that a run delivers, and that its claim is bound to. */
export const deliveredAs = (run: AgentRun, name: string): string | undefined =>
  contentIn(run, name, run.artifacts) ?? undefined;

/** What the claim of a run says about a file, delivered or changed. */
export const claimedAs = (run: AgentRun, name: string): Content | undefined =>
  deliveredAs(run, name) ?? contentIn(run, name, run.changedHashes);

/** By the time of the claim, not by the number: two runs can overlap. */
function byTime(one: AgentRun, other: AgentRun): number {
  const [time = "", than = ""] = [one.finishedAt, other.finishedAt];
  if (time === than) return one.sequence - other.sequence;
  return time > than ? 1 : -1;
}

/**
 * Whether OMA has accepted what a run says about a file: with its own claim, or
 * with a later one of the same task that says nothing about this file.
 */
function isAccepted(run: AgentRun, name: string, runs: AgentRun[]): boolean {
  const { sessionId, taskId, lineageId = sessionId, goalId = taskId } = run;
  const later = goalRuns(runs, lineageId, goalId)
    .filter((one) => byTime(one, run) > 0)
    .sort(byTime);
  for (const one of [run, ...later]) {
    if (one !== run && claimedAs(one, name) !== undefined) return false;
    if (one.status === "completed") return true;
  }
  return false;
}

/**
 * Whether a delivered file is a report or a record. It belongs to its run alone:
 * a reviewer stands for the findings, and nobody who changes them later does.
 */
function isReport({ artifactRoot }: AgentRun, name: string): boolean {
  return isGeneratedEvidencePath(
    relative(artifactRoot, resolve(artifactRoot, name)),
  );
}

/** What a changed file of another task was like when a run began. */
export const foundAs = (run: AgentRun, name: string): Content | undefined =>
  contentIn(run, name, run.foundChanged);

/**
 * Whether a run of another task has left a changed file of `owner` as it is now,
 * so that a later run of that task can claim it. One without an end has left no
 * word about its files. It can have changed any that it has not found so.
 */
export function hasLeft(
  run: AgentRun,
  owner: AgentRun,
  { name, current }: ChangedDelivery,
): boolean {
  if (isReport(owner, name)) return false;
  if (claimedAs(run, name) === current) return true;
  return run.finishedAt === undefined
    ? foundAs(run, name) !== current
    : contentIn(run, name, run.leftChanged) === current;
}

/** The accepted claims for a file that came after that of `run`, in their order. */
function laterClaims(run: AgentRun, name: string, runs: AgentRun[]) {
  if (isReport(run, name)) return [];
  return runs
    .filter((one) => byTime(one, run) > 0)
    .sort(byTime)
    .flatMap((one) => {
      const content = claimedAs(one, name);
      return content !== undefined && isAccepted(one, name, runs)
        ? [{ run: one, content }]
        : [];
    });
}

/** The later run that stands for this content of a file, or none. */
export function claimantOf(
  run: AgentRun,
  name: string,
  content: Content,
  runs: AgentRun[],
): AgentRun | undefined {
  return laterClaims(run, name, runs).find((one) => one.content === content)
    ?.run;
}

/** The last accepted content of a file that `run` delivers, and its run. */
export function lastClaim(
  run: AgentRun,
  name: string,
  runs: AgentRun[],
): { run: AgentRun; content: string } {
  const claims = [
    { run, content: deliveredAs(run, name) },
    ...laterClaims(run, name, runs),
  ];
  const { run: last, content } = claims.findLast((one) => one.content) ?? {};
  return { run: last ?? run, content: content ?? "" };
}

/**
 * The run that has claimed what is in a file now, when that is a reason not to
 * bring the content back that `run` delivers: it stands for the change, or
 * another accepted claim holds now and would not after that.
 */
export function claimAgainst(
  run: AgentRun,
  name: string,
  runs: AgentRun[],
): AgentRun | undefined {
  const present = contentNow(run.artifactRoot, name) ?? null;
  const later = claimantOf(run, name, present, runs);
  if (later) return later;
  const own = deliveredAs(run, name) ?? null;
  return lastRuns(runs)
    .filter(({ status }) => status === "completed")
    .flatMap((one) => {
      const bound = deliveredAs(one, name);
      if (!bound) return [];
      const holder = (content: Content) =>
        bound === content ? one : claimantOf(one, name, content, runs);
      return holder(own) ? [] : (holder(present) ?? []);
    })[0];
}
