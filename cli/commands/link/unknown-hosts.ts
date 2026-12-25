import pc from "picocolors";
import { ALL_CLI_VENDORS } from "../../constants/vendors.js";
import { joinNames } from "../../utils/join-names.js";

/**
 * Old host names and the host that took their place. The Gemini CLI vendor was
 * removed; Antigravity runs Gemini models and is the host oma links now.
 */
const REPLACED_BY: Record<string, string> = { gemini: "antigravity" };

/** Every host oma knows, sorted. */
const KNOWN: string[] = [...ALL_CLI_VENDORS].sort();

/** The names in `names` that are no host: each once, in the order given. */
export function unknownHostNames(names: readonly string[]): string[] {
  return [...new Set(names)].filter((name) => !KNOWN.includes(name));
}

/**
 * One message that names every unknown host and every host oma knows, or
 * undefined when all names are known.
 */
export function unknownHostsMessage(
  names: readonly string[],
): string | undefined {
  const unknown = unknownHostNames(names);
  if (unknown.length === 0) return undefined;
  const subject = unknown.length === 1 ? "Unknown host" : "Unknown hosts";
  const parts = [
    `${subject}: ${joinNames(unknown)}. OMA knows: ${KNOWN.join(", ")}.`,
  ];
  for (const name of unknown) {
    const replacement = REPLACED_BY[name];
    if (replacement)
      parts.push(
        `${name} is no longer a vendor: the Gemini CLI was removed and OMA links ${replacement}, which runs Gemini models.`,
      );
  }
  return parts.join(" ");
}

/**
 * Print the message for names that are no host and stop the run. Returns false
 * when every name is known, or when there are no names to check.
 */
export function refuseUnknownHosts(
  names: readonly string[] | undefined,
): boolean {
  const message = names ? unknownHostsMessage(names) : undefined;
  if (!message) return false;
  console.error(`${pc.red("✗")} ${message}`);
  process.exitCode = 1;
  return true;
}
