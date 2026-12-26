/**
 * A copy of each delivered file, beside the records of the runs and outside of
 * the repository. With it, OMA can show what changed since the claim, and bring
 * the claimed content back when somebody asks for that.
 */
import {
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { runGit } from "../io/git.js";
import { sha256Hex } from "../utils/hash.js";
import { joinNames } from "../utils/join-names.js";
import { isPathWithin } from "../utils/run-dir.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { type AgentRun, listAgentRuns, runOfTask } from "./agent-results.js";
import { claimAgainst } from "./file-claims.js";
import { runtimeStateDir } from "./project-runtime.js";
import { type FilesNow, listed } from "./run-evidence.js";

/** A claim leaves no copy of a larger file. */
const LARGEST_COPY = 10 * 1024 * 1024;

/** The folder of the copies, beside the records of the runs. */
export const COPIES = "files";

const copyPath = (root: string, hash: string) =>
  join(runtimeStateDir(root, "agent-runs"), COPIES, hash);

/** The content with this hash, or null when OMA has no copy of it. */
export function readCopy(root: string, hash: string): Buffer | null {
  try {
    const content = readFileSync(copyPath(root, hash));
    return sha256Hex(content) === hash ? content : null;
  } catch {
    return null;
  }
}

/** Keep a content under its hash, with the rights of the records. */
function keepCopy(root: string, content: Buffer): string {
  const hash = sha256Hex(content);
  const file = copyPath(root, hash);
  if (!readCopy(root, hash))
    atomicWriteFileSync(file, content, { mode: 0o600 });
  return file;
}

/** Keep the content of a file that a run delivers. Its claim holds without. */
export function keepDelivered(root: string, content: Buffer): void {
  if (content.length > LARGEST_COPY) return;
  try {
    keepCopy(root, content);
  } catch {
    // A full disk, for example. The reason of a block says when there is none.
  }
}

/** The place of a delivered file. No link may lead out of the project to it. */
function placeOf(root: string, name: string): string {
  const target = resolve(root, name);
  if (target === resolve(root) || !isPathWithin(target, root))
    throw new Error("it is not a file inside of the project");
  let path = resolve(root);
  for (const part of relative(path, target).split(sep)) {
    path = join(path, part);
    const stat = lstatSync(path, { throwIfNoEntry: false });
    if (!stat) break;
    if (stat.isSymbolicLink()) throw new Error(`${path} is a link`);
    if (path === target ? !stat.isFile() : !stat.isDirectory())
      throw new Error(
        `${path} is not a ${path === target ? "file" : "folder"} any more`,
      );
  }
  return target;
}

function contentOf(file: string): Buffer | null {
  return lstatSync(file, { throwIfNoEntry: false }) ? readFileSync(file) : null;
}

/** The mode of a script that is gone. Git knows it when it has the file. */
function modeInGit(root: string, name: string): number | undefined {
  const { stdout } = runGit(root, [
    "--literal-pathspecs",
    "ls-files",
    "--stage",
    "--",
    name,
  ]);
  return stdout.startsWith("100755 ") ? 0o755 : undefined;
}

export interface RestoredFile {
  name: string;
  /** SHA-256 at the claim. */
  claimed: string;
  /** SHA-256 as this command found the file, or null when there was none. */
  found: string | null;
  /** Whether it has the claimed content now. */
  asClaimed: boolean;
  /** The run that stands for the content which this command found. */
  claimedBy?: Pick<AgentRun, "sessionId" | "taskId" | "runId">;
  /** Where a copy of the content lies that was replaced. */
  replaced?: string;
  /** Why it cannot be brought back. */
  problem?: string;
}

function restoreFile(
  run: AgentRun,
  name: string,
  runs: AgentRun[],
  { named, dryRun }: { named: boolean; dryRun: boolean },
): RestoredFile {
  const root = run.artifactRoot;
  const claimed = run.artifacts[name] as string;
  const file: RestoredFile = { name, claimed, found: null, asClaimed: false };
  try {
    const target = placeOf(root, name);
    const present = contentOf(target);
    file.found = present && sha256Hex(present);
    file.asClaimed = file.found === claimed;
    if (file.asClaimed) return file;
    const other = claimAgainst(run, name, runs);
    if (other) {
      const { sessionId, taskId, runId } = other;
      file.claimedBy = { sessionId, taskId, runId };
    }
    const content = readCopy(root, claimed);
    if (!content)
      throw new Error(
        "OMA has no copy of the claimed content. It keeps none of a file above 10 MB, and older releases kept none at all",
      );
    if (dryRun || (other && !named)) return file;
    if (present) file.replaced = keepCopy(root, present);
    atomicWriteFileSync(
      target,
      content,
      present ? {} : { mode: modeInGit(root, name) },
    );
    file.asClaimed = true;
  } catch (error) {
    file.problem = (error as Error).message;
  }
  return file;
}

/**
 * Bring delivered files back as a run claimed them, byte for byte: these, or
 * all of them but those whose present content another accepted claim needs. It
 * never writes through a link, and never without a copy of what it replaces. A
 * dry run writes nothing.
 */
export function restoreDelivered(
  run: AgentRun,
  names: string[] = [],
  dryRun = false,
): RestoredFile[] {
  const place = (name: string) => resolve(run.artifactRoot, name);
  const delivered = Object.keys(run.artifacts);
  const known = names.map((name) =>
    delivered.find((one) => place(one) === place(name)),
  );
  const unknown = names.filter((_, index) => known[index] === undefined);
  if (delivered.length === 0 || unknown.length > 0)
    throw new Error(
      `Run ${run.runId} did not deliver ${joinNames(unknown) || "any file"}${delivered.length > 0 ? `, but ${joinNames(delivered)}` : ""}`,
    );
  const named = names.length > 0;
  const runs = listAgentRuns(run.artifactRoot);
  return [...new Set(named ? known : delivered)].map((name) =>
    restoreFile(run, name as string, runs, { named, dryRun }),
  );
}

/** Lines of the claimed version of a file that are not in it any more. */
function linesGone(run: AgentRun, name: string): number {
  const claimed = readCopy(run.artifactRoot, run.artifacts[name] as string);
  const present = contentOf(resolve(run.artifactRoot, name));
  // In a binary file there are no lines.
  if (!claimed || !present || claimed.includes(0)) return 0;
  const lines = (content: Buffer) => content.toString().split(/\r?\n/);
  const left = new Set(lines(present));
  return lines(claimed).filter((line) => !left.has(line)).length;
}

/** Which later runs stand for changed delivered files of a run. */
export function claimedLater(run: AgentRun, now: FilesNow): string[] {
  const files = now
    .deliveries(run)
    .flatMap((file) =>
      file.claimedBy ? [{ ...file, claimedBy: file.claimedBy }] : [],
    );
  const groups = Map.groupBy(files, ({ current, claimedBy }) =>
    JSON.stringify([claimedBy.runId, current === null]),
  );
  const who = [...groups.values()].flatMap(([first, ...more]) => {
    if (!first) return [];
    const names = listed([first, ...more].map(({ name }) => name));
    const by = runOfTask(first.claimedBy, run.sessionId);
    if (first.current === null)
      return `${names} ${more.length ? "are" : "is"} gone: ${by} has removed ${more.length ? "them" : "it"}`;
    return `${names} ${more.length ? "have" : "has"} changed since this claim, and ${by} has claimed ${more.length ? "them as they are" : "it as it is"} now`;
  });
  const gone = files.reduce((sum, { name }) => sum + linesGone(run, name), 0);
  return gone > 0
    ? [
        ...who,
        `${gone} line${gone > 1 ? "s" : ""} of the claimed version ${gone > 1 ? "are" : "is"} not there any more: oma agent restore ${run.runId} --dry-run shows ${gone > 1 ? "them" : "it"}`,
      ]
    : who;
}

/** What changed in these delivered files since the claim, as Git shows it. */
export function changeSinceClaim(run: AgentRun, names: string[]): string {
  if (names.length === 0) return "";
  const dir = mkdtempSync(join(tmpdir(), "oma-restore-"));
  try {
    for (const side of ["claimed", "now"]) {
      mkdirSync(join(dir, side));
      for (const name of names) {
        const content =
          side === "claimed"
            ? readCopy(run.artifactRoot, run.artifacts[name] as string)
            : contentOf(placeOf(run.artifactRoot, name));
        if (!content) continue;
        const file = join(dir, side, name);
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, content);
      }
    }
    // Line endings count here, as they do in the hash.
    const config = ["core.autocrlf=false", "core.quotePath=false"];
    return runGit(dir, [
      ...config.flatMap((setting) => ["-c", setting]),
      "diff",
      "--no-index",
      "--no-ext-diff",
      "--no-textconv",
      "--no-color",
      "--src-prefix=",
      "--dst-prefix=",
      "claimed",
      "now",
    ]).stdout;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
