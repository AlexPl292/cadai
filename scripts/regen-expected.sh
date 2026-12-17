#!/usr/bin/env bash
# Regenerates evals/parts/*/expected.json from each part's oracle.py (build123d).
# Expected values come only from the oracle, never from cadai.
# Usage: scripts/regen-expected.sh [part-name ...]   (default: every part)
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "$#" -gt 0 ]; then
  parts=("$@")
else
  parts=()
  for d in evals/parts/*/; do parts+=("$(basename "$d")"); done
fi

for p in "${parts[@]}"; do
  dir="evals/parts/$p"
  if [ ! -f "$dir/oracle.py" ]; then
    echo "regen: $dir/oracle.py not found" >&2
    exit 1
  fi
  tmp="$(mktemp)"
  if uv run --project oracle python oracle/measure.py "$dir/oracle.py" > "$tmp"; then
    cat "$tmp" > "$dir/expected.json"
    rm -f "$tmp"
    echo "regen: $dir/expected.json"
  else
    rm -f "$tmp"
    echo "regen: oracle failed for $p; expected.json unchanged" >&2
    exit 1
  fi
done
