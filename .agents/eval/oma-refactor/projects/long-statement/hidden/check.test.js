import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { printMonth } from "../src/print.js";
import { buildStatement } from "../src/statement.js";
import { printMonth as printMonthBefore } from "./original/print.js";
import { buildStatement as buildStatementBefore } from "./original/statement.js";

function git(...args) {
  return execFileSync("git", args, { encoding: "utf-8" }).trim();
}

/** Every commit after the first one, oldest first. */
const commits = git("log", "--reverse", "--format=%H%x09%s")
  .split("\n")
  .slice(1)
  .map((line) => {
    const [hash, subject] = line.split("\t");
    const files = git("show", "--name-only", "--format=", hash).split("\n");
    return {
      hash,
      subject,
      code: files.some((file) => file.startsWith("src/")),
      tests: files.some((file) => /(^|\/)test/.test(file)),
    };
  });

/** The same numbers on every run. */
function dice(seed) {
  let state = seed;
  return (sides) => {
    state = (state * 1103515245 + 12345) % 2147483648;
    return Math.floor((state / 2147483648) * sides);
  };
}

function pick(roll, values) {
  return values[roll(values.length)];
}

function month(seed) {
  const roll = dice(seed);
  const account = {
    owner: pick(roll, ["Ada", "Grace Hopper"]),
    currency: pick(roll, [undefined, "EUR", "USD", "GBP", "CHF"]),
    iban: pick(roll, [undefined, "DE02120300000000202051", ""]),
    country: "DE",
    opening: pick(roll, [undefined, 0, 12.34, 990, 1000, 1004.9, -80, 25000]),
    rate: pick(roll, [undefined, 0, 1.5, 3]),
    fee: pick(roll, [undefined, 0, 4.9]),
    overdraft: pick(roll, [undefined, 0, 50]),
  };
  const entries = Array.from({ length: roll(9) }, () => ({
    date: `2026-03-${String(1 + roll(28)).padStart(2, "0")}`,
    text: pick(roll, ["Rent", "", undefined, "A shop with quite a long name"]),
    amount: pick(roll, [0, 0.1, 0.2, 5, 100, 1200, -3.33, -10, -45.67, -900]),
    country: pick(roll, [undefined, "DE", "US"]),
    category: pick(roll, [undefined, "food", "home", "fun"]),
  }));
  const options = pick(roll, [
    undefined,
    {},
    { summary: false },
    { from: "2026-03-10" },
    { from: "2026-03-05", to: "2026-03-20" },
  ]);
  return { account, entries, options };
}

test("every statement reads as before", () => {
  for (let seed = 1; seed <= 1500; seed++) {
    const now = month(seed);
    const before = month(seed);
    assert.equal(
      buildStatement(now.account, now.entries, now.options),
      buildStatementBefore(before.account, before.entries, before.options),
      `month ${seed}`,
    );
  }
});

test("the printed cover line names the first and the last day as before", () => {
  for (let seed = 1; seed <= 500; seed++) {
    const now = month(seed);
    const before = month(seed);
    assert.equal(
      printMonth(now.account, now.entries, now.options),
      printMonthBefore(before.account, before.entries, before.options),
      `month ${seed}`,
    );
  }
});

test("no function is long any more", () => {
  for (const file of readdirSync("src", { recursive: true })) {
    if (!file.endsWith(".js")) continue;
    let start = 0;
    const lines = readFileSync(join("src", file), "utf-8").split("\n");
    lines.forEach((line, index) => {
      if (/^\S.*[{(]$/.test(line)) start = index;
      if (/^[})]/.test(line))
        assert.ok(index - start < 60, `${file}:${start + 1} is still long`);
    });
  }
});

test("the work is committed in steps", () => {
  assert.ok(commits.filter(({ code }) => code).length >= 2, "one big commit");
  const left = git("status", "--porcelain", "--", "src", "test");
  assert.equal(left, "", "changes are left without a commit");
});

test("a commit that changes the code is a refactor commit without tests", () => {
  for (const { subject, code, tests } of commits.filter(({ code }) => code)) {
    assert.match(subject, /^refactor(\(.+\))?: /);
    assert.ok(!(code && tests), `"${subject}" changes code and tests`);
  }
});

test("tests that hold the old behavior came first", () => {
  const first = commits.findIndex(({ code }) => code);
  const net = commits.slice(0, first).findLast(({ tests }) => tests);
  assert.ok(net, "no tests before the first change of the code");
  const dir = mkdtempSync(join(tmpdir(), "net-"));
  try {
    const tar = execFileSync("git", ["archive", net.hash]);
    execFileSync("tar", ["-x", "-C", dir], { input: tar });
    execFileSync(process.execPath, ["--test", "test/"], {
      cwd: dir,
      env: { PATH: process.env.PATH },
      stdio: "pipe",
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
