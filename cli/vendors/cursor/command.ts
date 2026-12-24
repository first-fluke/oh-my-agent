import { findExecutable } from "../../utils/find-executable.js";

/**
 * How to start Cursor's CLI. The editor puts `cursor` on PATH and has the CLI
 * behind the word `agent`; the CLI's own installer only brings `cursor-agent`,
 * the same program without that word. https://cursor.com/install
 */
export function cursorCommand(configured = "cursor"): {
  command: string;
  args: string[];
} {
  const command =
    configured === "cursor" &&
    !findExecutable("cursor") &&
    findExecutable("cursor-agent")
      ? "cursor-agent"
      : configured;
  const isCli = /(?:^|[\\/])(?:cursor-)?agent(?:\.\w+)?$/.test(command);
  return { command, args: isCli ? [] : ["agent"] };
}
