#!/usr/bin/env bash
# Runs `next-task` iterations in fresh headless Claude sessions.
# Stops when .autopilot/STOP exists, after MAX_ITER iterations,
# or after MAX_STALL iterations in a row that made no commit.
#
# Usage: [AGENT=claude|codex] scripts/autopilot.sh [MAX_ITER]
set -uo pipefail

cd "$(dirname "$0")/.."
MAX_ITER="${1:-20}"
MAX_STALL="${MAX_STALL:-2}"
AGENT="${AGENT:-claude}" # claude | codex
MODEL="${MODEL:-opus}"   # claude only
CODEX_PROFILE="${CODEX_PROFILE:-central}"
LOG_DIR=".autopilot/logs"
mkdir -p "$LOG_DIR"
rm -f .autopilot/STOP

stall=0
for ((i = 1; i <= MAX_ITER; i++)); do
  if [[ -f .autopilot/STOP ]]; then
    echo "stop: $(cat .autopilot/STOP)"
    break
  fi

  before=$(git rev-parse HEAD 2>/dev/null || echo none)
  log="$LOG_DIR/$(date +%Y%m%d-%H%M%S)-iter$i.log"
  echo "[$(date +%T)] iteration $i -> $log"

  case "$AGENT" in
    claude)
      claude -p "/next-task" \
        --model "$MODEL" \
        --permission-mode auto \
        --output-format stream-json --verbose \
        >"$log" 2>&1
      ;;
    codex)
      codex -p "$CODEX_PROFILE" exec --approve-for-me --json \
        "Read .agents/skills/next-task/SKILL.md and run exactly one iteration as it describes." \
        >"$log" 2>&1
      ;;
    *)
      echo "unknown AGENT=$AGENT" >&2
      exit 2
      ;;
  esac
  status=$?

  after=$(git rev-parse HEAD 2>/dev/null || echo none)
  last=$(git log -1 --format='%h %s' 2>/dev/null)
  echo "[$(date +%T)] exit=$status head=$last"

  if [[ "$before" == "$after" ]]; then
    stall=$((stall + 1))
    if ((stall >= MAX_STALL)); then
      echo "stop: $stall iterations without a commit; see $log"
      break
    fi
  else
    stall=0
  fi
done
