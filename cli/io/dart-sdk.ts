import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";
import { parseDocument } from "yaml";

function capture(command: string, args: string[], cwd: string): string {
  return execFileSync(command, args, {
    cwd,
    encoding: "utf8",
    timeout: 5000,
    maxBuffer: 8192,
    stdio: ["ignore", "pipe", "pipe"],
  }).trim();
}

/**
 * Resolve the installed SDK without running Flutter or downloading tools.
 *
 * Flutter's own `bin/dart` is a script. Windows cannot start it, and the SDK
 * binary there is `dart.exe`. `mise_dart` in oma_dart.py must agree with this.
 */
export function resolveDartExecutable(
  root: string,
  configured?: string,
  platform: NodeJS.Platform = process.platform,
): string {
  if (configured && configured !== "mise") {
    if (!isAbsolute(configured))
      throw new Error("dart_executable must be an absolute path or 'mise'");
    return realpathSync(configured);
  }
  const binary = platform === "win32" ? "dart.exe" : "dart";
  try {
    const flutter = capture("mise", ["which", "flutter"], root);
    return realpathSync(join(dirname(flutter), "cache/dart-sdk/bin", binary));
  } catch {}
  const dart = realpathSync(capture("mise", ["which", "dart"], root));
  if (platform === "win32" && !dart.toLowerCase().endsWith(".exe"))
    throw new Error(
      `${dart} is a script, not the Dart SDK's dart.exe; run flutter once to download the SDK`,
    );
  return dart;
}

/** What `.serena/project.yml` names as the project's Dart: a path or `mise`. */
export function configuredDart(root: string): string | undefined {
  const path = join(root, ".serena/project.yml");
  if (!existsSync(path)) return undefined;
  const value = parseDocument(readFileSync(path, "utf8")).getIn([
    "ls_specific_settings",
    "dart",
    "dart_executable",
  ]);
  if (value !== undefined && typeof value !== "string")
    throw new Error("Invalid dart_executable");
  return value as string | undefined;
}

/** Undefined when none is configured and mise has none. */
export function projectDart(root: string): string | undefined {
  const configured = configuredDart(root);
  try {
    return resolveDartExecutable(root, configured);
  } catch (error) {
    if (configured) throw error;
    // Code discovery can use Serena's bundled Dart. A package check requires
    // a project SDK, but unrelated MCP sessions must still be able to start.
    return undefined;
  }
}

/** The line that names version and platform. */
export function dartVersion(dart: string, root: string): string {
  return capture(dart, ["--version"], root);
}
