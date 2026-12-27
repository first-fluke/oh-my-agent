import { createHash } from "node:crypto";
import {
  lstatSync,
  readFileSync,
  rmdirSync,
  statSync,
  unlinkSync,
} from "node:fs";
import { join } from "node:path";
import { OMA_CODE_VERSION } from "../../../.agents/hooks/core/oma-code.js";
import { hasHookCommand } from "../../utils/oma-code-hook.js";
import { atomicWriteFileSync } from "../../utils/safe-write.js";
import { OMA_HOOK_WRAPPER_FILENAME } from "./hook-command.js";

/**
 * Well-known install locations, searched (in order) only when `oma` is not on
 * the hook environment's PATH.
 *
 * GUI-launched agents inherit a minimal PATH — no shell rc runs — so a
 * perfectly working `oma` is routinely invisible to `command -v` inside a hook.
 * That is the one problem an install-time path solved, and this list solves it
 * without writing anything machine-specific into the wrapper.
 *
 * Emitted verbatim into the script, so every entry must be a literal we control
 * (`$HOME` expands in the wrapper's shell, not here).
 */
const OMA_BIN_CANDIDATES = [
  '"$HOME/.bun/bin/oma"',
  '"$HOME/.local/bin/oma"',
  '"$HOME/.local/share/mise/shims/oma"',
  // mise-managed node without shims on PATH: the version dir is not stable, so
  // glob it. An unmatched glob stays literal and simply fails the -x test.
  '"$HOME"/.local/share/mise/installs/node/*/bin/oma',
  '"$HOME/.volta/bin/oma"',
  '"$HOME/.npm-global/bin/oma"',
  // Windows (Git Bash): npm's global prefix and mise's shims under %APPDATA% /
  // %LOCALAPPDATA%. MSYS resolves `oma` to `oma.exe` for the -x test.
  '"$HOME/AppData/Roaming/npm/oma"',
  '"$HOME/AppData/Local/mise/shims/oma"',
  '"/opt/homebrew/bin/oma"',
  '"/usr/local/bin/oma"',
];

/** Native pre-tool event names across the hook variants (case-insensitive). */
const PRE_TOOL_EVENTS = ["pretooluse", "beforetoolcall"];

/**
 * A shell-tool payload whose command reaches `git merge`, `git push`,
 * `gh pr merge`, or a `gh api …merge` endpoint — the commands scm-guard checks
 * against declared merge invariants. Matches inside the JSON string value of
 * `command` / `CommandLine` (escaped quotes included). POSIX ERE without `\b`
 * so BSD grep (macOS) and GNU grep agree.
 */
const JSON_STR = String.raw`([^"\\]|\\.)*`;
const MERGE_COMMAND_ERE =
  `"(command|CommandLine)"[[:space:]]*:[[:space:]]*"` +
  JSON_STR +
  String.raw`(git([[:space:]]+[^[:space:]"\\]+)*[[:space:]]+(merge|push)|gh[[:space:]]+pr[[:space:]]+merge|gh[[:space:]]+api[[:space:]]` +
  JSON_STR +
  "merge)";

/** A non-empty `merge_invariants:` key (block list, or a non-empty flow list). */
const MERGE_INVARIANTS_ERE = String.raw`^[[:space:]]+merge_invariants:[[:space:]]*($|#|\[[[:space:]]*[^][:space:]])`;

/** Reason printed when a declared merge invariant cannot run without oma. */
export const MISSING_OMA_MERGE_INVARIANT_REASON =
  "[oma hook] Blocked: this project declares scm.merge_invariants in " +
  ".agents/oma-config.yaml, but the oma CLI was not found, so the merge " +
  "invariant cannot run. Install oh-my-agent (npm install -g oh-my-agent) " +
  "or set OMA_BIN to the oma executable, then retry.";

/** Only the recognized npm shim gives us Node and the CLI as separate
 * arguments. Never try an unversioned executable from PATH or an override.
 * The marker contains one version number, never a command or a path.
 */
const HOOK_FRONT = `    __oma_try_hook() {
      case "$2 $4" in
        'claude PreToolUse'|'claude PostToolUse'|'codex PreToolUse'|'codex PostToolUse') ;;
        *) return ;;
      esac
      [ "$1" = --vendor ] && [ "$3" = --event ] && [ -z "\${OMA_CODE_BIN:-}" ] || return
      __oma_home=\${OMA_HOME:-\${USERPROFILE:-$HOME}/.oma}
      case "$__oma_home" in
        /*|[A-Za-z]:[/\\\\]*) ;;
        *) return ;;
      esac
      __oma_versions="$__oma_home/tools/oma-code"
      [ -f "$__oma_versions/hook-v1" ] || return
      IFS= read -r __oma_version < "$__oma_versions/hook-v1" || return
      case "$__oma_version" in
        0.3.*) case "\${__oma_version#0.3.}" in ''|*[!0-9]*|0*|[1-3]) return ;; esac ;;
        *) return ;;
      esac
      __oma_code="$__oma_versions/$__oma_version/oma-code"
      [ -x "$__oma_code" ] || return
      __oma_runtime="$__oma_node"
      if [ "$__oma_runtime" = node ]; then
        [ "\${BASH_VERSINFO:-0}" -ge 4 ] && hash node && eval '__oma_runtime="\${BASH_CMDS[node]:-}"'
        [ "$__oma_runtime" != node ] || __oma_runtime="$(command -v node)"
      fi
      [ -n "$__oma_runtime" ] || return
      "$__oma_code" hook "$__oma_runtime" "$__oma_cli" hook run "$@" && exit 0
      # Only an unsupported command or a failed start leaves stdin intact.
      case $? in 2|126|127) return ;; *) exit 0 ;; esac
    }
    [ "$#" -ge 4 ] && __oma_try_hook "$@"
`;

/**
 * Generate the oma-hook wrapper shell script for a given vendor.
 *
 * oma resolution, entirely at runtime — the script is byte-identical on every
 * machine, so projects can commit their vendor hook dir without carrying one
 * developer's install path (and without the file churning as teammates with
 * different install methods each re-link):
 *
 *   1. `$OMA_BIN` — explicit override for an install in an exotic location.
 *   2. `command -v oma` — the hook environment's PATH.
 *   3. The well-known install locations above (GUI agents get a minimal PATH).
 *   4. If nothing resolves — `exit 0` (fail-open, never block the agent),
 *      except for one fail-closed case: a pre-tool shell command that merges
 *      or pushes in a project whose oma-config declares
 *      `scm.merge_invariants`. That gate is fail-closed inside oma, so a
 *      missing oma must not silently waive it; the wrapper denies the command
 *      (exit 2 + stderr, plus the Claude-dialect deny JSON) with the fix.
 *
 * When a project and a global install both register an event, the global one
 * yields: its wrapper sets `OMA_HOOK_GLOBAL`, see `shouldYieldToProject`.
 *
 * An agent waits for it at every tool call, and on Windows each process takes
 * 10 to 20 ms before it does anything. So it is plain `sh`, which needs no `env`
 * in its first line. An installed oma-code can handle quiet tool events
 * itself and starts Node with the original bytes for everything else.
 *
 * On Windows npm's `oma` is a shell script that runs `dirname`, `sed`,
 * `uname` and `cygpath` before Node. When `$__oma_bin` is actually that npm
 * `oma` shell shim and `node_modules/oh-my-agent/bin/cli.js` lies beside it,
 * the wrapper starts Node with that file itself: `node.exe` beside `oma` when
 * there is one, else `node` from the PATH, and `oma` as before when there is
 * no Node at all. The folder is what precedes the last `/` or backslash,
 * handling Windows and mixed-separator paths.
 *
 * Passes `"$@"` verbatim so `--vendor`, `--event`, `--matcher` args that
 * the settings entry emits reach `oma hook run` unchanged (no shell injection).
 */
export function generateOmaHookWrapper(
  omaHome?: string,
  codeVersion = OMA_CODE_VERSION,
): string {
  // A multi-statement script that exits 0 except for the declared-invariant
  // deny — a non-zero hook exit (e.g. a stale oma without the `hook` command)
  // can disrupt the vendor agent.
  const denyJson = JSON.stringify({
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: "deny",
      permissionDecisionReason: MISSING_OMA_MERGE_INVARIANT_REASON,
    },
  });
  return `#!/bin/sh
${omaHome ? `export OMA_HOME='${omaHome.replaceAll("'", "'\"'\"'")}'\nexport OMA_HOOK_GLOBAL=1\n` : ""}\
__oma_bin=""
if [ -n "\${OMA_BIN:-}" ] && [ -x "\${OMA_BIN}" ]; then
  __oma_bin="\${OMA_BIN}"
elif command -v oma >/dev/null 2>&1; then
  # On Windows each "$( )" starts one more process. Bash 4 can do without.
  [ "\${BASH_VERSINFO:-0}" -ge 4 ] && hash oma && eval '__oma_bin="\${BASH_CMDS[oma]:-}"'
  [ -n "$__oma_bin" ] || __oma_bin="$(command -v oma)"
else
  # PATH is minimal under GUI-launched agents; check the usual install dirs.
  for __oma_candidate in ${OMA_BIN_CANDIDATES.join(" ")}; do
    if [ -x "$__oma_candidate" ]; then
      __oma_bin="$__oma_candidate"
      break
    fi
  done
fi
if [ -n "$__oma_bin" ]; then
  # npm on Windows writes oma as a shell script that starts more processes
  # before Node. Start Node with the file itself only when $__oma_bin is that
  # oma npm shim and cli.js lies beside it. OMA_BIN may hold a Windows or mixed
  # path, so split on the last '/' or backslash.
  __oma_dir=""
  __oma_base=""
  __oma_cli=""
  case "$__oma_bin" in
    *[/\\\\]*)
      __oma_dir=\${__oma_bin%[/\\\\]*}
      __oma_base=\${__oma_bin##*[/\\\\]}
      ;;
  esac
  __oma_node=""
  case "$__oma_base" in
    oma|oh-my-agent)
      if [ -f "$__oma_bin" ] && [ ! -L "$__oma_bin" ]; then
        __oma_cli="$__oma_dir/node_modules/oh-my-agent/bin/cli.js"
        if [ -f "$__oma_cli" ]; then
          __oma_shim_basedir=0
          __oma_shim_target=0
          __oma_lines=0
          while IFS= read -r __oma_line; do
            __oma_lines=$((__oma_lines + 1))
            [ "$__oma_lines" -gt 32 ] && break
            case "$__oma_lines $__oma_line" in
              '1 #!/bin/sh'*) ;;
              '1 '*)
                break
                ;;
              *' basedir=$(dirname '*)
                __oma_shim_basedir=1
                ;;
              *' "$basedir/node_modules/oh-my-agent/bin/cli.js"'*)
                __oma_shim_target=1
                ;;
            esac
          done < "$__oma_bin"
          if [ "$__oma_shim_basedir" = 1 ] && [ "$__oma_shim_target" = 1 ]; then
            if [ -x "$__oma_dir/node.exe" ]; then
              __oma_node="$__oma_dir/node.exe"
            elif command -v node >/dev/null 2>&1; then
              __oma_node="node"
            fi
          fi
        fi
      fi
      ;;
  esac
  # Run oma hook; swallow a non-zero exit so the wrapper is always fail-open.
  if [ -n "$__oma_node" ]; then
${hasHookCommand(codeVersion) ? HOOK_FRONT : ""}    "$__oma_node" "$__oma_cli" hook run "$@" || true
  else
    "$__oma_bin" hook run "$@" || true
  fi
else
  # No oma: every handler is skipped (fail-open), except that a declared
  # scm.merge_invariants gate must not vanish with it. Deny a merge/push shell
  # command in such a project; anything else still passes.
  __oma_event=""
  __oma_prev=""
  for __oma_arg in "$@"; do
    [ "$__oma_prev" = "--event" ] && __oma_event="$__oma_arg"
    __oma_prev="$__oma_arg"
  done
  case "$(printf '%s' "$__oma_event" | tr '[:upper:]' '[:lower:]')" in
    ${PRE_TOOL_EVENTS.join("|")})
      __oma_config=""
      for __oma_dir in "\${CLAUDE_PROJECT_DIR:-}" "$(git rev-parse --show-toplevel 2>/dev/null)" "$PWD"; do
        if [ -n "$__oma_dir" ] && [ -f "$__oma_dir/.agents/oma-config.yaml" ]; then
          __oma_config="$__oma_dir/.agents/oma-config.yaml"
          break
        fi
      done
      if [ -n "$__oma_config" ] &&
        grep -Eq '${MERGE_INVARIANTS_ERE}' "$__oma_config" &&
        cat | grep -Eq '${MERGE_COMMAND_ERE}'; then
        printf '%s\\n' '${denyJson}'
        printf '%s\\n' '${MISSING_OMA_MERGE_INVARIANT_REASON}' >&2
        exit 2
      fi
      ;;
  esac
fi
exit 0
`;
}

/**
 * Canonical SHA-256 digests of every unmodified `oma-hook.sh` wrapper body
 * shipped by earlier releases (after normalizing CRLF to LF and stripping the
 * optional `export OMA_HOME='...'` and `export OMA_HOOK_GLOBAL=1` lines).
 *
 * Used alongside the current `generateOmaHookWrapper()` digest so cleanup on
 * `oma update`, `oma link`, and `oma uninstall` deletes ONLY unmodified
 * OMA-generated copies and never removes user-modified scripts.
 */
const HISTORICAL_OMA_WRAPPER_HASHES: ReadonlySet<string> = new Set([
  // 2f9e0e48d - sh wrapper before the oma-code hook command
  "63f6c53c79f5a03f1d681c2c592dbc05f4a606c0df1a2930a09cfe226d56b2c2",
  // 47df82bf7 — Windows npm shim shortcut v2, the last one for bash
  "c92bb865a1ebd8c5e9f37ad41586d869b2d00a8798b0762e4d86bff2af4257ec",
  // 8c0596fde — Windows npm shim shortcut v1
  "abd63a13e896d5bd2aa5f739fed707145dd53a3ffd0091361b67e8d92c2c5903",
  // 6a98ca651 — OMA_HOOK_GLOBAL without Windows npm shim shortcut
  "93e6164ba919d6bbc4d65c890be5960cf86c2937e1546569641e801c580616a5",
  // 42d3d86f0 — fail-closed scm.merge_invariants
  "df011c253dd70fa9b3da73dd76ccf43908eac8bcdff8792f4e76467b254fda9b",
  // b3607ffbb / f0d5ed33b — OMA_HOOK_WRAPPER dedup
  "4ab4fd72e42946b65dddc7e8e6d0ed0f63cfbcf7ccb8d7b299d7e20722f592cd",
  // 23a2b1518 / 43b3fc71c — HOOK_DEDUP_PREAMBLE + hook run
  "b91a77fbfcae010bd525f13c68e7de4587788793e7a6fd963f07146fc6688423",
  // 23a2b1518 (qwen) — Qwen-specific dedup comment + hook run
  "35f02fafca532437c3caa6f9f386cb31c236cc22e2b2dea828e70a3287d4bd7a",
  // b2340eedd (qwen) — Qwen-specific dedup comment + hook run (earlier)
  "d2609c30d65d4f8d6df65dd8c611142ec4adf7be8255f9328b6da12fff364f6a",
  // 10754d483 — HOOK_DEDUP_PREAMBLE + legacy `oma hook "$@"`
  "334aa5a971d320125536db817adb57fddc94b3aedfd3b04371a4d61c8764c09c",
]);

function normalizeWrapperBody(text: string): string {
  return text
    .replace(/\r\n/g, "\n")
    .replace(
      /^(#!.*\n)(?:export OMA_HOME='(?:[^']|'"'"')*'\n)?(?:export OMA_HOOK_GLOBAL=1\n)?/,
      "$1",
    );
}

function wrapperBodyHash(text: string): string {
  return createHash("sha256").update(normalizeWrapperBody(text)).digest("hex");
}

let currentWrapperHash: string | undefined;
function knownOmaWrapperHashes(): ReadonlySet<string> {
  if (!currentWrapperHash) {
    currentWrapperHash = wrapperBodyHash(generateOmaHookWrapper());
  }
  return new Set([currentWrapperHash, ...HISTORICAL_OMA_WRAPPER_HASHES]);
}

/** True when `path` is an unmodified file `generateOmaHookWrapper` wrote, in any version. */
export function isOmaWrapperScript(path: string): boolean {
  try {
    if (!lstatSync(path).isFile()) return false;
    const text = readFileSync(path, "utf-8");
    return knownOmaWrapperHashes().has(wrapperBodyHash(text));
  } catch {
    return false;
  }
}

/** Directory holding the single shared hook wrapper under `OMA_HOME`. */
export function globalHookDir(omaHomeRoot: string): string {
  return join(omaHomeRoot, "hooks");
}

/** Path of the single shared `oma-hook.sh` wrapper under `OMA_HOME`. */
export function globalHookWrapperPath(omaHomeRoot: string): string {
  return join(globalHookDir(omaHomeRoot), OMA_HOOK_WRAPPER_FILENAME);
}

function isUpToDateWrapper(path: string, expected: string): boolean {
  try {
    if (!lstatSync(path).isFile()) return false;
    if (process.platform !== "win32" && (statSync(path).mode & 0o111) === 0)
      return false;
    return readFileSync(path, "utf8") === expected;
  } catch {
    return false;
  }
}

/**
 * Write (or refresh when changed) the single global `oma-hook.sh` wrapper in
 * `<omaHome>/hooks/oma-hook.sh`. Returns the wrapper path.
 */
export function ensureGlobalHookWrapper(omaHomeRoot: string): string {
  const wrapperPath = globalHookWrapperPath(omaHomeRoot);
  const wrapper = generateOmaHookWrapper(omaHomeRoot);
  if (!isUpToDateWrapper(wrapperPath, wrapper)) {
    atomicWriteFileSync(wrapperPath, wrapper, { mode: 0o755 });
  }
  return wrapperPath;
}

/**
 * Remove an old duplicate OMA-managed `oma-hook.sh` inside a vendor folder.
 *
 * Verifies the script is an unmodified OMA wrapper (regular file + SHA-256
 * match) before deleting so user-modified scripts and symlinks are never
 * removed. Prunes `hooksDir` when empty unless `pruneEmptyDir` is false.
 */
export function removeOldVendorWrapper(
  hooksDir: string,
  options: { pruneEmptyDir?: boolean } = {},
): boolean {
  const wrapper = join(hooksDir, OMA_HOOK_WRAPPER_FILENAME);
  if (!isOmaWrapperScript(wrapper)) return false;
  try {
    unlinkSync(wrapper);
  } catch {
    return false;
  }
  if (options.pruneEmptyDir !== false) {
    try {
      rmdirSync(hooksDir);
    } catch {
      // Directory still holds other files (e.g. oma.json, oma-hooks.json, or user scripts).
    }
  }
  return true;
}
