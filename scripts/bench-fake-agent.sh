#!/usr/bin/env bash
# Fixed-result agent for tests of scripts/bench.sh. Writes a 10 mm cube with one corner at the
# origin (ModelMania Phase 2: 10 × 10 × 20). Each source records the job dir and its files, so
# tests can check isolation. build123d sources and text-to-cad STEP exports carry a
# `# measure:` line with the analytic measurement for a fake BENCH_MEASURE. FAKE_AGENT_SLEEP delays the session (timeout tests).
# FAKE_AGENT_SOLIDS sets the solid count of that measurement (default 1; `none` leaves it out).
# FAKE_AGENT_MEASURE replaces the whole measurement line. Every `*.stl` name in BENCH_PROMPT
# gets an ASCII STL of the same cube. FAKE_AGENT_PROMPT_OUT, if set, receives BENCH_PROMPT.
# Multi-part tasks: every name in BENCH_PARTS gets its own cube model file, except the names
# in FAKE_AGENT_SKIP.
set -eu
if [[ -n "${FAKE_AGENT_PROMPT_OUT:-}" ]]; then printf '%s' "$BENCH_PROMPT" >"$FAKE_AGENT_PROMPT_OUT"; fi
sleep "${FAKE_AGENT_SLEEP:-0}"
solids="${FAKE_AGENT_SOLIDS:-1}"
if [[ "$solids" == none ]]; then solids_field=""; else solids_field="\"solids\":$solids,"; fi

write() { # $1 = file stem, $2 = height in mm
  local files measure session
  files="$(find . ! -type d | sort | tr '\n' ' ')"
  measure="$(printf '{"volume":%s,"bbox":{"min":[0,0,0],"max":[10,10,%s]},"face_types":{"PLANE":6},%s"is_valid":true}' \
    "$((100 * $2))" "$2" "$solids_field")"
  # What the session sees: every `cad` on its PATH, whether FAKE_AGENT_TOOL (a program the
  # test puts beside a foreign `cad`) is reachable, and the text-to-cad environment.
  session="$(printf '# cad: %s\n# tool: %s\n# env: DO_NOT_TRACK=%s CAD_TELEMETRY=%s CAD_UPDATE_CHECK=%s' \
    "$(type -ap cad | tr '\n' ' ')" \
    "$(if [[ -n "${FAKE_AGENT_TOOL:-}" ]] && command -v "$FAKE_AGENT_TOOL" >/dev/null; then echo yes; else echo no; fi)" \
    "${DO_NOT_TRACK:-}" "${CAD_TELEMETRY:-}" "${CAD_UPDATE_CHECK:-}")"
  case "$BENCH_BACKEND" in
    cadai)
      printf '# dir: %s\n# files: %s\n%s\nresult = box(10, 10, %s)\n' "$PWD" "$files" "$session" "$2" >"$1.cad"
      ;;
    build123d)
      printf '# measure: %s\n# dir: %s\n# files: %s\n%s\nfrom build123d import Align, Box\nresult = Box(10, 10, %s, align=Align.MIN)\n' \
        "${FAKE_AGENT_MEASURE:-$measure}" "$PWD" "$files" "$session" "$2" >"$1.py"
      ;;
    text-to-cad)
      # The model script, and its STEP export with the measurement line. FAKE_AGENT_NO_STEP
      # leaves the STEP out.
      printf '# dir: %s\n# files: %s\n%s\nimport build123d as bd\nfrom cad import model\n\n\n@model\ndef part():\n    return bd.Box(10, 10, %s, align=bd.Align.MIN)\n' \
        "$PWD" "$files" "$session" "$2" >"$1.py"
      if [[ -z "${FAKE_AGENT_NO_STEP:-}" ]]; then
        printf '# measure: %s\nISO-10303-21;\nEND-ISO-10303-21;\n' "${FAKE_AGENT_MEASURE:-$measure}" >"$1.step"
      fi
      ;;
  esac
}

cube_stl() { # $1 = file; ASCII STL of the 10 mm cube [0,10]³, outward winding
  local v=(
    "0 0 0|0 10 0|10 10 0" "0 0 0|10 10 0|10 0 0"
    "0 0 10|10 0 10|10 10 10" "0 0 10|10 10 10|0 10 10"
    "0 0 0|10 0 0|10 0 10" "0 0 0|10 0 10|0 0 10"
    "0 10 0|0 10 10|10 10 10" "0 10 0|10 10 10|10 10 0"
    "0 0 0|0 0 10|0 10 10" "0 0 0|0 10 10|0 10 0"
    "10 0 0|10 10 0|10 10 10" "10 0 0|10 10 10|10 0 10"
  )
  local t a b c
  {
    echo "solid cube"
    for t in "${v[@]}"; do
      IFS='|' read -r a b c <<<"$t"
      printf ' facet normal 0 0 0\n  outer loop\n   vertex %s\n   vertex %s\n   vertex %s\n  endloop\n endfacet\n' "$a" "$b" "$c"
    done
    echo "endsolid cube"
  } >"$1"
}

case "$BENCH_SUITE" in
  tasks)
    write model 10
    for part in ${BENCH_PARTS:-}; do
      [[ " ${FAKE_AGENT_SKIP:-} " == *" $part "* ]] || write "$part" 10
    done
    # STL outputs the prompt asks for (BENCH_PROMPT: the prompt bench-agent.sh would send).
    for stl in $(grep -oE '[A-Za-z0-9_.-]+\.stl' <<<"${BENCH_PROMPT:-}" | sort -u); do
      cube_stl "$stl"
    done
    ;;
  modelmania) write phase1 10 && write phase2 20 ;;
esac
# One command (cadai: the skill read; build123d: a script run) and one file change.
case "$BENCH_BACKEND" in
  cadai) command="cad skills show cadai-modeling" output="skill text" ;;
  text-to-cad) command="cad run model.py" output="built" ;;
  *) command="bench-python model.py" output="ok" ;;
esac
# FAKE_AGENT_ROLLOUT (full|short|none): emit a Codex `thread.started` and write the session
# rollout under CODEX_HOME. full: one API call after each of the two calls (cumulative input 30,
# 65, 100); short: the file change is missing; none: no rollout file.
if [[ -n "${FAKE_AGENT_ROLLOUT:-}" ]]; then
  thread="fake-$BENCH_SUITE-$BENCH_BACKEND-$$"
  printf '%s\n' "{\"type\":\"thread.started\",\"thread_id\":\"$thread\"}"
  tokens() { printf '{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":%s}}}}\n' "$1"; }
  call() { printf '{"type":"response_item","payload":{"type":"custom_tool_call","name":"exec","call_id":"%s"}}\n' "$1"; }
  output() { printf '{"type":"response_item","payload":{"type":"custom_tool_call_output","call_id":"%s"}}\n' "$1"; }
  item() { printf '{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"%s"}}}\n' "$1"; }
  case "$FAKE_AGENT_ROLLOUT" in
    full | short)
      dir="${CODEX_HOME:?FAKE_AGENT_ROLLOUT needs CODEX_HOME}/sessions/2099/01/01"
      mkdir -p "$dir"
      {
        printf '{"type":"session_meta","payload":{"id":"%s"}}\n' "$thread"
        call a && item CommandExecution && output a && tokens 30
        call b
        [[ "$FAKE_AGENT_ROLLOUT" == short ]] || item FileChange
        output b && tokens 65
        tokens 100
      } >"$dir/rollout-2099-01-01T00-00-00-$thread.jsonl"
      ;;
  esac
fi
printf '%s\n' '{"type":"turn.started"}' \
  "{\"type\":\"item.completed\",\"item\":{\"id\":\"item_0\",\"type\":\"command_execution\",\"command\":\"/bin/zsh -lc '$command'\",\"aggregated_output\":\"$output\",\"exit_code\":0,\"status\":\"completed\"}}" \
  '{"type":"item.completed","item":{"id":"item_1","type":"file_change","status":"completed"}}' \
  '{"type":"turn.completed","usage":{"input_tokens":100,"output_tokens":20}}'
