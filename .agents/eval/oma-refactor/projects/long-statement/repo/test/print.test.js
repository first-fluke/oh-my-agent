import assert from "node:assert/strict";
import { test } from "node:test";
import { printMonth } from "../src/print.js";

test("prints a month", () => {
  const text = printMonth({ owner: "Ada", opening: 100 }, [
    { date: "2026-03-02", text: "Rent", amount: -40 },
  ]);
  assert.match(text, /^02\.03\.2026 to 02\.03\.2026\n/);
  assert.match(text, /Closing balance €60\.00/);
});
