import { join } from "node:path";
import { stablePathList } from "../../utils/stable-node.js";
import { WINDOWS_NO_CONSOLE } from "../oma-invocation.js";
import { type OsService, osServicePath } from "../os-service.js";

/** The launchd plist, systemd user unit and Windows task of AgentMemory. */
export const AGENTMEMORY_SERVICE: OsService = {
  title: "AgentMemory service",
  label: "dev.oma.agentmemory",
  unit: "oma-agentmemory.service",
  task: "OMA AgentMemory",
  taskFile: [".agentmemory", "oma-agentmemory.task.xml"],
};

export function servicePathEnvironment(
  homeDir: string,
  runtimePath?: string,
  platform: NodeJS.Platform = process.platform,
): string {
  const defaults = [
    join(homeDir, ".bun", "bin"),
    join(homeDir, ".local", "bin"),
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "/usr/bin",
    "/bin",
    "/usr/sbin",
    "/sbin",
  ];
  if (runtimePath === undefined) return defaults.join(":");
  const separator = platform === "win32" ? ";" : ":";
  const fallback = platform === "win32" ? defaults.slice(0, 2) : defaults;
  return [
    ...new Set([
      ...stablePathList(runtimePath.split(separator).filter(Boolean)),
      ...fallback,
    ]),
  ].join(separator);
}

export function agentMemoryServicePath(
  homeDir: string,
  platform: NodeJS.Platform,
): string | undefined {
  return osServicePath(AGENTMEMORY_SERVICE, homeDir, platform);
}

function agentMemoryDataHome(homeDir: string): string {
  return join(homeDir, ".agentmemory");
}

function escapeXml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&apos;");
}

function quoteSystemd(value: string): string {
  return `"${value.replaceAll("\\", "\\\\").replaceAll('"', '\\"').replaceAll("%", "%%").replaceAll("\n", "\\n").replaceAll("\r", "\\r").replaceAll("\t", "\\t")}"`;
}

function quotePowerShell(value: string): string {
  return `'${value.replaceAll("'", "''")}'`;
}

// `agentmemory` starts its engine detached and ends. Only a failure is a reason
// to run it again, at most once a minute, and what is left in its process group
// has to stay. An older `agentmemory` that stays in the foreground is started
// again when it fails.
export const LAUNCHD_LIFECYCLE = `  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <dict>
    <key>SuccessfulExit</key>
    <false/>
  </dict>
  <key>AbandonProcessGroup</key>
  <true/>
  <key>ThrottleInterval</key>
  <integer>60</integer>
`;

// The unit stays active once `agentmemory` has ended, or systemd would end the
// engine with it. The type stays `simple`: an older `agentmemory` never ends,
// and `oneshot` would wait for that.
export const SYSTEMD_LIFECYCLE = `Restart=on-failure
RestartSec=60
RemainAfterExit=yes
`;

export function renderLaunchdService(args: {
  homeDir: string;
  port: number;
  executable?: string;
  runtimePath?: string;
}): string {
  // AgentMemory's iii-engine writes its store to a cwd-relative `./data/`, so
  // pin WorkingDirectory to the config home (launchd otherwise defaults to `/`).
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>${AGENTMEMORY_SERVICE.label}</string>
  <key>ProgramArguments</key>
  <array>
${args.executable ? `    <string>${escapeXml(args.executable)}</string>` : "    <string>/usr/bin/env</string>\n    <string>agentmemory</string>"}
  </array>
  <key>WorkingDirectory</key>
  <string>${agentMemoryDataHome(args.homeDir)}</string>
  <key>EnvironmentVariables</key>
  <dict>
    <key>PATH</key>
    <string>${escapeXml(servicePathEnvironment(args.homeDir, args.runtimePath, "darwin"))}</string>
    <key>III_REST_PORT</key>
    <string>${args.port}</string>
  </dict>
${LAUNCHD_LIFECYCLE}  <key>StandardOutPath</key>
  <string>/tmp/oma-agentmemory.out.log</string>
  <key>StandardErrorPath</key>
  <string>/tmp/oma-agentmemory.err.log</string>
</dict>
</plist>
`;
}

export function renderSystemdService(args: {
  homeDir: string;
  port: number;
  executable?: string;
  runtimePath?: string;
}): string {
  // WorkingDirectory pins AgentMemory's cwd-relative `./data/` store.
  return `[Unit]
Description=OMA AgentMemory daemon
After=network.target

[Service]
Type=simple
WorkingDirectory=${agentMemoryDataHome(args.homeDir)}
Environment=${args.runtimePath === undefined ? `PATH=${servicePathEnvironment(args.homeDir)}` : quoteSystemd(`PATH=${servicePathEnvironment(args.homeDir, args.runtimePath, "linux")}`)}
Environment=III_REST_PORT=${args.port}
ExecStart=${args.executable ? quoteSystemd(args.executable.replaceAll("$", "$$$$")) : "/usr/bin/env agentmemory"}
${SYSTEMD_LIFECYCLE}
[Install]
WantedBy=default.target
`;
}

// Windows Task Scheduler definition. Task Scheduler has no per-task env block,
// so III_REST_PORT is set inline via cmd; WorkingDirectory pins the cwd-relative
// ./data store to the AgentMemory home, and MultipleInstancesPolicy=IgnoreNew
// prevents the overlapping-engine race that produces 404s. schtasks rejects a
// RestartOnFailure Interval below PT1M ("incorrectly formatted or out of range").
// A LogonTrigger without <UserId> fires for any user's logon, which only an
// elevated shell may register ("Access is denied"); scoping it to the current
// user keeps registration possible from a standard shell.
export function windowsTaskUserId(
  env: NodeJS.ProcessEnv = process.env,
): string | undefined {
  const user = env.USERNAME?.trim();
  if (!user) return undefined;
  const domain = env.USERDOMAIN?.trim();
  return domain ? `${domain}\\${user}` : user;
}

export function renderWindowsTaskXml(args: {
  homeDir: string;
  port: number;
  executable?: string;
  runtimePath?: string;
  userId?: string;
}): string {
  const dataHome = agentMemoryDataHome(args.homeDir);
  const userIdLine = args.userId
    ? `\n      <UserId>${escapeXml(args.userId)}</UserId>`
    : "";
  // Encoded PowerShell keeps PATH values literal; cmd.exe expands %NAME% even
  // inside quotes. The default task retains its existing cmd invocation.
  const encodedCommand =
    args.runtimePath === undefined
      ? undefined
      : Buffer.from(
          [
            `$env:PATH = ${quotePowerShell(servicePathEnvironment(args.homeDir, args.runtimePath, "win32"))}`,
            `$env:III_REST_PORT = '${args.port}'`,
            `& ${quotePowerShell(args.executable ?? "agentmemory")}`,
            "exit $LASTEXITCODE",
          ].join("; "),
          "utf16le",
        ).toString("base64");
  const [conhost, ...options] = WINDOWS_NO_CONSOLE;
  const command = encodedCommand
    ? `powershell.exe -NoProfile -NonInteractive -EncodedCommand ${encodedCommand}`
    : `cmd /c set "III_REST_PORT=${args.port}" &amp;&amp; ${args.executable ? escapeXml(`"${args.executable}"`) : "agentmemory"}`;
  return `<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>OMA AgentMemory daemon</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>${userIdLine}
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">${userIdLine}
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure>
      <Interval>PT1M</Interval>
      <Count>3</Count>
    </RestartOnFailure>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>${conhost}</Command>
      <Arguments>${[...options, command].join(" ")}</Arguments>
      <WorkingDirectory>${dataHome}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
`;
}
