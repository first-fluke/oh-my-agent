import { writeFileSync } from "node:fs";
import { basename } from "node:path";

/**
 * Write `script` as a command and return the path that starts it. Windows
 * cannot start a `#!` file, so it gets a `.cmd` beside it, like npm installs.
 */
export function writeLauncher(
  path: string,
  runtime: "bun" | "node",
  script: string,
): string {
  writeFileSync(path, `#!/usr/bin/env ${runtime}\n${script}`, { mode: 0o755 });
  if (process.platform !== "win32") return path;
  const shim = `${path}.cmd`;
  writeFileSync(shim, `@${runtime} "%~dp0${basename(path)}" %*\r\n`);
  return shim;
}
