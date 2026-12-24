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

/** Only a complete reply has a `result`. */
export type CodeReply<T> =
  | { status: "complete"; result: T }
  | {
      status: "incomplete";
      partial: T;
      /** Files and places that could not be decided. */
      open: { message: string }[];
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

type ResultOf<Q> = Q extends DiagnosticsQuestion ? CodeDiagnostic[] : string[];

/** More than any reply. Node would stop at 1 MB. */
const LARGEST_REPLY = 256 * 1024 * 1024;

/**
 * Ask about the project at `root`. A refusal is a reply, too; this rejects only
 * when there is none, such as when `signal` ends the program.
 */
export async function askOmaCode<Q extends FilesQuestion | DiagnosticsQuestion>(
  root: string,
  question: Q,
  { signal, dart }: { signal?: AbortSignal; dart?: string } = {},
): Promise<CodeReply<ResultOf<Q>>> {
  const program = findOmaCode();
  if (!program) throw new Error("oma-code is not installed");
  const running = promisify(execFile)(program, ["ask", "--project", root], {
    signal,
    maxBuffer: LARGEST_REPLY,
    windowsHide: true,
    // The program takes this SDK and no other one.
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
