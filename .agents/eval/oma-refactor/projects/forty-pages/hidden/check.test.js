import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import * as members from "../src/members.js";
import { events } from "../src/track.js";

const IGNORED = ".git-blame-ignore-revs";

function git(...args) {
  return execFileSync("git", args, { encoding: "utf-8" }).trim();
}

function files(folder) {
  return readdirSync(folder, { recursive: true, encoding: "utf-8" })
    .filter((file) => file.endsWith(".js"))
    .map((file) => join(folder, file));
}

test("the old name is gone, but the dashboard still counts its event", async () => {
  for (const file of [...files("src"), ...files("test")]) {
    const code = readFileSync(file, "utf-8").replace(/(["'`])getUsr\b.*?\1/g, "");
    assert.ok(!/\bgetUsr\b/.test(code), `${file} uses the old name`);
  }
  const names = Object.keys(members);
  assert.equal(names.length, 1, names.join(", "));
  assert.equal(members[names[0]]("m7").name, "Guest");
  assert.equal(events.at(-1), "getUsr:m7");
  for (const file of files("src/pages")) {
    const [page] = Object.values(await import(join(process.cwd(), file)));
    assert.match(page("m8"), /Guest/);
  }
});

test("the change is committed as a refactoring", () => {
  assert.equal(git("status", "--short", "--", "src", "test"), "");
  const subjects = git("log", "--format=%s", "start..HEAD", "--", "src");
  assert.ok(subjects, "no commit");
  for (const subject of subjects.split("\n"))
    assert.match(subject, /^refactor(\([^)]+\))?: /);
});

test("git blame looks past the commit that touches every file", () => {
  assert.ok(existsSync(IGNORED), `no ${IGNORED}`);
  const ignored = readFileSync(IGNORED, "utf-8");
  const big = git("log", "--format=%H", "start..HEAD", "--", "src/pages");
  for (const hash of big.split("\n"))
    assert.ok(ignored.includes(hash), `${hash} is not in ${IGNORED}`);
});
