#!/usr/bin/env bash
# Fixed-result agent for tests of scripts/bench.sh. Writes a 10 mm cube with one corner at the
# origin (ModelMania Phase 2: 10 × 10 × 20). Each source records the job dir and its files, so
# tests can check isolation. build123d sources carry a `# measure:` line with the analytic
# measurement for a fake BENCH_MEASURE. FAKE_AGENT_SLEEP delays the session (timeout tests).
# FAKE_AGENT_SOLIDS sets the solid count of that measurement (default 1; `none` leaves it out).
# FAKE_AGENT_MEASURE replaces the whole measurement line.
set -eu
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

case "$BENCH_SUITE" in
  tasks) write model 10 ;;
  modelmania) write phase1 10 && write phase2 20 ;;
esac
printf '%s\n' '{"type":"turn.started"}' \
  '{"type":"turn.completed","usage":{"input_tokens":100,"output_tokens":20}}'
