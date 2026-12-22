# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342, 2026-12-19-1101, 2026-12-19-1926, 2026-12-20-1404, 2026-12-20-1932, 2026-12-20-2205, 2026-12-20-2310, 2026-12-21-0009, 2026-12-21-0205, 2026-12-21-0253, 2026-12-21-0327, 2026-12-21-0342, 2026-12-21-1734, 2026-12-21-1817, 2026-12-22-0018, 2026-12-22-0107, 2026-12-22-0153, 2026-12-22-0308, 2026-12-22-0327, 2026-12-22-0435, 2026-12-22-0525, 2026-12-22-0624, 2026-12-22-0732, 2026-12-22-0830, 2026-12-22-0847, 2026-12-22-1009, 2026-12-22-1134, 2026-12-22-1320, 2026-12-22-1406.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| tasks | 166 | 156/166 | 153/166 | 1.02 | 0.97 | 0.88 | 0.97 | 1.00 | 0.84 | 0.76 |
| modelmania | 194 | 229/262 | 204/262 | 1.12 | 1.31 | 1.02 | 1.31 | 1.37 | 1.22 | 1.04 |
| modelmania official | 80 | 102/112 | 93/112 | 1.10 | 1.38 | 1.06 | 1.38 | 1.59 | 1.21 | 1.06 |
| modelmania community | 112 | 116/136 | 101/136 | 1.15 | 1.26 | 0.99 | 1.25 | 1.17 | 1.23 | 1.01 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | – | 1.14 |
| all | 360 | 385/428 | 357/428 | 1.08 | 1.25 | 1.00 | 1.25 | 1.23 | 1.16 | 1.00 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| tasks speaker-wall-mount |  | 9 | 0/9 | 3/9 | 0.00 | 1.09 | 1.02 | 1.09 | 1.00 | 1.15 | 0.91 |
| modelmania 2009 phase1 | official | 8 | 5/8 | 7/8 | 0.71 | 1.37 | 1.02 | 1.37 | 1.00 | 1.30 | 1.01 |
| modelmania 2021 phase1 | community | 8 | 5/8 | 7/8 | 0.71 | 1.36 | 1.05 | 1.35 | 1.24 | 1.28 | 1.20 |
| modelmania 2015 phase1 | community | 8 | 7/8 | 8/8 | 0.88 | 1.52 | 1.33 | 1.52 | 1.00 | 1.46 | 1.18 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | – | 1.26 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2024 phase1 | official | 8 | 8/8 | 8/8 | 1.00 | 1.53 | 0.93 | 1.52 | 2.08 | 1.17 | 0.84 |
| modelmania 2024 phase2 | official | 8 | 7/8 | 7/8 | 1.00 | 1.53 | 0.93 | 1.52 | 2.08 | 1.17 | 0.84 |
| modelmania 2007 phase1 | community | 8 | 8/8 | 8/8 | 1.00 | 1.52 | 1.08 | 1.52 | 1.00 | 1.47 | 1.15 |
| modelmania 2013 phase1 | official | 8 | 7/8 | 7/8 | 1.00 | 1.47 | 1.09 | 1.47 | 1.00 | 1.35 | 1.02 |
| modelmania 2025 phase1 | official | 8 | 8/8 | 8/8 | 1.00 | 1.43 | 1.42 | 1.43 | 1.41 | 1.26 | 1.34 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | – | 1.41 |
| modelmania 2011 phase1 | official | 8 | 8/8 | 8/8 | 1.00 | 1.39 | 0.97 | 1.39 | 1.00 | 1.32 | 1.43 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | – | 1.39 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | – | 1.44 |
| modelmania 2008 phase1 | community | 8 | 5/8 | 5/8 | 1.00 | 1.24 | 0.93 | 1.24 | 1.00 | 1.18 | 0.89 |
| modelmania 2008 phase2 | community | 8 | 5/8 | 5/8 | 1.00 | 1.24 | 0.93 | 1.24 | 1.00 | 1.18 | 0.89 |
| modelmania 2010 phase1 | official | 8 | 7/8 | 7/8 | 1.00 | 1.18 | 0.92 | 1.18 | 1.00 | 1.18 | 1.25 |
| modelmania 2002 phase1 | community | 8 | 5/8 | 5/8 | 1.00 | 1.17 | 0.87 | 1.15 | 1.00 | 1.07 | 0.86 |
| tasks shelled_box |  | 10 | 10/10 | 10/10 | 1.00 | 1.13 | 0.89 | 1.13 | 1.08 | 1.00 | 0.81 |
| tasks rounded_block |  | 10 | 10/10 | 10/10 | 1.00 | 1.07 | 1.17 | 1.07 | 1.00 | 0.96 | 0.82 |
| modelmania 2022 phase1 | official | 8 | 6/8 | 6/8 | 1.00 | 1.06 | 0.72 | 1.06 | 0.91 | 1.09 | 0.93 |
| tasks hole_plate |  | 9 | 9/9 | 9/9 | 1.00 | 1.05 | 0.71 | 1.05 | 1.00 | 0.83 | 0.76 |
| tasks slot_plate |  | 10 | 10/10 | 10/10 | 1.00 | 1.03 | 0.99 | 1.03 | 1.00 | 1.00 | 0.80 |
| tasks pipe_elbow |  | 9 | 9/9 | 9/9 | 1.00 | 1.02 | 0.95 | 1.02 | 1.00 | 0.81 | 0.79 |
| tasks face_sketch_block |  | 9 | 9/9 | 9/9 | 1.00 | 1.02 | 0.88 | 1.02 | 1.00 | 0.81 | 0.80 |
| tasks l_bracket |  | 10 | 10/10 | 10/10 | 1.00 | 0.99 | 1.00 | 0.99 | 1.00 | 0.87 | 0.79 |
| tasks plate_with_holes |  | 10 | 10/10 | 10/10 | 1.00 | 0.96 | 0.87 | 0.96 | 1.00 | 0.88 | 0.76 |
| tasks stepped_shaft |  | 9 | 9/9 | 9/9 | 1.00 | 0.95 | 0.91 | 0.95 | 1.00 | 0.77 | 0.73 |
| tasks pin |  | 10 | 10/10 | 10/10 | 1.00 | 0.94 | 0.97 | 0.94 | 1.00 | 0.70 | 0.75 |
| tasks filleted_plate |  | 10 | 10/10 | 10/10 | 1.00 | 0.94 | 0.97 | 0.94 | 0.92 | 0.92 | 0.78 |
| tasks chamfered_block |  | 10 | 10/10 | 10/10 | 1.00 | 0.93 | 0.88 | 0.93 | 1.00 | 0.74 | 0.72 |
| tasks snapfit_box |  | 7 | 7/7 | 7/7 | 1.00 | 0.92 | 0.82 | 0.91 | 1.00 | 0.81 | 0.72 |
| tasks flanged_bushing |  | 10 | 10/10 | 10/10 | 1.00 | 0.91 | 0.85 | 0.91 | 1.00 | 0.74 | 0.71 |
| tasks l_bracket_countersunk |  | 7 | 7/7 | 7/7 | 1.00 | 0.90 | 0.80 | 0.90 | 1.00 | 0.83 | 0.73 |
| tasks stock |  | 10 | 10/10 | 10/10 | 1.00 | 0.88 | 0.84 | 0.88 | 1.00 | 0.70 | 0.74 |
| modelmania 2004 phase2 | community | 8 | 5/8 | 5/8 | 1.00 | 0.85 | 0.81 | 0.85 | 1.00 | 0.91 | 0.78 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | – | 0.99 |
| modelmania 2016 phase1 | community | 8 | 8/8 | 8/8 | 1.00 | 0.73 | 0.64 | 0.73 | 1.00 | 0.99 | 0.71 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2020 phase1 | community | 8 | 8/8 | 7/8 | 1.14 | 1.82 | 1.32 | 1.81 | 1.48 | 1.68 | 1.69 |
| modelmania 2023 phase1 | official | 8 | 8/8 | 7/8 | 1.14 | 1.74 | 1.25 | 1.73 | 2.77 | 1.16 | 1.10 |
| modelmania 2023 phase2 | official | 8 | 8/8 | 7/8 | 1.14 | 1.74 | 1.25 | 1.73 | 2.77 | 1.16 | 1.10 |
| modelmania 2019 phase1 | official | 8 | 8/8 | 7/8 | 1.14 | 1.26 | 1.14 | 1.25 | 1.59 | 1.18 | 0.89 |
| modelmania 2019 phase2 | community | 8 | 8/8 | 7/8 | 1.14 | 1.26 | 1.14 | 1.25 | 1.59 | 1.18 | 0.89 |
| modelmania 2001 phase1 | community | 8 | 8/8 | 7/8 | 1.14 | 1.08 | 0.90 | 1.08 | 1.00 | 1.08 | 0.80 |
| modelmania 2004 phase1 | community | 8 | 8/8 | 7/8 | 1.14 | 0.85 | 0.81 | 0.85 | 1.00 | 0.91 | 0.78 |
| modelmania 2014 phase1 | community | 8 | 8/8 | 7/8 | 1.14 | 0.83 | 0.72 | 0.83 | 1.00 | 0.91 | 0.71 |
| modelmania 2003 phase1 | community | 8 | 7/8 | 5/8 | 1.40 | 1.59 | 1.07 | 1.59 | 1.00 | 1.43 | 1.12 |
| modelmania 2017 phase2 | community | 8 | 7/8 | 5/8 | 1.40 | 1.43 | 1.06 | 1.43 | 1.00 | 1.57 | 1.08 |
| modelmania 2025 phase2 | official | 8 | 6/8 | 4/8 | 1.50 | 1.43 | 1.42 | 1.43 | 1.41 | 1.26 | 1.34 |
| modelmania 2026 phase1 | official | 8 | 8/8 | 5/8 | 1.60 | 1.10 | 0.93 | 1.10 | 1.69 | 1.08 | 0.81 |
| modelmania 2026 phase2 | official | 8 | 8/8 | 5/8 | 1.60 | 1.10 | 0.93 | 1.10 | 1.69 | 1.08 | 0.81 |
| modelmania 2018 phase1 | community | 8 | 8/8 | 3/8 | 2.67 | 1.49 | 1.05 | 1.48 | 1.00 | 1.39 | 1.45 |
| modelmania 2018 phase2 | community | 8 | 6/8 | 2/8 | 3.00 | 1.49 | 1.05 | 1.48 | 1.00 | 1.39 | 1.45 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | – | 0.65 |
| tasks hose_adapter_m24 |  | 7 | 6/7 | 0/7 | – | 0.66 | 0.43 | 0.66 | 1.00 | 0.57 | 0.45 |
