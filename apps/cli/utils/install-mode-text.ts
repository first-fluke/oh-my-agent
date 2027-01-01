import { join } from "node:path";
import { safeGetInstallMode } from "../platform/install-context.js";
import { tildePath } from "./display-path.js";
import { omaHome } from "./oma-home.js";

/**
 * The settings file as the user knows it: `.agents/oma-config.yaml` in a
 * project, the one of the OMA home in a global installation.
 */
export function settingsFile(): string {
  return safeGetInstallMode() === "global"
    ? tildePath(join(omaHome(), ".agents", "oma-config.yaml"))
    : ".agents/oma-config.yaml";
}

/** A command for this installation: a global one needs `--global`. */
export function installCommand(command: string): string {
  return safeGetInstallMode() === "global" ? `${command} --global` : command;
}
