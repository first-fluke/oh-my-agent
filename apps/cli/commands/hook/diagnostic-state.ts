import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { profileDir } from "../../../../.agents/hooks/core/session-storage.js";
import { isProcessAlive } from "../../utils/process-alive.js";

export const BACKGROUND_MS = 20_000;
// Allow the owner to close its child and publish the reply after an abort.
export const LEASE_MS = BACKGROUND_MS + 1_000;
export const statesDir = () => join(profileDir(), "diagnostic-feedback");
export const hash = (value: string) =>
  createHash("sha256").update(value).digest("hex");

export function sessionDir(root: string, vendor: string, sid: string) {
  return join(statesDir(), hash([root, vendor, sid].join("\0")));
}

// Prefix host-supplied ids so none is a property of Object.prototype.
export const MAIN = "@";
export function thread(id: unknown) {
  return typeof id === "string" ? MAIN + id : MAIN;
}

interface Look {
  pid: number;
  at: number;
  agents: string[];
  commands: number;
  /** Only the first command can spend time waiting for SessionStart. */
  firstWait?: boolean;
  captured?: boolean;
}

interface Delivery {
  answer?: string;
  sent?: string;
  stopUntil?: number;
  /** A child that has finished can no longer collect its own feedback. */
  parent?: string;
  closedAt?: number;
}

export interface Work {
  owner?: Look;
  waiting?: Look;
  ended?: boolean;
  mail?: Record<string, Delivery>;
}

export function readWork(dir: string): Work {
  return JSON.parse(readFileSync(join(dir, "work.json"), "utf8"));
}

/** A recycled pid is not evidence that a hook can still own the index. */
export function expire(work: Work, now: number, alive = isProcessAlive) {
  for (const key of ["owner", "waiting"] as const) {
    const look = work[key];
    if (
      look &&
      (!Number.isFinite(look.at) ||
        // A waiter may observe the owner's expiry one poll later.
        now - look.at >= LEASE_MS + (key === "waiting" ? 1_000 : 0) ||
        !alive(look.pid))
    )
      delete work[key];
  }
  // Even a hook queued just before SubagentStop has had time to finish.
  for (const [agent, delivery] of Object.entries(work.mail ?? {}))
    if (
      delivery.closedAt !== undefined &&
      now - delivery.closedAt > 2 * LEASE_MS + 1_000
    )
      delete work.mail?.[agent];
}

/** A baseline has no recipients. A single waiting process covers all commands
 * that finish before it takes the index, even between release and takeover. */
export function requestLook(
  work: Work,
  pid: number,
  agent: string | undefined,
  now: number,
  background = true,
) {
  if (work.ended) return "skip";
  if (!work.owner && !work.waiting) {
    work.owner = {
      pid,
      at: now,
      agents: agent ? [agent] : [],
      commands: agent ? 1 : 0,
    };
    if (background && !agent) work.owner.firstWait = true;
    return "run";
  }
  // Only a first command may wait for SessionStart. Synchronous checks
  // never join the queue, including hosts still using the old settings.
  if (!background) {
    if (agent || !work.owner?.firstWait) return "skip";
    delete work.owner.firstWait;
    return "baseline";
  }
  if (!agent) return "skip";
  // Git can already see the command that just finished. Include that agent
  // in the current snapshot as well as the pending look until the read ends.
  if (work.owner && !work.owner.captured && work.owner.agents.length)
    includeCommand(work.owner, agent);
  if (!work.waiting) {
    work.waiting = { pid, at: now, agents: [agent], commands: 1 };
    return "wait";
  }
  includeCommand(work.waiting, agent);
  return "skip";
}

function includeCommand(look: Look, agent: string) {
  look.commands++;
  if (!look.agents.includes(agent)) look.agents.push(agent);
}

export function capture(work: Work, pid: number) {
  if (work.owner?.pid !== pid) return 0;
  work.owner.captured = true;
  return work.owner.commands;
}

export function takeOver(work: Work, pid: number, now: number) {
  if (work.ended || work.owner || work.waiting?.pid !== pid) return false;
  work.owner = { ...work.waiting, at: now };
  delete work.waiting;
  return true;
}

export function recipient(work: Work, agent: string) {
  // An ended child can itself have a parent that has already finished.
  const visited = new Set<string>();
  while (agent !== MAIN && work.mail?.[agent]?.parent) {
    if (visited.has(agent)) return MAIN;
    visited.add(agent);
    agent = work.mail[agent]?.parent ?? MAIN;
  }
  return agent;
}

export function pending(work: Work, agent: string) {
  return [work.owner, work.waiting].some((look) =>
    look?.agents.some((id) => recipient(work, id) === agent),
  );
}

export function mailbox(work: Work, agent: string): Delivery {
  work.mail ??= {};
  work.mail[agent] ??= {};
  return work.mail[agent];
}

/** Publish and give up the index together. Only the thread the host will
 * actually notify may use stdout. Other recipients claim their own copies. */
export function finishLook(
  work: Work,
  pid: number,
  answer: string,
  native: string,
  codex: boolean,
  now: number,
) {
  if (work.owner?.pid !== pid) return "";
  const { agents } = work.owner;
  delete work.owner;
  if (!answer || work.ended) return "";
  let output = "";
  for (const agent of new Set(agents.map((id) => recipient(work, id)))) {
    if (agent === native && (work.mail?.[agent]?.stopUntil ?? 0) <= now) {
      output = answer;
      if (codex) mailbox(work, agent).sent = hash(answer);
    } else {
      const delivery = mailbox(work, agent);
      delivery.answer = [delivery.answer, answer].filter(Boolean).join("\n\n");
    }
  }
  return output;
}

export function takeAnswer(work: Work, agent: string) {
  const delivery = work.mail?.[agent];
  if (!delivery) return;
  const { answer } = delivery;
  delete delivery.answer;
  if (!Object.keys(delivery).length && work.mail) delete work.mail[agent];
  return answer;
}

/** Claim a reply and decide whether this child has finished under the same
 * lock. No result can land between the claim and the forwarding address. */
export function finishStop(
  work: Work,
  agent: string,
  parent: string,
  confirmed: string | undefined,
  now: number,
) {
  const delivery = work.mail?.[agent];
  const sent = delivery?.sent;
  if (work.mail) delete work.mail[agent];
  if (delivery?.answer) return delivery.answer;
  if (sent && sent !== confirmed)
    return "OMA will deliver the pending check automatically. No tool call is needed. Consider any new diagnostic feedback before finishing.";
  // A pending check alone is no reason to continue the turn. A host may
  // even start the last command's hook just after SubagentStop.
  if (agent !== MAIN) {
    const closed = mailbox(work, agent);
    closed.parent = parent;
    closed.closedAt = now;
  }
}
