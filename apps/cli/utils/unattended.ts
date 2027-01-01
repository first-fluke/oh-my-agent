import { isatty } from "node:tty";

const isOn = (name: string): boolean =>
  ["1", "true"].includes(process.env[name] ?? "");

/**
 * Whether nobody is there to answer a question: `OMA_YES` or `CI` is set, or
 * one end is not a terminal, as under an agent, a hook or a pipe. A prompt
 * there never settles: Node ends with "unsettled top-level await" and exit
 * code 13 once stdin is closed, and waits forever while it is open.
 */
export function isUnattended(): boolean {
  return isOn("OMA_YES") || isOn("CI") || !isatty(0) || !isatty(1);
}
