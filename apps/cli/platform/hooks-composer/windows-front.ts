import { quotePowerShell } from "./hook-command.js";

// Codex already starts PowerShell. Resolve the same npm installation here
// without paying for a second shell. An unknown layout or explicit override
// goes to the original wrapper, including its missing-CLI merge guard.
export function windowsFront(fallback: string, omaHome?: string) {
  const bind = omaHome
    ? `$env:OMA_HOME=${quotePowerShell(omaHome)}; $env:OMA_HOOK_GLOBAL='1'; `
    : "";
  const args =
    "hook run --vendor 'codex' --event 'PreToolUse' --matcher 'Bash'";
  return String.raw`${bind}& {
    if ($env:OMA_BIN -or $env:OMA_CODE_BIN) { return }
    try {
      $ErrorActionPreference='Stop'
      $PSNativeCommandUseErrorActionPreference=$false
      $find=$ExecutionContext.InvokeCommand
      $dir=[IO.Path]::GetDirectoryName($find.GetCommand('oma','Application,ExternalScript').Path)
      if (!$dir) { return }
      $pkg="$dir/node_modules/oh-my-agent"
      $cli="$pkg/bin/cli.js"
      if (![IO.File]::Exists($cli)) { return }
      $shim=[IO.File]::ReadAllText("$dir/oma")
      if (!$shim.StartsWith('#!/bin/sh') -or !$shim.Contains('basedir=$(dirname ') -or !$shim.Contains(' "$basedir/node_modules/oh-my-agent/bin/cli.js"')) { return }
      $node="$dir/node.exe"
      if (![IO.File]::Exists($node)) { $node=$find.GetCommand('node.exe','Application').Path }
      if (!$node) { return }
      $base=$env:OMA_HOME
      if (!$base) { $base="$env:USERPROFILE/.oma" }
      if ($base -notmatch '^[A-Za-z]:[\\/]') { return }
      $tools="$base/tools/oma-code"
      $v=[IO.File]::ReadAllText("$tools/hook-v2").TrimEnd()
      if ($v -notmatch '^0\.3\.(?:[6-9]|[1-9][0-9]+)$') { return }
      $meta=[IO.File]::ReadAllText("$pkg/package.json")
      if (!$meta.Contains('"name": "oh-my-agent",') -or !$meta.Contains('"omaHookProtocol": 2,') -or !$meta.Contains('"omaHookCodeVersion": "'+$v+'",')) { return }
    } catch { return }
    try {
      & "$tools/$v/oma-code.exe" hook $node $cli ${args}
      if ($LASTEXITCODE -ne 2) { exit 0 }
    } catch [System.Management.Automation.CommandNotFoundException], [System.Management.Automation.ApplicationFailedException] {
    } catch { exit 0 }
    & $node $cli ${args}
    exit 0
  }
  ${fallback}`;
}
