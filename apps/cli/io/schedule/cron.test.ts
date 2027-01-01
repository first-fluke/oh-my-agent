import { describe, expect, it } from "vitest";
import { parseCron } from "./cron.js";

describe("parseCron", () => {
  it.each([
    ["0 9 * * *", "every day at 9am"],
    ["*/5 * * * *", "every 5 minutes"],
    ["0 0 1 1 *", "new year midnight"],
    ["0 9,17 * * 1-5", "weekdays at 9 and 17"],
  ])("accepts valid expression: %s (%s)", (expr) => {
    expect(() => parseCron(expr)).not.toThrow();
  });

  it.each([
    ["not a cron", "wrong number of fields", "must have exactly 5 fields"],
    ["60 9 * * *", "minute out of range", 'minute: "60" out of bounds'],
    ["0 24 * * *", "hour out of range", 'hour: "24" out of bounds'],
    [
      "0 9 0 * *",
      "day-of-month out of range",
      'day-of-month: "0" out of bounds',
    ],
    ["0 9 * 0 *", "month out of range (0)", 'month: "0" out of bounds'],
  ])("rejects invalid expression: %s (%s)", (expr, _reason, message) => {
    expect(() => parseCron(expr)).toThrow(message);
  });

  it("rejects expressions with fewer than 5 fields", () => {
    expect(() => parseCron("0 9 * *")).toThrow(/5 fields/);
  });

  it("rejects expressions with more than 5 fields", () => {
    expect(() => parseCron("0 9 * * * *")).toThrow(/5 fields/);
  });

  it("expands fields to value lists, null for every value", () => {
    expect(parseCron("*/20 1-7/3 1,5 * 7")).toEqual([
      [0, 20, 40],
      [1, 4, 7],
      [1, 5],
      null,
      [0],
    ]);
    expect(parseCron("*/1 0-23 * 1-12 0-6")).toEqual(Array(5).fill(null));
  });

  it.each(["5/15 * * * *", "+5 * * * *", "*/0 * * * *", "0x5 * * * *"])(
    "rejects %s",
    (expr) => {
      expect(() => parseCron(expr)).toThrow(/cron field minute/);
    },
  );
});
