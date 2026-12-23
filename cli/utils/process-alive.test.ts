import { afterEach, describe, expect, it, vi } from "vitest";
import { isProcessAlive } from "./process-alive.js";

afterEach(() => {
  vi.restoreAllMocks();
});

describe("isProcessAlive", () => {
  it("treats the current process as alive", () => {
    expect(isProcessAlive(process.pid)).toBe(true);
  });

  it("retries a transient ESRCH probe", () => {
    const kill = vi.spyOn(process, "kill").mockImplementation(() => {
      if (kill.mock.calls.length === 1) {
        const error = new Error("ESRCH") as NodeJS.ErrnoException;
        error.code = "ESRCH";
        throw error;
      }
      return true as never;
    });

    expect(isProcessAlive(424242)).toBe(true);
    expect(kill).toHaveBeenCalledTimes(2);
  });

  it("reports ESRCH when the process is really gone", () => {
    vi.spyOn(process, "kill").mockImplementation(() => {
      const error = new Error("ESRCH") as NodeJS.ErrnoException;
      error.code = "ESRCH";
      throw error;
    });

    expect(isProcessAlive(424242)).toBe(false);
  });

  it("treats EPERM as alive", () => {
    vi.spyOn(process, "kill").mockImplementation(() => {
      const error = new Error("EPERM") as NodeJS.ErrnoException;
      error.code = "EPERM";
      throw error;
    });

    expect(isProcessAlive(424242)).toBe(true);
  });
});
