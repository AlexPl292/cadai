# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342, 2026-12-19-1101, 2026-12-19-1926, 2026-12-20-1404, 2026-12-20-1932, 2026-12-20-2205, 2026-12-20-2310, 2026-12-21-0009, 2026-12-21-0205, 2026-12-21-0253.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| tasks | 71 | 66/71 | 67/71 | 0.99 | 1.09 | 0.94 | 1.09 | 1.00 | 1.04 | 0.83 |
| modelmania | 79 | 94/107 | 88/107 | 1.07 | 1.18 | 0.93 | 1.19 | 1.00 | 1.19 | 0.99 |
| modelmania official | 30 | 38/42 | 40/42 | 0.95 | 1.11 | 0.89 | 1.11 | 1.00 | 1.10 | 0.93 |
| modelmania community | 42 | 45/51 | 38/51 | 1.18 | 1.23 | 0.96 | 1.22 | 1.00 | 1.28 | 0.99 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | – | 1.14 |
| all | 150 | 160/178 | 155/178 | 1.03 | 1.16 | 0.93 | 1.18 | 1.00 | 1.17 | 0.97 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| tasks speaker-wall-mount |  | 4 | 0/4 | 2/4 | 0.00 | 0.95 | 0.99 | 0.95 | 1.00 | 1.00 | 0.79 |
| modelmania 2009 phase1 | official | 3 | 1/3 | 3/3 | 0.33 | 1.82 | 1.26 | 1.82 | 1.00 | 1.67 | 1.22 |
| modelmania 2022 phase1 | official | 3 | 2/3 | 3/3 | 0.67 | 1.25 | 1.03 | 1.25 | 1.00 | 1.27 | 1.27 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2015 phase1 | community | 3 | 3/3 | 3/3 | 1.00 | 2.07 | 1.61 | 2.07 | 1.00 | 1.73 | 1.55 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | – | 1.26 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2013 phase1 | official | 3 | 3/3 | 3/3 | 1.00 | 1.67 | 1.08 | 1.66 | 1.00 | 1.54 | 1.14 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | – | 1.41 |
| modelmania 2018 phase2 | community | 3 | 2/3 | 2/3 | 1.00 | 1.39 | 1.00 | 1.39 | 1.00 | 1.34 | 1.49 |
| modelmania 2017 phase2 | community | 3 | 2/3 | 2/3 | 1.00 | 1.37 | 1.07 | 1.36 | 1.00 | 1.67 | 1.02 |
| tasks hole_plate |  | 4 | 4/4 | 4/4 | 1.00 | 1.36 | 0.85 | 1.36 | 1.00 | 1.17 | 0.93 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | – | 1.39 |
| tasks rounded_block |  | 5 | 5/5 | 5/5 | 1.00 | 1.30 | 1.22 | 1.30 | 1.00 | 1.33 | 0.95 |
| tasks pipe_elbow |  | 4 | 4/4 | 4/4 | 1.00 | 1.30 | 1.09 | 1.29 | 1.00 | 1.17 | 0.90 |
| tasks face_sketch_block |  | 4 | 4/4 | 4/4 | 1.00 | 1.29 | 1.02 | 1.29 | 1.00 | 1.17 | 0.94 |
| modelmania 2019 phase1 | official | 3 | 3/3 | 3/3 | 1.00 | 1.28 | 0.92 | 1.28 | 1.00 | 1.41 | 0.91 |
| modelmania 2019 phase2 | community | 3 | 3/3 | 3/3 | 1.00 | 1.28 | 0.92 | 1.28 | 1.00 | 1.41 | 0.91 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | – | 1.44 |
| tasks shelled_box |  | 4 | 4/4 | 4/4 | 1.00 | 1.22 | 0.91 | 1.22 | 1.00 | 1.17 | 0.88 |
| tasks slot_plate |  | 4 | 4/4 | 4/4 | 1.00 | 1.20 | 1.05 | 1.20 | 1.00 | 1.67 | 0.87 |
| tasks l_bracket |  | 4 | 4/4 | 4/4 | 1.00 | 1.20 | 1.14 | 1.20 | 1.00 | 1.33 | 0.93 |
| modelmania 2011 phase1 | official | 3 | 3/3 | 3/3 | 1.00 | 1.19 | 0.98 | 1.19 | 1.00 | 1.08 | 1.10 |
| modelmania 2007 phase1 | community | 3 | 3/3 | 3/3 | 1.00 | 1.13 | 0.88 | 1.13 | 1.00 | 1.22 | 0.89 |
| tasks stepped_shaft |  | 4 | 4/4 | 4/4 | 1.00 | 1.13 | 1.04 | 1.13 | 1.00 | 1.00 | 0.84 |
| tasks filleted_plate |  | 4 | 4/4 | 4/4 | 1.00 | 1.12 | 1.13 | 1.12 | 1.00 | 1.50 | 0.90 |
| tasks plate_with_holes |  | 5 | 5/5 | 5/5 | 1.00 | 1.11 | 1.06 | 1.11 | 1.00 | 1.22 | 0.94 |
| modelmania 2024 phase1 | official | 3 | 3/3 | 3/3 | 1.00 | 1.09 | 0.81 | 1.08 | 1.00 | 1.11 | 0.81 |
| modelmania 2024 phase2 | official | 3 | 3/3 | 3/3 | 1.00 | 1.09 | 0.81 | 1.08 | 1.00 | 1.11 | 0.81 |
| tasks snapfit_box |  | 2 | 2/2 | 2/2 | 1.00 | 1.07 | 0.78 | 1.07 | 1.00 | 1.00 | 0.76 |
| modelmania 2002 phase1 | community | 3 | 2/3 | 2/3 | 1.00 | 1.07 | 0.92 | 1.03 | 1.00 | 1.07 | 0.80 |
| tasks pin |  | 5 | 5/5 | 5/5 | 1.00 | 1.00 | 0.94 | 1.00 | 1.00 | 0.67 | 0.79 |
| tasks chamfered_block |  | 5 | 5/5 | 5/5 | 1.00 | 1.00 | 0.86 | 1.00 | 1.00 | 0.78 | 0.77 |
| modelmania 2004 phase1 | community | 3 | 3/3 | 3/3 | 1.00 | 0.98 | 0.89 | 0.98 | 1.00 | 1.07 | 0.84 |
| modelmania 2014 phase1 | community | 3 | 3/3 | 3/3 | 1.00 | 0.92 | 0.84 | 0.92 | 1.00 | 0.96 | 0.79 |
| tasks flanged_bushing |  | 4 | 4/4 | 4/4 | 1.00 | 0.92 | 0.75 | 0.92 | 1.00 | 0.67 | 0.76 |
| modelmania 2025 phase1 | official | 3 | 3/3 | 3/3 | 1.00 | 0.91 | 0.78 | 0.91 | 1.00 | 0.98 | 0.89 |
| modelmania 2025 phase2 | official | 3 | 2/3 | 2/3 | 1.00 | 0.91 | 0.78 | 0.91 | 1.00 | 0.98 | 0.89 |
| tasks stock |  | 5 | 5/5 | 5/5 | 1.00 | 0.88 | 0.84 | 0.88 | 1.00 | 0.67 | 0.80 |
| tasks l_bracket_countersunk |  | 2 | 2/2 | 2/2 | 1.00 | 0.86 | 0.79 | 0.86 | 1.00 | 0.88 | 0.70 |
| modelmania 2001 phase1 | community | 3 | 3/3 | 3/3 | 1.00 | 0.71 | 0.70 | 0.85 | 1.00 | 0.81 | 0.69 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | – | 0.99 |
| modelmania 2026 phase1 | official | 3 | 3/3 | 3/3 | 1.00 | 0.69 | 0.61 | 0.69 | 1.00 | 0.87 | 0.56 |
| modelmania 2026 phase2 | official | 3 | 3/3 | 3/3 | 1.00 | 0.69 | 0.61 | 0.69 | 1.00 | 0.87 | 0.56 |
| modelmania 2023 phase1 | official | 3 | 3/3 | 3/3 | 1.00 | 0.68 | 0.64 | 0.68 | 1.00 | 0.73 | 0.62 |
| modelmania 2023 phase2 | official | 3 | 3/3 | 3/3 | 1.00 | 0.68 | 0.64 | 0.68 | 1.00 | 0.73 | 0.62 |
| modelmania 2016 phase1 | community | 3 | 3/3 | 3/3 | 1.00 | 0.57 | 0.56 | 0.57 | 1.00 | 1.00 | 0.60 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2020 phase1 | community | 3 | 3/3 | 2/3 | 1.50 | 2.04 | 1.11 | 2.03 | 1.00 | 1.87 | 1.88 |
| modelmania 2003 phase1 | community | 3 | 3/3 | 2/3 | 1.50 | 1.83 | 1.37 | 1.83 | 1.00 | 1.82 | 1.26 |
| modelmania 2021 phase1 | community | 3 | 3/3 | 2/3 | 1.50 | 1.40 | 0.95 | 1.40 | 1.00 | 1.35 | 1.35 |
| modelmania 2018 phase1 | community | 3 | 3/3 | 2/3 | 1.50 | 1.39 | 1.00 | 1.39 | 1.00 | 1.34 | 1.49 |
| modelmania 2010 phase1 | official | 3 | 3/3 | 2/3 | 1.50 | 0.99 | 0.81 | 0.99 | 1.00 | 0.97 | 0.82 |
| modelmania 2008 phase1 | community | 3 | 2/3 | 1/3 | 2.00 | 1.16 | 0.83 | 1.16 | 1.00 | 1.08 | 0.74 |
| modelmania 2008 phase2 | community | 3 | 2/3 | 1/3 | 2.00 | 1.16 | 0.83 | 1.16 | 1.00 | 1.08 | 0.74 |
| modelmania 2004 phase2 | community | 3 | 2/3 | 1/3 | 2.00 | 0.98 | 0.89 | 0.98 | 1.00 | 1.07 | 0.84 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | – | 0.65 |
| tasks hose_adapter_m24 |  | 2 | 1/2 | 0/2 | – | 0.83 | 0.49 | 0.83 | 1.00 | 0.80 | 0.56 |
