#!/usr/bin/env bash
# Runs a test command (`cargo test ...`) and ends it red when one test binary runs longer than
# the hang limit: CADAI_TEST_HANG_LIMIT seconds, default 1200 (20 min, far above the slowest
# binary on a loaded machine). It then names the binary and its unfinished tests.
#
# This is not a check of speed (docs/development.md, Checks and time): like
# testing::HANG_GUARD, it only ends a run that would otherwise never end.
#
# A binary starts at cargo's `Running <src> (<path>)` or `Doc-tests <crate>` line and ends at
# the next one or at the end of the command.
#
# Test hook: with CADAI_TEST_HANG_START_FILE set, the limit of a binary counts only once that
# file exists (the checks' fake binary creates it after its result lines), so the checks do
# not depend on how fast the fake binary prints. The gate does not set it.
set -uo pipefail

limit="${CADAI_TEST_HANG_LIMIT:-1200}"
start_file="${CADAI_TEST_HANG_START_FILE:-}"
work="$(mktemp -d)"
log="$work/log"
status="$work/status"
trap 'rm -rf "$work"' EXIT

marker_re='^ +(Running|Doc-tests) '
# The markers are matched as plain text.
export CARGO_TERM_COLOR=never

# Kills a process and all its descendants, children first.
kill_tree() {
  local child
  for child in $(pgrep -P "$1"); do
    kill_tree "$child"
  done
  kill -KILL "$1" 2>/dev/null
}

: >"$log"
# The runner subshell writes its pid (bash 3.2 has no BASHPID: the parent of `sh`).
( sh -c 'echo $PPID' >"$work/runner";"$@"; echo $? >"$status" ) 2>&1 | tee "$log" &
tee_pid=$!

marker=""
since=$SECONDS
hang=""
while kill -0 "$tee_pid" 2>/dev/null; do
  sleep 1
  current=$(grep -E "$marker_re" "$log" | tail -n 1)
  if [ "$current" != "$marker" ]; then
    marker=$current
    since=$SECONDS
  elif [ -n "$start_file" ] && [ ! -e "$start_file" ]; then
    since=$SECONDS
  elif [ -n "$marker" ] && (( SECONDS - since > limit )); then
    hang=1
    break
  fi
done

if [ -z "$hang" ]; then
  wait "$tee_pid"
  [ -s "$status" ] || exit 1
  exit "$(cat "$status")"
fi

# The binary is killed first: once `tee` ends, the log holds every line the binary wrote.
kill_tree "$(cat "$work/runner")"
wait "$tee_pid" 2>/dev/null

# The tests of the hanging binary that printed no result.
unfinished="(unknown)"
if [[ "$marker" =~ ^\ +Running\ (.*)\ \((.*)\)$ ]]; then
  name="${BASH_REMATCH[1]} (${BASH_REMATCH[2]})"
  path="${BASH_REMATCH[2]}"
  start=$(grep -nE "$marker_re" "$log" | tail -n 1 | cut -d: -f1)
  tail -n +"$((start + 1))" "$log" | sed -nE 's/^test (.*) \.\.\. .*$/\1/p' | sort -u >"$work/done"
  # The list call can hang too (static init, a `harness = false` binary): it gets 30 polls.
  "$path" --list --format terse >"$work/list" 2>/dev/null &
  list_pid=$!
  for _ in $(seq 1 30); do
    kill -0 "$list_pid" 2>/dev/null || break
    sleep 1
  done
  if kill -0 "$list_pid" 2>/dev/null; then
    kill_tree "$list_pid"
    wait "$list_pid" 2>/dev/null
  elif wait "$list_pid"; then
    sed -nE 's/^(.*): test$/\1/p' "$work/list" | sort -u >"$work/all"
    unfinished=$(comm -23 "$work/all" "$work/done" | tr '\n' ' ' | sed 's/ $//')
    [ -n "$unfinished" ] || unfinished="(none; the binary hung after its tests)"
  fi
else
  name="${marker#"${marker%%[! ]*}"}"
fi

echo "== hang: test binary $name ran longer than $limit s (CADAI_TEST_HANG_LIMIT); it was killed"
echo "== unfinished tests: $unfinished"
exit 1
