# Benchmark tasks

Real-world part prompts used to test cadai end to end (see backlog T009, T012).

Each task: `bench/tasks/<name>/`
- `prompt.md` — the task text exactly as a user gives it. Never edit it to make a task easier.
- `reference.json` — expected values with provenance and tolerance. External oracle: never derived from cadai.

Tasks:
- `speaker-wall-mount` — hard, real: tilted wedge with plane cut, peg with countersunk head, countersunk screw holes, recesses on a tilted face, fillets, shell open to the wall, embossed decor, mirrored variants, STL export. Owner-provided reference.

Datasets:
- `modelmania/` — SOLIDWORKS Model Mania 2000–2026 (drawings fetched locally, official answers with provenance). See `modelmania/README.md`.
