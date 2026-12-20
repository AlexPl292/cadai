#!/usr/bin/env bash
# Live benchmark for the outer loop (constitution rule 9): scripts/autopilot.sh runs it between
# iterations. Each agent session runs in a fresh temp dir with only its input; the host
# (`bench_run`) measures, scores and publishes to bench/results/, then this script commits
# only bench/results/.
#
# Usage: [BENCH_AGENT=claude|codex|fake] scripts/bench.sh [--suite tasks|modelmania|all] [--limit N]
#          [--backends LIST]
#   --limit N   run at most N sessions in total. A unit (one task or one ModelMania year) takes
#               one session per backend. Each limited run continues after the units of
#               the previous one (bench/results/cursor.json) and publishes partial results.
#   --backends  comma-separated, cadai first: cadai,build123d (default) or
#               cadai,build123d,text-to-cad (both suites). text-to-cad sessions use the
#               pinned install of scripts/bench-text-to-cad.sh.
# One run per day: a run is skipped when a result file of its date exists.
# Environment: BENCH_TIMEOUT (s per session, default 900), BENCH_DATE (default today),
#   BENCH_ROOT (repo with bench/, default this repo), BENCH_BIN (prebuilt bench_run),
#   BENCH_MEASURE (build123d measurement program, default scripts/bench-measure.sh),
#   BENCH_ADVANTAGE (report program, default `advantage` next to BENCH_BIN),
#   BENCH_CADAI_BIN (dir of cadai's `cad` for cadai sessions, default target/debug),
#   BENCH_T2C_HOME (text-to-cad install, default ~/.cache/cadai-bench/text-to-cad),
#   BENCH_T2C_INSTALL (installer program, default scripts/bench-text-to-cad.sh).
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(dirname "$here")"
root="${BENCH_ROOT:-$repo}"
usage() { echo "bench.sh: $1. Usage: scripts/bench.sh [--suite tasks|modelmania|all] [--limit N] [--backends cadai,build123d[,text-to-cad]]" >&2; exit 2; }

suite=all
limit=
backends=
while (($#)); do
  case "$1" in
    --suite) [[ $# -ge 2 ]] || usage "--suite needs a value"; suite="$2"; shift 2 ;;
    --limit) [[ $# -ge 2 && "$2" =~ ^[0-9]+$ ]] || usage "--limit needs a count"; limit="$2"; shift 2 ;;
    --backends) [[ $# -ge 2 && -n "$2" ]] || usage "--backends needs a comma-separated list"; backends="$2"; shift 2 ;;
    *) usage "unexpected argument $1" ;;
  esac
done
case "$suite" in
  tasks | modelmania | all) ;;
  *) usage "--suite must be tasks, modelmania or all, got $suite" ;;
esac
export BENCH_AGENT="${BENCH_AGENT:-claude}"
case "$BENCH_AGENT" in
  claude | codex | fake) ;;
  *) echo "bench.sh: BENCH_AGENT must be claude, codex or fake, got $BENCH_AGENT" >&2; exit 2 ;;
esac
date="${BENCH_DATE:-$(date +%F)}"
export BENCH_TIMEOUT="${BENCH_TIMEOUT:-900}"
export BENCH_AGENT_CMD="$here/bench-agent.sh"
export BENCH_MEASURE="${BENCH_MEASURE:-$here/bench-measure.sh}"
if [[ -z "${BENCH_BIN:-}" ]]; then
  (cd "$repo" && cargo build -q -p cad-evals -p cad-cli) || exit 1
  BENCH_BIN="$repo/target/debug/bench_run"
fi
# Each session puts only its own backend's `cad` on its PATH (bench-agent.sh).
export BENCH_CADAI_BIN="${BENCH_CADAI_BIN:-$repo/target/debug}"
export BENCH_T2C_HOME="${BENCH_T2C_HOME:-$HOME/.cache/cadai-bench/text-to-cad}"
# The text-to-cad install (network) runs only for valid arguments. Fake-agent runs skip it
# unless BENCH_T2C_INSTALL names a replacement installer (tests).
if [[ ",$backends," == *,text-to-cad,* ]]; then
  "$BENCH_BIN" check "$suite" "$backends" || exit 2 # before the install (network)
  if [[ "$BENCH_AGENT" != fake || -n "${BENCH_T2C_INSTALL:-}" ]]; then
    "${BENCH_T2C_INSTALL:-$here/bench-text-to-cad.sh}" "$BENCH_T2C_HOME" || exit 1
  fi
fi

advantage="${BENCH_ADVANTAGE:-$(dirname "$BENCH_BIN")/advantage}"

cd "$root" || exit 1
"$BENCH_BIN" run "$suite" --root "$root" --date "$date" ${limit:+--limit "$limit"} ${backends:+--backends "$backends"}
status=$?

# The paired cadai vs build123d report over all published runs (bench/results/advantage.md),
# and the README benchmark block generated from it.
paths=(bench/results)
readme=()
# A README with uncommitted edits stays untouched: the results commit must not carry them.
if [[ -f README.md ]] && git diff --quiet HEAD -- README.md 2>/dev/null; then
  paths+=(README.md)
  readme=(--readme README.md)
fi
if [[ -d bench/results ]]; then
  "$advantage" bench/results ${readme[@]+"${readme[@]}"} || status=1
fi

# A failed run still commits what it published.
if [[ -d bench/results ]]; then
  git add -- "${paths[@]}"
  if ! git diff --cached --quiet -- "${paths[@]}"; then
    git commit -q -m "chore(bench): $suite results $date" \
      -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" -- "${paths[@]}" || status=1
  fi
fi
exit "$status"
