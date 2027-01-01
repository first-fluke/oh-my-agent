/**
 * Fail any test that would change the developer's machine: a write below the
 * real home folder, or a call to the real scheduler.
 *
 * isolated-home.ts already moves the home away, so this finds what slips past
 * it. Product code often ignores errors of these calls, so a blocked call is
 * also remembered and fails the test when it ends.
 */
import childProcess from "node:child_process";
import { randomUUID } from "node:crypto";
import fs from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { homedir, tmpdir } from "node:os";
import { basename, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { afterAll, afterEach } from "vitest";
import { SCHEDULER_COMMANDS } from "./isolated-home.js";

const { OMA_TEST_HOME: testHome, OMA_TEST_REAL_HOME: realHome } = process.env;
if (!testHome || !realHome || homedir() !== testHome)
  throw new Error(
    `Tests must run with the home of test/isolated-home.ts, not ${homedir()}.`,
  );

const repository = fileURLToPath(new URL("../../../", import.meta.url));
const writable = [repository, tmpdir(), testHome];
const { existsSync, readFileSync, rmSync } = fs;
const violations: string[] = [];

function block(action: string): never {
  violations.push(action);
  throw new Error(`Test guard: blocked ${action} on the real machine`);
}

const inside = (folder: string, path: string): boolean => {
  const rel = relative(folder, path);
  return rel === "" || (!/^\.\.(?:[\\/]|$)/.test(rel) && !isAbsolute(rel));
};

function checkPath(call: string, target: unknown): void {
  // Anything else is an open file, which was checked when it was opened.
  if (
    typeof target !== "string" &&
    !(target instanceof URL) &&
    !Buffer.isBuffer(target)
  )
    return;
  const path = resolve(
    target instanceof URL ? fileURLToPath(target) : String(target),
  );
  if (
    inside(realHome as string, path) &&
    !writable.some((folder) => inside(folder, path))
  )
    block(`fs.${call} ${path}`);
}

const NAMES = SCHEDULER_COMMANDS.join("|");
const SCHEDULER = new RegExp(`^(?:${NAMES})(?:\\.exe)?$`, "i");
const IN_SHELL = new RegExp(`(?:^|[\\s"'&|;(])(?:${NAMES})(?:\\.exe)?\\s`, "i");
const SHELL = /^(?:cmd|powershell|pwsh|sh|bash|zsh)(?:\.exe)?$/i;

function checkCommand(command: unknown, args?: unknown): void {
  if (process.env.OMA_TEST_REAL_SCHEDULER) return;
  const program = basename(String(command).replaceAll("\\", "/"));
  const list = Array.isArray(args) ? args.map(String) : [];
  if (
    SCHEDULER.test(program) ||
    (SHELL.test(program) && IN_SHELL.test(`${list.join(" ")} `))
  )
    block([command, ...list].join(" "));
}

/** A child without the test's home variable gets the real home from the OS. */
function checkEnvironment(command: unknown, args: unknown[]): void {
  const options = args.find(
    (arg) => typeof arg === "object" && arg !== null && !Array.isArray(arg),
  ) as { env?: NodeJS.ProcessEnv } | undefined;
  if (!options?.env) return;
  const name = process.platform === "win32" ? "USERPROFILE" : "HOME";
  const home = Object.entries(options.env).find(([key]) =>
    process.platform === "win32" ? key.toUpperCase() === name : key === name,
  )?.[1];
  if (!home || resolve(home) === resolve(realHome as string))
    block(`${String(command)} with ${name}=${home ?? ""}`);
}

type Call = (...args: unknown[]) => unknown;

/** Replace `owner[name]` by a version that runs `check` on the arguments. */
function guard(owner: object, name: string, check: (args: unknown[]) => void) {
  const functions = owner as Record<string, Call | undefined>;
  const original = functions[name];
  if (typeof original !== "function") return;
  const wrap = (call: Call): Call =>
    function (this: unknown, ...args: unknown[]) {
      check(args);
      return call.apply(this, args);
    };
  const guarded = Object.assign(wrap(original), original);
  const custom = (original as { [promisify.custom]?: Call })[promisify.custom];
  if (custom)
    Object.defineProperty(guarded, promisify.custom, { value: wrap(custom) });
  functions[name] = guarded;
}

/** Which arguments of a file system call name something it changes. */
const WRITES: Record<string, number[]> = {
  appendFile: [0],
  chmod: [0],
  copyFile: [1],
  cp: [1],
  createWriteStream: [0],
  link: [1],
  mkdir: [0],
  mkdtemp: [0],
  rename: [0, 1],
  rm: [0],
  rmdir: [0],
  symlink: [1],
  truncate: [0],
  unlink: [0],
  utimes: [0],
  writeFile: [0],
};
const opensForWriting = (flags: unknown): boolean =>
  typeof flags === "number"
    ? (flags &
        (fs.constants.O_WRONLY |
          fs.constants.O_RDWR |
          fs.constants.O_CREAT)) !==
      0
    : typeof flags === "string" && /[wa+]/.test(flags);

for (const [owner, suffixes] of [
  [fs, ["", "Sync"]],
  [fs.promises, [""]],
] as const)
  for (const suffix of suffixes) {
    for (const [name, positions] of Object.entries(WRITES))
      guard(owner, `${name}${suffix}`, (args) => {
        for (const position of positions)
          checkPath(`${name}${suffix}`, args[position]);
      });
    guard(owner, `open${suffix}`, (args) => {
      if (opensForWriting(args[1])) checkPath(`open${suffix}`, args[0]);
    });
  }
for (const name of ["spawn", "spawnSync", "execFile", "execFileSync", "fork"])
  guard(childProcess, name, (args) => {
    checkCommand(args[0], args[1]);
    checkEnvironment(args[0], args.slice(1));
  });
for (const name of ["exec", "execSync"])
  guard(childProcess, name, (args) => {
    checkCommand("sh", [args[0]]);
    checkEnvironment(args[0], args.slice(1));
  });
// Named imports of the built-in modules see the change only after this.
syncBuiltinESMExports();

// The stand-ins of isolated-home.ts report calls of child processes here.
const childLog = join(testHome, "..", `violations-${randomUUID()}`);
process.env.OMA_TEST_VIOLATIONS = childLog;

/** The blocked calls since the last time, so that they no longer count. */
export function takeViolations(): string[] {
  if (existsSync(childLog)) {
    violations.push(...readFileSync(childLog, "utf8").trim().split("\n"));
    rmSync(childLog);
  }
  return violations.splice(0);
}

function report(): void {
  const found = takeViolations();
  if (found.length > 0)
    throw new Error(
      `This test reached for the real machine:\n${found.join("\n")}`,
    );
}
afterEach(report);
afterAll(report);
