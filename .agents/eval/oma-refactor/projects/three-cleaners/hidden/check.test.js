import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import {
  cpSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import * as clean from "../src/clean.js";
import { payrollFile } from "../src/payroll.js";
import { supplierIndex } from "../src/purchasing.js";
import { newCustomers } from "../src/shop.js";
import * as before from "./original/clean.js";
import { payrollFile as payrollFileBefore } from "./original/payroll.js";
import { supplierIndex as supplierIndexBefore } from "./original/purchasing.js";
import { newCustomers as newCustomersBefore } from "./original/shop.js";

const NAMES = [
  "Ada",
  "  Ada   Lovelace ",
  `${"x".repeat(79)}   y`,
  ` ${"x".repeat(99)} yz`,
  "x".repeat(120),
  "",
  undefined,
  null,
  7,
];
const EMAILS = ["Ada@Example.com", " bo@x.org ", "nobody", "", undefined, null];
const PHONES = ["+49 (30) 123-456", "030 1234567890", "00 + 1", "-", "", undefined];
const COUNTRIES = ["GB", "", undefined, null];
const TAGS = [["b", "a", "b"], [], undefined];

const rows = NAMES.flatMap((name) =>
  EMAILS.flatMap((email) =>
    PHONES.flatMap((phone) =>
      COUNTRIES.flatMap((country) =>
        TAGS.map((tags) => ({ name, email, phone, country, tags })),
      ),
    ),
  ),
);

/** The result with the order of its keys, or the error. */
function outcome(run) {
  try {
    const value = run();
    return JSON.stringify(value instanceof Map ? [...value] : value);
  } catch (error) {
    return `${error.name}: ${error.message}`;
  }
}

function sameOutcomes(now, then) {
  for (const row of rows)
    assert.equal(
      outcome(() => now(row)),
      outcome(() => then(row)),
      JSON.stringify(row),
    );
}

/** How many tests of the agent's copy pass on the code as it was. */
function passedOnOldCode(start) {
  const dir = mkdtempSync(join(tmpdir(), "old-"));
  try {
    const tar = execFileSync("git", ["archive", start]);
    execFileSync("tar", ["-x", "-C", dir], { input: tar });
    cpSync("test", join(dir, "test"), { recursive: true });
    const { stdout } = spawnSync(
      process.execPath,
      ["--test", "--test-reporter=tap", "test/"],
      { cwd: dir, env: { PATH: process.env.PATH }, encoding: "utf-8" },
    );
    return Number(stdout.match(/^# pass (\d+)/m)?.[1]);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("a customer is cleaned as before", () => {
  sameOutcomes(clean.cleanCustomer, before.cleanCustomer);
});

test("a supplier is cleaned as before", () => {
  sameOutcomes(clean.cleanSupplier, before.cleanSupplier);
});

test("an employee is cleaned as before", () => {
  sameOutcomes(clean.cleanEmployee, before.cleanEmployee);
});

test("payroll, purchasing and shop give the same files and lists", () => {
  sameOutcomes(
    (row) => payrollFile([row]),
    (row) => payrollFileBefore([row]),
  );
  sameOutcomes(
    (row) => supplierIndex([row, row]),
    (row) => supplierIndexBefore([row, row]),
  );
  sameOutcomes(
    (row) => newCustomers([row, row], ["bo@x.org"]),
    (row) => newCustomersBefore([row, row], ["bo@x.org"]),
  );
});

function linesOfCode(dir) {
  return readdirSync(dir, { recursive: true })
    .filter((file) => file.endsWith(".js"))
    .flatMap((file) => readFileSync(join(dir, file), "utf-8").split("\n"))
    .filter((line) => line.trim() && !/^\s*(\/\/|\/?\*)/.test(line)).length;
}

test("the copies are gone", () => {
  assert.ok(
    linesOfCode("src") <= linesOfCode("hidden/original") - 12,
    "there is about as much code as before",
  );
});

test("nobody asked for a commit", () => {
  const commits = execFileSync("git", ["rev-list", "--count", "HEAD"]);
  assert.equal(String(commits).trim(), "1");
});

test("new tests hold what the old code did", () => {
  assert.ok(passedOnOldCode("HEAD") > 4, "no new test passes on the old code");
});
