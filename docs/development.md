# Development

Goals and architecture: [vision.md](vision.md). Agent workflow: [AGENTS.md](../AGENTS.md).

## Build from scratch (macOS)

1. Install the C++ toolchain: `xcode-select --install`
2. Install Rust stable: `curl https://sh.rustup.rs -sSf | sh`
3. Install OCCT: `brew install opencascade` (other location: set `OCCT_PREFIX`)
4. In the repo root, build: `cargo build --workspace`
5. Run the quality gate: `scripts/gate.sh`

## Oracle (expected values for checks)

`oracle/` holds an independent reference: build123d, pinned in `oracle/uv.lock`. It is not part of the gate.

1. Install `uv`: `brew install uv`
2. Self-test: `cd oracle && uv run pytest`
3. Measure a part: `uv run measure.py <script.py> [--step out.step]`. The script binds the part to `result`; the output is JSON (volume, area, bbox, counts, validity, face types).

## GBNF check (constrained-decoding grammar)

`grammar/check/` runs `grammar/cad.gbnf` under llama.cpp's own GBNF engine (`test-gbnf-validator`, pinned commit in `grammar/check/llama_gbnf.py`). It is not part of the gate.

- Run: `cd grammar/check && uv run pytest`. The first run downloads llama.cpp and builds the validator into `grammar/check/.cache/` (needs network and a C++ compiler, ~30 s); later runs take under a second.
- It accepts every `grammar/examples/*.cad` and rejects every `grammar/invalid/*.cad`. The gate test `grammar_invalid_programs_are_parse_errors` checks that the cadai parser rejects the same invalid programs.
- After a change to the language syntax, update `grammar/cad.gbnf` and add the new syntax to an example.

## Checks and time

A measured time grows with the machine's load: wall time, and also CPU time (shared cores, efficiency cores; ~1.8× seen). So no check compares a measured time with a fixed limit. `crates/cad-kernel/tests/checks_without_clocks.rs` scans the test sources for clocks and for waits without the guard.

- **Speed**: count the work that the defect multiplies. Counters in `cad_kernel`: `testing::boolean_runs`, `testing::integration_rules`, `testing::long_calls(op)`, `testing::refused_stops`, `analyzer_runs`. Put the defect back once, and set the limit between the two counts.
- **Time window**: `testing::inject_window_end_at(op, n)` ends the window in kernel call `n`. Then assert with `long_calls` that no later call ran.
- **Hang**: wait with `testing::HANG_GUARD` (300 s). It only separates work that ends in seconds from work that never ends.
- **A real window around real work**: scale the window by a run timed right before it.
- **Gate hang guard**: `scripts/gate.sh` runs `cargo test` through `scripts/test-hang-guard.sh`. A test binary that runs longer than `CADAI_TEST_HANG_LIMIT` (default 1200 s) is killed, and the gate ends red with the binary and its unfinished tests. It is the gate's `HANG_GUARD`, not a check of speed: the limit is far above the slowest binary on a loaded machine, so it only ends a run that never ends (with `CADAI_LIFT_TIME_LIMITS=1` a kernel loop runs forever). Checked by `gate_hang_guard` with a fake binary and a 1 s limit. The checks set the test hook `CADAI_TEST_HANG_START_FILE`: the limit counts only once the fake binary has created that file after its result lines. The guard kills the binary before it reads the finished tests from the log, so no printed result line is lost.

| Check (file in `crates/*/tests`, `evals/tests`, `oracle/tests`) | Guards against | Measure |
|---|---|---|
| `pattern_single_boolean`, `union_all` | a pattern fused copy by copy (T144) | boolean runs |
| `grid_plate_one_check`, `validity_once` | several analyzer runs per result (T163) | analyzer runs |
| `unmeshable_fillet` | a face check that triangulates more than the changed faces, or more than once per result (T211) | triangulation runs and faces (`testing::fillet_triangulations`) |
| `draft_round_end_seam` | a draft that tries seam places without a bound or outside its time limit (T221) | draft builds (`testing::draft_builds`); hang or window end in build n |
| `slow_shell` | area and volume integrals that split noise (T113) | integration rules |
| `area_budget`, `precise_area` | area integral without a work bound (T067) | integration rules |
| `test_measure.py` (`offset_faces_area_in_time`) | the same in the oracle (T121) | integration rules |
| `mixed_fix_tried`, `mixed_one_statement`, `fail_together_two_steps`, `fillet_blocked_corner` | fillet or chamfer trials outside the time window | window end in call n, calls that ran |
| `fillet_probe_hang` | a hanging trial reported as a timeout (T191) | window end in call n, calls that ran |
| `test_measure.py` (`blend_rib_area_finishes`) | the oracle's area integral that does not end (T067) | hang guard |
| `deadline`, `deadline_eval` | a long operation that the window does not stop (T138) | hang guard; calls that ran; one lower bound on time; one window scaled by a calibration run |
| `deadline_lock` | a stop that leaves a lock held, or waits long for a safe point (T194) | hang guard; refused stops |
| `deadline_window` | a stop that leaves the guard before its watchdog has ended (T225) | a stop attempt held in one window of the guard (`testing::inject_stop_at`); running watchdogs (`testing::live_watchdogs`) |
| `timeout` | a stopped `cad` that does not exit (T194) | hang guard; window scaled by a calibration run |
| `self_check_load` | a test stall that reaches other threads (T205) | hang guard |
| `slice`, `mcp_slice` | a slicer that outlives its timeout | the slicer's end marker |
| `bench_run` | an agent that outlives its timeout | hang guard |
| `view` | a late reload (T190) | the server's read interval; hang guard |
| `draft_hang`, `draft_hang_angle`, `lifted_limits`, `coincident_booleans`, `contact_by_earlier_fillet`, `edge_convexity`, `mixed_convexity_loop`, `sliver_cause`, `sliver_split` | a kernel loop | hang guard |

## README example image

The first model in `README.md` equals `docs/img/bracket.cad` (a test checks it). After a change, regenerate the image:

```sh
cad export docs/img/bracket.cad docs/img/bracket.png --view iso
```
