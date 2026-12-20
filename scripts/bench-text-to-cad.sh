#!/usr/bin/env bash
# Installs text-to-cad (https://github.com/earthtojake/text-to-cad, MIT) at a pinned release
# for bench sessions of the `text-to-cad` backend, into its own home and nowhere else:
#   <home>/bin/cad    the `cad` command (PyPI `cad`, as `uv tool install cad==X` in its docs)
#   <home>/tools/     uv's tool environments (UV_TOOL_DIR)
#   <home>/plugin/    the agent plugin at the pinned commit (.claude-plugin, skills, LICENSE)
#   <home>/state/, <home>/cache/, <home>/engine/
#                     cad's state, cache (the CAD kernel, ~690 MB) and server dirs
#   <home>/version    the pin; task rows record it as `backend_version`
# The owner's agent apps get no plugin (bench-agent.sh loads it per session), and cad's own
# default dirs stay untouched. The install builds one box, so the kernel download is not
# part of the first session's wall time.
# Idempotent: a home whose `version` matches the pin is left as it is.
# Usage: scripts/bench-text-to-cad.sh <home>
#        scripts/bench-text-to-cad.sh --env <home>   prints the session environment
set -euo pipefail

# The environment of every text-to-cad process: no telemetry, no self-update, cad's dirs in
# the home.
session_env() {
  printf '%s\n' DO_NOT_TRACK=1 CAD_TELEMETRY=0 CAD_UPDATE_CHECK=0 \
    "CAD_STATE_DIR=$1/state" "CAD_CACHE_DIR=$1/cache" "CAD_ENGINE_DIR=$1/engine"
}
if [[ $# -eq 2 && "$1" == --env ]]; then
  session_env "$2"
  exit 0
fi

VERSION=0.11.30
COMMIT=5ee29e3b846ac38c213a012f77926c92edc8de8a # tag v0.11.30
pin="cad $VERSION, plugin $COMMIT"

[[ $# -eq 1 && -n "$1" ]] || { echo "usage: scripts/bench-text-to-cad.sh [--env] <home>" >&2; exit 2; }
home="$1"
if [[ "$(cat "$home/version" 2>/dev/null)" == "$pin" ]]; then
  exit 0
fi
# Replace only an install of this script (a `version` file) or an empty dir, never a dir of
# other files.
if [[ -d "$home" && ! -f "$home/version" && -n "$(ls -A "$home")" ]]; then
  echo "bench-text-to-cad: $home holds files but no text-to-cad install of this script; set BENCH_T2C_HOME to a new or empty dir" >&2
  exit 1
fi
echo "bench-text-to-cad: installing $pin into $home" >&2
rm -rf "$home"
mkdir -p "$home"
while read -r assignment; do export "${assignment?}"; done < <(session_env "$home")
UV_TOOL_DIR="$home/tools" UV_TOOL_BIN_DIR="$home/bin" UV_NO_MODIFY_PATH=1 \
  uv tool install --quiet "cad==$VERSION"

plugin="$home/plugin"
git init -q "$plugin"
git -C "$plugin" remote add origin https://github.com/earthtojake/text-to-cad.git
git -C "$plugin" sparse-checkout set --no-cone /.claude-plugin/ /skills/ /LICENSE /codex.mcp.json
git -C "$plugin" fetch -q --depth 1 origin "$COMMIT"
git -C "$plugin" checkout -q FETCH_HEAD

"$home/bin/cad" --version >&2

# Warm-up: one box through the server and its STEP export (fetches the kernel).
warm="$(mktemp -d)"
printf '%s\n' 'import build123d as bd' 'from cad import step' '' '' '@step("box.step")' \
  'def box():' '    return bd.Box(1, 1, 1)' '' '' 'if __name__ == "__main__":' '    box()' >"$warm/box.py"
trap '"$home/bin/cad" server stop >&2 || true' EXIT
"$home/bin/cad" server start >&2
(cd "$warm" && "$home/bin/cad" run box.py >&2)
"$home/bin/cad" server stop >&2
trap - EXIT
[[ -s "$warm/box.step" ]] || { echo "bench-text-to-cad: the warm-up wrote no STEP" >&2; exit 1; }
rm -rf "$warm"
printf '%s\n' "$pin" >"$home/version"
