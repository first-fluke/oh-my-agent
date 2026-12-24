import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { OMA_CODE_VERSION } from "../../.agents/hooks/core/oma-code.js";

/** Put an empty program where oma keeps oma-code. Returns its path. */
export function placeOmaCode(
  omaHome: string,
  version: string = OMA_CODE_VERSION,
): string {
  const name = process.platform === "win32" ? "oma-code.exe" : "oma-code";
  const program = join(omaHome, "tools", "oma-code", version, name);
  mkdirSync(dirname(program), { recursive: true });
  writeFileSync(program, "");
  return program;
}
