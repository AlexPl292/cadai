# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342, 2026-12-19-1101, 2026-12-19-1926, 2026-12-20-1404, 2026-12-20-1932, 2026-12-20-2205, 2026-12-20-2310, 2026-12-21-0009, 2026-12-21-0205, 2026-12-21-0253, 2026-12-21-0327, 2026-12-21-0342, 2026-12-21-1734, 2026-12-21-1817, 2026-12-22-0018, 2026-12-22-0107, 2026-12-22-0153, 2026-12-22-0308, 2026-12-22-0327, 2026-12-22-0435, 2026-12-22-0525, 2026-12-22-0624, 2026-12-22-0732, 2026-12-22-0830, 2026-12-22-0847.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| tasks | 156 | 146/156 | 143/156 | 1.02 | 0.96 | 0.86 | 0.96 | 1.00 | 0.83 | 0.75 |
| modelmania | 174 | 205/234 | 183/234 | 1.12 | 1.19 | 0.92 | 1.20 | 1.00 | 1.19 | 0.99 |
| modelmania official | 70 | 90/98 | 84/98 | 1.07 | 1.11 | 0.89 | 1.11 | 1.00 | 1.12 | 0.95 |
| modelmania community | 101 | 104/122 | 89/122 | 1.17 | 1.23 | 0.94 | 1.22 | 1.00 | 1.23 | 0.99 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | – | 1.14 |
| all | 330 | 351/390 | 326/390 | 1.08 | 1.15 | 0.91 | 1.16 | 1.00 | 1.13 | 0.95 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| tasks speaker-wall-mount |  | 9 | 0/9 | 3/9 | 0.00 | 1.09 | 1.02 | 1.09 | 1.00 | 1.15 | 0.91 |
| modelmania 2009 phase1 | official | 7 | 4/7 | 6/7 | 0.67 | 1.42 | 1.07 | 1.41 | 1.00 | 1.33 | 1.08 |
| modelmania 2021 phase1 | community | 7 | 5/7 | 6/7 | 0.83 | 1.28 | 0.96 | 1.27 | 1.00 | 1.26 | 1.21 |
| modelmania 2013 phase1 | official | 7 | 6/7 | 7/7 | 0.86 | 1.58 | 1.12 | 1.58 | 1.00 | 1.44 | 1.09 |
| modelmania 2015 phase1 | community | 7 | 6/7 | 7/7 | 0.86 | 1.53 | 1.35 | 1.53 | 1.00 | 1.46 | 1.18 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | – | 1.26 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2007 phase1 | community | 7 | 7/7 | 7/7 | 1.00 | 1.60 | 1.11 | 1.60 | 1.00 | 1.53 | 1.20 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | – | 1.41 |
| modelmania 2011 phase1 | official | 7 | 7/7 | 7/7 | 1.00 | 1.34 | 0.95 | 1.34 | 1.00 | 1.28 | 1.30 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | – | 1.39 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | – | 1.44 |
| modelmania 2008 phase1 | community | 7 | 4/7 | 4/7 | 1.00 | 1.23 | 0.94 | 1.23 | 1.00 | 1.19 | 0.89 |
| modelmania 2008 phase2 | community | 7 | 4/7 | 4/7 | 1.00 | 1.23 | 0.94 | 1.23 | 1.00 | 1.19 | 0.89 |
| modelmania 2025 phase1 | official | 7 | 7/7 | 7/7 | 1.00 | 1.21 | 1.01 | 1.21 | 1.00 | 1.21 | 1.22 |
| modelmania 2002 phase1 | community | 8 | 5/8 | 5/8 | 1.00 | 1.17 | 0.87 | 1.15 | 1.00 | 1.07 | 0.86 |
| modelmania 2022 phase1 | official | 7 | 6/7 | 6/7 | 1.00 | 1.13 | 0.92 | 1.13 | 1.00 | 1.13 | 1.02 |
| tasks shelled_box |  | 9 | 9/9 | 9/9 | 1.00 | 1.08 | 0.83 | 1.08 | 1.00 | 0.95 | 0.79 |
| tasks rounded_block |  | 9 | 9/9 | 9/9 | 1.00 | 1.08 | 1.07 | 1.08 | 1.00 | 0.95 | 0.81 |
| tasks hole_plate |  | 9 | 9/9 | 9/9 | 1.00 | 1.05 | 0.71 | 1.05 | 1.00 | 0.83 | 0.76 |
| tasks pipe_elbow |  | 9 | 9/9 | 9/9 | 1.00 | 1.02 | 0.95 | 1.02 | 1.00 | 0.81 | 0.79 |
| tasks slot_plate |  | 9 | 9/9 | 9/9 | 1.00 | 1.02 | 0.98 | 1.02 | 1.00 | 1.00 | 0.78 |
| tasks face_sketch_block |  | 9 | 9/9 | 9/9 | 1.00 | 1.02 | 0.88 | 1.02 | 1.00 | 0.81 | 0.80 |
| tasks l_bracket |  | 9 | 9/9 | 9/9 | 1.00 | 0.98 | 0.94 | 0.98 | 1.00 | 0.86 | 0.77 |
| tasks filleted_plate |  | 9 | 9/9 | 9/9 | 1.00 | 0.97 | 1.00 | 0.97 | 1.00 | 0.95 | 0.78 |
| tasks stepped_shaft |  | 9 | 9/9 | 9/9 | 1.00 | 0.95 | 0.91 | 0.95 | 1.00 | 0.77 | 0.73 |
| tasks plate_with_holes |  | 9 | 9/9 | 9/9 | 1.00 | 0.95 | 0.87 | 0.95 | 1.00 | 0.86 | 0.76 |
| modelmania 2024 phase1 | official | 7 | 7/7 | 7/7 | 1.00 | 0.93 | 0.67 | 0.93 | 1.00 | 0.98 | 0.68 |
| modelmania 2024 phase2 | official | 7 | 6/7 | 6/7 | 1.00 | 0.93 | 0.67 | 0.93 | 1.00 | 0.98 | 0.68 |
| tasks pin |  | 9 | 9/9 | 9/9 | 1.00 | 0.92 | 0.92 | 0.92 | 1.00 | 0.67 | 0.74 |
| tasks snapfit_box |  | 7 | 7/7 | 7/7 | 1.00 | 0.92 | 0.82 | 0.91 | 1.00 | 0.81 | 0.72 |
| tasks chamfered_block |  | 9 | 9/9 | 9/9 | 1.00 | 0.91 | 0.82 | 0.91 | 1.00 | 0.71 | 0.72 |
| tasks l_bracket_countersunk |  | 7 | 7/7 | 7/7 | 1.00 | 0.90 | 0.80 | 0.90 | 1.00 | 0.83 | 0.73 |
| tasks flanged_bushing |  | 9 | 9/9 | 9/9 | 1.00 | 0.89 | 0.80 | 0.89 | 1.00 | 0.71 | 0.70 |
| tasks stock |  | 9 | 9/9 | 9/9 | 1.00 | 0.85 | 0.80 | 0.85 | 1.00 | 0.67 | 0.73 |
| modelmania 2023 phase1 | official | 7 | 7/7 | 7/7 | 1.00 | 0.81 | 0.74 | 0.81 | 1.00 | 0.86 | 0.81 |
| modelmania 2023 phase2 | official | 7 | 7/7 | 7/7 | 1.00 | 0.81 | 0.74 | 0.81 | 1.00 | 0.86 | 0.81 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | – | 0.99 |
| modelmania 2016 phase1 | community | 7 | 7/7 | 7/7 | 1.00 | 0.73 | 0.65 | 0.73 | 1.00 | 1.01 | 0.71 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2001 phase1 | community | 8 | 8/8 | 7/8 | 1.14 | 1.08 | 0.90 | 1.08 | 1.00 | 1.08 | 0.80 |
| modelmania 2020 phase1 | community | 7 | 7/7 | 6/7 | 1.17 | 1.80 | 1.00 | 1.79 | 1.00 | 1.67 | 1.63 |
| modelmania 2010 phase1 | official | 7 | 7/7 | 6/7 | 1.17 | 0.98 | 0.86 | 0.98 | 1.00 | 1.02 | 0.84 |
| modelmania 2019 phase1 | official | 7 | 7/7 | 6/7 | 1.17 | 0.94 | 0.82 | 0.94 | 1.00 | 1.08 | 0.75 |
| modelmania 2019 phase2 | community | 7 | 7/7 | 6/7 | 1.17 | 0.94 | 0.82 | 0.94 | 1.00 | 1.08 | 0.75 |
| modelmania 2014 phase1 | community | 7 | 7/7 | 6/7 | 1.17 | 0.87 | 0.75 | 0.87 | 1.00 | 0.95 | 0.71 |
| modelmania 2004 phase1 | community | 7 | 7/7 | 6/7 | 1.17 | 0.79 | 0.80 | 0.79 | 1.00 | 0.95 | 0.75 |
| modelmania 2025 phase2 | official | 7 | 5/7 | 4/7 | 1.25 | 1.21 | 1.01 | 1.21 | 1.00 | 1.21 | 1.22 |
| modelmania 2004 phase2 | community | 7 | 5/7 | 4/7 | 1.25 | 0.79 | 0.80 | 0.79 | 1.00 | 0.95 | 0.75 |
| modelmania 2003 phase1 | community | 8 | 7/8 | 5/8 | 1.40 | 1.59 | 1.07 | 1.59 | 1.00 | 1.43 | 1.12 |
| modelmania 2017 phase2 | community | 7 | 6/7 | 4/7 | 1.50 | 1.41 | 1.03 | 1.40 | 1.00 | 1.56 | 1.04 |
| modelmania 2026 phase1 | official | 7 | 7/7 | 4/7 | 1.75 | 0.78 | 0.74 | 0.78 | 1.00 | 0.98 | 0.71 |
| modelmania 2026 phase2 | official | 7 | 7/7 | 4/7 | 1.75 | 0.78 | 0.74 | 0.78 | 1.00 | 0.98 | 0.71 |
| modelmania 2018 phase1 | community | 7 | 7/7 | 3/7 | 2.33 | 1.41 | 0.99 | 1.41 | 1.00 | 1.34 | 1.36 |
| modelmania 2018 phase2 | community | 7 | 5/7 | 2/7 | 2.50 | 1.41 | 0.99 | 1.41 | 1.00 | 1.34 | 1.36 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | – | 0.65 |
| tasks hose_adapter_m24 |  | 7 | 6/7 | 0/7 | – | 0.66 | 0.43 | 0.66 | 1.00 | 0.57 | 0.45 |
