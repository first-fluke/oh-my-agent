import { spawn } from "node:child_process";
import { once } from "node:events";
import { describe, expect, it } from "vitest";
import { listProcesses } from "./process-list.js";

// One command line on Windows has at most 32,767 characters.
describe.skipIf(process.platform === "win32")("listProcesses", () => {
  it("reads long command lines", async () => {
    // Together above the megabyte that Node reads without a limit of ours.
    const long = Array.from({ length: 6 }, () => "x".repeat(100_000));
    const children = [1, 2].map(() =>
      spawn(process.execPath, ["-e", "setInterval(() => {}, 1000)", ...long], {
        stdio: "ignore",
      }),
    );
    try {
      await Promise.all(children.map((child) => once(child, "spawn")));
      const list = listProcesses();
      for (const { pid } of children)
        expect(list).toMatch(new RegExp(`^\\s*${pid} `, "m"));
    } finally {
      for (const child of children) child.kill("SIGKILL");
    }
  });
});
