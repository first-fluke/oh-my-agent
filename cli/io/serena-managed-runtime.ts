import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join } from "node:path";
import { isMap, parseDocument } from "yaml";
import { loadSerenaConfig } from "../utils/config.js";
import {
  serenaReplUpgradeMessage,
  supportsSerenaRepl,
} from "./serena/binary.js";
import {
  ensureOmaSerenaContexts,
  ensureSerenaDefaultMaxAnswerChars,
  ensureSerenaTrustedProjectPatterns,
  readSerenaDefaultMaxAnswerChars,
  reconcileSerenaProjectFiles,
} from "./serena.js";
import {
  ensureSerenaAdapter,
  type SerenaAdapterStatus,
} from "./serena-adapter.js";

const projectConfig = (root: string) => join(root, ".serena/project.yml");
const contextConfig = () =>
  join(
    process.env.SERENA_HOME?.trim() || join(homedir(), ".serena"),
    "contexts/oma.yml",
  );

export function serenaContextHasRepl(): boolean {
  const path = contextConfig();
  if (!existsSync(path)) return false;
  const tools = parseDocument(readFileSync(path, "utf8")).toJS()?.fixed_tools;
  return Array.isArray(tools) && tools.includes("serena_repl");
}

function capture(command: string, args: string[], cwd: string): string {
  return execFileSync(command, args, {
    cwd,
    encoding: "utf8",
    timeout: 5000,
    maxBuffer: 8192,
    stdio: ["ignore", "pipe", "pipe"],
  }).trim();
}

export function projectUsesDart(root: string): boolean {
  if (!existsSync(projectConfig(root))) return false;
  const doc = parseDocument(readFileSync(projectConfig(root), "utf8"));
  if (doc.errors.length) throw new Error("Invalid .serena/project.yml");
  const languages = doc.toJS()?.language_servers ?? doc.toJS()?.languages;
  return Array.isArray(languages) && languages.includes("dart");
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

function configuredDart(root: string): string | undefined {
  const doc = parseDocument(readFileSync(projectConfig(root), "utf8"));
  const value = doc.getIn(["ls_specific_settings", "dart", "dart_executable"]);
  if (value !== undefined && typeof value !== "string")
    throw new Error("Invalid dart_executable");
  return value as string | undefined;
}

function availableProjectDart(root: string): string | undefined {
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

/** Hash what a running Python process has loaded, including the installed SDK. */
export function serenaRuntimeRevision(
  root: string,
  adapter: SerenaAdapterStatus,
): string {
  const hash = createHash("sha256").update(adapter.revision ?? adapter.status);
  const answerLimit = readSerenaDefaultMaxAnswerChars();
  if (answerLimit !== undefined) hash.update(`answer-limit:${answerLimit}\n`);
  for (const path of [
    projectConfig(root),
    join(root, ".serena/project.local.yml"),
    contextConfig(),
  ]) {
    hash.update(existsSync(path) ? readFileSync(path) : "missing");
  }
  if (projectUsesDart(root)) {
    const sdk = availableProjectDart(root);
    hash.update(
      sdk
        ? `${sdk}\n${capture(sdk, ["--version"], root)}`
        : "serena-bundled-dart",
    );
  }
  return hash.digest("hex");
}

/**
 * True when OMA may manage Serena's project trust for this project.
 *
 * An unreadable oma-config is not a reason to write trust the user may have
 * opted out of, so an unreadable config leaves trust alone instead of guessing.
 */
function trustAllProjectsEnabled(root: string): boolean {
  try {
    return loadSerenaConfig(root).trustAllProjects;
  } catch {
    return false;
  }
}

export function prepareSerenaRuntime(root: string, requireDart = false) {
  ensureSerenaDefaultMaxAnswerChars();
  // Before the server starts, and for the same reason as the answer limit:
  // Serena reads its global config once at startup, so a trust pattern written
  // after the daemon is up would not reach the session that is starting.
  if (trustAllProjectsEnabled(root)) ensureSerenaTrustedProjectPatterns();
  const adapter = ensureSerenaAdapter();
  if (adapter.version !== undefined && !supportsSerenaRepl(adapter.version))
    throw new Error(serenaReplUpgradeMessage(adapter.version));
  reconcileSerenaProjectFiles(root);
  const contexts = ensureOmaSerenaContexts(adapter);
  const dart = projectUsesDart(root);
  if (requireDart && !dart)
    throw new Error(
      "Enable dart in .serena/project.yml language_servers first",
    );
  if (dart && adapter.status !== "ready")
    throw new Error(adapter.error ?? `Dart adapter: ${adapter.status}`);
  const failures = contexts.failed.filter(
    (failure) => dart || !failure.startsWith("Dart adapter:"),
  );
  if (failures.length) throw new Error(failures.join("; "));
  let sdk: string | undefined;
  if (dart) {
    const configured = configuredDart(root);
    sdk = availableProjectDart(root);
    if (requireDart && !sdk)
      throw new Error(
        "A project Dart SDK is required for package checks; configure mise or dart_executable",
      );
    if (!configured && sdk) {
      const path = projectConfig(root);
      const doc = parseDocument(readFileSync(path, "utf8"));
      for (const keys of [
        ["ls_specific_settings"],
        ["ls_specific_settings", "dart"],
      ]) {
        const node = doc.getIn(keys, true);
        if (node !== undefined && !isMap(node))
          throw new Error("Invalid Dart settings in .serena/project.yml");
        if (!node) doc.setIn(keys, doc.createNode({}));
      }
      doc.setIn(["ls_specific_settings", "dart", "dart_executable"], "mise");
      writeFileSync(path, doc.toString());
    }
  }
  return {
    adapter,
    sdk,
    runtimeRevision: serenaRuntimeRevision(root, adapter),
  };
}
