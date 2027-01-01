import {
  closeSync,
  existsSync,
  fstatSync,
  openSync,
  readSync,
  statSync,
} from "node:fs";
import { basename, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withSessionWriteLock } from "../../../../.agents/hooks/core/state-index-lock.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import {
  expire,
  finishStop,
  hash,
  LEASE_MS,
  mailbox,
  pending,
  readWork,
  requestLook,
  sessionDir,
  takeOver,
  type Work,
} from "./diagnostic-state.js";

const POLL_MS = 100;
const STOP_MS = 3_000;

export class DiagnosticSession {
  readonly dir: string;
  private readonly file: string;

  constructor(
    private readonly root: string,
    vendor: string,
    sid: string,
  ) {
    this.dir = sessionDir(root, vendor, sid);
    this.file = join(this.dir, "work.json");
  }

  locked<T>(action: () => T): T {
    return withSessionWriteLock(this.root, basename(this.dir), action);
  }

  private read(): Work {
    const work = readWork(this.dir);
    expire(work, Date.now());
    return work;
  }

  /** Readers may race a replace on Windows. No observation is not a release. */
  private observe(): Work | undefined {
    try {
      return this.read();
    } catch {
      return undefined;
    }
  }

  update<T>(action: (work: Work) => T): T {
    return this.locked(() => {
      const work = existsSync(this.file) ? this.read() : {};
      const result = action(work);
      atomicWriteFileSync(this.file, JSON.stringify(work), { mode: 0o600 });
      return result;
    });
  }

  private async until(done: (work: Work) => boolean, deadline: number) {
    for (;;) {
      const work = this.observe();
      if (work && (work.ended || done(work))) return;
      const remaining = deadline - Date.now();
      if (remaining <= 0) return;
      await delay(Math.min(POLL_MS, remaining));
    }
  }

  async acquire(agent: string | undefined, foregroundWaitMs?: number) {
    const started = Date.now();
    const result = this.update((work) =>
      requestLook(
        work,
        process.pid,
        agent,
        Date.now(),
        foregroundWaitMs === undefined,
      ),
    );
    if (result === "baseline" && foregroundWaitMs !== undefined) {
      await this.until(
        (work) => !work.owner || work.owner.commands > 0,
        started + foregroundWaitMs,
      );
      // The background hook continues on its own after the command starts.
      return false;
    }
    if (result !== "wait") return result === "run";
    await this.until(
      (work) => !work.owner || work.waiting?.pid !== process.pid,
      Date.now() + LEASE_MS,
    );
    return this.update((work) => takeOver(work, process.pid, Date.now()));
  }

  /** Only an explicit SessionEnd cancels a running check. */
  cancellation(controller: AbortController) {
    const timer = setInterval(() => {
      if (this.observe()?.ended) controller.abort();
    }, POLL_MS);
    return () => clearInterval(timer);
  }

  end() {
    if (existsSync(this.file))
      this.update((work) => {
        work.ended = true;
        delete work.waiting;
      });
  }

  async stop(
    agent: string,
    parent: string,
    transcript?: string,
  ): Promise<string | undefined> {
    if (!existsSync(this.file)) return;
    const until = Date.now() + STOP_MS;
    const start = this.update((work) => {
      const delivery = work.mail?.[agent];
      const waiting = !delivery?.answer && pending(work, agent);
      if (!waiting && !delivery?.sent)
        return {
          answer: finishStop(work, agent, parent, undefined, Date.now()),
        };
      if (waiting) mailbox(work, agent).stopUntil = until;
      return { waiting, sent: delivery?.sent };
    });
    if ("answer" in start) return start.answer;
    if (start.waiting)
      await this.until(
        (work) => !!work.mail?.[agent]?.answer || !pending(work, agent),
        until,
      );
    const confirmed =
      start.sent && delivered(transcript, start.sent) ? start.sent : undefined;
    return this.update((work) =>
      finishStop(work, agent, parent, confirmed, Date.now()),
    );
  }
}

/** Codex records delivered hook context as a developer message. Read only
 * the end of this session's transcript, never return text from it. */
function delivered(transcript: string | undefined, sent: string): boolean {
  if (!transcript) return false;
  try {
    if (!statSync(transcript).isFile()) return false;
    const fd = openSync(transcript, "r");
    try {
      const { size } = fstatSync(fd);
      const tail = Buffer.alloc(Math.min(128 * 1024, size));
      readSync(fd, tail, 0, tail.length, size - tail.length);
      return tail
        .toString()
        .split("\n")
        .some((line) => {
          if (!line.includes("[OMA diagnostic feedback]")) return false;
          try {
            const { type, payload } = JSON.parse(line);
            return (
              type === "response_item" &&
              payload?.role === "developer" &&
              payload.content?.some(
                (item: { text?: string }) =>
                  item.text && hash(item.text) === sent,
              )
            );
          } catch {
            return false;
          }
        });
    } finally {
      closeSync(fd);
    }
  } catch {
    return false;
  }
}
