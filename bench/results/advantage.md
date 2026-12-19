# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | wall |
|---|---|---|---|---|---|---|---|---|---|
| tasks | 30 | 28/30 | 28/30 | 1.00 | 1.19 | 1.04 | 1.19 | 1.00 | 0.90 |
| modelmania | 12 | 12/16 | 12/16 | 1.00 | – | – | 1.27 | 1.00 | 1.08 |
| modelmania community | 2 | 1/2 | 2/2 | 0.50 | – | – | 1.06 | 1.00 | 0.85 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | 1.14 |
| all | 42 | 40/46 | 40/46 | 1.00 | 1.19 | 1.04 | 1.24 | 1.00 | 1.03 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| modelmania 2002 phase1 | community | 1 | 0/1 | 1/1 | 0.00 | – | – | 0.94 | 1.00 | 0.76 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | 1.68 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | 1.26 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | 1.63 |
| tasks face_sketch_block |  | 2 | 2/2 | 2/2 | 1.00 | 1.51 | 1.09 | 1.51 | 1.00 | 0.99 |
| tasks hole_plate |  | 2 | 2/2 | 2/2 | 1.00 | 1.51 | 0.94 | 1.51 | 1.00 | 0.96 |
| tasks pipe_elbow |  | 2 | 2/2 | 2/2 | 1.00 | 1.50 | 1.16 | 1.50 | 1.00 | 1.05 |
| tasks rounded_block |  | 2 | 2/2 | 2/2 | 1.00 | 1.48 | 1.31 | 1.48 | 1.00 | 0.97 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | 1.41 |
| tasks shelled_box |  | 2 | 2/2 | 2/2 | 1.00 | 1.36 | 1.03 | 1.35 | 1.00 | 0.95 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | 1.39 |
| tasks pin |  | 2 | 2/2 | 2/2 | 1.00 | 1.32 | 1.09 | 1.32 | 1.00 | 0.96 |
| tasks l_bracket |  | 2 | 2/2 | 2/2 | 1.00 | 1.31 | 1.17 | 1.31 | 1.00 | 1.04 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | 1.44 |
| tasks stepped_shaft |  | 2 | 2/2 | 2/2 | 1.00 | 1.18 | 1.06 | 1.18 | 1.00 | 0.86 |
| tasks plate_with_holes |  | 2 | 2/2 | 2/2 | 1.00 | 1.16 | 1.27 | 1.16 | 1.00 | 0.97 |
| tasks chamfered_block |  | 2 | 2/2 | 2/2 | 1.00 | 1.16 | 1.24 | 1.16 | 1.00 | 0.90 |
| modelmania 2001 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.11 | 1.00 | 0.90 |
| tasks slot_plate |  | 2 | 2/2 | 2/2 | 1.00 | 1.07 | 0.95 | 1.07 | 1.00 | 0.73 |
| tasks flanged_bushing |  | 2 | 2/2 | 2/2 | 1.00 | 1.04 | 0.90 | 1.03 | 1.00 | 0.81 |
| tasks filleted_plate |  | 2 | 2/2 | 2/2 | 1.00 | 1.01 | 1.18 | 1.02 | 1.00 | 0.85 |
| tasks stock |  | 2 | 2/2 | 2/2 | 1.00 | 1.01 | 1.01 | 1.01 | 1.00 | 1.02 |
| tasks speaker-wall-mount |  | 2 | 0/2 | 0/2 | – | 0.86 | 0.93 | 0.86 | 1.00 | 0.80 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | 0.69 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | 0.99 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | 0.64 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | 0.65 |
