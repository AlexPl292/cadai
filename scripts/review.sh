#!/usr/bin/env bash
# Runs the independent reviewer in a fresh session of the chosen CLI.
# Usage: scripts/review.sh <task-id> <base-commit>   (task id TN = GitHub issue #N)
# AGENT=claude (default) | codex
set -euo pipefail

cd "$(dirname "$0")/.."
task="${1:?task id}"
base="${2:?base commit}"
prompt="Read docs/agents/reviewer.md and follow it. Task: $task. Base commit: $base. Do not edit files."

case "${AGENT:-claude}" in
  claude) claude -p "$prompt" --permission-mode auto ;;
  codex) codex -p "${CODEX_PROFILE:-central}" exec --approve-for-me "$prompt" ;;
  *) echo "unknown AGENT=$AGENT" >&2; exit 2 ;;
esac
