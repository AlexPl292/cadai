#!/usr/bin/env bash
# Measures a build123d benchmark script with the oracle; prints the measure.py JSON.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
exec uv run -q --project "$repo/oracle" python "$repo/oracle/measure.py" "$1"
