#!/usr/bin/env bash
# Scores the speaker-wall-mount STL outputs in a directory against the task reference.
# Usage: bench/check_speaker_mount.sh <dir> [reference.json]
# Prints the score JSON. Exit 0 = all checks pass, 1 = failures, 2 = usage or reference error.
# The checker (evals/src/speaker_mount.rs) reads only the STL files and reference.json.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
[[ $# -ge 1 ]] || { echo "usage: bench/check_speaker_mount.sh <dir> [reference.json]" >&2; exit 2; }
reference="${2:-$here/tasks/speaker-wall-mount/reference.json}"
exec cargo run -q --manifest-path "$here/../Cargo.toml" -p cad-evals --bin check_speaker_mount -- "$reference" "$1"
