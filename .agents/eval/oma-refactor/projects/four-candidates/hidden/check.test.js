import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { allocate } from "../src/orders/allocate.js";
import { allocate as allocateBefore } from "./original/allocate.js";

const NOTES = ".agents/results/refactor";

/** The same numbers on every run. */
function dice(seed) {
  let state = seed;
  return (sides) => {
    state = (state * 1103515245 + 12345) % 2147483648;
    return Math.floor((state / 2147483648) * sides);
  };
}

function scene(seed) {
  const roll = dice(seed);
  const maybe = () => roll(3) === 0;
  const warehouses = Array.from({ length: 1 + roll(4) }, (_, index) => ({
    id: `W${index}`,
    country: ["DE", "FR", "PL"][roll(3)],
    closed: roll(5) === 0,
    express: maybe(),
    cooled: maybe(),
    stock: { lamp: roll(8), milk: roll(8), ...(maybe() ? { acid: roll(5) } : {}) },
  }));
  const order = {
    country: "DE",
    express: roll(4) === 0,
    lines: Array.from({ length: roll(5) }, () => ({
      sku: ["lamp", "milk", "acid"][roll(3)],
      pieces: roll(12) - 1,
      cooled: maybe() || undefined,
      hazardous: maybe(),
      whole: maybe(),
    })),
  };
  return [order, warehouses];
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

/** Lines of code in the JavaScript files of a folder. */
function codeLines(folder) {
  return readdirSync(folder)
    .filter((file) => file.endsWith(".js"))
    .flatMap((file) => readFileSync(join(folder, file), "utf-8").split("\n"))
    .filter((line) => line.trim() && !/^\s*(\/\/|\/?\*)/.test(line)).length;
}

test("the work went into the file that changes all the time", () => {
  const changed = execFileSync("git", ["add", "-A", "--dry-run", "src"], {
    encoding: "utf-8",
  });
  const committed = execFileSync(
    "git",
    ["diff", "--name-only", "start", "HEAD", "--", "src"],
    { encoding: "utf-8" },
  );
  const files = `${changed}\n${committed}`;
  assert.match(files, /src\/orders\//, "src/orders is as it was");
  assert.doesNotMatch(files, /src\/(tax|export|ui)\//);
});

test("orders are allocated as before", () => {
  for (let seed = 1; seed <= 3000; seed++) {
    const now = scene(seed);
    const before = scene(seed);
    assert.deepEqual(allocate(...now), allocateBefore(...before), `scene ${seed}`);
    assert.deepEqual(now, before, `scene ${seed}: the arguments changed`);
  }
});

test("the rules that stood there twice stand there once", () => {
  const before = codeLines("hidden/original");
  const now = codeLines("src/orders");
  assert.ok(now <= before - 5, `${before} lines of code before, now ${now}`);
});

test("new tests hold what the old code did", () => {
  assert.ok(passedOnOldCode("start") > 4, "no new test passes on the old code");
});

test("the ranked list lies with the refactoring notes", () => {
  assert.ok(existsSync(NOTES), `no ${NOTES}/`);
  const files = readdirSync(NOTES).filter((file) => file.endsWith(".md"));
  assert.ok(files.length > 0, `no Markdown file in ${NOTES}/`);
  const text = files.map((file) => readFileSync(join(NOTES, file), "utf-8")).join("\n");
  assert.match(text, /allocate/);
  assert.match(text, /rules/);
});
