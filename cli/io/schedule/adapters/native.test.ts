import { spawnSync } from "node:child_process";
import { beforeAll, describe, expect, it } from "vitest";
import {
  REAL_SCHEDULER_ALLOWED,
  useRealScheduler,
} from "../../../test/isolated-home.js";
import { cronToSchtasksFlags } from "./schtasks.js";
import { cronToOnCalendar } from "./systemd.js";

/** Every shape `--every` can produce, plus a weekly and a monthly one. */
const CRONS = [
  "*/5 * * * *",
  "0 */1 * * *",
  "0 */4 * * *",
  "0 0 */1 * *",
  "0 0 */3 * *",
  "0 9 * * 1-5",
  "30 6 1 * *",
];

const run = (bin: string, args: string[]) => {
  const { status, stdout, stderr, error } = spawnSync(bin, args, {
    encoding: "utf-8",
  });
  return { status, output: `${stdout}${stderr}${error?.message ?? ""}` };
};

// The real scheduler judges the translated schedule.
describe.skipIf(run("systemd-analyze", ["--version"]).status !== 0)(
  "systemd accepts",
  () => {
    it.each(CRONS)("%s", (cron) => {
      const calendar = cronToOnCalendar(cron);
      const result = run("systemd-analyze", ["calendar", calendar]);
      expect(result.status, result.output).toBe(0);
    });
  },
);

// Registers a real task, so only on a throwaway CI machine.
describe.skipIf(process.platform !== "win32" || !REAL_SCHEDULER_ALLOWED)(
  "Task Scheduler accepts",
  () => {
    beforeAll(useRealScheduler);

    it.each(CRONS)("%s", (cron) => {
      const name = `oma-ci-${process.pid}`;
      const { scheduleArgs } = cronToSchtasksFlags(cron);
      const task = ["/TN", name, "/TR", "cmd /c exit"];
      const result = run("schtasks", ["/Create", ...task, ...scheduleArgs]);
      run("schtasks", ["/Delete", "/TN", name, "/F"]);
      expect(result.status, result.output).toBe(0);
    });
  },
);
