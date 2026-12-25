import { lstatSync, readFileSync } from "node:fs";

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
export function generateOmaHookWrapper(omaHome?: string): string {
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
  return `#!/usr/bin/env bash
${omaHome ? `export OMA_HOME='${omaHome.replaceAll("'", "'\"'\"'")}'\nexport OMA_HOOK_GLOBAL=1\n` : ""}\
__oma_bin=""
if [ -n "\${OMA_BIN:-}" ] && [ -x "\${OMA_BIN}" ]; then
  __oma_bin="\${OMA_BIN}"
elif command -v oma >/dev/null 2>&1; then
  __oma_bin="$(command -v oma)"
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
          __oma_head=""
          IFS= read -r -n 11 __oma_head < "$__oma_bin" 2>/dev/null || __oma_head=""
          if [ "\${__oma_head%$'\\r'}" = "#!/bin/sh" ]; then
            __oma_shim_basedir=0
            __oma_shim_target=0
            __oma_lines=0
            while IFS= read -r __oma_line; do
              __oma_lines=$((__oma_lines + 1))
              [ "$__oma_lines" -gt 32 ] && break
              case "$__oma_line" in
                'basedir=$(dirname '*)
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
      fi
      ;;
  esac
  # Run oma hook; swallow a non-zero exit so the wrapper is always fail-open.
  if [ -n "$__oma_node" ]; then
    "$__oma_node" "$__oma_cli" hook run "$@" || true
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

/** True when `path` is a file `generateOmaHookWrapper` wrote, in any version. */
export function isOmaWrapperScript(path: string): boolean {
  try {
    if (!lstatSync(path).isFile()) return false;
    const text = readFileSync(path, "utf-8");
    return ["__oma_bin", "hook run"].every((marker) => text.includes(marker));
  } catch {
    return false;
  }
}
