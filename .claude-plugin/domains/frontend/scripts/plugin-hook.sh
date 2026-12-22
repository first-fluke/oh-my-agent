#!/usr/bin/env sh
# Marketplace hooks use the installed CLI after project bootstrap completes.
#
# OMA_PLUGIN_VENDOR selects the host whose project registration this plugin
# copy must defer to and whose payload contract `oma hook` should parse:
#   claude  (default) — Claude Code marketplace entry (.claude/settings.json)
#   copilot           — Agent Plugins package, com.github.copilot/ namespace
#                       (.github/hooks/oma.json)
set -eu

case "${1:-}" in
  UserPromptSubmit|PreToolUse|Stop) ;;
  *) exit 0 ;;
esac

VENDOR="${OMA_PLUGIN_VENDOR:-claude}"
case "${VENDOR}" in
  claude)
    PROJECT_SETTINGS=".claude/settings.json"
    ;;
  copilot)
    PROJECT_SETTINGS=".github/hooks/oma.json"
    ;;
  *) exit 0 ;;
esac

PROJECT_DIR="${CLAUDE_PROJECT_DIR:-$PWD}"
[ -f "${PROJECT_DIR}/.agents/oma-config.yaml" ] || exit 0
cd "${PROJECT_DIR}" || exit 0

export PATH="${PATH}:${HOME}/.bun/bin:${HOME}/.local/bin"

# The project registration owns the hooks after bootstrap and session restart.
# Leaving both registrations active can run a long Stop gate twice.
if grep -q "oma-hook.sh" "${PROJECT_SETTINGS}" 2>/dev/null; then
  exit 0
fi

if ! command -v oma >/dev/null 2>&1; then
  exit 0
fi

if [ -n "${2:-}" ]; then
  oma hook --vendor "${VENDOR}" --event "$1" --matcher "$2" || true
else
  oma hook --vendor "${VENDOR}" --event "$1" || true
fi
