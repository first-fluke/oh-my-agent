// Some hosts drop the context that a hook gives at one event, but listen at
// another one. So it waits in the project's state until the host listens.

import {
  appendFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  renameSync,
  rmSync,
} from "node:fs";
import { dirname, join } from "node:path";
import type { HandlerResult, HookInput, Vendor } from "./types.js";

type Kinds = readonly HookInput["kind"][];

/** Hosts with events at which they are `deaf` to context, and where they hear it. */
const HALF_DEAF_HOSTS: Partial<Record<Vendor, { deaf: Kinds; hears: Kinds }>> =
  {
    grok: { deaf: ["prompt"], hears: ["pre_tool", "post_tool"] },
    copilot: { deaf: ["prompt", "pre_tool"], hears: ["post_tool"] },
    cursor: { deaf: ["pre_tool"], hears: ["post_tool"] },
    kiro: { deaf: ["pre_tool"], hears: ["post_tool"] },
    // Its prompt hook runs before each call of the model.
    antigravity: { deaf: ["pre_tool"], hears: ["prompt"] },
  };

export interface HeldContextScope {
  vendor: Vendor;
  kind: HookInput["kind"];
  /** The host's name of the event. A session start runs as a prompt, and is heard. */
  event?: string;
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
 * The result to render for this event. Context that the host would drop is held
 * back, and joins the result of the next event at which it listens.
 */
export function passHeldContext(
  result: HandlerResult | null,
  { vendor, kind, event = "", projectRoot, sid }: HeldContextScope,
): HandlerResult | null {
  const host = HALF_DEAF_HOSTS[vendor];
  if (!host || !sid || /^sessionstart$/i.test(event)) return result;
  const file = heldFile(projectRoot, sid);
  try {
    // What the prompt before this one left behind is out of date.
    if (kind === "prompt" && host.deaf.includes(kind))
      rmSync(file, { force: true });
    // Context next to a refusal is dropped, so it waits for the next call.
    if (result?.type === "block") return result;
    if (kind === "stop") {
      rmSync(file, { force: true });
      return result;
    }
    if (host.deaf.includes(kind)) {
      if (!result?.additionalContext) return result;
      mkdirSync(dirname(file), { recursive: true });
      const gap = existsSync(file) ? "\n\n" : "";
      appendFileSync(file, gap + result.additionalContext, "utf-8");
      return result.type === "mutate"
        ? { type: "mutate", updatedInput: result.updatedInput }
        : null;
    }
    if (!host.hears.includes(kind)) return result;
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
