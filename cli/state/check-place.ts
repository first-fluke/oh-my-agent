/**
 * Where a check runs. One can fail in a sandbox without a network, or without a
 * tool or a login, and pass everywhere else. So each receipt names its place,
 * and what failed there runs once more in another one.
 *
 * The place is a name that follows from the environment. A process inherits
 * that, so the name can be wrong. It decides only whether a check runs once
 * more, never whether OMA accepts something.
 */
import { detectRuntimeVendor } from "../io/runtime-dispatch/detect.js";
import { joinNames } from "../utils/join-names.js";
import type { AgentRun } from "./agent-results.js";

/** Variables that agent programs set for a command in their sandbox. */
const SANDBOX_SIGNS = [
  "CODEX_SANDBOX",
  "CODEX_SANDBOX_NETWORK_DISABLED",
  "CURSOR_SANDBOX",
  // Claude Code.
  "SANDBOX_RUNTIME",
];

/** The place of this process. Undefined outside of every agent. */
export function placeHere(
  env: NodeJS.ProcessEnv = process.env,
): string | undefined {
  const vendor = detectRuntimeVendor(env);
  if (vendor !== "unknown") return placeName(vendor, sandboxSigns(env, vendor));
  const signs = sandboxSigns(env);
  return signs.length > 0 ? placeName("an unknown agent", signs) : undefined;
}

/**
 * The place of a check that the agent of a run asks for. A spawned one can be
 * of the same vendor as its parent and still have another sandbox.
 */
export function placeOfAgent(
  { runnerPid, vendor }: Pick<AgentRun, "runnerPid" | "vendor">,
  env: NodeJS.ProcessEnv = process.env,
): string | undefined {
  return runnerPid
    ? placeName(vendor, ["spawned", ...sandboxSigns(env, vendor)])
    : placeHere(env);
}

/** The part of a sentence that names these places. Not every receipt has one. */
export function inSessionOf(...places: (string | undefined)[]): string {
  const names = [...new Set(places.flatMap((place) => place ?? []))];
  if (names.length === 0) return "";
  return ` in the session${names.length > 1 ? "s" : ""} of ${joinNames(names)}`;
}

function sandboxSigns(env: NodeJS.ProcessEnv, vendor?: string): string[] {
  // Anybody can mean something else by a name like this one.
  const own = vendor === "qwen" ? ["SANDBOX"] : [];
  return [...SANDBOX_SIGNS, ...own].filter((name) => env[name]);
}

function placeName(agent: string, details: string[]): string {
  return details.length > 0 ? `${agent} (${details.join(", ")})` : agent;
}
