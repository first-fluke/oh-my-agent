import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join, posix } from "node:path";
import { dartVersion } from "../../io/dart-sdk.js";
import {
  askOmaCode,
  type CodeReply,
  type OpenPlace,
} from "../../io/oma-code.js";

export interface DartPackage {
  /** The project. */
  root: string;
  /** The folder of the package, relative to the root and with `/`. */
  folder: string;
  /** The executable of the SDK. */
  dart: string;
  /** For a question. */
  seconds: number;
  /** The findings have to be about what the Git index holds. */
  staged?: boolean;
}

/**
 * Whether this is about plugins of Dart's analyzer. oma-code goes without them,
 * because they come from the network, and names the line that asks for them.
 */
const isAboutPlugins = ({ path, line, why }: OpenPlace) =>
  why === "undecided" &&
  line !== undefined &&
  path.endsWith("analysis_options.yaml");

/** One place for each message. `pub get` is missing for all files of a package. */
const once = (open: OpenPlace[]) =>
  open.filter(
    ({ message }, at) =>
      open.findIndex((other) => other.message === message) === at,
  );

/**
 * Only a complete answer can say that a package is clean. Plugins are the one
 * exception: a package that has some would never pass, so they are a note.
 */
function complete<T>(reply: CodeReply<T>): T {
  if (reply.status === "complete") return reply.result;
  if (reply.status === "refused") throw new Error(reply.message);
  const doubts = reply.open.filter((place) => !isAboutPlugins(place));
  if (doubts.some(({ why }) => why === "changed"))
    throw new Error(
      "Project changed during analysis; retry on a stable working tree",
    );
  if (doubts.length > 0)
    throw new Error(
      once(doubts)
        .map(({ path, message }) => `${path}: ${message}`)
        .join("; "),
    );
  for (const { path, line, message } of once(reply.open))
    console.error(`${path}:${line}: note: ${message}`);
  return reply.partial;
}

/**
 * What the index holds of the package. The analyzer reads the disk, so both
 * have to agree. Never stash or rewrite files: others can work on them.
 */
function readIndex(root: string, folder: string): string {
  const git = (...args: string[]) =>
    execFileSync("git", [...args, "-z", "--", folder], {
      cwd: root,
      encoding: "utf8",
      maxBuffer: 64 * 1024 * 1024,
    });
  const differ = [
    git("diff", "--name-only"),
    git("ls-files", "--others", "--exclude-standard"),
  ]
    .flatMap((paths) => paths.split("\0"))
    .filter((path) => /\.(?:dart|ya?ml|lock)$/.test(path));
  if (differ.length > 0)
    throw new Error(
      `Mobile analysis inputs differ from the index: ${differ.slice(0, 10).join(", ")}`,
    );
  return git("ls-files", "--stage");
}

/**
 * Analyze a Dart package with oma-code. Git hooks of projects read what this
 * prints and returns, so both are those of the check through Serena: 0 without
 * findings, 1 with some. No complete answer is an error.
 */
export async function checkDartPackage({
  root,
  folder,
  dart,
  seconds,
  staged,
}: DartPackage): Promise<number> {
  if (!existsSync(join(root, folder, "pubspec.yaml")))
    throw new Error("Expected a pub package inside the active project");
  const index = staged && readIndex(root, folder);
  const version = dartVersion(dart, root);
  const options = {
    dart,
    seconds,
    // For a program that does not keep to its limit.
    signal: AbortSignal.timeout((seconds + 5) * 1000),
  };

  // Dart's analyzer reads what Git ignores as well, like generated code, but
  // nothing whose name begins with a dot, like `.dart_tool`.
  const files = complete(
    await askOmaCode(
      root,
      {
        operation: "files",
        globs: ["*.dart", "pubspec.yaml", "analysis_options.yaml"],
        paths: [folder],
        ignored: true,
      },
      options,
    ),
  ).filter((path) => !/(?:^|\/)\./.test(posix.relative(folder, path)));
  if (!files.some((path) => path.endsWith(".dart")))
    throw new Error("No Dart source files in the requested package");
  const findings = complete(
    await askOmaCode(
      root,
      { operation: "diagnostics", paths: files, severity: "info" },
      options,
    ),
  );
  if (staged && readIndex(root, folder) !== index)
    throw new Error("Git index changed during analysis; retry");

  for (const { path, line, code = "diagnostic", message } of findings)
    console.log(`${path}:${line}: ${code}: ${message}`);
  console.log(
    `Serena Dart: analysis complete, ${findings.length} issue(s); ${version}`,
  );
  return findings.length > 0 ? 1 : 0;
}
