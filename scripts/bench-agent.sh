#!/usr/bin/env bash
# Starts one benchmark agent session in the current directory (the job dir).
# Called by bench_run with BENCH_AGENT (claude|codex|fake), BENCH_SUITE (tasks|modelmania)
# and BENCH_BACKEND (cadai|build123d); BENCH_OUTPUTS (space-separated STL names) for tasks
# with several STL outputs; BENCH_PARTS (space-separated model file stems) for tasks with one
# model file per part. stdout is the session event stream.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"

case "$BENCH_BACKEND" in
  cadai)
    ext=cad
    tool="cadai, a CAD engine with its own model language. Read the skill first: \`cad skills show cadai-modeling\`; \`cad spec <function>\` gives the reference of one function. The model binds the final part to \`result\`."
    if [[ "$BENCH_SUITE" == modelmania ]]; then
      tool="$tool For the drawing, read \`cad skills show cadai-from-drawing\`."
    fi
    ;;
  build123d)
    ext=py
    tool="build123d 0.14 in Python. Run scripts with \`bench-python <file>\`. The script binds the final part to the global \`result\`."
    export PATH="$here/bench-path:$PATH"
    ;;
  *) echo "bench-agent: unknown BENCH_BACKEND $BENCH_BACKEND" >&2; exit 2 ;;
esac

case "$BENCH_SUITE" in
  tasks)
    if [[ -n "${BENCH_PARTS:-}" ]]; then
      files=""
      for part in $BENCH_PARTS; do files="${files:+$files, }$part.$ext"; done
      task="Read prompt.md in this directory and build those parts. Save each part as its own model file in this directory, with exactly these names: $files (one file per part, named after the part). Each file is a complete model that binds its one part to \`result\`."
    elif [[ -n "${BENCH_OUTPUTS:-}" ]]; then
      task="Read prompt.md in this directory and build those parts. Save the model source as model.$ext and export each part as a separate STL file in this directory, with exactly these names: ${BENCH_OUTPUTS// /, }. Each STL file holds one closed solid."
    else
      task="Read prompt.md in this directory and build that part. Save the final model as model.$ext in this directory."
    fi
    ;;
  modelmania)
    task="Read the task file under bench/modelmania/ in this directory and its drawings. Build Phase 1 and save it as phase1.$ext in this directory. Then, if the task has a Phase 2, edit that model for Phase 2 and save it as phase2.$ext."
    ;;
  *) echo "bench-agent: unknown BENCH_SUITE $BENCH_SUITE" >&2; exit 2 ;;
esac
prompt="$task Use $tool Units are mm. Work only in this directory. The host measures your saved files; you do not need to report numbers."

case "$BENCH_AGENT" in
  claude)
    exec claude -p "$prompt" --model "${BENCH_MODEL:-opus}" --permission-mode auto \
      --output-format stream-json --verbose
    ;;
  codex)
    exec codex -p "${CODEX_PROFILE:-central}" exec --approve-for-me --skip-git-repo-check --json "$prompt"
    ;;
  fake) BENCH_PROMPT="$prompt" exec "$here/bench-fake-agent.sh" ;;
  *) echo "bench-agent: BENCH_AGENT must be claude, codex or fake" >&2; exit 2 ;;
esac
