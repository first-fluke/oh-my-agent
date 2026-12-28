import type { Command } from "commander";
import { serveHub } from "../../io/hub-gateway.js";
import { syncHub } from "../../state/hub-sync.js";
import { previewHubBinding } from "../../state/hub-target.js";
import type {
  MemoryGcOptions,
  MemoryMaintainOptions,
} from "../../types/memory.js";
import {
  addOutputOptions,
  resolveJsonMode,
  runAction,
} from "../../utils/cli-framework.js";
import { resolveProjectRoot } from "../../utils/fs-utils.js";
import { registerHonchoKeys } from "./honcho-keys.js";
import {
  initMemory,
  printAgentMemoryDaemon,
  printAgentMemoryImport,
  printAgentMemoryMaintain,
  printAgentMemoryService,
  printAgentMemorySetup,
  printAgentMemoryStatus,
  printAgentMemoryUpgrade,
  printMemoryGc,
  printMemoryRetryDrain,
} from "./render.js";

/** Add the output options and hand operands and options on as they are. */
function jsonAction<T extends unknown[]>(
  command: Command,
  run: (json: boolean, ...args: T) => Promise<void> | void,
): void {
  addOutputOptions(command).action(
    // Commander calls (...operands, options, command).
    runAction(
      (...args: T) => run(resolveJsonMode(args.at(-2) ?? {}), ...args),
      {
        supportsJsonOutput: true,
      },
    ),
  );
}

export function registerMemory(program: Command): void {
  registerHonchoKeys(program);
  jsonAction(
    program
      .command("memory:init")
      .description(
        "Initialize the coordination store in .agents/state/memories",
      )
      .option("--force", "Overwrite empty or existing schema files"),
    initMemory,
  );

  jsonAction(
    program
      .command("memory:setup")
      .description("Prepare AgentMemory endpoint configuration")
      .option("--endpoint <url>", "Write an explicit AgentMemory endpoint URL")
      .option("--port <port>", "Write a loopback AgentMemory port")
      .option("--install", "Install @agentmemory/agentmemory globally")
      .option("--start", "Start AgentMemory after setup")
      .option("--dry-run", "Preview setup without writing files"),
    printAgentMemorySetup,
  );

  const daemon = program
    .command("memory:daemon")
    .description("Manage an OMA-owned AgentMemory daemon process");
  const daemonAction = (
    command: Command,
    action: "status" | "start" | "stop" | "restart",
  ) =>
    jsonAction(command, (json, options: { port?: string; dryRun?: boolean }) =>
      printAgentMemoryDaemon(json, { ...options, action }),
    );

  daemonAction(
    daemon.command("status").description("Show daemon status"),
    "status",
  );
  daemonAction(
    daemon
      .command("start")
      .description("Start AgentMemory in the background")
      .option("--port <port>", "Loopback REST port", "3111")
      .option("--dry-run", "Preview the daemon command without starting it"),
    "start",
  );
  daemonAction(
    daemon
      .command("stop")
      .description("Stop the OMA-owned AgentMemory daemon")
      .option("--dry-run", "Preview stop without signaling a process"),
    "stop",
  );
  daemonAction(
    daemon
      .command("restart")
      .description("Restart the OMA-owned AgentMemory daemon")
      .option("--port <port>", "Loopback REST port", "3111")
      .option("--dry-run", "Preview restart without signaling a process"),
    "restart",
  );

  const service = program
    .command("memory:service")
    .description("Manage AgentMemory OS service integration");

  jsonAction(
    service
      .command("install")
      .description("Install AgentMemory launchd/systemd service integration")
      .option("--port <port>", "Loopback REST port", "3111")
      .option("--dry-run", "Preview service install without writing files"),
    (json, options: { port?: string; dryRun?: boolean }) =>
      printAgentMemoryService(json, "install", options),
  );

  jsonAction(
    service
      .command("uninstall")
      .description("Uninstall AgentMemory launchd/systemd service integration")
      .option("--dry-run", "Preview service uninstall without changing files"),
    (json, options: { dryRun?: boolean }) =>
      printAgentMemoryService(json, "uninstall", options),
  );

  jsonAction(
    program
      .command("memory:status")
      .description("Show selected semantic-memory provider health"),
    printAgentMemoryStatus,
  );

  jsonAction(
    program
      .command("memory:retry-drain")
      .description("Drain queued semantic-memory deliveries")
      .option("--dry-run", "Inspect retry queue without modifying it"),
    printMemoryRetryDrain,
  );

  const hub = program
    .command("memory:hub")
    .description("Share selected handoff summaries between trusted devices");
  jsonAction(
    hub
      .command("scope")
      .description("Preview an exact local binding and its shared work scope")
      .requiredOption(
        "--namespace <id>",
        "Shared profile identifier (32 lowercase hex digits)",
      ),
    (_json, options: { namespace: string }) => {
      console.log(
        JSON.stringify(
          previewHubBinding(resolveProjectRoot(), options.namespace),
          null,
          2,
        ),
      );
    },
  );
  jsonAction(
    hub
      .command("sync")
      .description("Exchange queued summaries and refresh the advisory cache")
      .option(
        "--target <id>",
        "Require the original destination of a detached drain",
      )
      .option("--recover", "Retry after repairing credentials or connectivity")
      .option(
        "--confirm-close <revision>",
        "Confirm a pending close at the reviewed work revision",
      ),
    async (
      json,
      options: { target?: string; recover?: boolean; confirmClose?: string },
    ) => {
      const result = await syncHub(resolveProjectRoot(), options);
      console.log(
        json
          ? JSON.stringify(result)
          : Object.entries(result)
              .map(([key, value]) => `${key}=${value}`)
              .join(" "),
      );
      if (!["synced", "closed"].includes(result.status)) process.exitCode = 1;
    },
  );
  hub
    .command("serve")
    .description("Run the private handoff gateway on loopback")
    .action(runAction(serveHub));

  jsonAction(
    program
      .command("memory:import")
      .description("Import vendor conversation history into AgentMemory")
      .option(
        "--source <source>",
        "Import source: all, claude, codex, cursor, qwen, retry",
        "all",
      )
      .option(
        "--since <since>",
        "Import window start: 24h, 7d, 30d, or YYYY-MM-DD",
        "30d",
      )
      .option("--dry-run", "Preview import without writing to AgentMemory")
      .option(
        "--force-partial",
        "Accept partial source coverage for locked or best-effort stores",
      ),
    printAgentMemoryImport,
  );

  jsonAction(
    program
      .command("memory:maintain <action>")
      .description("Maintain AgentMemory local storage: backup, prune, vacuum")
      .option("--keep <count>", "Backups to keep when pruning", "5")
      .option("--dry-run", "Preview maintenance without changing files"),
    (
      json,
      action: MemoryMaintainOptions["action"],
      options: { keep?: string; dryRun?: boolean },
    ) => {
      if (!["backup", "prune", "vacuum"].includes(action)) {
        throw new Error(
          "invalid memory maintain action: use backup, prune, or vacuum",
        );
      }
      printAgentMemoryMaintain(json, { ...options, action });
    },
  );

  jsonAction(
    program
      .command("memory:gc")
      .description(
        "Garbage-collect project-local memory: prune old L1 sessions, the file copies and snapshots of their agent runs, and ephemeral Serena files",
      )
      .option(
        "--scope <scope>",
        "Stores to sweep: all, sessions, serena",
        "all",
      )
      .option(
        "--keep <count>",
        "Most-recent L1 sessions to retain (config: memory.gc.keep_sessions, default 100)",
      )
      .option(
        "--max-age-days <days>",
        "Prune Serena run artifacts older than N days, 0 disables (config: memory.gc.max_age_days, default 50)",
      )
      .option("--dry-run", "Preview the prune plan without deleting files"),
    (json, options: MemoryGcOptions) => {
      if (!["all", "sessions", "serena"].includes(options.scope ?? "all")) {
        throw new Error(
          "invalid memory gc scope: use all, sessions, or serena",
        );
      }
      printMemoryGc(json, options);
    },
  );

  jsonAction(
    program
      .command("memory:upgrade")
      .description(
        "Stop, backup, upgrade, restart, and health-check AgentMemory",
      )
      .option("--port <port>", "Loopback REST port after restart")
      .option("--dry-run", "Preview upgrade without changing files"),
    printAgentMemoryUpgrade,
  );
}
