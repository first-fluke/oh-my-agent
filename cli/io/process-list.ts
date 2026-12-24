import { execFileSync } from "node:child_process";

/** `<pid> <command line>` of every process on this machine, one in a line. */
export function listProcesses(): string {
  if (process.platform === "win32")
    return execFileSync(
      "powershell.exe",
      [
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        'Get-CimInstance Win32_Process | ForEach-Object { "{0} {1}" -f $_.ProcessId, $_.CommandLine }',
      ],
      { encoding: "utf8", timeout: 5000 },
    );
  return execFileSync("ps", ["-ww", "-axo", "pid=,command="], {
    encoding: "utf8",
    timeout: 5000,
  });
}
