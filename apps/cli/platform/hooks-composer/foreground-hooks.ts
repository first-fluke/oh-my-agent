import { supportsHookFront } from "../../utils/hook-protocol.js";

// Keep whole handler chains. Skill always needs Node, and the host cannot
// distinguish compiled-file edits (usually a miss) from other edits. Only
// split known unions, never an arbitrary regular expression from a variant.
const ROUTES = [
  {
    vendor: "claude",
    event: "PreToolUse",
    front: "Bash|Grep|Glob|PowerShell",
    node: "Edit|Write|NotebookEdit|MultiEdit",
  },
  {
    vendor: "claude",
    event: "PostToolUse",
    front: "Read",
    node: "Skill|Edit|Write|MultiEdit",
  },
  {
    vendor: "codex",
    event: "PreToolUse",
    front: "Bash",
    node: "apply_patch|Edit|Write",
  },
];

export function foregroundGroups(
  vendor: string,
  event: string,
  matcher?: string,
) {
  const route = ROUTES.find((r) => r.vendor === vendor && r.event === event);
  if (route && matcher && supportsHookFront()) {
    const tools = matcher.split("|").sort();
    if (
      tools.join("|") ===
      [route.front, route.node].join("|").split("|").sort().join("|")
    )
      return [
        { matcher: route.front, front: true },
        { matcher: route.node, front: false },
      ];
  }
  return [{ matcher, front: false }];
}

// No process substitutions or external commands in Git Bash. npm and Bun on
// Unix link the bin entry directly. Check the link's identity
// before bypassing it. The marker is data, never an executable path.
const patterns = ROUTES.map(
  ({ vendor, event, front }) => `'${vendor} ${event} ${front}'`,
).join("|");

export const shellFront = `  __oma_try_hook() {
    [ "$#" = 6 ] && [ "$1" = --vendor ] && [ "$3" = --event ] && [ "$5" = --matcher ] || return 1
    case "$2 $4 $6" in
      ${patterns}) ;;
      *) return 1 ;;
    esac
    [ -z "\${OMA_BIN:-}\${OMA_CODE_BIN:-}" ] || return 1
    __oma_runtime="$__oma_node"
    if [ -z "$__oma_runtime" ]; then
      [ -L "$__oma_bin" ] && [ -x "$__oma_bin" ] || return 1
      for __oma_cli in \\
        "$__oma_dir/../lib/node_modules/oh-my-agent/bin/cli.js" \\
        "$__oma_dir/../install/global/node_modules/oh-my-agent/bin/cli.js" \\
        "$__oma_dir/../oh-my-agent/bin/cli.js"; do
        [ "$__oma_bin" -ef "$__oma_cli" ] && break
      done
      [ "$__oma_bin" -ef "$__oma_cli" ] || return 1
      __oma_runtime=node
    fi
    __oma_user="$HOME"
    [ "\${OS:-}" != Windows_NT ] || __oma_user="\${USERPROFILE:-$HOME}"
    __oma_home=\${OMA_HOME:-$__oma_user/.oma}
    case "$__oma_home" in /*|[A-Za-z]:[/\\\\]*) ;; *) return 1 ;; esac
    __oma_versions="$__oma_home/tools/oma-code"
    [ -f "$__oma_versions/hook-v2" ] && IFS= read -r __oma_v < "$__oma_versions/hook-v2" || return 1
    case "$__oma_v" in
      0.3.*) case "\${__oma_v#0.3.}" in ''|*[!0-9]*|0*|[1-5]) return 1 ;; esac ;;
      *) return 1 ;;
    esac
    __oma_code="$__oma_versions/$__oma_v/oma-code"
    [ "\${OS:-}" != Windows_NT ] || __oma_code="$__oma_code.exe"
    [ -x "$__oma_code" ] || return 1
    # Check the CLI selected by PATH, which can differ from the installing CLI.
    __oma_pkg="\${__oma_cli%/bin/cli.js}/package.json"
    [ -f "$__oma_pkg" ] || return 1
    __oma_fields=0
    __oma_lines=0
    while read -r __oma_line; do
      __oma_lines=$((__oma_lines + 1))
      [ "$__oma_lines" -le 32 ] || break
      case "$__oma_line" in
        '"name": "oh-my-agent",'*) __oma_fields=$((__oma_fields | 1)) ;;
        '"omaHookProtocol": 2,'*) __oma_fields=$((__oma_fields | 2)) ;;
        '"omaHookCodeVersion": "'"$__oma_v"'",'*) __oma_fields=$((__oma_fields | 4)) ;;
      esac
      [ "$__oma_fields" = 7 ] && break
    done < "$__oma_pkg"
    [ "$__oma_fields" = 7 ] || return 1
    if [ "$__oma_runtime" = node ]; then
      [ "\${BASH_VERSINFO:-0}" -ge 4 ] && hash node && eval '__oma_runtime="\${BASH_CMDS[node]:-}"'
      [ "$__oma_runtime" != node ] || __oma_runtime="$(command -v node)"
    fi
    [ -x "$__oma_runtime" ] || return 1
    "$__oma_code" hook "$__oma_runtime" "$__oma_cli" hook run "$@"
    # Only launch errors and exit 2 leave stdin untouched. Never replay a miss.
    case $? in 2|126|127) return 1 ;; *) return 0 ;; esac
  }
  __oma_try_hook "$@" && exit
`;
