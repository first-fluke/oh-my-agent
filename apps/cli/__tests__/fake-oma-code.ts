import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { vi } from "vitest";
import { OMA_CODE_VERSION } from "../../../.agents/hooks/core/oma-code.js";

/** Put an empty program where oma keeps oma-code. Returns its path. */
export function placeOmaCode(
  omaHome: string,
  version: string = OMA_CODE_VERSION,
): string {
  const name = process.platform === "win32" ? "oma-code.exe" : "oma-code";
  const program = join(omaHome, "tools", "oma-code", version, name);
  mkdirSync(dirname(program), { recursive: true });
  writeFileSync(program, "");
  return program;
}

/**
 * Put a program into `folder` that speaks like oma-code, and let `OMA_CODE_BIN`
 * name it. It gives the reply for the operation of the question, never answers
 * for `"never"`, and fails when there is none. With `stays` it does not end after
 * a reply. Returns what it was asked so far.
 *
 * Windows starts no script by its first line. There the program is Node, which
 * runs the script before it looks at its arguments.
 */
export function answeringOmaCode(
  folder: string,
  replies: { [operation: string]: unknown },
  { stays = false } = {},
) {
  const program = join(folder, "oma-code");
  const log = join(folder, "asked.jsonl");
  const onWindows = process.platform === "win32";
  writeFileSync(
    program,
    `#!${process.execPath}
const { appendFileSync, readFileSync, writeSync } = require("node:fs");
const { basename } = require("node:path");
const question = JSON.parse(readFileSync(0, "utf8"));
const [operation, ...args] = process.argv.slice(${onWindows ? 1 : 2});
const asked = {
  args: [basename(operation), ...args],
  question,
  dart: process.env.OMA_CODE_DART,
  pid: process.pid,
};
appendFileSync(${JSON.stringify(log)}, JSON.stringify(asked) + "\\n");
const reply = ${JSON.stringify(replies)}[question.operation];
if (!reply) throw new Error("no reply for " + question.operation);
if (reply !== "never") writeSync(1, JSON.stringify(reply) + "\\n");
if (reply === "never" || ${stays})
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 60_000);
process.exit();
`,
    { mode: 0o755 },
  );
  vi.stubEnv("OMA_CODE_BIN", onWindows ? process.execPath : program);
  if (onWindows)
    vi.stubEnv("NODE_OPTIONS", `--require ${JSON.stringify(program)}`);
  return (): {
    args: string[];
    question: { operation: string; [field: string]: unknown };
    dart?: string;
    pid: number;
  }[] =>
    existsSync(log)
      ? readFileSync(log, "utf8")
          .trim()
          .split("\n")
          .map((line) => JSON.parse(line))
      : [];
}
