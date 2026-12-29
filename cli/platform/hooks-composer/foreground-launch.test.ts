import { spawnSync } from "node:child_process";
import { describe, expect, it } from "vitest";
import { shellFront } from "./foreground-hooks.js";
import { windowsFront } from "./windows-front.js";

// Exercise the generated launch branches with shell functions in place of
// both executables. No files, installed hosts or real hook programs.
it.each([0, 1, 2, 126, 127])(
  "sh handles front exit %i without replaying stdin",
  (status) => {
    const launch = shellFront.slice(
      shellFront.indexOf('    "$__oma_code" hook'),
    );
    const script = `
    front() { return ${status}; }
    __oma_code=front
    __oma_try_hook() {
      ${launch}
    IFS= read -r payload
    echo "node $payload"
  `;
    const result = spawnSync("bash", ["--noprofile", "--norc", "-c", script], {
      input: "payload\n",
      encoding: "utf8",
      timeout: 3000,
    });
    expect(result.status, result.stderr).toBe(0);
    expect(result.stdout.trim()).toBe(
      [2, 126, 127].includes(status) ? "node payload" : "",
    );
  },
);

describe.skipIf(process.platform !== "win32")("Codex", () => {
  it.each([0, 1, 2, "missing"])(
    "PowerShell handles front exit %s once",
    (status) => {
      const command = windowsFront("throw 'unexpected wrapper invocation'");
      const launch = command
        .slice(command.lastIndexOf("    try {"))
        .replace(
          '"$tools/$v/oma-code.exe"',
          status === "missing"
            ? "'Z:\\oma-absent\\oma-code.exe'"
            : "'Test-Front'",
        );
      const script = `
    function Test-Front { $global:LASTEXITCODE=${status === "missing" ? 0 : status} }
    function Test-Node { 'node ' + [Console]::ReadLine() }
    & {
      $ErrorActionPreference='Stop'
      $node='Test-Node'
      ${launch}
  `;
      const result = spawnSync(
        "powershell.exe",
        ["-NoProfile", "-NonInteractive", "-Command", script],
        { input: "payload\n", encoding: "utf8", timeout: 5000 },
      );
      expect(result.status, result.stderr).toBe(0);
      expect(result.stdout.trim()).toBe(
        status === 2 || status === "missing" ? "node payload" : "",
      );
    },
  );
});
