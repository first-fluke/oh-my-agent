/**
 * Which code files of a project have changed since the last look. A copy of Git's
 * index has the state of the beginning, and beside it lies what has changed since
 * then, as the agent knows it. So one look costs one `git status`, and nothing in
 * the repository changes.
 */
import { execFile, execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { isRefactorableFile } from "../../../../.agents/hooks/core/refactor-guard.js";
import { COMPILED_FILE } from "../../io/oma-code.js";
import { isProcessAlive } from "../../utils/process-alive.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";

/** Nobody looks at a larger file. */
export const MAX_FILE_BYTES = 1024 * 1024;
/** Texts are kept of so many files that change at once. Each one is a file to write. */
const MAX_TEXTS = 50;
/** So long a Git that was too slow may go on without us. */
const LATE_MS = 60_000;
/** Compilers leave folders like `.venv` out, too. OMA has its own files there. */
const HIDDEN_FOLDER = /(?:^|\/)\.[^/]*\//;
/** A new file, a changed one with its blob, or one in a merge: their lines in `git status`. */
const CHANGED = /^(?:\? |1 .[^.] (?:\S+ ){5}(\S+) |u .. (?:\S+ ){8})(.+)$/s;
const INDEX = ["rev-parse", "--show-prefix", "--git-path", "index"];
const CAT = ["cat-file", "--batch"];
const STATUS = [
  // A split index would write a part of ours into the repository.
  "-c",
  "core.splitIndex=false",
  // Git can keep in our index which new files a folder has, until the time of the
  // folder changes. On macOS that saves most of a look. Git for Windows takes these
  // times from a list that is behind, and misses new files.
  "-c",
  `core.untrackedCache=${process.platform === "darwin"}`,
  // With the option for the same, Git does not use what it has kept.
  "-c",
  "status.showUntrackedFiles=all",
  "status",
  "--porcelain=v2",
  "-z",
  "--no-renames",
  "--ignore-submodules=all",
];

export interface ChangedFile {
  /** From the folder of the project, with `/`. */
  path: string;
  /** Its text at the last look. Null for a file that is new. */
  before: string | null;
}

export interface Snapshot extends ChangedFile {
  now: string;
}

type Blobs = Map<string, string | undefined>;

/** The state of a file without its text. Null when there is no file. */
type Stamp = string | null;

const knownFile = (folder: string) => join(folder, "known.json");

/** False until the first look is done. Before that there is nothing to compare with. */
export function hasBegun(folder: string): boolean {
  return existsSync(knownFile(folder));
}

export class CodeLook {
  private readonly index: string;
  /** What has changed since the beginning, as `[path, stamp]`. The first look writes it last. */
  private readonly known: string;
  /** Has the texts of these files. */
  private readonly texts: string;
  /** Has the way from the root of the repository to the project. */
  private readonly place: string;
  /** Names the Git that goes on without us. */
  private readonly late: string;

  /**
   * `timeoutMs` is for the whole hook. A look gets a sixth of it, because the
   * agent waits for one after each command, and any other call of Git a third.
   */
  constructor(
    private readonly project: string,
    private readonly folder: string,
    private readonly timeoutMs: number,
  ) {
    this.index = join(folder, "index");
    this.known = knownFile(folder);
    this.texts = join(folder, "texts");
    this.place = join(folder, "place");
    this.late = join(folder, "late.json");
  }

  get hasBegun(): boolean {
    return hasBegun(this.folder);
  }

  get firstWaitMs(): number {
    return this.timeoutMs / 3;
  }

  /**
   * The first look. What nobody has committed yet is no change for the next one.
   * When Git is too slow, another call goes on here.
   */
  begin(): void {
    if (this.hasBegun || !existsSync(this.place))
      this.start(this.git(INDEX, { env: process.env }));
    const blobs = this.find(this.firstWaitMs);
    if (blobs) this.note([...blobs.keys()]);
  }

  /**
   * What has changed since the last look. The next one does not name it again.
   * When Git is too slow, that is nothing, and the next one names it.
   */
  changes(): ChangedFile[] {
    return this.snapshots().map(({ path, before }) => ({ path, before }));
  }

  snapshots(): Snapshot[] {
    const blobs = this.find(this.timeoutMs / 6);
    if (!blobs) return [];
    const { snapshots, changed, input } = this.compare(blobs);
    const files = snapshots(input ? this.git(CAT, { input }) : undefined);
    // After a checkout the index of the repository knows them all already.
    if (changed.length > MAX_TEXTS) this.begin();
    else if (changed.length) this.note(changed);
    return files;
  }

  /** A host-owned background hook spends its remaining budget on Git.
   * It never starts a detached retry. The caller acknowledges the snapshots
   * only after the compiler replies, so a stale file stays dirty. */
  async scan(
    signal: AbortSignal,
    locked: <T>(action: () => T) => T,
  ): Promise<Snapshot[]> {
    const started = Date.now();
    const status = async () => {
      const { args, place } = this.statusArgs();
      const output = await this.backgroundGit(args, signal);
      return this.parseStatus(output.toString(), place);
    };
    const reset = async (asked?: Set<string>) => {
      const index = await this.backgroundGit(INDEX, signal, "", process.env);
      locked(() => {
        this.start(index);
        // An edit during a checkout can still record its own result.
        if (asked) this.note([]);
      });
      const blobs = await status();
      const paths = [...blobs.keys()].filter((path) => !asked?.has(path));
      locked(() => this.note(paths, undefined, started));
    };
    if (!this.hasBegun) {
      await reset();
      return [];
    }
    const blobs = await status();
    const { snapshots, changed, input } = this.compare(blobs);
    const files = snapshots(
      input ? await this.backgroundGit(CAT, signal, input) : undefined,
    );
    const asked = new Set(files.map(({ path }) => path));
    // As in snapshots(), take the new index once after a large checkout.
    // Leave the sampled files to be acknowledged after the compiler replies.
    if (changed.length > MAX_TEXTS) await reset(asked);
    else {
      const others = changed.filter((path) => !asked.has(path));
      if (others.length) locked(() => this.note(others));
    }
    return files;
  }

  /** An edit that completed during the look has already accounted for its file. */
  unreported(files: Snapshot[]): Snapshot[] {
    const known = this.readKnown();
    return files.filter(({ path }) => this.stamp(path) !== known.get(path));
  }

  private compare(blobs: Blobs) {
    const known = this.readKnown();
    // Git does not name a file that is again as it was at the beginning.
    const paths = new Set([...blobs.keys(), ...known.keys()]);
    const changed = [...paths].sort().filter((path) => {
      const stamp = this.stamp(path);
      return stamp !== undefined && stamp !== known.get(path);
    });
    const some = changed.slice(0, MAX_TEXTS);
    const ids = some.flatMap((path) =>
      known.has(path) ? [] : (blobs.get(path) ?? []),
    );
    const input = ids.length ? `${ids.join("\n")}\n` : undefined;
    const snapshots = (output?: Buffer) => {
      const inGit = this.textsInGit(ids, output);
      return some.flatMap((path): Snapshot[] => {
        const blob = blobs.get(path);
        const before = known.has(path)
          ? known.get(path) && readText(this.copy(path))
          : blob
            ? inGit.get(blob)
            : null;
        const now = readText(join(this.project, path));
        // Nobody has kept its text, it is gone, or only its time is new.
        return before === undefined || now === undefined || now === before
          ? []
          : [{ path, before, now }];
      });
    };
    return { input, snapshots, changed };
  }

  /** The next look has nothing to say about these files as they are now. */
  note(
    paths: string[],
    expected?: Map<string, string>,
    baselineAt?: number,
  ): void {
    const known = this.readKnown();
    for (const [i, path] of paths.entries()) {
      const stamp = this.stamp(path, baselineAt);
      if (stamp === undefined) continue;
      const text =
        i < MAX_TEXTS && stamp !== null && readText(join(this.project, path));
      if (expected && expected.get(path) !== text) continue;
      known.set(path, stamp);
      if (typeof text === "string") writeFileSync(this.copy(path), text);
      else rmSync(this.copy(path), { force: true });
    }
    atomicWriteFileSync(this.known, JSON.stringify([...known]));
  }

  /** Makes our folder anew. */
  private start(output: Buffer): void {
    rmSync(this.folder, { recursive: true, force: true });
    const [place = "", index = ""] = output.toString().split("\n");
    mkdirSync(this.texts, { recursive: true, mode: 0o700 });
    // Nobody has written one before the first `git add`.
    const theirs = resolve(this.project, index);
    if (existsSync(theirs)) copyFileSync(theirs, this.index);
    writeFileSync(this.place, place);
  }

  /**
   * The code files that are not as at the beginning, with what Git calls their
   * texts there. Undefined when Git needs more time than the agent has. Then it
   * goes on without us: what it reads now is at hand for the next look.
   */
  private find(limit: number): Map<string, string | undefined> | undefined {
    const late = existsSync(this.late)
      ? (JSON.parse(readFileSync(this.late, "utf8")) as LateGit)
      : undefined;
    if (late && Date.now() - late.at < LATE_MS && isProcessAlive(late.pid))
      return undefined;
    const { args, place } = this.statusArgs();
    let found: Blobs;
    try {
      found = this.parseStatus(this.git(args, { limit }).toString(), place);
    } catch (error) {
      // Twice in a row, and Git is too slow for this repository.
      if (late || (error as NodeJS.ErrnoException).code !== "ETIMEDOUT")
        throw error;
      this.goOn(args);
      return undefined;
    }
    rmSync(this.late, { force: true });
    return found;
  }

  private statusArgs() {
    // Left behind by a call that took too long. Nobody else writes our index.
    rmSync(`${this.index}.lock`, { force: true });
    const place = readFileSync(this.place, "utf8");
    return { args: place ? [...STATUS, "--", "."] : STATUS, place };
  }

  private parseStatus(output: string, place: string): Blobs {
    const found: Blobs = new Map();
    for (const line of output.split("\0")) {
      const [, blob, name = ""] = CHANGED.exec(line) ?? [];
      const path = name.slice(place.length);
      if (
        COMPILED_FILE.test(path) &&
        !HIDDEN_FOLDER.test(path) &&
        isRefactorableFile(path)
      )
        found.set(path, blob);
    }
    return found;
  }

  private goOn(args: string[]): void {
    const git = spawn("git", args, {
      cwd: this.project,
      // Without that, Windows would end it together with us.
      detached: true,
      env: this.env,
      stdio: "ignore",
      windowsHide: true,
    });
    git.on("error", () => {});
    git.unref();
    const late: LateGit = { pid: git.pid, at: Date.now() };
    atomicWriteFileSync(this.late, JSON.stringify(late));
  }

  /** Undefined when nobody looks at such a file. */
  private stamp(path: string, baselineAt?: number): Stamp | undefined {
    const stat = ifThere(() => lstatSync(join(this.project, path)));
    if (!stat) return null;
    if (!stat.isFile() || stat.size > MAX_FILE_BYTES) return undefined;
    // The first command can start before a slow baseline has finished.
    if (baselineAt !== undefined && stat.mtimeMs > baselineAt) return undefined;
    return `${stat.size} ${stat.mtimeMs} ${stat.ctimeMs}`;
  }

  private readKnown(): Map<string, Stamp> {
    return new Map(
      this.hasBegun
        ? (JSON.parse(readFileSync(this.known, "utf8")) as [string, Stamp][])
        : [],
    );
  }

  private copy(path: string): string {
    return join(this.texts, createHash("sha256").update(path).digest("hex"));
  }

  /** The texts of these blobs, without those that the repository does not have. */
  private textsInGit(blobs: string[], all?: Buffer): Map<string, string> {
    const texts = new Map<string, string>();
    if (!all) return texts;
    let at = 0;
    for (const blob of blobs) {
      // "BLOB blob SIZE" and the text, or only "BLOB missing".
      const start = all.indexOf("\n", at) + 1;
      const size = Number(all.toString("utf8", at, start).split(" ")[2]);
      at = start;
      if (Number.isNaN(size)) continue;
      texts.set(blob, all.toString("utf8", start, start + size));
      at += size + 1;
    }
    return texts;
  }

  private get env(): NodeJS.ProcessEnv {
    return {
      ...process.env,
      GIT_INDEX_FILE: this.index,
      // What is missing in a partial clone is not worth a call to a server.
      GIT_NO_LAZY_FETCH: "1",
    };
  }

  /** All three Git calls share the hook's deadline and session cancellation. */
  private backgroundGit(
    args: string[],
    signal: AbortSignal,
    input = "",
    env = this.env,
  ): Promise<Buffer> {
    signal.throwIfAborted();
    return new Promise((resolve, reject) => {
      const git = execFile(
        "git",
        args,
        {
          cwd: this.project,
          env,
          signal,
          windowsHide: true,
          encoding: "buffer",
          maxBuffer: 64 * 1024 * 1024,
        },
        (error, stdout) => (error ? reject(error) : resolve(stdout)),
      );
      git.stdin?.on("error", () => {});
      git.stdin?.end(input);
    });
  }

  /** Throws when Git fails or takes too long. */
  private git(
    args: string[],
    { input = "", limit = this.timeoutMs / 3, env = this.env } = {},
  ): Buffer {
    return execFileSync("git", args, {
      cwd: this.project,
      env,
      input,
      maxBuffer: 64 * 1024 * 1024,
      stdio: ["pipe", "pipe", "ignore"],
      timeout: Math.ceil(limit),
      windowsHide: true,
    });
  }
}

interface LateGit {
  pid?: number;
  at: number;
}

const readText = (path: string) => ifThere(() => readFileSync(path, "utf8"));

/** Undefined when there is no such file. */
function ifThere<T>(read: () => T): T | undefined {
  try {
    return read();
  } catch (error) {
    const { code } = error as NodeJS.ErrnoException;
    // The second one says that a folder on the way to it is a file now.
    if (code === "ENOENT" || code === "ENOTDIR") return undefined;
    throw error;
  }
}
