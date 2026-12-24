// Where the `oma-code` program lies. Shared by the hooks and the CLI.
import { existsSync } from "node:fs";
import { join } from "node:path";
import release from "./oma-code.json" with { type: "json" };
import { omaHome } from "./oma-home.ts";

/** The version of oma-code that this OMA starts. */
export const OMA_CODE_VERSION = release.versions["oma-code"];

/** The name of the program on this system. */
export const OMA_CODE_PROGRAM =
  process.platform === "win32" ? "oma-code.exe" : "oma-code";

/** Where oma keeps oma-code, with a folder for each version. */
export function omaCodeVersions(): string {
  return join(omaHome(), "tools", "oma-code");
}

/**
 * The program that answers questions about code: `OMA_CODE_BIN`, else the
 * pinned version. Undefined when it is not there.
 */
export function findOmaCode(): string | undefined {
  const program =
    process.env.OMA_CODE_BIN ||
    join(omaCodeVersions(), OMA_CODE_VERSION, OMA_CODE_PROGRAM);
  return existsSync(program) ? program : undefined;
}
