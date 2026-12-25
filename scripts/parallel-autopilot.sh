#!/usr/bin/env bash
# Runs `next-task` iterations in WORKERS parallel worktrees.
#
# Each worker owns a git worktree (branch auto/w<k>) with its own target/ dir.
# - Claim: under a short lock, the worker takes the ready task with the lowest priority
#   number whose depends are done on master and that no other worker holds.
#   With no ready task, one worker at a time runs Plan.
# - Work: a fresh agent session runs one iteration on that task (`/next-task <id>`).
# - Integrate: under the integration lock, the branch is rebased onto master
#   (journal/LOG.md merges as union), gated when the base moved, and fast-forwarded into
#   master. Issues named by "Closes #N" in the merged commits are closed. A conflict or a red gate goes to a fixer session.
#   Work that still cannot integrate is kept on branch auto/failed/<task>-<time>.
# - Bench: every BENCH_EVERY integrated tasks, scripts/bench.sh runs on master (rule 9).
#
# Several machines (HOST_NAME, default the short host name) share the backlog through GitHub:
# a machine labels each task it takes `host:<HOST>`, and no machine takes a task that
# another one holds; its areas count as busy. ROLE=main (one machine) integrates, plans
# and benches as above, and also integrates the branches auto/done/<task>-<host>-<time>
# that the other machines push. ROLE=worker runs task sessions only: it pushes each
# finished task to such a branch and swaps its label for `merging`; it keeps an
# unfinished task under its own label and continues it after a restart.
#
# Stops when .autopilot/STOP exists, after MAX_TASKS iterations in all,
# or a worker stops after MAX_STALL iterations in a row without an integrated commit.
#
# Usage: [WORKERS=3] [AGENT=claude|codex] [FALLBACK=codex|claude|none] \
#        scripts/parallel-autopilot.sh [MAX_TASKS]
set -uo pipefail

# Bash reads a script while it runs, so a commit that changes this file would change the
# running code mid-loop. The loop runs from a private copy; changes apply at the next start.
if [[ -z "${AUTOPILOT_MAIN:-}" ]]; then
  AUTOPILOT_MAIN="$(cd "$(dirname "$0")/.." && pwd)"
  export AUTOPILOT_MAIN
  copy="$(mktemp -t parallel-autopilot)"
  cp "$0" "$copy"
  exec bash "$copy" "$@"
fi
cd "$AUTOPILOT_MAIN"
MAIN="$PWD"
MAX_TASKS="${1:-60}"
WORKERS="${WORKERS:-3}"
MAX_STALL="${MAX_STALL:-2}"
AGENT="${AGENT:-claude}"
FALLBACK="${FALLBACK:-none}"
LIMIT_WAIT="${LIMIT_WAIT:-1800}"
BENCH_EVERY="${BENCH_EVERY:-20}"
BENCH_AGENT="${BENCH_AGENT:-claude}"
BENCH_LIMIT="${BENCH_LIMIT:-12}"
# An idle worker benches only after this many tasks closed since the newest results.
BENCH_MIN_TASKS="${BENCH_MIN_TASKS:-3}"
# With too few tasks for a bench, an idle worker benches this long after an empty plan.
REPLAN_AFTER="${REPLAN_AFTER:-1800}"
ROLE="${ROLE:-main}"
HOST="${HOST_NAME:-$(hostname -s | tr '[:upper:]' '[:lower:]')}"
[[ "$ROLE" == main || "$ROLE" == worker ]] || { echo "ROLE must be main or worker" >&2; exit 2; }
# Running tasks that may hold one area (GitHub label area:*) at once.
AREA_SHARE="${AREA_SHARE:-3}"
# Claude subscription budget, percent used of the five-hour and the seven-day window. The
# allowed use grows with the time gone in the window, so the use spreads evenly over it:
# "start end at" = start% when the window opens, rising linearly to end% when at% of the
# window is gone, end% after that. No new session at or above the limit of either window;
# no bench at or above the limit minus BENCH_MARGIN.
BUDGET_FIVE="${BUDGET_FIVE:-20 90 90}"
BUDGET_SEVEN="${BUDGET_SEVEN:-10 90 86}"
BENCH_MARGIN="${BENCH_MARGIN:-10}"
MODEL="${MODEL:-opus}"
CODEX_PROFILE="${CODEX_PROFILE:-central}"
# Workers share the CPU: each cargo build and test run gets an equal share.
NCPU="$(sysctl -n hw.ncpu 2>/dev/null || nproc)"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$((NCPU / WORKERS + 1))}"
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-$((NCPU / WORKERS + 1))}"
WT_ROOT="${WT_ROOT:-$(dirname "$MAIN")/cadai-worktrees}"
STATE=".autopilot/par"
LOG_DIR=".autopilot/logs"
mkdir -p "$LOG_DIR" "$STATE/claims" "$WT_ROOT"
rm -f .autopilot/STOP
rm -rf "$STATE/claims"/* "$STATE/claim.lock" "$STATE/integrate.lock"
echo 0 >"$STATE/started"
[[ -f "$STATE/integrated" ]] || echo 0 >"$STATE/integrated"

say() { echo "[$(date +%T)] $*"; }

lock() { # $1 = lock dir; mkdir is atomic
  until mkdir "$1" 2>/dev/null; do sleep 5; done
}
unlock() { rmdir "$1" 2>/dev/null; }

stopped() { [[ -f .autopilot/STOP ]]; }

# Prints "id status priority touches holder depends..." for each backlog task (GitHub
# issue #N is task TN; format in backlog/README.md). status: done (closed as completed),
# dropped (closed otherwise), blocked (label), ready. touches is a comma list of areas, or
# "-". holder: `merging` (label), else the machine of a host:<name> label, else "-".
# Fails when GitHub cannot be read.
backlog_table() {
  local rows
  # Only issues of the gh account: the repo is public, and anyone may open an issue.
  rows="$(gh issue list --author @me --state all --limit 2000 --json number,state,stateReason,labels,body \
    --jq '.[] | [.number,
        (if .state == "CLOSED" then (if .stateReason == "COMPLETED" then "done" else "dropped" end)
         elif any(.labels[]; .name == "blocked") then "blocked" else "ready" end),
        ([.labels[].name | select(test("^p[0-9]+$")) | ltrimstr("p")] | first // "99"),
        ([.labels[].name | select(startswith("area:")) | ltrimstr("area:")] | join(",") | if . == "" then "-" else . end),
        (([.labels[].name | select(. == "merging")] | first)
          // ([.labels[].name | select(startswith("host:")) | ltrimstr("host:")] | first) // "-"),
        ((.body | split("\n") | map(select(startswith("Depends on:"))) | first // "")
          | [scan("#([0-9]+)")[0]] | join(" "))] | @tsv')" || return 1
  awk -F'\t' '{ d = ""; n = split($6, a, " "); for (i = 1; i <= n; i++) d = d sprintf(" T%03d", a[i])
                printf "T%03d %s %s %s %s%s\n", $1, $2, $3, $4, $5, d }' <<<"$rows"
}

# Prints the task to take next; WAIT when every startable task touches an area that
# AREA_SHARE running tasks hold, or when GitHub cannot be read; nothing when no task is
# startable. Tasks that share an area merge through the rebase, gate and fixer. Tasks
# that another machine holds are not startable; their areas count as busy.
pick_task() {
  local table done_ids busy
  if ! table="$(backlog_table)" || [[ -z "$table" ]]; then
    echo WAIT
    return
  fi
  done_ids=" $(awk '$2 == "done" { printf "%s ", $1 }' <<<"$table")"
  busy=",$(cat "$STATE/claims"/* 2>/dev/null | tr '\n' ',' | tr -d ' '),"
  busy="$busy$(awk -v host="$HOST" '$2 == "ready" && $5 != "-" && $5 != host && $4 != "-" { print $4 }' \
    <<<"$table" | tr '\n' ','),"
  awk -v done_ids="$done_ids" -v busy="$busy" -v share="$AREA_SHARE" -v host="$HOST" \
    -v claims=" $(ls "$STATE/claims" | tr '\n' ' ') " '
    BEGIN { m = split(busy, b, ","); for (j = 1; j <= m; j++) if (b[j] != "") held[b[j]]++ }
    $2 == "ready" && ($5 == "-" || $5 == host) && index(claims, " " $1 " ") == 0 {
      ok = 1
      for (i = 6; i <= NF; i++) if (index(done_ids, " " $i " ") == 0) ok = 0
      if (!ok) next
      free = 1
      n = split($4, a, ",")
      for (i = 1; i <= n; i++) if (a[i] != "-" && held[a[i]] >= share) free = 0
      print (free ? 0 : 1), ($5 == host ? 0 : $3), $1
    }' <<<"$table" | sort -n -k1,1 -k2,2 -k3,3 |
    awk 'NR == 1 { print ($1 == 0 ? $3 : "WAIT") }'
}

# Labels task $1 for this machine on GitHub. Fails, and takes the label back, when another
# machine holds it too (of two at once, the smaller host name keeps it) or it is merging.
claim_issue() { # $1 = task id
  [[ "$1" == T* ]] || return 0
  local n=$((10#${1#T})) labels
  gh issue edit "$n" --add-label "host:$HOST" >/dev/null 2>&1 || return 1
  labels="$(gh issue view "$n" --json labels --jq '.labels[].name')" || labels=""
  if grep -qx merging <<<"$labels" ||
    [[ -n "$(grep '^host:' <<<"$labels" | sed 's/^host://' | awk -v h="$HOST" '$0 != h && $0 < h')" ]]; then
    release_issue "$1"
    return 1
  fi
}

release_issue() { # $1 = task id
  [[ "$1" == T* ]] || return 0
  gh issue edit "$((10#${1#T}))" --remove-label "host:$HOST" >/dev/null 2>&1 || true
}

# Prints the touches of one task for its claim file.
task_touches() { # $1 = task id
  backlog_table | awk -v id="$1" '$1 == id && $4 != "-" { print $4 }'
}

LIMIT_RE='usage_limit_reached|rate_limit_exceeded|You.ve hit your'
# Seconds a session may stay alive after its final result. A session that ends its turn
# while a background command (the gate: ~10 min under load) runs waits for it, then goes on.
HANG_WAIT=${HANG_WAIT:-1800}

# True if the session log holds its final event (claude: result, codex: turn.completed).
session_finished() { # $1 = log
  tail -n 3 "$1" 2>/dev/null | grep -qE '"type":"result"|"type":"turn\.completed"'
}

run_agent() { # $1 = agent, $2 = log, $3 = prompt for claude, $4 = prompt for codex
  local pid status
  case "$1" in
    claude)
      claude -p "$3" --model "$MODEL" --permission-mode auto \
        --output-format stream-json --verbose >"$2" 2>&1 &
      pid=$! ;;
    codex)
      codex -p "$CODEX_PROFILE" exec --approve-for-me --json "$4" >"$2" 2>&1 &
      pid=$! ;;
    *) echo "unknown agent $1" >&2; return 1 ;;
  esac
  # A session can stay alive after its final result; stop it after HANG_WAIT idle seconds.
  local hung=0
  while kill -0 "$pid" 2>/dev/null; do
    sleep 30
    if session_finished "$2" &&
      (( $(date +%s) - $(stat -f %m "$2") > HANG_WAIT )); then
      say "session still alive ${HANG_WAIT}s after its result, stopping it ($2)"
      kill "$pid" 2>/dev/null
      hung=1
      break
    fi
  done
  wait "$pid"; status=$?
  [[ $hung -eq 1 ]] && return 0
  if [[ $status -ne 0 ]] && tail -n 5 "$2" | grep -qE "$LIMIT_RE"; then
    return 3
  fi
  return $status
}

# Runs one session with fallback; waits while every agent is limited.
session() { # $1 = log prefix, $2 = claude prompt, $3 = codex prompt
  local status
  while true; do
    run_agent "$AGENT" "$1.$AGENT.log" "$2" "$3"; status=$?
    if [[ $status -eq 3 && "$FALLBACK" != "none" ]]; then
      say "$AGENT usage limit -> $FALLBACK ($1)"
      run_agent "$FALLBACK" "$1.$FALLBACK.log" "$2" "$3"; status=$?
    fi
    [[ $status -ne 3 ]] && return $status
    say "all agents limited, waiting ${LIMIT_WAIT}s ($1)"
    sleep "$LIMIT_WAIT"
  done
}

setup_worktree() { # $1 = worker
  local wt="$WT_ROOT/w$1"
  if [[ ! -d "$wt" ]]; then
    git worktree add -q -B "auto/w$1" "$wt" master || return 1
  fi
  # APFS clones: a warm build cache and the local OCCT build at no copy cost.
  if [[ ! -d "$wt/target" && -d target ]]; then cp -c -R target "$wt/target" 2>/dev/null || true; fi
  local inst
  for inst in third_party/occt/*/install; do
    [[ -d "$inst" && ! -d "$wt/$inst" ]] || continue
    mkdir -p "$wt/$(dirname "$inst")"
    cp -c -R "$inst" "$wt/$inst" 2>/dev/null || true
  done
}

# Puts the worktree on a fresh branch at master. Leftovers are stashed, never discarded.
reset_worktree() { # $1 = worker, $2 = task
  local wt="$WT_ROOT/w$1"
  if [[ -n "$(git -C "$wt" status --porcelain)" ]]; then
    git -C "$wt" stash push -q -u -m "autopilot leftover $(date +%F-%H%M%S)"
  fi
  # An unfinished task continues on its kept branch, rebased onto master when that is clean.
  if git rev-parse -q --verify "auto/wip/$2" >/dev/null; then
    git -C "$wt" checkout -q -B "auto/w$1" "auto/wip/$2"
    git -C "$wt" rebase -q master >/dev/null 2>&1 || git -C "$wt" rebase --abort >/dev/null 2>&1
    return
  fi
  git -C "$wt" checkout -q -B "auto/w$1" master
}

# True when a task session ended before its task was done or blocked: no close commit on the
# branch and the issue has no blocked label. A plan is never unfinished.
unfinished() { # $1 = worker, $2 = task
  [[ "$2" == T* ]] || return 1
  [[ -n "$(git -C "$WT_ROOT/w$1" log --format=%s "master..auto/w$1" |
    grep -F "docs($2): close task")" ]] && return 1
  [[ -z "$(gh issue view "$((10#${2#T}))" --json labels --jq '.labels[].name' 2>/dev/null |
    grep -x blocked)" ]]
}

keep_failed() { # $1 = worker, $2 = task
  local name="auto/failed/$2-$(date +%m%d-%H%M%S)"
  git -C "$WT_ROOT/w$1" branch -q "$name" "auto/w$1"
  say "w$1: $2 not integrated, kept on $name"
}

# Closes the issues that the commits in a range name with "Closes #N" (GitHub does this
# too when the push lands; this covers PUSH=0 and a slow webhook).
close_issues() { # $1 = commit range
  local n
  for n in $(git log --format=%B "$1" | grep -oE '^Closes #[0-9]+' | grep -oE '[0-9]+' | sort -u); do
    gh issue close "$n" --reason completed >/dev/null 2>&1 || true
    gh issue edit "$n" --remove-label in-progress >/dev/null 2>&1 || true
  done
}

fix_prompt() { # $1 = worker, $2 = task, $3 = problem
  printf '%s\n' \
    "You are the integration fixer of the parallel autopilot, in worktree branch auto/w$1." \
    "Task $2 was done on this branch. Problem: $3" \
    "Fix only that. Rules: AGENTS.md constitution holds (never change an expected value, never loosen or skip a check). Keep the intent of both master and this branch." \
    "A change to a check (its input, expected value or assertion) goes in its own commit 'test-fix($2): ...' with the proof in journal/LOG.md (rule 3); product fixes go in the integrate commit." \
    "journal/LOG.md is append-only: keep every entry of both sides." \
    "Never push, never reset --hard. End with a clean tree, the branch rebased onto master, and scripts/gate.sh green; commit fixes as 'fix($2): integrate with master'."
}

# Rebases the branch onto master, gates when the base moved.
# Prints the problem, or nothing when the branch is ready to fast-forward.
prepare() { # $1 = worker, $2 = log prefix
  local wt="$WT_ROOT/w$1"
  if [[ "$(git -C "$wt" merge-base master "auto/w$1")" == "$(git rev-parse master)" ]]; then
    return 0 # the session gated this exact base
  fi
  if ! git -C "$wt" rebase -q master >>"$2.integrate.log" 2>&1; then
    git -C "$wt" rebase --abort >/dev/null 2>&1
    echo "git rebase onto master has conflicts. Run 'git rebase master' and resolve them."
    return 0
  fi
  # A branch that changes only the journal (a plan) gates like master, which is green:
  # no check reads the journal.
  if [[ "$(git -C "$wt" diff --name-only master HEAD)" == journal/LOG.md ]]; then
    return 0
  fi
  if ! (cd "$wt" && scripts/gate.sh) >"$2.gate.log" 2>&1; then
    echo "scripts/gate.sh is red after the rebase onto master; see $2.gate.log"
  fi
}

# Brings one worker branch onto master. Rebase and gate run outside the lock, so
# workers gate in parallel; under the lock the branch only fast-forwards, or, if master
# moved meanwhile, is rebased and gated once more. Fixer sessions run outside the lock.
integrate() { # $1 = worker, $2 = task, $3 = log prefix
  local wt="$WT_ROOT/w$1" attempt problem
  for attempt in 1 2 3; do
    problem="$(prepare "$1" "$3")"
    if [[ -z "$problem" ]]; then
      lock "$STATE/integrate.lock"
      problem="$(prepare "$1" "$3")"
      if [[ -z "$problem" ]]; then
        local before
        before="$(git rev-parse master)"
        if git merge -q --ff-only "auto/w$1" >>"$3.integrate.log" 2>&1; then
          echo $(($(cat "$STATE/integrated") + 1)) >"$STATE/integrated"
          say "w$1: $2 on master: $(git log -1 --format='%h %s')"
          push_master
          close_issues "$before..master"
          maybe_bench
          unlock "$STATE/integrate.lock"
          return 0
        fi
        problem="master fast-forward failed (see $3.integrate.log)"
      fi
      unlock "$STATE/integrate.lock"
    fi
    [[ $attempt -eq 3 ]] && break
    if [[ "$problem" == "master fast-forward failed"* ]]; then
      sleep 60
      continue
    fi
    say "w$1: $2 integration: $problem -> fixer"
    (cd "$wt" && session "$MAIN/$3.fix" "$(fix_prompt "$1" "$2" "$problem")" \
      "$(fix_prompt "$1" "$2" "$problem")")
    git -C "$wt" rebase --abort >/dev/null 2>&1
  done
  say "w$1: $2 integration failed: $problem"
  return 1
}

# Publishes master to origin. A failed push is logged and retried after the next merge.
push_master() {
  [[ "${PUSH:-1}" == 1 ]] && git remote get-url origin >/dev/null 2>&1 || return 0
  git push -q origin master >>"$LOG_DIR/push.log" 2>&1 && return 0
  # Another machine or a person pushed to master. The local commits are not published
  # yet: rebase them onto origin and push again. Callers hold integrate.lock.
  git fetch -q origin master >>"$LOG_DIR/push.log" 2>&1 ||
    { say "push failed, see $LOG_DIR/push.log"; return 1; }
  if git rebase -q origin/master >>"$LOG_DIR/push.log" 2>&1; then
    say "push: rebased master onto origin/master"
  else
    git rebase --abort >/dev/null 2>&1
    sync_conflicts || { say "push failed: master conflicts with origin/master"; return 1; }
  fi
  git push -q origin master >>"$LOG_DIR/push.log" 2>&1 || say "push failed, see $LOG_DIR/push.log"
}

# The local master conflicts with origin/master. A fixer session rebases a copy of master
# onto origin/master in worktree ws, resolves the conflicts and gates it; master then moves
# to the result. Only unpublished local commits change. Caller holds integrate.lock.
sync_conflicts() {
  local wt="$WT_ROOT/ws" log="$LOG_DIR/$(date +%Y%m%d-%H%M%S)-sync"
  [[ -d "$wt" ]] || git worktree add -q -B auto/ws "$wt" master || return 1
  git -C "$wt" stash push -q -u -m "autopilot leftover $(date +%F-%H%M%S)" 2>/dev/null
  git -C "$wt" checkout -q -B auto/ws master || return 1
  say "push: master conflicts with origin/master -> fixer ($log)"
  local prompt="You are the sync fixer of the parallel autopilot, in worktree branch auto/ws.
Branch auto/ws holds this machine's master, whose newest commits are not yet on origin; origin/master got other commits meanwhile, and 'git rebase origin/master' conflicts.
Rebase auto/ws onto origin/master and resolve every conflict, keeping the intent of both sides. AGENTS.md constitution holds (never change an expected value, never loosen or skip a check; a check change goes in its own test-fix commit with proof in journal/LOG.md). journal/LOG.md is append-only: keep every entry of both sides.
Never push, never reset --hard. End with a clean tree, auto/ws rebased onto origin/master, and scripts/gate.sh green."
  (cd "$wt" && session "$log" "$prompt" "$prompt")
  git -C "$wt" rebase --abort >/dev/null 2>&1
  # The result is clean, contains origin/master and keeps every local commit (by subject).
  local lost
  lost="$(comm -23 <(git log --format=%s origin/master..master | sort) \
    <(git log --format=%s origin/master..auto/ws | sort))"
  if [[ -n "$(git -C "$wt" status --porcelain)" ]] ||
    ! git merge-base --is-ancestor origin/master auto/ws || [[ -n "$lost" ]]; then
    say "push: sync fixer left no clean rebase of master (see $log)"
    return 1
  fi
  git checkout -q -B master auto/ws
}

# Prints "five seven five_gone seven_gone": percent used (0-100) of the five-hour and the
# seven-day Claude subscription window, and percent of each window's time gone, from the
# newest rate_limit_event in the claude session logs (stream-json). A window whose reset
# time has passed counts 0 used, and its time gone counts from that reset, so an idle
# machine with no new event still moves along the curve; no event yet counts 0 used.
budget_used() {
  local f
  f="$(ls -t "$LOG_DIR"/*.claude.log 2>/dev/null | head -40 |
    xargs grep -l '"rate_limit_event"' 2>/dev/null | head -1)"
  [[ -n "$f" ]] || { echo 0 0 0 0; return; }
  python3 - "$f" <<'EOF' 2>/dev/null || echo 0 0 0 0
import json, sys, time
last = None
for line in open(sys.argv[1], errors="replace"):
    if '"rate_limit_event"' in line:
        try:
            last = json.loads(line)["rate_limit_info"]
        except Exception:
            pass
windows = (last or {}).get("unifiedWindows", {})
used, gone = [], []
for name, length in (("five_hour", 5 * 3600), ("seven_day", 7 * 86400)):
    w = windows.get(name, {})
    u, g = 0.0, 0.0
    left = w.get("resetsAt", 0) - time.time()
    if left > 0:
        u = 1.0 if w.get("status") == "rejected" else w.get("utilization", 0)
    elif w.get("resetsAt"):
        left = length - (-left % length)
    g = max(0.0, min(1.0, 1 - left / length)) if left > 0 else 0.0
    used.append(str(int(u * 100)))
    gone.append(str(int(g * 100)))
print(" ".join(used + gone))
EOF
}

# The allowed percent of one window: $1 = "start end at" curve, $2 = percent of time gone.
budget_curve() {
  local start end at
  read -r start end at <<<"$1"
  (($2 >= at)) && { echo "$end"; return; }
  echo $((start + (end - start) * $2 / at))
}

# Prints "used_five used_seven max_five max_seven" for a margin $1 below the curves.
budget_state() {
  local five seven gone_five gone_seven
  read -r five seven gone_five gone_seven <<<"$(budget_used)"
  echo "$five $seven $(($(budget_curve "$BUDGET_FIVE" "$gone_five") - $1))" \
    "$(($(budget_curve "$BUDGET_SEVEN" "$gone_seven") - $1))"
}

# True when each Claude window is below its limit minus the margin $1. Keeps part of the
# owner's subscription free: work that would pass a limit waits.
budget_ok() {
  local five seven max_five max_seven
  read -r five seven max_five max_seven <<<"$(budget_state "$1")"
  ((five < max_five && seven < max_seven))
}

# "Claude 5h/7d at 30/54% (limits 62/71%)" for the log.
budget_text() {
  local five seven max_five max_seven
  read -r five seven max_five max_seven <<<"$(budget_state "$1")"
  echo "Claude 5h/7d at $five/$seven% (limits $max_five/$max_seven%)"
}

# Takes master from origin when it moved there (other machines' merges, owner commits).
sync_master() {
  [[ "${PUSH:-1}" == 1 ]] && git remote get-url origin >/dev/null 2>&1 || return 0
  lock "$STATE/integrate.lock"
  git fetch -q origin master 2>/dev/null && git merge -q --ff-only origin/master >/dev/null 2>&1
  unlock "$STATE/integrate.lock"
}

# ROLE=worker: publishes a finished task for the main machine to integrate.
ship_task() { # $1 = worker, $2 = task
  local branch="auto/done/$2-$HOST-$(date +%m%d-%H%M%S)"
  if ! git push -q origin "auto/w$1:refs/heads/$branch" >>"$LOG_DIR/push.log" 2>&1; then
    say "w$1: $2 push of $branch failed, see $LOG_DIR/push.log"
    return 1
  fi
  gh issue edit "$((10#${2#T}))" --add-label merging --remove-label "host:$HOST" >/dev/null 2>&1
  say "w$1: $2 shipped on $branch"
}

# ROLE=main: integrates the auto/done/* branches that worker machines pushed.
remote_integrator() {
  setup_worktree r || { say "remote: worktree setup failed"; return 1; }
  local ref branch task log
  while ! stopped; do
    git fetch -q --prune origin '+refs/heads/auto/done/*:refs/remotes/origin/auto/done/*' 2>/dev/null
    for ref in $(git for-each-ref --format='%(refname:short)' refs/remotes/origin/auto/done/); do
      stopped && break
      branch="${ref#origin/}"
      task="${branch#auto/done/}"
      task="${task%%-*}"
      log="$LOG_DIR/$(date +%Y%m%d-%H%M%S)-remote-$task"
      reset_worktree r none
      git -C "$WT_ROOT/wr" checkout -q -B auto/wr "$ref"
      say "remote: $task from $branch"
      integrate r "$task" "$log" || keep_failed r "$task"
      git push -q origin --delete "$branch" >>"$LOG_DIR/push.log" 2>&1
      [[ "$task" == T* ]] &&
        gh issue edit "$((10#${task#T}))" --remove-label merging >/dev/null 2>&1
    done
    sleep 60
  done
}

maybe_bench() {
  local n
  n=$(cat "$STATE/integrated")
  ((BENCH_EVERY > 0)) || return 0
  ((n % BENCH_EVERY == 0)) || return 0
  # Plans also count as merges; skip when only plans landed after the newest results.
  new_since_bench || return 0
  run_bench
}

# True when a commit other than a plan landed on master after the newest bench results.
new_since_bench() {
  local last
  last="$(git log -1 --format=%H --grep='^chore(bench)' master)"
  [[ -n "$last" ]] || return 0
  # No grep -q: it exits at the first match, git log can then die on SIGPIPE, and
  # pipefail turns that into a false result.
  [[ -n "$(git log --format=%s "$last..master" | grep -vE '^docs: plan')" ]]
}

# Number of tasks closed on master after the newest bench results.
closed_since_bench() {
  local last
  last="$(git log -1 --format=%H --grep='^chore(bench)' master)"
  git log --format=%s ${last:+"$last..master"} master | grep -cE '^docs\(T[0-9]+\): close task'
}

run_bench() {
  [[ -x scripts/bench.sh && -z "$(git status --porcelain)" ]] || return 1
  if [[ "$BENCH_AGENT" == claude ]] && ! budget_ok "$BENCH_MARGIN"; then
    say "benchmark skipped: $(budget_text "$BENCH_MARGIN")"
    return 1
  fi
  local blog="$LOG_DIR/$(date +%Y%m%d-%H%M%S)-bench.log"
  say "benchmark ($BENCH_AGENT) -> $blog"
  BENCH_DATE="$(date +%F-%H%M)" BENCH_AGENT="$BENCH_AGENT" \
    scripts/bench.sh --suite all --limit "$BENCH_LIMIT" >"$blog" 2>&1
  say "benchmark exit=$? $(tail -1 "$blog")"
  push_master
}

# Seconds since the newest master commit.
master_age() {
  echo $(($(date +%s) - $(git log -1 --format=%ct master)))
}

# A bench is due when BENCH_MIN_TASKS tasks closed after the newest bench results, or when
# the newest empty plan is older than REPLAN_AFTER seconds: a plan that found no new
# evidence needs new bench results (closed tasks measured, or the next suite cases).
bench_due() {
  (($(closed_since_bench) >= BENCH_MIN_TASKS)) || (($(master_age) >= REPLAN_AFTER))
}

# An idle worker runs the bench when the newest master commit is a plan that found no new
# evidence and a bench is due. Returns 0 only when it ran.
idle_bench() {
  [[ "$(git log -1 --format=%s master)" == "docs: plan, no new task" ]] || return 1
  bench_due || return 1
  # Tasks done on worker machines land first: the bench holds the integrate lock.
  [[ -z "$(git for-each-ref --format=x refs/remotes/origin/auto/done/)" ]] || return 1
  # So do tasks in progress on this machine.
  [[ -z "$(ls "$STATE/claims")" ]] || return 1
  mkdir "$STATE/bench.lock" 2>/dev/null || return 1
  local ran=1
  lock "$STATE/integrate.lock"
  if { new_since_bench || (($(master_age) >= REPLAN_AFTER)); } && run_bench; then ran=0; fi
  unlock "$STATE/integrate.lock"
  rmdir "$STATE/bench.lock"
  return $ran
}

worker() { # $1 = worker number
  local k="$1" wt="$WT_ROOT/w$1" stall=0 task n log claude_prompt codex_prompt want_bench
  setup_worktree "$k" || { say "w$k: worktree setup failed"; return 1; }
  while ! stopped; do
    if [[ "$AGENT" == claude ]] && ! budget_ok 0; then
      say "w$k: no new session: $(budget_text 0)"
      sleep 600
      continue
    fi
    sync_master
    lock "$STATE/claim.lock"
    n=$(cat "$STATE/started")
    if ((n >= MAX_TASKS)) || stopped; then unlock "$STATE/claim.lock"; break; fi
    task="$(pick_task)"
    # Only the main machine plans and benches.
    if [[ "$ROLE" == worker && ( -z "$task" || "$task" == WAIT ) ]]; then
      unlock "$STATE/claim.lock"; sleep 300; continue
    fi
    # A worker that waits on busy areas plans new tasks while the ready queue is short.
    # It does not plan again while the newest master commit is a plan that added
    # nothing: the evidence is the same until another commit (task, bench) lands.
    if [[ "$task" == WAIT ]]; then
      if [[ -e "$STATE/claims/PLAN" ]] ||
        [[ "$(git log -1 --format=%s master)" == "docs: plan, no new task" ]] ||
        (($(backlog_table | awk '$2 == "ready"' | wc -l) >= 2 * WORKERS)); then
        unlock "$STATE/claim.lock"; idle_bench || sleep 120; continue
      fi
      task=PLAN
    fi
    # No free task. While the newest master commit is an empty plan, a new plan has no
    # new evidence: wait for a task, a bench or another machine's commit. The bench comes
    # at the latest REPLAN_AFTER seconds after the empty plan (bench_due), so the loop
    # never waits forever.
    if [[ -z "$task" ]]; then
      if [[ -e "$STATE/claims/PLAN" ]] ||
        [[ "$(git log -1 --format=%s master)" == "docs: plan, no new task" ]]; then
        unlock "$STATE/claim.lock"; idle_bench || sleep 300; continue
      fi
      task=PLAN
    fi
    if ! claim_issue "$task"; then
      unlock "$STATE/claim.lock"; say "w$k: $task is held by another machine"; sleep 30; continue
    fi
    task_touches "$task" >"$STATE/claims/$task"
    echo $((n + 1)) >"$STATE/started"
    unlock "$STATE/claim.lock"

    reset_worktree "$k" "$task"
    log="$LOG_DIR/$(date +%Y%m%d-%H%M%S)-w$k-$task"
    if [[ "$task" == PLAN ]]; then
      claude_prompt="/next-task PLAN base-green"
      codex_prompt="Read .agents/skills/next-task/SKILL.md and run exactly one iteration as it describes. Prompt arguments: PLAN base-green"
    else
      claude_prompt="/next-task $task base-green"
      codex_prompt="Read .agents/skills/next-task/SKILL.md and run exactly one iteration as it describes. Prompt arguments: $task base-green"
    fi
    say "w$k: $task -> $log.*.log"
    (cd "$wt" && session "$MAIN/$log" "$claude_prompt" "$codex_prompt")
    say "w$k: $task session exit=$? head=$(git -C "$wt" log -1 --format='%h %s')"
    # A plan that stops on an empty backlog only lacks evidence while tasks landed after
    # the newest bench results: then the loop runs the bench and plans again.
    want_bench=0
    if [[ -f "$wt/.autopilot/STOP" ]]; then
      if grep -q 'backlog empty' "$wt/.autopilot/STOP" && new_since_bench; then
        rm -f "$wt/.autopilot/STOP"
        want_bench=1
      else
        mv "$wt/.autopilot/STOP" .autopilot/STOP
      fi
    fi

    if [[ -z "$(git -C "$wt" rev-list "master..auto/w$k")" ]]; then
      release_issue "$task"
      stall=$((stall + 1))
    elif unfinished "$k" "$task"; then
      # Checks without their implementation would make master red: keep the branch for
      # the next session of the task (reset_worktree starts it there).
      git -C "$wt" branch -q -f "auto/wip/$task" "auto/w$k"
      say "w$k: $task unfinished, kept on auto/wip/$task for the next session"
      stall=$((stall + 1))
    elif [[ "$ROLE" == worker ]]; then
      if ship_task "$k" "$task"; then
        git branch -q -D "auto/wip/$task" 2>/dev/null
        stall=0
      else
        keep_failed "$k" "$task"
        release_issue "$task"
        stall=$((stall + 1))
      fi
    else
      if integrate "$k" "$task" "$log"; then
        git branch -q -D "auto/wip/$task" 2>/dev/null
        stall=0
      else
        keep_failed "$k" "$task"
        stall=$((stall + 1))
      fi
      release_issue "$task"
    fi
    rm -f "$STATE/claims/$task"
    if ((want_bench)); then
      lock "$STATE/integrate.lock"
      new_since_bench && run_bench
      unlock "$STATE/integrate.lock"
      stall=0
    fi
    if ((stall >= MAX_STALL)); then
      say "w$k: stop, $stall iterations without an integrated commit"
      break
    fi
  done
  say "w$k: done"
}

say "parallel autopilot: $ROLE on $HOST, $WORKERS workers, max $MAX_TASKS tasks, worktrees in $WT_ROOT"
gh label create "host:$HOST" --color ededed --description "an autopilot machine works on it" >/dev/null 2>&1
gh label create merging --color ededed --description "done on a worker machine, waiting for integration" >/dev/null 2>&1
# Labels of this machine from an earlier run: a task without its kept branch is free again.
for n in $(gh issue list --author @me --state open --label "host:$HOST" --json number --jq '.[].number' 2>/dev/null); do
  git rev-parse -q --verify "auto/wip/$(printf 'T%03d' "$n")" >/dev/null || release_issue "$(printf 'T%03d' "$n")"
done
integrator=""
if [[ "$ROLE" == main ]]; then
  remote_integrator &
  integrator=$!
fi
workers=()
for ((k = 1; k <= WORKERS; k++)); do
  worker "$k" &
  workers+=($!)
  sleep "${START_SPREAD:-30}" # spread the starts: first builds do not collide
done
wait "${workers[@]}"
# On STOP the integrator finishes its current branch and exits. Otherwise stop it with
# its children: a gate left running keeps writing to the wr worktree of the next run.
kill_tree() {
  local child
  for child in $(pgrep -P "$1"); do kill_tree "$child"; done
  kill "$1" 2>/dev/null
}
if [[ -n "$integrator" ]]; then
  stopped || kill_tree "$integrator"
  wait "$integrator"
fi
say "parallel autopilot: all workers stopped"
