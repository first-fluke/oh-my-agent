import { realpathSync } from "node:fs";
import { relative, resolve } from "node:path";
import { projectDart } from "../../io/dart-sdk.js";
import { resolveProjectRoot, toPosixPath } from "../../utils/fs-utils.js";
import { checkDartPackage } from "./dart-package.js";

export interface DartCheckOptions {
  project: string;
  dartSdk?: string;
  timeout: string;
  staged?: boolean;
}

/** Exit code: 0 without findings, 1 with some, 2 when the check is incomplete. */
export async function checkDart(options: DartCheckOptions): Promise<number> {
  try {
    const root = realpathSync(resolveProjectRoot());
    const seconds = Number(options.timeout);
    if (!Number.isInteger(seconds) || seconds < 1 || seconds > 120)
      throw new Error("--timeout must be between 1 and 120");
    const project =
      relative(root, realpathSync(resolve(root, options.project))) || ".";
    if (
      project === ".." ||
      project.startsWith("../") ||
      project.startsWith("..\\")
    )
      throw new Error("--project must be inside the repository");
    const dart = options.dartSdk
      ? realpathSync(options.dartSdk)
      : projectDart(root);
    if (!dart)
      throw new Error(
        "A project Dart SDK is required for package checks; configure mise or dart_executable",
      );
    return await checkDartPackage({
      root,
      folder: toPosixPath(project),
      dart,
      seconds,
      staged: options.staged,
    });
  } catch (error) {
    console.error(
      `Serena Dart check incomplete: ${error instanceof Error ? error.message : error}`,
    );
    return 2;
  }
}
