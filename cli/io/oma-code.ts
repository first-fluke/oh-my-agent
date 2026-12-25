import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { findOmaCode } from "../../.agents/hooks/core/oma-code.js";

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
  /** Its program, such as `tsc`. */
  engine: string;
  version?: string;
  ready: boolean;
  /** Why it is not. */
  message?: string;
}

/** Only a complete reply has a `result`. */
export type CodeReply<T> =
  | { status: "complete"; result: T }
  | {
      status: "incomplete";
      partial: T;
      /** Files and places that could not be decided, each with its reason. */
      open: { why: string; message: string }[];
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

/** More than any reply. Node would stop at 1 MB. */
const LARGEST_REPLY = 256 * 1024 * 1024;

interface Options {
  /** After this time the reply is a refusal. The program has its own default. */
  seconds?: number;
  /** Ends the program at once, without a reply. */
  signal?: AbortSignal;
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
  { seconds, signal, dart }: Options = {},
): Promise<CodeReply<Results[Q["operation"]]>> {
  const program = findOmaCode();
  if (!program) throw new Error("oma-code is not installed");
  const args = ["ask", "--project", root];
  if (seconds) args.push("--timeout", String(seconds));
  const running = promisify(execFile)(program, args, {
    signal,
    maxBuffer: LARGEST_REPLY,
    windowsHide: true,
    env: dart ? { ...process.env, OMA_CODE_DART: dart } : process.env,
  });
  const { stdin } = running.child;
  // It can end before it has read everything. Its exit code tells, not the pipe.
  stdin?.on("error", () => {});
  stdin?.end(JSON.stringify(question));
  try {
    return JSON.parse((await running).stdout);
  } catch (error) {
    signal?.throwIfAborted(); // names the time limit, which `error` does not
    throw error;
  }
}
