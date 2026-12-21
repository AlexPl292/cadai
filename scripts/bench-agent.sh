#!/usr/bin/env bash
# Starts one benchmark agent session in the current directory (the job dir).
# Called by bench_run with BENCH_AGENT (claude|codex|fake), BENCH_SUITE (tasks|modelmania)
# and BENCH_BACKEND (cadai|build123d|text-to-cad); BENCH_OUTPUTS (space-separated STL names)
# for tasks with several STL outputs; BENCH_PARTS (space-separated model file stems) for tasks
# with one model file per part. BENCH_CADAI_BIN is the dir of cadai's `cad` (default
# target/debug), BENCH_T2C_HOME
# the text-to-cad install of scripts/bench-text-to-cad.sh (`bin/cad`, `plugin/`).
# stdout is the session event stream.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"

# Session PATH. cadai and text-to-cad both install a command `cad`, so every inherited PATH
# dir with a `cad` leaves the PATH. Its other programs (e.g. `claude` and `uv` beside
# text-to-cad's `cad` in ~/.local/bin) stay reachable through links in a session bin dir,
# which takes the place of the first such dir (so with two such dirs, the programs of the
# second come before the dirs between them). The job dir's parent belongs to this session
# and the host deletes it with the session.
session_bin="$(dirname "$PWD")/bin"
mkdir -p "$session_bin"
session_path=""
linked=false
IFS=: read -ra inherited <<<"$PATH"
for dir in "${inherited[@]}"; do
  [[ -n "$dir" ]] || continue
  if [[ -f "$dir/cad" && -x "$dir/cad" ]]; then
    for program in "$dir"/*; do
      name="${program##*/}"
      if [[ "$name" != cad && -f "$program" && -x "$program" && ! -e "$session_bin/$name" ]]; then
        ln -s "$program" "$session_bin/$name"
      fi
    done
    if [[ "$linked" == false ]]; then
      session_path="${session_path:+$session_path:}$session_bin"
      linked=true
    fi
  else
    session_path="${session_path:+$session_path:}$dir"
  fi
done

# Per backend: the model file extension, the export the host measures (`step`: a STEP file
# beside each model script), the tool text, and the backend's own `cad` dir.
step=""
read_all=""
case "$BENCH_BACKEND" in
  cadai)
    ext=cad
    # The prompt opens with one shell call for the task and its skills: each extra call
    # re-sends the context.
    if [[ "$BENCH_SUITE" == modelmania ]]; then
      read_all="Read the task, the skill \`cad skills show cadai-modeling\` and the drawing skill \`cad skills show cadai-from-drawing\` in one shell call: \`cat bench/modelmania/task.md; cad skills show cadai-modeling; cad skills show cadai-from-drawing\`."
    else
      read_all="Read the task and the skill \`cad skills show cadai-modeling\` in one shell call: \`cat prompt.md; cad skills show cadai-modeling\`."
    fi
    tool="cadai, a CAD engine with its own model language. \`cad spec <function>\` gives the reference of one function. The model binds the final part to \`result\`."
    export PATH="${BENCH_CADAI_BIN:-$(dirname "$here")/target/debug}:$session_path"
    ;;
  build123d)
    ext=py
    tool="build123d 0.14 in Python. Run scripts with \`bench-python <file>\`. The script binds the final part to the global \`result\`."
    export PATH="$here/bench-path:$session_path"
    ;;
  text-to-cad)
    ext=py
    step=yes
    home="${BENCH_T2C_HOME:?set BENCH_T2C_HOME to the text-to-cad install (scripts/bench-text-to-cad.sh)}"
    tool="text-to-cad: build123d models in Python, run and exported with its \`cad\` command. Follow its \`cad\` skill."
    if [[ "$BENCH_AGENT" == codex ]]; then
      # Codex has no per-session plugin: it reads the plugin's skills from the job dir.
      mkdir -p .agents
      ln -s "$home/plugin/skills" .agents/skills
      tool="$tool The skills are in .agents/skills/ (start with .agents/skills/cad/SKILL.md)."
    fi
    export PATH="$home/bin:$session_path"
    # No telemetry, no self-update (the pinned release), cad's dirs in the home.
    while read -r assignment; do export "${assignment?}"; done < <("$here/bench-text-to-cad.sh" --env "$home")
    ;;
  *) echo "bench-agent: unknown BENCH_BACKEND $BENCH_BACKEND" >&2; exit 2 ;;
esac

# `files a b` lists a.<ext>, b.<ext> (and their STEP exports for text-to-cad).
files() {
  local list="" stem
  for stem in "$@"; do list="${list:+$list, }$stem.$ext"; done
  if [[ -n "$step" ]]; then
    for stem in "$@"; do list="$list, $stem.step"; done
  fi
  printf '%s' "$list"
}
if [[ -n "$step" ]]; then
  each="Each script is a complete model of its one part; export each part as a STEP file named after its script (model.py → model.step)."
else
  each="Each file is a complete model that binds its one part to \`result\`."
fi

case "$BENCH_SUITE" in
  tasks)
    if [[ -n "${BENCH_PARTS:-}" ]]; then
      # shellcheck disable=SC2086 # BENCH_PARTS is a space-separated list
      task="Read prompt.md in this directory and build those parts. Save each part as its own model file in this directory, with exactly these names: $(files $BENCH_PARTS) (one file per part, named after the part). $each"
    elif [[ -n "${BENCH_OUTPUTS:-}" ]]; then
      task="Read prompt.md in this directory and build those parts. Save the model source as model.$ext and export each part as a separate STL file in this directory, with exactly these names: ${BENCH_OUTPUTS// /, }. Each STL file holds one closed solid."
    elif [[ -n "$step" ]]; then
      task="Read prompt.md in this directory and build that part. Save the final model script as model.py and export the part as model.step in this directory."
    else
      task="Read prompt.md in this directory and build that part. Save the final model as model.$ext in this directory."
    fi
    ;;
  modelmania)
    if [[ -n "$step" ]]; then
      task="Read the task file under bench/modelmania/ in this directory and its drawings. Build Phase 1, save the model script as phase1.py and export the part as phase1.step in this directory. Then, if the task has a Phase 2, edit that model for Phase 2, save it as phase2.py and export it as phase2.step."
    else
      task="Read the task file under bench/modelmania/ in this directory and its drawings. Build Phase 1 and save it as phase1.$ext in this directory. Then, if the task has a Phase 2, edit that model for Phase 2 and save it as phase2.$ext."
    fi
    ;;
  *) echo "bench-agent: unknown BENCH_SUITE $BENCH_SUITE" >&2; exit 2 ;;
esac
prompt="${read_all:+$read_all }$task Use $tool Units are mm. Work only in this directory. The host measures your saved files; you do not need to report numbers."

agent() {
  case "$BENCH_AGENT" in
    claude)
      local plugin=()
      if [[ "$BENCH_BACKEND" == text-to-cad ]]; then plugin=(--plugin-dir "$home/plugin"); fi
      claude -p "$prompt" --model "${BENCH_MODEL:-opus}" --permission-mode auto \
        --output-format stream-json --verbose ${plugin[@]+"${plugin[@]}"}
      ;;
    codex)
      codex -p "${CODEX_PROFILE:-central}" exec --approve-for-me --skip-git-repo-check --json "$prompt"
      ;;
    fake) BENCH_PROMPT="$prompt" "$here/bench-fake-agent.sh" ;;
    *) echo "bench-agent: BENCH_AGENT must be claude, codex or fake" >&2; return 2 ;;
  esac
}

if [[ "$BENCH_BACKEND" != text-to-cad ]]; then
  agent
  exit
fi
# text-to-cad: the cad server the session started runs on after the agent; stop it. (A
# session killed at its timeout skips this; the next session's `cad` finds that server.)
status=0
agent || status=$?
"$home/bin/cad" server stop >&2 || true
exit "$status"
