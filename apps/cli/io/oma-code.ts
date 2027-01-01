import { spawn } from "node:child_process";
import { findOmaCode } from "../../../.agents/hooks/core/oma-code.js";

/**
 * Questions to the program oma-code. Their JSON form is fixed by the examples
 * in crates/oma-code-core/tests/json, which the tests of this file read, too.
 */

/** Files that oma-code has a compiler for. */
export const COMPILED_FILE = /\.(?:[cm]?[jt]s|[jt]sx|pyi?|dart)$/;

/** What a compiler says about a place. Lines and columns count from 1. */
export interface CodeDiagnostic {
  path: string;
  line: number;
  column: number;
  severity: "error" | "warning" | "info" | "hint";
  code?: string;
  message: string;
}

/** What answers the questions that need types in one language. */
export interface CodeEngine {
  language: string;
  /** Its compiler, such as `tsrs`. */
  engine: string;
  version?: string;
  ready: boolean;
  /** Why it is not. */
  message?: string;
}

/** Something that could not be decided, and the reason. */
export interface OpenPlace {
  path: string;
  /** Nothing: this is about the whole file. */
  line?: number;
  why: string;
  message: string;
}

/** Only a complete reply has a `result`. */
export type CodeReply<T> =
  | { status: "complete"; result: T }
  | {
      status: "incomplete";
      partial: T;
      open: OpenPlace[];
      /** How many were left out because of `limit`. */
      omitted: number;
    }
  | { status: "refused"; message: string };

interface FilesQuestion {
  operation: "files";
  globs?: string[];
  paths?: string[];
  /** Also files that Git ignores. */
  ignored?: boolean;
}

interface DiagnosticsQuestion {
  operation: "diagnostics";
  paths: string[];
  /** Earlier texts of these files. The reply then has only what is new since. */
  baseline?: { path: string; text: string }[];
  /** Nothing that is less severe. */
  severity: CodeDiagnostic["severity"];
  limit?: number;
}

interface StatusQuestion {
  operation: "status";
}

type Question = FilesQuestion | DiagnosticsQuestion | StatusQuestion;

/** What each question is answered with. */
interface Results {
  files: string[];
  diagnostics: CodeDiagnostic[];
  status: { version: string; engines: CodeEngine[] };
}

interface Options {
  /** After this time the reply is a refusal. The program has its own default. */
  seconds?: number;
  /** Ends the program at once, without a reply. */
  signal?: AbortSignal;
  /** Keep a background hook's compiler in the host's process tree. */
  foregroundChild?: boolean;
  /** The Dart SDK to take, and no other one. */
  dart?: string;
}

/**
 * Ask about the project at `root`. A refusal is a reply, too; this rejects only
 * when there is none.
 */
export async function askOmaCode<Q extends Question>(
  root: string,
  question: Q,
  { seconds, signal, dart, foregroundChild }: Options = {},
): Promise<CodeReply<Results[Q["operation"]]>> {
  const program = findOmaCode();
  if (!program) throw new Error("oma-code is not installed");
  const args = ["ask", "--project", root];
  if (seconds) args.push("--timeout", String(seconds));
  const child = spawn(program, args, {
    signal,
    windowsHide: true,
    // Windows would end it together with us.
    detached: !foregroundChild && process.platform === "win32",
    env: dart ? { ...process.env, OMA_CODE_DART: dart } : process.env,
  });
  // It can end before it has read everything. What it says tells, not the pipe.
  child.stdin.on("error", () => {});
  child.stdin.end(JSON.stringify(question));
  const reply = await new Promise<string>((resolve, reject) => {
    const parts: Buffer[] = [];
    let reason = "";
    child.stdout.on("data", (part: Buffer) => {
      parts.push(part);
      // One line, and nothing in it is the end of a line.
      if (part.at(-1) === 10) resolve(Buffer.concat(parts).toString());
    });
    child.stderr.on("data", (part) => {
      reason += part;
    });
    // `signal` names the time limit, which `error` does not.
    child.on("error", (error) =>
      reject(signal?.aborted ? signal.reason : error),
    );
    child.on("close", (code, killed) =>
      reject(
        new Error(reason.trim() || `oma-code ended with ${code ?? killed}`),
      ),
    );
  });
  // After its reply it can go on by itself, until Dart's server has written its
  // cache. Nobody has to wait for that.
  if (!foregroundChild) child.unref();
  for (const pipe of child.stdio) pipe?.destroy();
  return JSON.parse(reply);
}
