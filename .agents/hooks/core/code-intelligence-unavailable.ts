/**
 * oh-my-agent — whether the code-intelligence provider can answer.
 *
 * The prompt primer and the PreToolUse guard ask this, to fail open instead of
 * blocking native search while the provider is not there.
 */

import type { CodeIntelligenceProvider } from "./code-provider.ts";
import { findOmaCode } from "./oma-code.ts";

/**
 * True when `oma-code` is not installed, or when
 * `OMA_CODE_INTELLIGENCE_UNAVAILABLE=1` is set.
 */
export function isCodeIntelligenceUnavailable(
  provider: CodeIntelligenceProvider,
): boolean {
  return (
    process.env.OMA_CODE_INTELLIGENCE_UNAVAILABLE === "1" ||
    (provider === "oma-code" && findOmaCode() === undefined)
  );
}
