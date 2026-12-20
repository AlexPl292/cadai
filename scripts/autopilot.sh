#!/usr/bin/env bash
# Runs `next-task` iterations in fresh headless agent sessions.
# Each iteration tries AGENT first; on a usage limit it falls back to FALLBACK.
# If both are limited, it waits LIMIT_WAIT seconds (not counted as a stall).
# Stops when .autopilot/STOP exists, after MAX_ITER iterations,
# or after MAX_STALL iterations in a row that made no commit.
#
# Usage: [AGENT=claude|codex] [FALLBACK=codex|claude|none] scripts/autopilot.sh [MAX_ITER]
set -uo pipefail

cd "$(dirname "$0")/.."
MAX_ITER="${1:-20}"
MAX_STALL="${MAX_STALL:-2}"
AGENT="${AGENT:-claude}"
FALLBACK="${FALLBACK:-codex}"
LIMIT_WAIT="${LIMIT_WAIT:-1800}"
BENCH_EVERY="${BENCH_EVERY:-10}"   # run scripts/bench.sh every N iterations; 0 = never
BENCH_AGENT="${BENCH_AGENT:-codex}"  # benchmark sessions use Codex so Claude quota stays for development
BENCH_LIMIT="${BENCH_LIMIT:-24}"     # max agent sessions per benchmark run
MODEL="${MODEL:-opus}" # claude only
CODEX_PROFILE="${CODEX_PROFILE:-central}"
LOG_DIR=".autopilot/logs"
mkdir -p "$LOG_DIR"
rm -f .autopilot/STOP

run_agent() { # $1 = agent, $2 = log; returns 0 ok, 1 failed, 3 usage limit
  case "$1" in
    claude)
      claude -p "/next-task" --model "$MODEL" --permission-mode auto \
        --output-format stream-json --verbose >"$2" 2>&1
      ;;
    codex)
      codex -p "$CODEX_PROFILE" exec --approve-for-me --json \
        "Read .agents/skills/next-task/SKILL.md and run exactly one iteration as it describes." \
        >"$2" 2>&1
      ;;
    *) echo "unknown agent $1" >&2; exit 2 ;;
  esac
  local status=$?
  # Only the last lines: every claude log has rate_limit_event lines, and a task text can say "usage limit".
  if [[ $status -ne 0 ]] && tail -n 5 "$2" | grep -qE "usage_limit_reached|rate_limit_exceeded|You.ve hit your"; then
    return 3
  fi
  return $status
}

stall=0
i=0
while ((i < MAX_ITER)); do
  if [[ -f .autopilot/STOP ]]; then
    echo "stop: $(cat .autopilot/STOP)"
    break
  fi
  i=$((i + 1))

  before=$(git rev-parse HEAD 2>/dev/null || echo none)
  log="$LOG_DIR/$(date +%Y%m%d-%H%M%S)-iter$i"
  echo "[$(date +%T)] iteration $i ($AGENT) -> $log.$AGENT.log"
  run_agent "$AGENT" "$log.$AGENT.log"
  status=$?
  used="$AGENT"

  if [[ $status -eq 3 && "$FALLBACK" != "none" ]]; then
    echo "[$(date +%T)] $AGENT usage limit -> $FALLBACK"
    run_agent "$FALLBACK" "$log.$FALLBACK.log"
    status=$?
    used="$FALLBACK"
  fi

  if [[ $status -eq 3 ]]; then
    echo "[$(date +%T)] all agents limited, waiting ${LIMIT_WAIT}s"
    i=$((i - 1))
    sleep "$LIMIT_WAIT"
    continue
  fi

  after=$(git rev-parse HEAD 2>/dev/null || echo none)
  echo "[$(date +%T)] $used exit=$status head=$(git log -1 --format='%h %s')"
  # Publish master; a failed push is logged and retried after the next iteration.
  if [[ "${PUSH:-1}" == 1 ]] && git remote get-url origin >/dev/null 2>&1; then
    git push -q origin master >>"$LOG_DIR/push.log" 2>&1 || echo "[$(date +%T)] push failed, see $LOG_DIR/push.log"
  fi

  # Live benchmark runs belong to the outer loop (constitution rule 9).
  if ((BENCH_EVERY > 0 && i % BENCH_EVERY == 0)) && [[ -x scripts/bench.sh ]] \
    && [[ -z "$(git status --porcelain)" ]]; then
    blog="$LOG_DIR/$(date +%Y%m%d-%H%M%S)-bench.log"
    echo "[$(date +%T)] benchmark ($BENCH_AGENT) -> $blog"
    # A time stamp, not only the date: bench.sh skips a run whose result file exists.
    BENCH_DATE="$(date +%F-%H%M)" BENCH_AGENT="$BENCH_AGENT" \
      scripts/bench.sh --suite all --limit "$BENCH_LIMIT" >"$blog" 2>&1
    echo "[$(date +%T)] benchmark exit=$? $(tail -1 "$blog")"
  fi

  if [[ "$before" == "$after" ]]; then
    stall=$((stall + 1))
    if ((stall >= MAX_STALL)); then
      echo "stop: $stall iterations without a commit; see $log.*"
      break
    fi
  else
    stall=0
  fi
done
