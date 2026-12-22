# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342, 2026-12-19-1101, 2026-12-19-1926, 2026-12-20-1404, 2026-12-20-1932, 2026-12-20-2205, 2026-12-20-2310, 2026-12-21-0009, 2026-12-21-0205, 2026-12-21-0253, 2026-12-21-0327, 2026-12-21-0342, 2026-12-21-1734, 2026-12-21-1817, 2026-12-22-0018, 2026-12-22-0107, 2026-12-22-0153.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| tasks | 109 | 102/109 | 101/109 | 1.01 | 1.03 | 0.90 | 1.03 | 1.00 | 0.91 | 0.80 |
| modelmania | 125 | 150/169 | 133/169 | 1.13 | 1.24 | 0.96 | 1.24 | 1.00 | 1.23 | 1.04 |
| modelmania official | 50 | 64/70 | 60/70 | 1.07 | 1.18 | 0.93 | 1.18 | 1.00 | 1.18 | 1.02 |
| modelmania community | 70 | 75/85 | 63/85 | 1.19 | 1.27 | 0.97 | 1.26 | 1.00 | 1.28 | 1.02 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | – | 1.14 |
| all | 234 | 252/278 | 234/278 | 1.08 | 1.20 | 0.95 | 1.20 | 1.00 | 1.19 | 1.00 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| tasks speaker-wall-mount |  | 6 | 0/6 | 2/6 | 0.00 | 1.14 | 1.05 | 1.14 | 1.00 | 1.30 | 0.94 |
| modelmania 2009 phase1 | official | 5 | 3/5 | 5/5 | 0.60 | 1.75 | 1.17 | 1.74 | 1.00 | 1.62 | 1.29 |
| modelmania 2015 phase1 | community | 5 | 4/5 | 5/5 | 0.80 | 1.79 | 1.45 | 1.79 | 1.00 | 1.59 | 1.30 |
| modelmania 2013 phase1 | official | 5 | 4/5 | 5/5 | 0.80 | 1.74 | 1.21 | 1.73 | 1.00 | 1.55 | 1.22 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | – | 1.26 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2007 phase1 | community | 5 | 5/5 | 5/5 | 1.00 | 1.48 | 1.07 | 1.48 | 1.00 | 1.45 | 1.10 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | – | 1.41 |
| modelmania 2011 phase1 | official | 5 | 5/5 | 5/5 | 1.00 | 1.40 | 1.02 | 1.40 | 1.00 | 1.30 | 1.36 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | – | 1.39 |
| modelmania 2022 phase1 | official | 5 | 4/5 | 4/5 | 1.00 | 1.33 | 1.03 | 1.32 | 1.00 | 1.30 | 1.25 |
| modelmania 2002 phase1 | community | 5 | 3/5 | 3/5 | 1.00 | 1.39 | 0.98 | 1.31 | 1.00 | 1.22 | 0.94 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | – | 1.44 |
| tasks hole_plate |  | 6 | 6/6 | 6/6 | 1.00 | 1.16 | 0.73 | 1.16 | 1.00 | 0.93 | 0.79 |
| tasks rounded_block |  | 7 | 7/7 | 7/7 | 1.00 | 1.16 | 1.13 | 1.16 | 1.00 | 1.07 | 0.85 |
| tasks pipe_elbow |  | 6 | 6/6 | 6/6 | 1.00 | 1.13 | 1.02 | 1.13 | 1.00 | 0.92 | 0.83 |
| tasks face_sketch_block |  | 6 | 6/6 | 6/6 | 1.00 | 1.13 | 0.93 | 1.13 | 1.00 | 0.92 | 0.84 |
| tasks shelled_box |  | 6 | 6/6 | 6/6 | 1.00 | 1.13 | 0.88 | 1.12 | 1.00 | 1.00 | 0.86 |
| tasks slot_plate |  | 6 | 6/6 | 6/6 | 1.00 | 1.12 | 1.01 | 1.12 | 1.00 | 1.25 | 0.84 |
| modelmania 2008 phase1 | community | 5 | 3/5 | 3/5 | 1.00 | 1.12 | 0.86 | 1.12 | 1.00 | 1.08 | 0.79 |
| modelmania 2008 phase2 | community | 5 | 3/5 | 3/5 | 1.00 | 1.12 | 0.86 | 1.12 | 1.00 | 1.08 | 0.79 |
| tasks l_bracket |  | 6 | 6/6 | 6/6 | 1.00 | 1.06 | 0.98 | 1.06 | 1.00 | 1.00 | 0.84 |
| tasks filleted_plate |  | 7 | 7/7 | 7/7 | 1.00 | 1.02 | 1.04 | 1.02 | 1.00 | 1.07 | 0.82 |
| tasks plate_with_holes |  | 7 | 7/7 | 7/7 | 1.00 | 1.02 | 0.94 | 1.02 | 1.00 | 1.00 | 0.85 |
| tasks stepped_shaft |  | 6 | 6/6 | 6/6 | 1.00 | 1.02 | 0.92 | 1.02 | 1.00 | 0.85 | 0.76 |
| modelmania 2025 phase1 | official | 5 | 5/5 | 5/5 | 1.00 | 1.00 | 0.83 | 1.00 | 1.00 | 1.10 | 0.96 |
| modelmania 2025 phase2 | official | 5 | 3/5 | 3/5 | 1.00 | 1.00 | 0.83 | 1.00 | 1.00 | 1.10 | 0.96 |
| modelmania 2001 phase1 | community | 5 | 5/5 | 5/5 | 1.00 | 0.95 | 0.91 | 0.99 | 1.00 | 0.99 | 0.80 |
| modelmania 2024 phase1 | official | 5 | 5/5 | 5/5 | 1.00 | 0.98 | 0.70 | 0.98 | 1.00 | 1.03 | 0.73 |
| tasks pin |  | 7 | 7/7 | 7/7 | 1.00 | 0.95 | 0.93 | 0.95 | 1.00 | 0.67 | 0.76 |
| tasks chamfered_block |  | 7 | 7/7 | 7/7 | 1.00 | 0.94 | 0.82 | 0.94 | 1.00 | 0.73 | 0.73 |
| tasks snapfit_box |  | 4 | 4/4 | 4/4 | 1.00 | 0.93 | 0.80 | 0.93 | 1.00 | 0.83 | 0.73 |
| modelmania 2023 phase1 | official | 5 | 5/5 | 5/5 | 1.00 | 0.92 | 0.83 | 0.92 | 1.00 | 0.93 | 0.94 |
| modelmania 2023 phase2 | official | 5 | 5/5 | 5/5 | 1.00 | 0.92 | 0.83 | 0.92 | 1.00 | 0.93 | 0.94 |
| tasks flanged_bushing |  | 7 | 7/7 | 7/7 | 1.00 | 0.91 | 0.79 | 0.91 | 1.00 | 0.73 | 0.72 |
| tasks l_bracket_countersunk |  | 4 | 4/4 | 4/4 | 1.00 | 0.89 | 0.79 | 0.89 | 1.00 | 0.86 | 0.74 |
| modelmania 2004 phase1 | community | 5 | 5/5 | 5/5 | 1.00 | 0.89 | 0.86 | 0.89 | 1.00 | 1.04 | 0.82 |
| tasks stock |  | 7 | 7/7 | 7/7 | 1.00 | 0.86 | 0.83 | 0.86 | 1.00 | 0.67 | 0.77 |
| modelmania 2014 phase1 | community | 5 | 5/5 | 5/5 | 1.00 | 0.84 | 0.78 | 0.84 | 1.00 | 0.90 | 0.74 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | – | 0.99 |
| modelmania 2016 phase1 | community | 5 | 5/5 | 5/5 | 1.00 | 0.69 | 0.61 | 0.69 | 1.00 | 1.04 | 0.68 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2020 phase1 | community | 5 | 5/5 | 4/5 | 1.25 | 1.82 | 1.00 | 1.82 | 1.00 | 1.70 | 1.61 |
| modelmania 2021 phase1 | community | 5 | 5/5 | 4/5 | 1.25 | 1.33 | 0.99 | 1.33 | 1.00 | 1.29 | 1.30 |
| modelmania 2019 phase1 | official | 5 | 5/5 | 4/5 | 1.25 | 1.13 | 0.86 | 1.13 | 1.00 | 1.25 | 0.84 |
| modelmania 2019 phase2 | community | 5 | 5/5 | 4/5 | 1.25 | 1.13 | 0.86 | 1.13 | 1.00 | 1.25 | 0.84 |
| modelmania 2010 phase1 | official | 5 | 5/5 | 4/5 | 1.25 | 1.00 | 0.89 | 1.00 | 1.00 | 1.04 | 0.87 |
| modelmania 2024 phase2 | official | 5 | 5/5 | 4/5 | 1.25 | 0.98 | 0.70 | 0.98 | 1.00 | 1.03 | 0.73 |
| modelmania 2017 phase2 | community | 5 | 4/5 | 3/5 | 1.33 | 1.43 | 1.09 | 1.43 | 1.00 | 1.62 | 1.07 |
| modelmania 2004 phase2 | community | 5 | 4/5 | 3/5 | 1.33 | 0.89 | 0.86 | 0.89 | 1.00 | 1.04 | 0.82 |
| modelmania 2026 phase1 | official | 5 | 5/5 | 3/5 | 1.67 | 0.78 | 0.73 | 0.78 | 1.00 | 0.98 | 0.69 |
| modelmania 2026 phase2 | official | 5 | 5/5 | 3/5 | 1.67 | 0.78 | 0.73 | 0.78 | 1.00 | 0.98 | 0.69 |
| modelmania 2018 phase2 | community | 5 | 4/5 | 2/5 | 2.00 | 1.57 | 1.10 | 1.57 | 1.00 | 1.43 | 1.55 |
| modelmania 2003 phase1 | community | 5 | 5/5 | 2/5 | 2.50 | 1.73 | 1.23 | 1.72 | 1.00 | 1.63 | 1.24 |
| modelmania 2018 phase1 | community | 5 | 5/5 | 2/5 | 2.50 | 1.57 | 1.10 | 1.57 | 1.00 | 1.43 | 1.55 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | – | 0.65 |
| tasks hose_adapter_m24 |  | 4 | 3/4 | 0/4 | – | 0.77 | 0.51 | 0.77 | 1.00 | 0.70 | 0.54 |
