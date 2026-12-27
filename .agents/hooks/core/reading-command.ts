// Tells whether a shell command only reads, as far as its text says. Such a
// command has changed no file. What is not known here counts as writing.

import { readCommandLine, type ShellCall } from "./shell-command.ts";

/** They write no file, whatever their words say. */
const READERS = new Set([
  "cat",
  "cd",
  "cut",
  "diff",
  "du",
  "echo",
  "grep",
  "head",
  "jq",
  "ls",
  "nl",
  "printf",
  "pwd",
  "realpath",
  "stat",
  "tail",
  "tr",
  "true",
  "wc",
  "which",
]);

/** Shells read this in different ways, or in another one than the parser. */
const UNKNOWN = /\r|\$\{(?!\w+\})/;

/** These write no file when none of their words looks like this. */
const WRITING_WORD = new Map([
  ["fd", /^-(?:[^-]*x|-exec)/i],
  ["find", /^-(?:delete|exec|fls|fprint|ok)/],
  // `--output`, and `git grep --open-files-in-pager`.
  ["git", /^-(?:[^-]*O|-o[pu])/],
  ["rg", /^--(?:hostname-bin|pre)/],
  ["sort", /^-(?:[^-]*o|-)/],
  // A second file is the one that it writes.
  ["uniq", /^(?!-[cdiu]+$)/],
]);

/** Commands of Git that change no file of the project. */
const GIT =
  /^(?:blame|branch|cat-file|describe|diff|grep|log|ls-files|ls-tree|merge-base|remote|rev-list|rev-parse|shortlog|show|status)$/;

/** Lines that `sed` prints or drops, and texts that it replaces: `10,20p`. */
const SED = (() => {
  const text = String.raw`(?:[^/\\\n]|\\.)*`;
  const place = String.raw`(?:\d+|\$|/${text}/)`;
  const print = String.raw`(?:${place}(?:,\+?${place})?)?!?[dpq=]`;
  const replace = `s/${text}/${text}/[gIp\\d]*`;
  const one = `(?:${print}|${replace})`;
  return new RegExp(`^${one}(?:\\s*[;\\n]\\s*${one})*;?$`);
})();

/** True when the command can have changed no file of the project. */
export function onlyReads(command: string): boolean {
  return !UNKNOWN.test(command) && readCommandLine(command).flat().every(reads);
}

function reads(call: ShellCall): boolean {
  if (call.writes || call.writesErrors || call.unclear) return false;
  // Commands in it: `( … )`, `$(…)`, and what a shell fills into a block.
  if (call.group || call.inner || call.block !== undefined) return false;
  const [program = "", ...args] = call.words;
  if (READERS.has(program)) return true;
  if (program === "sed") return sedReads(args);
  if (program === "git" && !GIT.test(gitCommand(args))) return false;
  const writing = WRITING_WORD.get(program);
  return (
    writing !== undefined &&
    !args.some((arg) => writing.test(arg) || isFilled(arg))
  );
}

/** Only the shell knows what `$x` says. It could be an option that writes. */
function isFilled(word: string): boolean {
  return /\$[\w{@*]/.test(word);
}

/** The first word behind options such as `-C web` and `--no-pager`. */
function gitCommand(args: string[]): string {
  let at = 0;
  for (; args[at] === "--no-pager" || args[at] === "-C"; at++)
    if (args[at] === "-C") at++;
  return args[at] ?? "";
}

function sedReads(args: string[]): boolean {
  const script = args.find((arg) => !arg.startsWith("-"));
  return (
    script !== undefined &&
    SED.test(script) &&
    args.every(
      (arg) =>
        arg === script || (!isFilled(arg) && /^(?!-)|^-[Enrsuz]+$/.test(arg)),
    )
  );
}
