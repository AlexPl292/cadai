#!/usr/bin/env bash
# The single quality gate. Every commit must pass it.
set -euo pipefail
cd "$(dirname "$0")/.."
# The time limits that no caller sets never run out, so no check depends on the machine's
# load (cad_kernel::deadline::limits_lifted). A check that tests a limit forces it.
export CADAI_LIFT_TIME_LIMITS=1

echo "== fmt"
cargo fmt --all --check
echo "== clippy"
cargo clippy --workspace --all-targets -- -D warnings
echo "== test"
scripts/test-hang-guard.sh cargo test --workspace
echo "== evals"
cargo run -q -p cad-evals
echo "== gate green"
