// Finds the native code searches in a shell command, for the
// code-intelligence-guard. A search looks through a tree of files, and the agent
// reads its answer: `rg` / `ag` / `ack` / `fd`, `grep` with a recursive flag,
// `find` with a name/path predicate, or `git grep`. No search are a filter on a
// pipe, `--version`, and one whose answer goes to another program or into a file
// (`| xargs sed -i`, `find … -delete`, `$(rg -l x)`, `> list.txt`).

import { existsSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { isAbsolute, resolve } from "node:path";
import { searchPathRoot } from "./code-intelligence-scope.ts";
import { readCommandLine, type ShellCall } from "./shell-command.ts";

const RECURSIVE_SEARCHERS = new Set(["rg", "ag", "ack", "fd", "fdfind"]);
const GREP_BINARIES = new Set(["grep", "egrep", "fgrep", "ggrep"]);
/** Read a pipe instead of the tree when they get no path. `fd` does not. */
const PIPE_READERS = new Set(["rg", "ag", "ack"]);
const FIND_NAME_PREDICATES = new Set([
  "-name",
  "-iname",
  "-path",
  "-ipath",
  "-regex",
  "-iregex",
  "-wholename",
  "-iwholename",
]);
/** Programs that run what they read: a block they read is a list of commands. */
const SHELLS = new Set([
  "sh",
  "bash",
  "zsh",
  "dash",
  "ash",
  "ksh",
  "ksh93",
  "mksh",
  "fish",
]);
/** Words of the shell itself that stand in front of a command. */
const KEYWORDS = new Set([
  "if",
  "then",
  "elif",
  "else",
  "while",
  "until",
  "do",
  "!",
  "{",
]);
/** Programs that start the one behind them and its options. */
const WRAPPERS = new Set([
  "sudo",
  "command",
  "env",
  "time",
  "nice",
  "nohup",
  "timeout",
  "exec",
]);
const ASSIGNMENT = /^([A-Za-z_]\w*)=(.*)$/s;
/** Calls that only prepare, ask or announce something. */
const SIDE_CALLS = new Set([
  "cd",
  "pushd",
  "popd",
  "pwd",
  "echo",
  "printf",
  "true",
  "false",
  ":",
  "set",
  "export",
  "local",
  "declare",
  "unset",
  "read",
  "test",
  "[",
  "[[",
  "which",
  "type",
  "sleep",
  "wait",
  "exit",
  "return",
  "break",
  "continue",
  "for",
  "case",
  "esac",
  "done",
  "fi",
  "}",
]);
/** Programs that show what a pipe gives them, so that the agent reads it. */
const VIEWERS = new Set([
  "head",
  "tail",
  "cat",
  "less",
  "sort",
  "uniq",
  "wc",
  "cut",
  "tr",
  "sed",
  "awk",
  "nl",
  "column",
  "jq",
]);

function basename(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}

/** The program of a call with its words, without what stands in front of it. */
function programOf(words: string[]): string[] {
  let i = 0;
  for (;;) {
    const word = words[i] ?? "";
    if (KEYWORDS.has(word) || ASSIGNMENT.test(word)) i++;
    else if (WRAPPERS.has(basename(word))) {
      i++;
      if (word === "command" && /^-[vV]$/.test(words[i] ?? "")) return ["type"];
      // Its own options: `sudo -n`, `timeout -k 5 20s`.
      while (/^(?:-|\d)/.test(words[i] ?? "")) i++;
    } else return words.slice(i);
  }
}

/** True for a program that looks for text in the files or the pipe it gets. */
function isTextSearch(words: string[]): boolean {
  const bin = basename(programOf(words)[0] ?? "");
  return GREP_BINARIES.has(bin) || PIPE_READERS.has(bin);
}

/** True when the agent reads what this call makes of the pipe before it. */
function shows({ words, group, writes }: ShellCall): boolean {
  if (writes) return false;
  const [program = "", ...args] = programOf(words);
  if (basename(program) !== "xargs")
    return !group && (VIEWERS.has(basename(program)) || isTextSearch(words));
  // `xargs -n 1 grep x` searches in the files that the pipe names.
  const started = args.findIndex(
    (arg, i) =>
      !arg.startsWith("-") && !/^-[adEILnPs]$/.test(args[i - 1] ?? ""),
  );
  return started >= 0 && isTextSearch(args.slice(started));
}

/** The commands that a shell gets as text: `bash -c '…'`, `bash <<EOF`. */
function shellCommands(
  bin: string,
  args: string[],
  block?: string,
): ShellCall[][] | undefined {
  if (!SHELLS.has(bin)) return undefined;
  const option = args.findIndex((arg) => /^-\w*c$/.test(arg));
  const text = option < 0 ? block : args[option + 1];
  return text === undefined ? undefined : readCommandLine(text);
}

function grepIsRecursive(args: string[]): boolean {
  for (const a of args) {
    if (a === "--") break;
    if (a === "--recursive" || a === "--dereference-recursive") return true;
    // Combined short flags: `-r`, `-rn`, `-Rin`, `-nri` … (not `--` long opts)
    if (/^-[A-Za-z]+$/.test(a) && /[rR]/.test(a)) return true;
  }
  return false;
}

/** True when `find` or `fd` gives what it finds to a program of its own. */
function handsOver(bin: string, args: string[]): boolean {
  const option =
    bin === "find"
      ? /^-(?:delete|(?:exec|ok)(?:dir)?)$/
      : /^(?:-[xX]|--exec(?:-batch)?)$/;
  const at = args.findIndex((arg) => option.test(arg));
  return at >= 0 && !isTextSearch(args.slice(at + 1));
}

/** True when the search gets no path, so that it reads what it is given. */
function filtersInput(bin: string, args: string[]): boolean {
  if (!PIPE_READERS.has(bin) || args.includes("--files")) return false;
  if (bin !== "rg" && args.includes("-g")) return false; // file names
  return searchWords(bin, args).every((word) => word === "-");
}

/** The name of the search that a call makes in a tree, or null. */
function treeSearch(
  bin: string,
  args: string[],
  hasInput: boolean,
): string | null {
  if (
    args.length === 1 &&
    /^(?:--version|--help|--type-list|-V)$/.test(args[0] ?? "")
  )
    return null;
  if (hasInput && filtersInput(bin, args)) return null;
  if (bin === "find")
    return args.some((arg) => FIND_NAME_PREDICATES.has(arg)) &&
      !handsOver(bin, args)
      ? bin
      : null;
  if (bin === "git") {
    // Its own options stand in front: `git -C web --no-pager grep x`.
    const command = args.find(
      (arg, i) => !arg.startsWith("-") && !/^-[cC]$/.test(args[i - 1] ?? ""),
    );
    return command === "grep" ? "git grep" : null;
  }
  if (GREP_BINARIES.has(bin)) return grepIsRecursive(args) ? bin : null;
  if (!RECURSIVE_SEARCHERS.has(bin)) return null;
  return bin.startsWith("fd") && handsOver(bin, args) ? null : bin;
}

/** Words of a search that can name a path. */
function searchWords(bin: string, args: string[]): string[] {
  if (bin === "git") {
    // The folder of `git -C`. The rest is revisions and pathspec magic.
    const option = args.indexOf("-C");
    return option < 0 ? [] : args.slice(option + 1, option + 2);
  }
  if (bin === "find") {
    // `-L` and the like stand in front of the folders, `-name` behind them. The
    // word after `-f` is a folder (macOS), the one after `-D` is none (Linux).
    const isOption = (arg: string) => /^-(?:[HLPEXdsx]+|O\d|[fD])$/.test(arg);
    const end = args.findIndex((arg) => /^[-(!]/.test(arg) && !isOption(arg));
    const front = end < 0 ? args : args.slice(0, end);
    return front.filter((arg, i) => !isOption(arg) && front[i - 1] !== "-D");
  }
  // Common options whose value is a separate word. The caller drops the value
  // of any other one, unless a path of that name exists.
  const isFd = bin.startsWith("fd");
  const takesValue = isFd
    ? /^-[deEt]$/
    : /^(?:-[ABCefgmtT]|--(?:regexp|file|i?glob|include|exclude(?:-dir)?|ignore-file|pre))$/;
  const words: string[] = [];
  let hasPattern = false;
  for (let i = 0; i < args.length; i++) {
    const arg = args[i] ?? "";
    if (!arg.startsWith("-") || arg === "-") words.push(arg);
    else if (!isFd && /^(?:-[ef]|--(?:regexp|files?)(?:=|$))/.test(arg))
      hasPattern = true;
    if (takesValue.test(arg)) i++;
  }
  return hasPattern ? words : words.slice(1);
}

/** A path for Node: `~`, and on Windows the names of Git Bash (`/c/`, `/tmp`). */
function localPath(path: string): string {
  if (/^~(?=\/|$)/.test(path)) return homedir() + path.slice(1);
  if (process.platform !== "win32") return path;
  return path
    .replace(/^\/tmp(?=\/|$)/, () => tmpdir())
    .replace(/^\/([a-zA-Z])(?=\/|$)/, "$1:/");
}

export interface NativeSearch {
  tool: string;
  /** Where it looks. Null when only a shell knows that. */
  roots: string[] | null;
}

/** What a command that starts in `folder` does, as far as its text tells. */
export function lookAtCommand(command: string, folder: string): CommandLook {
  return new CommandLook(folder).read(readCommandLine(command));
}

class CommandLook {
  /** Searches of a tree whose answer the agent reads. */
  readonly searches: NativeSearch[] = [];
  /** It does other work too. */
  works = false;

  constructor(
    /** The folder it is in. Null when only a shell knows that. */
    private folder: string | null,
    private readonly variables = new Map<string, string[] | null>([
      ["HOME", [homedir()]],
    ]),
  ) {}

  read(pipelines: ShellCall[][]): this {
    for (const calls of pipelines) {
      for (const [i, call] of calls.entries())
        this.look(call, i > 0, !call.writes && calls.slice(i + 1).every(shows));
    }
    return this;
  }

  private look(call: ShellCall, piped: boolean, shown: boolean): void {
    // What stands in a word gives its answer to the program.
    if (call.inner) this.enter(call.inner, false);
    const [program = "", ...args] = programOf(call.words);
    const bin = basename(program);
    const own = call.group ?? shellCommands(bin, args, call.block);
    if (own) {
      this.enter(own, shown);
      return;
    }
    const tool = treeSearch(bin, args, piped || call.reads);
    if (tool) this.add([{ tool, roots: this.rootsOf(bin, args) }], shown);
    else if (bin === "" || SIDE_CALLS.has(bin)) {
      this.prepare(bin, bin ? args : call.words);
      if (call.writes) this.works = true;
    } else if (!piped || !shows(call)) this.works = true;
  }

  /** Look at commands that run in a shell of their own. */
  private enter(pipelines: ShellCall[][], shown: boolean): void {
    const own = new CommandLook(this.folder, new Map(this.variables));
    this.add(own.read(pipelines).searches, shown);
    if (own.works) this.works = true;
  }

  /** An answer that goes to a program or into a file is a part of other work. */
  private add(searches: NativeSearch[], shown: boolean): void {
    if (shown) this.searches.push(...searches);
    else if (searches.length > 0) this.works = true;
  }

  /** Follow what a call changes for the ones behind it. */
  private prepare(bin: string, words: string[]): void {
    if (bin === "cd" || bin === "pushd") {
      const target = words.at(-1) ?? "~";
      this.folder = target === "-" ? null : (this.places(target)?.[0] ?? null);
    } else if (bin === "popd") this.folder = null;
    else if (bin === "for") this.set(words[0] ?? "", words.slice(2));
    else if (/^(?:|export|local|declare)$/.test(bin)) {
      for (const word of words) {
        const [, name, value = ""] = ASSIGNMENT.exec(word) ?? [];
        if (name) this.set(name, [value]);
      }
    }
  }

  private set(name: string, words: string[]): void {
    const values = words.map((word) => this.expand(word));
    const known = values.every((value) => value !== null);
    this.variables.set(name, known ? values.flat() : null);
  }

  /** What a word can stand for. Null when only a shell knows that. */
  private expand(word: string): string[] | null {
    const match = /\$(?:(\w+)|\{(\w+)\})/.exec(word);
    if (!match) return [word];
    const name = match[1] ?? match[2] ?? "";
    const single = name === "PWD" ? this.folder : process.env[name];
    const values = this.variables.has(name)
      ? this.variables.get(name)
      : single && [single];
    const rest = this.expand(word.slice(match.index + match[0].length));
    if (!values || !rest || values.length * rest.length > 50) return null;
    return values.flatMap((value) =>
      rest.map((end) => word.slice(0, match.index) + value + end),
    );
  }

  /** The places that a word names. Null when only a shell knows them. */
  private places(word: string): string[] | null {
    const found: string[] = [];
    for (const path of this.expand(word) ?? [""]) {
      const literal = localPath(searchPathRoot(path) ?? "");
      if (!literal || (!this.folder && !isAbsolute(literal))) return null;
      found.push(resolve(this.folder ?? "", literal));
    }
    return found;
  }

  private rootsOf(bin: string, args: string[]): string[] | null {
    const roots: string[] = [];
    for (const word of searchWords(bin, args)) {
      const places = this.places(word);
      if (!places) return null;
      // The value of an option looks like a path too. A path leads out of the
      // folder or exists.
      const isPath = (place: string) =>
        !place.startsWith(this.folder ?? "\0") || existsSync(place);
      if (bin === "find" || places.some(isPath)) roots.push(...places);
    }
    if (roots.length > 0) return roots;
    return this.folder ? [this.folder] : null;
  }
}
