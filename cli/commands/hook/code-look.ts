/**
 * Which code files of a project have changed since the last look. Git keeps their
 * state in an index and objects of our own, so one look costs one `git status`,
 * and nothing in the repository changes.
 */
import { execFileSync } from "node:child_process";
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
import { isRefactorableFile } from "../../../.agents/hooks/core/refactor-guard.js";
import { COMPILED_FILE } from "../../io/oma-code.js";
import { toPosixPath } from "../../utils/fs-utils.js";

/** Nobody looks at a larger file. */
export const MAX_FILE_BYTES = 1024 * 1024;
/** Texts are kept of so many files that change at once. Each one is a file to write. */
const MAX_TEXTS = 50;
const FILES = [
  // `COMPILED_FILE` in the words of Git.
  "*.[jt]s",
  "*.[cm][jt]s",
  "*.[jt]sx",
  "*.py",
  "*.pyi",
  "*.dart",
  // Compilers leave folders like `.venv` out, too. OMA has its own files there.
  ":(exclude,glob)**/.*/**",
];
/** A new file, a changed one with its blob, or one in a merge: their lines in `git status`. */
const CHANGED = /^(?:\? |1 .[^.] (?:\S+ ){5}(\S+) |u .. (?:\S+ ){8})(.+)$/s;

export interface ChangedFile {
  /** From the folder of the project, with `/`. */
  path: string;
  /** Its text at the last look. Null for a file that is new. */
  before: string | null;
}

interface Found {
  path: string;
  /** What Git calls its text at the last look. */
  blob?: string;
  isGone: boolean;
}

export class CodeLook {
  private readonly index: string;
  private readonly objects: string;
  /** Has the way from the root of the repository to the project. */
  private readonly place: string;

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
    this.objects = join(folder, "objects");
    this.place = join(folder, "place");
  }

  /** False before the first look, which has nothing to compare with. */
  get hasBegun(): boolean {
    return existsSync(this.place);
  }

  /** The first look. What nobody has committed yet is no change for the next one. */
  begin(): void {
    rmSync(this.folder, { recursive: true, force: true });
    const paths = ["--git-path", "index", "--git-path", "objects"];
    const [place = "", index = "", objects = ""] = this.git(
      ["rev-parse", "--show-prefix", ...paths],
      { env: process.env },
    )
      .toString()
      .split("\n");
    mkdirSync(join(this.objects, "info"), { recursive: true, mode: 0o700 });
    // There Git finds what is not in our objects.
    writeFileSync(
      join(this.objects, "info", "alternates"),
      `${toPosixPath(resolve(this.project, objects))}\n`,
    );
    // Nobody has written one before the first `git add`.
    const theirs = resolve(this.project, index);
    if (existsSync(theirs)) copyFileSync(theirs, this.index);
    this.note(this.find(place).map(({ path }) => path));
    // Last, because it says that all is there.
    writeFileSync(this.place, place);
  }

  /** What has changed since the last look. The next one does not name it again. */
  changes(): ChangedFile[] {
    const place = readFileSync(this.place, "utf8");
    const files = this.find(place, this.timeoutMs / 6);
    const some = files.slice(0, MAX_TEXTS);
    const texts = this.texts(some.flatMap(({ blob }) => blob ?? []));
    this.note(files.map(({ path }) => path));
    return some.flatMap(({ path, blob, isGone }) => {
      const before = blob ? texts.get(blob) : null;
      return isGone || before === undefined ? [] : [{ path, before }];
    });
  }

  /** The next look has nothing to say about these files as they are now. */
  note(paths: string[]): void {
    const update = (some: string[], ...options: string[]) => {
      if (some.length === 0) return;
      // Left behind by a call that took too long. Nobody else writes our index.
      rmSync(`${this.index}.lock`, { force: true });
      this.git(
        [
          "update-index",
          ...options,
          "--add",
          "--remove",
          "--replace",
          "-z",
          "--stdin",
        ],
        { input: some.join("\0") },
      );
    };
    update(paths.slice(0, MAX_TEXTS));
    update(paths.slice(MAX_TEXTS), "--info-only");
  }

  private find(place: string, limit?: number): Found[] {
    const status = this.git(
      [
        "status",
        "--porcelain=v2",
        "-z",
        "--untracked-files=all",
        "--no-renames",
        "--ignore-submodules=all",
        "--",
        ...FILES,
      ],
      { limit },
    );
    return status
      .toString()
      .split("\0")
      .flatMap((line) => {
        const [, blob, name = ""] = CHANGED.exec(line) ?? [];
        const path = name.slice(place.length);
        if (!COMPILED_FILE.test(path) || !isRefactorableFile(path)) return [];
        const stat = lstatSync(join(this.project, path), {
          throwIfNoEntry: false,
        });
        if (stat && (!stat.isFile() || stat.size > MAX_FILE_BYTES)) return [];
        return [{ path, blob, isGone: !stat }];
      });
  }

  /** The texts of these blobs, without those of which nothing was kept. */
  private texts(blobs: string[]): Map<string, string> {
    const texts = new Map<string, string>();
    if (blobs.length === 0) return texts;
    const all = this.git(["cat-file", "--batch"], {
      input: `${blobs.join("\n")}\n`,
    });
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

  /** Throws when Git fails or takes too long. */
  private git(
    args: string[],
    {
      input = "",
      limit = this.timeoutMs / 3,
      env = {
        ...process.env,
        GIT_INDEX_FILE: this.index,
        GIT_OBJECT_DIRECTORY: this.objects,
        // What is missing in a partial clone is not worth a call to a server.
        GIT_NO_LAZY_FETCH: "1",
      } as NodeJS.ProcessEnv,
    } = {},
  ): Buffer {
    // A split index would write a part of ours into the repository.
    return execFileSync("git", ["-c", "core.splitIndex=false", ...args], {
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
