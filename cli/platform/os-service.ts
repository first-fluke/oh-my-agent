import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import type {
  MemoryCommandStatus,
  MemoryServiceAction,
  MemoryServiceCommand,
  MemoryServiceOptions,
  MemoryServicePresence,
  MemoryServiceResult,
} from "../types/memory.js";
import { foreignHomeReason } from "../utils/account-home.js";

/** A job OMA registers with launchd, systemd --user or Windows Task Scheduler. */
export interface OsService {
  /** Name in messages. */
  title: string;
  /** launchd label. */
  label: string;
  /** systemd unit to enable; a `.timer` has a companion `.service`. */
  unit: string;
  /** Task Scheduler name. */
  task: string;
  /** Task Scheduler XML, relative to the home folder. */
  taskFile: string[];
}

export function osServicePath(
  service: OsService,
  homeDir: string,
  platform: NodeJS.Platform,
): string | undefined {
  if (platform === "darwin")
    return join(homeDir, "Library", "LaunchAgents", `${service.label}.plist`);
  if (platform === "linux")
    return join(homeDir, ".config", "systemd", "user", service.unit);
  // The XML is registered with schtasks; the task goes by its own name.
  if (platform === "win32") return join(homeDir, ...service.taskFile);
  return undefined;
}

export function osServicePresence(
  service: OsService,
  args: { homeDir?: string; platform?: NodeJS.Platform } = {},
): MemoryServicePresence {
  const platform = args.platform ?? process.platform;
  const servicePath = osServicePath(
    service,
    args.homeDir ?? homedir(),
    platform,
  );
  return {
    platform,
    supported: servicePath !== undefined,
    servicePath,
    installed: servicePath !== undefined && existsSync(servicePath),
  };
}

export function defaultServiceCommandRunner(
  command: MemoryServiceCommand,
  timeout = 10000,
): MemoryCommandStatus {
  const result = spawnSync(command.bin, command.args, {
    encoding: "utf-8",
    stdio: "pipe",
    timeout,
  });
  return {
    status: result.status,
    error: result.error?.message ?? result.stderr?.trim() ?? undefined,
  };
}

const companionUnit = (path: string) => path.replace(/\.timer$/, ".service");
const isTimer = (service: OsService) => service.unit.endsWith(".timer");

/** The commands that activate or remove a service, by platform. */
export function osServiceCommands(
  service: OsService,
  action: MemoryServiceAction,
  platform: NodeJS.Platform,
  path: string,
): MemoryServiceCommand[] {
  const command = (bin: string, args: string[], optional = false) =>
    optional ? { bin, args, optional } : { bin, args };
  const install = action === "install";

  if (platform === "darwin") {
    const domain = `gui/${process.getuid?.() ?? 0}`;
    const id = `${domain}/${service.label}`;
    const bootout = command("launchctl", ["bootout", domain, path], true);
    if (!install) return [command("launchctl", ["disable", id], true), bootout];
    return [
      bootout,
      command("launchctl", ["bootstrap", domain, path]),
      // No `kickstart`: `RunAtLoad` or the timer starts the job, and a second
      // start waits until `ThrottleInterval` is over.
      command("launchctl", ["enable", id]),
    ];
  }

  if (platform === "linux") {
    const systemctl = (args: string[], optional?: boolean) =>
      command("systemctl", ["--user", ...args], optional);
    const reload = systemctl(["daemon-reload"]);
    if (install)
      return isTimer(service)
        ? [reload, systemctl(["enable", "--now", service.unit])]
        : [
            reload,
            systemctl(["enable", service.unit]),
            // A unit stays active after its command ended: `start` does nothing.
            systemctl(["restart", service.unit]),
          ];
    return [
      systemctl(["disable", "--now", service.unit], true),
      ...(isTimer(service)
        ? [systemctl(["stop", companionUnit(service.unit)], true)]
        : []),
      reload,
    ];
  }

  if (platform === "win32") {
    const name = ["/tn", service.task];
    if (!install)
      return [
        command("schtasks", ["/end", ...name], true),
        command("schtasks", ["/delete", ...name, "/f"], true),
      ];
    return [
      command("schtasks", ["/create", ...name, "/xml", path, "/f"]),
      ...(isTimer(service) ? [] : [command("schtasks", ["/run", ...name])]),
    ];
  }

  return [];
}

const formatCommand = ({ bin, args }: MemoryServiceCommand) =>
  [bin, ...args].join(" ");

/** What install and uninstall share: the plan, and the run up to a failure. */
function prepare(
  service: OsService,
  action: MemoryServiceAction,
  args: MemoryServiceOptions,
) {
  const platform = args.platform ?? process.platform;
  const homeDir = args.homeDir ?? homedir();
  const servicePath = osServicePath(service, homeDir, platform);
  const commands = servicePath
    ? osServiceCommands(service, action, platform, servicePath)
    : [];
  const runner = args.runner ?? defaultServiceCommandRunner;
  const result: MemoryServiceResult = {
    action,
    platform,
    supported: servicePath !== undefined,
    dryRun: args.dryRun === true,
    servicePath,
    wroteFile: false,
    removedFile: false,
    activated: false,
    commands: commands.map(formatCommand),
    message: `${service.title} ${action} is not supported on ${platform}`,
  };
  // A stand-in runner reaches no scheduler, so it may work in any folder.
  const foreignHome = args.runner ? undefined : foreignHomeReason(homeDir);
  const run = () => {
    for (const command of commands) {
      const { status, error } = runner(command);
      if (status === 0 || command.optional) continue;
      result.commandExitCode = status;
      result.commandError = error;
      return;
    }
    result.activated = true;
  };
  /** The deprecated launchctl calls still work where the modern ones get EIO. */
  const runLegacy = (verb: "load" | "unload"): boolean => {
    const command = {
      bin: "launchctl",
      args: [verb, "-w", servicePath as string],
    };
    result.commands.push(formatCommand(command));
    return runner(command).status === 0;
  };
  return {
    result,
    platform,
    homeDir,
    servicePath,
    foreignHome,
    run,
    runLegacy,
  };
}

/** Write the service files (a timer has two) and activate the service. */
export function installOsService(
  service: OsService,
  render: (homeDir: string, platform: NodeJS.Platform) => string[],
  args: MemoryServiceOptions = {},
): MemoryServiceResult {
  const {
    result,
    platform,
    homeDir,
    servicePath,
    foreignHome,
    run,
    runLegacy,
  } = prepare(service, "install", args);
  if (!servicePath) return result;
  const [content = "", companion] = render(homeDir, platform);
  if (result.dryRun) {
    result.content = content;
    result.message = `${service.title} file would be written and activated`;
    return result;
  }
  if (foreignHome) {
    result.commands = [];
    result.skippedReason = foreignHome;
    result.message = `${service.title} not installed: ${foreignHome}`;
    return result;
  }

  const options = { encoding: "utf-8", mode: 0o600 } as const;
  mkdirSync(dirname(servicePath), { recursive: true, mode: 0o700 });
  writeFileSync(servicePath, content, options);
  if (companion) writeFileSync(companionUnit(servicePath), companion, options);
  result.wroteFile = true;

  run();
  if (!result.activated && platform === "darwin" && runLegacy("load")) {
    result.activated = true;
    result.commandExitCode = 0;
    result.commandError = undefined;
  }
  result.message = result.activated
    ? `${service.title} installed and activated`
    : `${service.title} file installed but activation failed`;
  return result;
}

export function uninstallOsService(
  service: OsService,
  args: Omit<MemoryServiceOptions, "port"> = {},
): MemoryServiceResult {
  const { result, platform, servicePath, foreignHome, run, runLegacy } =
    prepare(service, "uninstall", args);
  if (!servicePath) return result;
  if (result.dryRun) {
    result.message = `${service.title} would be disabled and removed`;
    return result;
  }

  // The files of another home go; the service of this account keeps running.
  if (foreignHome) {
    result.commands = [];
    result.skippedReason = foreignHome;
  } else {
    run();
    if (platform === "darwin") runLegacy("unload");
  }
  result.removedFile = existsSync(servicePath);
  rmSync(servicePath, { force: true });
  rmSync(companionUnit(servicePath), { force: true });
  result.message = foreignHome
    ? `${service.title} file removed, nothing disabled: ${foreignHome}`
    : result.commandError
      ? `${service.title} file removed but disable failed`
      : `${service.title} disabled and removed`;
  return result;
}
