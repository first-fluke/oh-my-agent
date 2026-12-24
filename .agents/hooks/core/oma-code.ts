// Where the `oma-code` program lies. Shared by the hooks and the CLI.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { omaHome } from "./oma-home.ts";

/** The version of oma-code that this OMA starts. */
export const OMA_CODE_VERSION = "0.0.0";

/**
 * The program that answers questions about code: `OMA_CODE_BIN`, else the
 * pinned version. Undefined when it is not there.
 */
export function findOmaCode(): string | undefined {
  const name = process.platform === "win32" ? "oma-code.exe" : "oma-code";
  const program =
    process.env.OMA_CODE_BIN ||
    join(omaHome(), "tools", "oma-code", OMA_CODE_VERSION, name);
  return existsSync(program) ? program : undefined;
}
