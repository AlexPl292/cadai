#!/usr/bin/env bash
# Fixed-result agent for tests of scripts/bench.sh. Writes a 10 mm cube with one corner at the
# origin (ModelMania Phase 2: 10 × 10 × 20). Each source records the job dir and its files, so
# tests can check isolation. build123d sources carry a `# measure:` line with the analytic
# measurement for a fake BENCH_MEASURE. FAKE_AGENT_SLEEP delays the session (timeout tests).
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
  local files
  files="$(find . ! -type d | sort | tr '\n' ' ')"
  case "$BENCH_BACKEND" in
    cadai)
      printf '# dir: %s\n# files: %s\nresult = box(10, 10, %s)\n' "$PWD" "$files" "$2" >"$1.cad"
      ;;
    build123d)
      local measure
      measure="$(printf '{"volume":%s,"bbox":{"min":[0,0,0],"max":[10,10,%s]},"face_types":{"PLANE":6},%s"is_valid":true}' \
        "$((100 * $2))" "$2" "$solids_field")"
      printf '# measure: %s\n# dir: %s\n# files: %s\nfrom build123d import Align, Box\nresult = Box(10, 10, %s, align=Align.MIN)\n' \
        "${FAKE_AGENT_MEASURE:-$measure}" "$PWD" "$files" "$2" >"$1.py"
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
  *) command="bench-python model.py" output="ok" ;;
esac
printf '%s\n' '{"type":"turn.started"}' \
  "{\"type\":\"item.completed\",\"item\":{\"id\":\"item_0\",\"type\":\"command_execution\",\"command\":\"/bin/zsh -lc '$command'\",\"aggregated_output\":\"$output\",\"exit_code\":0,\"status\":\"completed\"}}" \
  '{"type":"item.completed","item":{"id":"item_1","type":"file_change","status":"completed"}}' \
  '{"type":"turn.completed","usage":{"input_tokens":100,"output_tokens":20}}'
