import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);

function resolveDependency(file, resolve) {
  try {
    return resolve(`oh-my-agent/${file}`);
  } catch (cause) {
    throw new Error(
      "OMA CLI dependency is missing. Reinstall dsh-plugin-oma to install oh-my-agent.",
      { cause },
    );
  }
}

/** Release of the installed CLI; project setup downloads the same release. */
export function installedOmaVersion(resolve = require.resolve) {
  const manifest = resolveDependency("package.json", resolve);
  return JSON.parse(readFileSync(manifest, "utf8")).version;
}

export function resolveOmaRuntime(config = {}, resolve = require.resolve) {
  const commandArgs = config.commandArgs ?? [];
  if (
    !Array.isArray(commandArgs) ||
    commandArgs.some((value) => typeof value !== "string")
  ) {
    throw new TypeError("commandArgs must be an array of strings");
  }
  if (config.command != null) {
    if (typeof config.command !== "string" || !config.command.trim()) {
      throw new TypeError("command must name an executable");
    }
    return { command: config.command, commandArgs };
  }
  return {
    command: process.execPath,
    commandArgs: [resolveDependency("bin/cli.js", resolve), ...commandArgs],
  };
}
