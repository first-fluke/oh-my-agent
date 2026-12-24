/**
 * `oma code hotspots`: the code files that change often and are complex, so a
 * refactoring pays off there first. Git counts the changes, an installed lizard
 * measures the complexity.
 */
import { execFile } from "node:child_process";
import { realpathSync, statSync } from "node:fs";
import { extname, join } from "node:path";
import { promisify } from "node:util";
import { findExecutable } from "../../utils/find-executable.js";

export interface Hotspot {
  file: string;
  /** Changes times complexity. */
  score: number;
  /** Commits of the last year that touched the file. */
  changes: number;
  /** Cyclomatic complexity of all its functions together. */
  complexity: number;
}

/** Only the files that changed most are measured. */
const MEASURED_FILES = 300;
/** Windows limits the length of a command. */
const FILES_PER_RUN = 50;

// The file types that lizard knows. It reads every other file as C, even a picture.
const CODE = new Set(
  `c cbl cc cjs cob cobol cpp cs cxx dart erl es escript f f03 f08 f70 f90 f95
  feature for fpp fs fsx ftn gd go gradle groovy gsh gvy gy h hh hpp hrl java js
  jsx kt kts lua m mjs ml mm pck php pkb pks pl plb pls pm py r rb rs scala sol
  sql st svelte swift ts tsx ttcn ttcnpp twig vue zig`.split(/\s+/),
);

// nloc,complexity,tokens,parameters,length,"location","file",… for each function.
// Text is quoted, with a quote inside it doubled.
const REPORT_ROW =
  /^\d+,(\d+),\d+,\d+,\d+,"[^"]*(?:""[^"]*)*","([^"]*(?:""[^"]*)*)",/gm;

/** What a program prints. A failure carries what it wrote to stderr. */
async function run(program: string, args: string[], cwd: string) {
  try {
    const { stdout } = await promisify(execFile)(program, args, {
      cwd,
      // Python prints file names as UTF-8 then, on Windows too.
      env: { ...process.env, PYTHONUTF8: "1" },
      maxBuffer: 256 * 1024 * 1024,
    });
    return stdout;
  } catch (error) {
    const reason = (error as { stderr?: string }).stderr?.trim();
    throw reason ? new Error(reason) : error;
  }
}

/** Files by their number of changes. Names start at `folder`. */
async function countChanges(folder: string): Promise<Map<string, number>> {
  const names = await run(
    "git",
    [
      ...["log", "--format=", "--name-only", "-z", "--since=1 year ago"],
      // In a subfolder: its own files only.
      "--relative",
      // The search for renames compares old contents, and a partial clone
      // downloads each of them.
      "--no-renames",
    ],
    folder,
  );
  const changes = new Map<string, number>();
  for (const name of names.split("\0"))
    if (name) changes.set(name, (changes.get(name) ?? 0) + 1);
  return changes;
}

/** False for a deleted file, and for a link, which can leave the project. */
function isOwnFile(path: string): boolean {
  try {
    return realpathSync(path) === path && statSync(path).isFile();
  } catch {
    return false;
  }
}

/** Real path of each file with functions, and their complexity together. */
async function measure(lizard: string, paths: string[], cwd: string) {
  const runs: Promise<string>[] = [];
  for (let start = 0; start < paths.length; start += FILES_PER_RUN) {
    const batch = paths.slice(start, start + FILES_PER_RUN);
    runs.push(run(lizard, ["--csv", ...batch], cwd));
  }
  const totals = new Map<string, number>();
  for (const report of await Promise.all(runs))
    for (const [, complexity, quoted = ""] of report.matchAll(REPORT_ROW)) {
      const path = quoted.replaceAll('""', '"');
      totals.set(path, (totals.get(path) ?? 0) + Number(complexity));
    }
  return totals;
}

/** The `limit` files of a folder with the highest score, highest first. */
export async function findHotspots(
  folder: string,
  limit: number,
): Promise<Hotspot[]> {
  if (!(limit > 0)) throw new Error("--limit must be a positive integer");
  const lizard = findExecutable("lizard");
  if (!lizard)
    throw new Error(
      "lizard, which measures the complexity, is not installed. " +
        "Install it with `uv tool install lizard` or `pip install lizard`.",
    );
  const root = realpathSync(folder);
  const files: { file: string; path: string; changes: number }[] = [];
  const byChanges = [...(await countChanges(root))].sort((a, b) => b[1] - a[1]);
  for (const [file, changes] of byChanges) {
    if (files.length === MEASURED_FILES) break;
    const path = join(root, file);
    if (CODE.has(extname(file).slice(1).toLowerCase()) && isOwnFile(path))
      files.push({ file, path, changes });
  }
  const totals = await measure(
    lizard,
    files.map(({ path }) => path),
    root,
  );
  return files
    .map(({ file, path, changes }) => {
      const complexity = totals.get(path) ?? 0;
      return { file, score: changes * complexity, changes, complexity };
    })
    .filter(({ score }) => score > 0)
    .sort((a, b) => b.score - a.score)
    .slice(0, limit);
}

/** A table, one line for each file. */
export function formatHotspots(hotspots: Hotspot[]): string {
  const [first] = hotspots;
  if (!first) return "No code with functions changed here in the last year.";
  const width = Math.max("score".length, String(first.score).length);
  return [
    `${"score".padStart(width)}  changes  complexity  file`,
    ...hotspots.map(({ file, score, changes, complexity }) =>
      [
        String(score).padStart(width),
        String(changes).padStart("changes".length),
        String(complexity).padStart("complexity".length),
        // A line break or an escape code in a name would break the table.
        file.replace(
          /\p{Cc}/gu,
          (char) => `\\x${char.charCodeAt(0).toString(16).padStart(2, "0")}`,
        ),
      ].join("  "),
    ),
  ].join("\n");
}
