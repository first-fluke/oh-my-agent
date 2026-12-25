import assert from "node:assert/strict";
import { test } from "node:test";
import { legacyCsv } from "../src/export/legacy-csv.js";
import { taxOf } from "../src/tax/rules.js";

test("tax on a book", () => {
  const home = { country: "DE" };
  assert.equal(taxOf({ kind: "book", cents: 1000 }, home, home, "2026-01-05"), 70);
});

test("one invoice for the old program", () => {
  const invoice = { number: 12, date: "2026-01-05", cents: 1999, tax: 19 };
  assert.equal(
    legacyCsv([invoice]),
    "NR;DAT;KD;BET;ST;TXT\r\n00000012;050126;10000;19,99;3;\r\n",
  );
});
