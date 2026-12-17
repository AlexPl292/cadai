#!/usr/bin/env bash
# The single quality gate. Every commit must pass it.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== fmt"
cargo fmt --all --check
echo "== clippy"
cargo clippy --workspace --all-targets -- -D warnings
echo "== test"
cargo test --workspace
echo "== gate green"
