import { loadOmaConfig } from "../../utils/config.js";
import { isRecord } from "../../utils/type-guards.js";
import type { SerenaAgentInterface } from "../../vendors/serena.js";
import { projectPaths } from "./project-paths.js";
import { daemonKey, daemonRegistryPath } from "./registry.js";

/** Stop a language server that is not used for this long. */
const LANGUAGE_SERVER_IDLE_MINUTES = 5;
/** Stop Serena when no tool is called for this long, even with open sessions. */
const SERENA_IDLE_MINUTES = 15;

/** `serena.<name>` in minutes as seconds; 0 turns the limit off. */
function idleSeconds(settings: unknown, name: string, fallback: number) {
  const value = isRecord(settings) ? settings[name] : undefined;
  const minutes =
    typeof value === "number" && Number.isFinite(value) && value >= 0
      ? value
      : fallback;
  return minutes * 60;
}

/**
 * What the lifecycle part of the Python adapter needs to end the daemon by
 * itself (cli/assets/serena/oma_lifecycle.py): which registry record lists its
 * clients, the client that counts until that record exists, the paths that
 * vanish with the project, and idle limits.
 */
export function daemonLifecycleEnv(
  port: number,
  root: string,
  context: string,
  agentInterface?: SerenaAgentInterface,
): Record<string, string> {
  const config: unknown = loadOmaConfig(root);
  const settings = isRecord(config) ? config.serena : undefined;
  return {
    OMA_SERENA_DAEMON: JSON.stringify({
      registry: daemonRegistryPath(),
      key: daemonKey(root, context, agentInterface),
      port,
      client: process.pid,
      projectPaths: projectPaths(root),
      idleSeconds: idleSeconds(settings, "idle_minutes", SERENA_IDLE_MINUTES),
      languageServerIdleSeconds: idleSeconds(
        settings,
        "language_server_idle_minutes",
        LANGUAGE_SERVER_IDLE_MINUTES,
      ),
    }),
  };
}
