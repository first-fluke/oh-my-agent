import { spawnSync } from "node:child_process";
import { isVersionAtLeast, parseSemver } from "../../utils/claude-version.js";
import { mergeBase, readJsonForMerge } from "../../utils/merge-read.js";
import { isRecord } from "../../utils/type-guards.js";
import { prepareCommand } from "../../utils/windows-cmd.js";
import { buildCodexWindowsHookCmd, buildOmaHookCmd } from "./hook-command.js";
import { isOmaManagedHookGroup } from "./settings-merge.js";
import type { HookVariant } from "./variant-types.js";

const SHELLS = { claude: "Bash|PowerShell", codex: "Bash" };
type Host = keyof typeof SHELLS;

// One full wait, one full check and the handler chain's startup margin.
const SHELL_TIMEOUT = 50;

/** Claude ignores unknown flags. Codex 0.147 skips async handlers entirely.
 * Apps and IDEs can supply Codex without putting it on PATH. */
export function supportsBackgroundHooks(host: Host, version: string | null) {
  return (
    host === "claude" ||
    !version ||
    !parseSemver(version) ||
    isVersionAtLeast(version, "0.148.0")
  );
}

function codexVersion() {
  try {
    const { command, args, windowsVerbatimArguments } = prepareCommand(
      "codex",
      ["--version"],
    );
    const { status, stdout } = spawnSync(command, args, {
      windowsVerbatimArguments,
      windowsHide: true,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
      timeout: 3000,
    });
    if (status === 0) return stdout;
  } catch {
    // Unavailable in CI or on a teammate's machine.
  }
  return null;
}

export function backgroundHost(vendor: string): Host | undefined {
  if (vendor !== "claude" && vendor !== "codex") return;
  const version = vendor === "codex" ? codexVersion() : null;
  if (supportsBackgroundHooks(vendor, version)) return vendor;
}

/** The same-release upgrade check uses the composer's host decision. */
export function needsBackgroundRefresh(vendor: Host, file: string) {
  const hooks = mergeBase(readJsonForMerge(file))?.hooks;
  const groups =
    isRecord(hooks) && Array.isArray(hooks.PostToolUse)
      ? hooks.PostToolUse.filter(isOmaManagedHookGroup)
      : [];
  if (!groups.length) return false;
  const shell = groups
    .flatMap((group) => (Array.isArray(group.hooks) ? group.hooks : []))
    .find(
      (hook: unknown) =>
        isRecord(hook) && hook.name === "oma-hook-PostToolUse-shell",
    );
  return backgroundHost(vendor) ? shell?.timeout !== SHELL_TIMEOUT : !!shell;
}

/** Keep the existing guard, edit, primer and Stop chains in the foreground. */
export function foregroundMatcher(
  host: Host | undefined,
  event: string,
  matcher?: string,
) {
  if (
    !host ||
    !matcher ||
    !["PostToolUse", "PostToolUseFailure"].includes(event)
  )
    return matcher;
  const shells = SHELLS[host].split("|");
  return matcher
    .split("|")
    .filter((tool) => !shells.includes(tool))
    .join("|");
}

/** SessionStart warms the index independently of Claude's synchronous primer. */
export function shellHookGroups(variant: HookVariant, host: Host) {
  function group(event: string, matcher?: string) {
    const end = event === "SessionEnd";
    const wake = host === "claude" && !!matcher;
    const tail = end ? "" : " --background";
    const command = buildOmaHookCmd(variant, event, matcher) + tail;
    return {
      ...(matcher && { matcher }),
      hooks: [
        {
          name: `oma-hook-${event}-shell`,
          type: "command",
          // The shared wrapper deliberately swallows nonzero exits. Only a
          // diagnostic on stdout should wake Claude, never a failed CLI start.
          // The wrapper comes first: on Windows Claude puts `bash ` in front
          // of a command that starts a .sh file.
          command: wake
            ? `${command} | { IFS= read -r oma_line; case "$oma_line" in '[OMA diagnostic feedback]'*) { printf '%s\\n' "$oma_line"; cat; } >&2; exit 2;; esac; }`
            : command,
          ...(host === "codex" && {
            commandWindows:
              buildCodexWindowsHookCmd(variant.hookDir, event, matcher) + tail,
          }),
          timeout: end ? 3 : matcher ? SHELL_TIMEOUT : 30,
          ...(!end && (wake ? { asyncRewake: true } : { async: true })),
        },
      ],
    };
  }
  return {
    SessionStart: group("SessionStart"),
    SessionEnd: group("SessionEnd"),
    PostToolUse: group("PostToolUse", SHELLS[host]),
    ...(host === "claude" && {
      PostToolUseFailure: group("PostToolUseFailure", SHELLS[host]),
    }),
  };
}
