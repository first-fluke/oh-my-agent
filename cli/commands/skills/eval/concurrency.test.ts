import { describe, expect, it } from "vitest";
import { createDispatchPool } from "./concurrency.js";

describe("createDispatchPool", () => {
  it("never runs more dispatches at a time than its limit", async () => {
    const pool = createDispatchPool(2);
    let running = 0;
    let most = 0;
    const answers = await Promise.all(
      Array.from({ length: 5 }, (_, index) =>
        pool(async () => {
          running += 1;
          most = Math.max(most, running);
          await new Promise((resolve) => setImmediate(resolve));
          running -= 1;
          return index;
        }),
      ),
    );
    expect(answers).toEqual([0, 1, 2, 3, 4]);
    expect(most).toBe(2);
  });

  it("gives the place of a failed dispatch to the next one", async () => {
    const pool = createDispatchPool(1);
    const failed = pool(() => Promise.reject(new Error("timeout")));
    const next = pool(() => "answer");
    await expect(failed).rejects.toThrow("timeout");
    await expect(next).resolves.toBe("answer");
  });
});
