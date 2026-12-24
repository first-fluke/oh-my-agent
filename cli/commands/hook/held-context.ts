// Grok drops what a prompt hook returns, but listens to its tool hooks. So the
// context of a prompt waits in the project's state for the next tool call.

import {
  mkdirSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import type { HandlerResult, HookInput, Vendor } from "./types.js";

/** Hosts whose prompt hook cannot talk to the model. */
const DEAF_PROMPT_HOSTS: ReadonlySet<Vendor> = new Set<Vendor>(["grok"]);

export interface HeldContextScope {
  vendor: Vendor;
  kind: HookInput["kind"];
  projectRoot: string;
  /** The host's session; without one nothing is held. */
  sid?: string;
}

function heldFile(projectRoot: string, sid: string): string {
  const name = `prompt-context-${sid.replace(/[^\w.-]/g, "_")}.txt`;
  return join(projectRoot, ".agents", "state", name);
}

/** Take the held text. Of tool calls that run side by side, one gets it. */
function claim(file: string): string {
  const mine = `${file}.${process.pid}`;
  try {
    renameSync(file, mine);
  } catch {
    return "";
  }
  try {
    return readFileSync(mine, "utf-8");
  } finally {
    rmSync(mine, { force: true });
  }
}

/**
 * The result to render for this event: the context of a prompt is held back,
 * and joins the result of the next tool call.
 */
export function passHeldContext(
  result: HandlerResult | null,
  { vendor, kind, projectRoot, sid }: HeldContextScope,
): HandlerResult | null {
  if (!DEAF_PROMPT_HOSTS.has(vendor) || !sid) return result;
  const file = heldFile(projectRoot, sid);
  try {
    if (kind === "prompt") {
      // What the prompt before this one left behind is out of date.
      rmSync(file, { force: true });
      if (result?.type !== "context") return result;
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, result.additionalContext, "utf-8");
      return null;
    }
    // Context next to a refusal is dropped, so it waits for the next call.
    if (result?.type === "block") return result;
    if (kind === "stop") {
      rmSync(file, { force: true });
      return result;
    }
    const held = claim(file);
    if (!held) return result;
    const additionalContext = [held, result?.additionalContext]
      .filter(Boolean)
      .join("\n\n");
    return result
      ? { ...result, additionalContext }
      : { type: "context", additionalContext };
  } catch {
    return result; // fail-open: a state folder that cannot be written
  }
}
