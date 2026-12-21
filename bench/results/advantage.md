# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342, 2026-12-19-1101, 2026-12-19-1926, 2026-12-20-1404, 2026-12-20-1932, 2026-12-20-2205, 2026-12-20-2310, 2026-12-21-0009, 2026-12-21-0205, 2026-12-21-0253, 2026-12-21-0327, 2026-12-21-0342, 2026-12-21-1734, 2026-12-21-1817.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| tasks | 96 | 90/96 | 90/96 | 1.00 | 1.05 | 0.92 | 1.05 | 1.00 | 0.96 | 0.81 |
| modelmania | 102 | 124/138 | 112/138 | 1.11 | 1.21 | 0.95 | 1.22 | 1.00 | 1.22 | 1.02 |
| modelmania official | 40 | 51/56 | 51/56 | 1.00 | 1.15 | 0.93 | 1.15 | 1.00 | 1.15 | 0.98 |
| modelmania community | 56 | 62/68 | 51/68 | 1.22 | 1.25 | 0.97 | 1.24 | 1.00 | 1.28 | 1.01 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | – | 1.14 |
| all | 198 | 214/234 | 202/234 | 1.06 | 1.18 | 0.95 | 1.19 | 1.00 | 1.18 | 0.98 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| tasks speaker-wall-mount |  | 5 | 0/5 | 2/5 | 0.00 | 1.14 | 1.06 | 1.14 | 1.00 | 1.38 | 0.93 |
| modelmania 2009 phase1 | official | 4 | 2/4 | 4/4 | 0.50 | 1.61 | 1.17 | 1.61 | 1.00 | 1.49 | 1.15 |
| modelmania 2013 phase1 | official | 4 | 3/4 | 4/4 | 0.75 | 1.76 | 1.21 | 1.75 | 1.00 | 1.60 | 1.24 |
| modelmania 2022 phase1 | official | 4 | 3/4 | 4/4 | 0.75 | 1.33 | 1.10 | 1.33 | 1.00 | 1.36 | 1.36 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2015 phase1 | community | 4 | 4/4 | 4/4 | 1.00 | 1.98 | 1.54 | 1.98 | 1.00 | 1.71 | 1.41 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | – | 1.26 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | – | 1.41 |
| tasks hole_plate |  | 5 | 5/5 | 5/5 | 1.00 | 1.36 | 0.83 | 1.36 | 1.00 | 1.22 | 0.92 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | – | 1.39 |
| modelmania 2017 phase2 | community | 4 | 3/4 | 3/4 | 1.00 | 1.31 | 1.01 | 1.31 | 1.00 | 1.52 | 0.95 |
| modelmania 2011 phase1 | official | 4 | 4/4 | 4/4 | 1.00 | 1.28 | 1.00 | 1.28 | 1.00 | 1.17 | 1.20 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | – | 1.44 |
| tasks rounded_block |  | 6 | 6/6 | 6/6 | 1.00 | 1.21 | 1.16 | 1.21 | 1.00 | 1.17 | 0.88 |
| modelmania 2002 phase1 | community | 4 | 3/4 | 3/4 | 1.00 | 1.30 | 1.05 | 1.21 | 1.00 | 1.29 | 0.93 |
| tasks face_sketch_block |  | 5 | 5/5 | 5/5 | 1.00 | 1.19 | 0.97 | 1.19 | 1.00 | 1.00 | 0.90 |
| modelmania 2007 phase1 | community | 4 | 4/4 | 4/4 | 1.00 | 1.19 | 0.94 | 1.19 | 1.00 | 1.27 | 0.93 |
| tasks pipe_elbow |  | 6 | 6/6 | 6/6 | 1.00 | 1.13 | 1.02 | 1.13 | 1.00 | 0.92 | 0.83 |
| tasks shelled_box |  | 6 | 6/6 | 6/6 | 1.00 | 1.13 | 0.88 | 1.12 | 1.00 | 1.00 | 0.86 |
| tasks slot_plate |  | 6 | 6/6 | 6/6 | 1.00 | 1.12 | 1.01 | 1.12 | 1.00 | 1.25 | 0.84 |
| tasks l_bracket |  | 6 | 6/6 | 6/6 | 1.00 | 1.06 | 0.98 | 1.06 | 1.00 | 1.00 | 0.84 |
| tasks filleted_plate |  | 6 | 6/6 | 6/6 | 1.00 | 1.06 | 1.06 | 1.06 | 1.00 | 1.17 | 0.85 |
| tasks plate_with_holes |  | 6 | 6/6 | 6/6 | 1.00 | 1.06 | 0.99 | 1.06 | 1.00 | 1.08 | 0.88 |
| tasks stepped_shaft |  | 6 | 6/6 | 6/6 | 1.00 | 1.02 | 0.92 | 1.02 | 1.00 | 0.85 | 0.76 |
| tasks snapfit_box |  | 3 | 3/3 | 3/3 | 1.00 | 0.98 | 0.78 | 0.98 | 1.00 | 0.89 | 0.73 |
| tasks pin |  | 6 | 6/6 | 6/6 | 1.00 | 0.97 | 0.94 | 0.97 | 1.00 | 0.67 | 0.75 |
| tasks chamfered_block |  | 6 | 6/6 | 6/6 | 1.00 | 0.97 | 0.87 | 0.96 | 1.00 | 0.75 | 0.74 |
| modelmania 2025 phase1 | official | 4 | 4/4 | 4/4 | 1.00 | 0.95 | 0.79 | 0.95 | 1.00 | 1.02 | 0.90 |
| modelmania 2025 phase2 | official | 4 | 3/4 | 3/4 | 1.00 | 0.95 | 0.79 | 0.95 | 1.00 | 1.02 | 0.90 |
| tasks flanged_bushing |  | 6 | 6/6 | 6/6 | 1.00 | 0.93 | 0.79 | 0.93 | 1.00 | 0.75 | 0.73 |
| modelmania 2004 phase1 | community | 4 | 4/4 | 4/4 | 1.00 | 0.93 | 0.81 | 0.93 | 1.00 | 0.97 | 0.77 |
| modelmania 2024 phase1 | official | 4 | 4/4 | 4/4 | 1.00 | 0.92 | 0.71 | 0.92 | 1.00 | 0.99 | 0.68 |
| modelmania 2024 phase2 | official | 4 | 4/4 | 4/4 | 1.00 | 0.92 | 0.71 | 0.92 | 1.00 | 0.99 | 0.68 |
| modelmania 2001 phase1 | community | 4 | 4/4 | 4/4 | 1.00 | 0.85 | 0.85 | 0.92 | 1.00 | 0.94 | 0.75 |
| modelmania 2023 phase1 | official | 4 | 4/4 | 4/4 | 1.00 | 0.91 | 0.82 | 0.91 | 1.00 | 0.91 | 0.91 |
| modelmania 2023 phase2 | official | 4 | 4/4 | 4/4 | 1.00 | 0.91 | 0.82 | 0.91 | 1.00 | 0.91 | 0.91 |
| tasks stock |  | 6 | 6/6 | 6/6 | 1.00 | 0.87 | 0.83 | 0.87 | 1.00 | 0.67 | 0.78 |
| tasks l_bracket_countersunk |  | 3 | 3/3 | 3/3 | 1.00 | 0.84 | 0.79 | 0.84 | 1.00 | 0.82 | 0.71 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | – | 0.99 |
| modelmania 2014 phase1 | community | 4 | 4/4 | 4/4 | 1.00 | 0.73 | 0.74 | 0.73 | 1.00 | 0.80 | 0.66 |
| modelmania 2016 phase1 | community | 4 | 4/4 | 4/4 | 1.00 | 0.63 | 0.59 | 0.63 | 1.00 | 1.00 | 0.64 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2020 phase1 | community | 4 | 4/4 | 3/4 | 1.33 | 2.06 | 1.09 | 2.05 | 1.00 | 1.86 | 1.78 |
| modelmania 2021 phase1 | community | 4 | 4/4 | 3/4 | 1.33 | 1.32 | 0.98 | 1.32 | 1.00 | 1.28 | 1.30 |
| modelmania 2019 phase1 | official | 4 | 4/4 | 3/4 | 1.33 | 1.27 | 0.90 | 1.27 | 1.00 | 1.38 | 0.90 |
| modelmania 2019 phase2 | community | 4 | 4/4 | 3/4 | 1.33 | 1.27 | 0.90 | 1.27 | 1.00 | 1.38 | 0.90 |
| modelmania 2010 phase1 | official | 4 | 4/4 | 3/4 | 1.33 | 1.01 | 0.89 | 1.00 | 1.00 | 1.02 | 0.87 |
| modelmania 2026 phase1 | official | 4 | 4/4 | 3/4 | 1.33 | 0.71 | 0.65 | 0.71 | 1.00 | 0.90 | 0.61 |
| modelmania 2026 phase2 | official | 4 | 4/4 | 3/4 | 1.33 | 0.71 | 0.65 | 0.71 | 1.00 | 0.90 | 0.61 |
| modelmania 2018 phase2 | community | 4 | 3/4 | 2/4 | 1.50 | 1.82 | 1.22 | 1.82 | 1.00 | 1.62 | 1.83 |
| modelmania 2008 phase1 | community | 4 | 3/4 | 2/4 | 1.50 | 1.11 | 0.85 | 1.11 | 1.00 | 1.07 | 0.77 |
| modelmania 2008 phase2 | community | 4 | 3/4 | 2/4 | 1.50 | 1.11 | 0.85 | 1.11 | 1.00 | 1.07 | 0.77 |
| modelmania 2004 phase2 | community | 4 | 3/4 | 2/4 | 1.50 | 0.93 | 0.81 | 0.93 | 1.00 | 0.97 | 0.77 |
| modelmania 2018 phase1 | community | 4 | 4/4 | 2/4 | 2.00 | 1.82 | 1.22 | 1.82 | 1.00 | 1.62 | 1.83 |
| modelmania 2003 phase1 | community | 4 | 4/4 | 2/4 | 2.00 | 1.75 | 1.29 | 1.75 | 1.00 | 1.63 | 1.21 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | – | 0.65 |
| tasks hose_adapter_m24 |  | 3 | 2/3 | 0/3 | – | 0.75 | 0.47 | 0.75 | 1.00 | 0.69 | 0.51 |
