import { registerSignalCleanup } from "../utils/process-signals.js";
import {
  type ExecutionOptions,
  ExecutionStoppedError,
  executionLimit,
  type SessionExecution,
} from "./session-execution.js";

/** What a check needs of whoever runs it: a time limit, and a way to stop. */
export type CheckExecution = Pick<
  SessionExecution,
  "assertActive" | "childEnv" | "onStop" | "recordResources"
>;

/**
 * The time limit and the signals of one command that only decides about claims.
 * It leaves no record: whoever stops a decision does not stop the session, and
 * a session whose time is over can still be decided about.
 */
export class CommandExecution implements CheckExecution {
  private stopped?: ExecutionStoppedError;
  private timer?: ReturnType<typeof setTimeout>;
  private readonly listeners = new Set<
    (error: ExecutionStoppedError) => void
  >();
  private readonly unregister: () => void;

  constructor(options: ExecutionOptions = {}) {
    const { absolute, duration } = executionLimit(
      options.timeoutSeconds,
      options.deadline,
    );
    const deadline =
      absolute ?? (duration && Date.now() + Number(duration) * 1000);
    if (deadline !== undefined) this.schedule(deadline);
    this.unregister = registerSignalCleanup(
      () => this.stop(new ExecutionStoppedError("cancelled", 130)),
      () => this.stop(new ExecutionStoppedError("cancelled", 143)),
    );
  }

  private schedule(deadline: number): void {
    const left = deadline - Date.now();
    if (left <= 0) {
      this.stop(new ExecutionStoppedError("timed_out", 124));
      return;
    }
    // A timer cannot hold more than 24 days.
    this.timer = setTimeout(
      () => this.schedule(deadline),
      Math.min(left, 2 ** 31 - 1),
    );
    this.timer.unref();
  }

  private stop(error: ExecutionStoppedError): void {
    if (this.stopped) return;
    this.stopped = error;
    for (const listener of this.listeners) listener(error);
  }

  assertActive(): void {
    if (this.stopped) throw this.stopped;
  }

  childEnv(): NodeJS.ProcessEnv {
    return process.env;
  }

  onStop(listener: (error: ExecutionStoppedError) => void): () => void {
    this.listeners.add(listener);
    if (this.stopped) listener(this.stopped);
    return () => this.listeners.delete(listener);
  }

  recordResources(): void {}

  dispose(): void {
    clearTimeout(this.timer);
    this.unregister();
  }
}
