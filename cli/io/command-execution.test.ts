import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CommandExecution } from "./command-execution.js";
import type { ExecutionOptions } from "./session-execution.js";

describe("the time limit and the signals of one command", () => {
  const active: CommandExecution[] = [];
  const create = (options?: ExecutionOptions) => {
    const execution = new CommandExecution(options);
    active.push(execution);
    return execution;
  };
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    for (const execution of active.splice(0)) execution.dispose();
    vi.useRealTimers();
  });

  it("goes on without a limit", () => {
    const execution = create();
    expect(vi.getTimerCount()).toBe(0);
    expect(() => execution.assertActive()).not.toThrow();
  });

  it("stops after its time, and tells whoever listens", () => {
    const execution = create({ timeoutSeconds: 5 });
    const early = vi.fn();
    const gone = vi.fn();
    execution.onStop(early);
    execution.onStop(gone)();
    vi.advanceTimersByTime(4_999);
    expect(() => execution.assertActive()).not.toThrow();
    vi.advanceTimersByTime(1);
    const stopped = expect.objectContaining({
      reason: "timed_out",
      exitCode: 124,
    });
    expect(() => execution.assertActive()).toThrow(stopped);
    expect(early).toHaveBeenCalledExactlyOnceWith(stopped);
    expect(gone).not.toHaveBeenCalled();
    const late = vi.fn();
    execution.onStop(late);
    expect(late).toHaveBeenCalledExactlyOnceWith(stopped);
  });

  it("does not start after its deadline", () => {
    const execution = create({ deadline: "2020-01-01T00:00:00Z" });
    expect(() => execution.assertActive()).toThrow(
      expect.objectContaining({ reason: "timed_out" }),
    );
  });

  it("waits longer than one timer can", () => {
    const day = 24 * 60 * 60;
    const execution = create({ timeoutSeconds: 60 * day });
    vi.advanceTimersByTime(59 * day * 1000);
    expect(() => execution.assertActive()).not.toThrow();
    vi.advanceTimersByTime(day * 1000);
    expect(() => execution.assertActive()).toThrow(
      expect.objectContaining({ reason: "timed_out" }),
    );
  });

  it.each([
    ["SIGINT", 130],
    ["SIGTERM", 143],
  ] as const)("stops on %s", (signal, exitCode) => {
    const execution = create();
    // Only the handlers of oma: those of the test runner would end it.
    const [handler] = process.listeners(signal).slice(-1);
    handler?.(signal);
    expect(() => execution.assertActive()).toThrow(
      expect.objectContaining({ reason: "cancelled", exitCode }),
    );
  });

  it("leaves nothing behind", () => {
    const execution = create({ timeoutSeconds: 5 });
    execution.dispose();
    expect(vi.getTimerCount()).toBe(0);
  });
});
