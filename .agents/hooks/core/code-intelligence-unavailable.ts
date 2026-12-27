/**
 * oh-my-agent — whether the code-intelligence provider can answer.
 *
 * The prompt primer and the PreToolUse guard ask this, to fail open instead of
 * blocking native search while the provider is not there.
 */

import { statSync } from "node:fs";
import type { CodeIntelligenceProvider } from "./code-provider.ts";
import { findExecutable } from "./find-executable.ts";
import { findOmaCode } from "./oma-code.ts";

/** A searchable directory can also pass an execute-bit check. */
export function isSerenaInstalled(): boolean {
  const path = findExecutable("serena");
  try {
    return path !== undefined && statSync(path).isFile();
  } catch {
    return false;
  }
}

/**
 * True when the selected oma-code or Serena binary is missing, or when
 * `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` is set.
 */
export function isCodeIntelligenceUnavailable(
  provider: CodeIntelligenceProvider,
): boolean {
  return (
    process.env.OMA_CODE_INTELLIGENCE_UNAVAILABLE === "1" ||
    (provider === "oma-code" && findOmaCode() === undefined) ||
    (provider === "serena" && !isSerenaInstalled())
  );
}
