# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342, 2026-12-19-1101, 2026-12-19-1926, 2026-12-20-1404, 2026-12-20-1932, 2026-12-20-2205, 2026-12-20-2310.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| tasks | 58 | 54/58 | 55/58 | 0.98 | 1.13 | 0.97 | 1.13 | 1.00 | 1.15 | 0.85 |
| modelmania | 56 | 66/76 | 63/76 | 1.05 | 1.29 | 0.95 | 1.28 | 1.00 | 1.24 | 1.03 |
| modelmania official | 20 | 25/28 | 26/28 | 0.96 | 1.18 | 0.93 | 1.18 | 1.00 | 1.13 | 0.99 |
| modelmania community | 28 | 30/34 | 27/34 | 1.11 | 1.38 | 0.97 | 1.34 | 1.00 | 1.38 | 1.02 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | – | 1.14 |
| all | 114 | 120/134 | 118/134 | 1.02 | 1.25 | 0.96 | 1.26 | 1.00 | 1.23 | 1.00 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| tasks speaker-wall-mount |  | 3 | 0/3 | 1/3 | 0.00 | 1.01 | 1.00 | 1.01 | 1.00 | 1.50 | 0.82 |
| modelmania 2009 phase1 | official | 2 | 1/2 | 2/2 | 0.50 | 1.69 | 1.29 | 1.69 | 1.00 | 1.54 | 1.17 |
| modelmania 2018 phase2 | community | 2 | 1/2 | 2/2 | 0.50 | 1.41 | 1.01 | 1.41 | 1.00 | 1.34 | 1.40 |
| modelmania 2017 phase2 | community | 2 | 1/2 | 2/2 | 0.50 | 1.30 | 0.91 | 1.30 | 1.00 | 2.00 | 0.95 |
| modelmania 2022 phase1 | official | 2 | 1/2 | 2/2 | 0.50 | 1.16 | 0.91 | 1.15 | 1.00 | 1.16 | 1.19 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2015 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 2.02 | 1.66 | 2.02 | 1.00 | 1.56 | 1.54 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | – | 1.26 |
| modelmania 2013 phase1 | official | 2 | 2/2 | 2/2 | 1.00 | 1.79 | 1.10 | 1.78 | 1.00 | 1.50 | 1.17 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2019 phase1 | official | 2 | 2/2 | 2/2 | 1.00 | 1.62 | 1.02 | 1.61 | 1.00 | 1.68 | 1.12 |
| modelmania 2019 phase2 | community | 2 | 2/2 | 2/2 | 1.00 | 1.62 | 1.02 | 1.61 | 1.00 | 1.68 | 1.12 |
| modelmania 2011 phase1 | official | 2 | 2/2 | 2/2 | 1.00 | 1.55 | 1.15 | 1.55 | 1.00 | 1.50 | 1.34 |
| tasks pipe_elbow |  | 3 | 3/3 | 3/3 | 1.00 | 1.46 | 1.17 | 1.46 | 1.00 | 1.67 | 0.99 |
| tasks face_sketch_block |  | 3 | 3/3 | 3/3 | 1.00 | 1.46 | 1.07 | 1.46 | 1.00 | 1.67 | 1.00 |
| modelmania 2004 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 1.44 | 0.88 | 1.43 | 1.00 | 1.25 | 0.95 |
| modelmania 2018 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 1.41 | 1.01 | 1.41 | 1.00 | 1.34 | 1.40 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | – | 1.41 |
| tasks hole_plate |  | 3 | 3/3 | 3/3 | 1.00 | 1.37 | 0.87 | 1.36 | 1.00 | 1.00 | 0.91 |
| tasks l_bracket_countersunk |  | 1 | 1/1 | 1/1 | 1.00 | 1.37 | 0.98 | 1.36 | 1.00 | 1.67 | 0.92 |
| tasks rounded_block |  | 4 | 4/4 | 4/4 | 1.00 | 1.35 | 1.24 | 1.35 | 1.00 | 1.50 | 0.99 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | – | 1.39 |
| modelmania 2025 phase1 | official | 2 | 2/2 | 2/2 | 1.00 | 1.26 | 1.00 | 1.26 | 1.00 | 1.29 | 1.20 |
| modelmania 2025 phase2 | official | 2 | 1/2 | 1/2 | 1.00 | 1.26 | 1.00 | 1.26 | 1.00 | 1.29 | 1.20 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | – | 1.44 |
| modelmania 2007 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 1.25 | 0.87 | 1.25 | 1.00 | 1.40 | 1.04 |
| tasks shelled_box |  | 4 | 4/4 | 4/4 | 1.00 | 1.22 | 0.91 | 1.22 | 1.00 | 1.17 | 0.88 |
| tasks slot_plate |  | 4 | 4/4 | 4/4 | 1.00 | 1.20 | 1.05 | 1.20 | 1.00 | 1.67 | 0.87 |
| tasks l_bracket |  | 4 | 4/4 | 4/4 | 1.00 | 1.20 | 1.14 | 1.20 | 1.00 | 1.33 | 0.93 |
| tasks plate_with_holes |  | 4 | 4/4 | 4/4 | 1.00 | 1.19 | 1.13 | 1.19 | 1.00 | 1.50 | 1.00 |
| tasks stepped_shaft |  | 3 | 3/3 | 3/3 | 1.00 | 1.15 | 1.06 | 1.14 | 1.00 | 1.00 | 0.85 |
| tasks filleted_plate |  | 4 | 4/4 | 4/4 | 1.00 | 1.12 | 1.13 | 1.12 | 1.00 | 1.50 | 0.90 |
| modelmania 2021 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 1.09 | 0.78 | 1.08 | 1.00 | 1.06 | 1.05 |
| tasks pin |  | 4 | 4/4 | 4/4 | 1.00 | 1.06 | 0.93 | 1.06 | 1.00 | 0.67 | 0.79 |
| modelmania 2024 phase1 | official | 2 | 2/2 | 2/2 | 1.00 | 1.04 | 0.77 | 1.03 | 1.00 | 1.06 | 0.75 |
| modelmania 2024 phase2 | official | 2 | 2/2 | 2/2 | 1.00 | 1.04 | 0.77 | 1.03 | 1.00 | 1.06 | 0.75 |
| tasks chamfered_block |  | 4 | 4/4 | 4/4 | 1.00 | 0.98 | 0.88 | 0.98 | 1.00 | 0.67 | 0.74 |
| tasks flanged_bushing |  | 4 | 4/4 | 4/4 | 1.00 | 0.92 | 0.75 | 0.92 | 1.00 | 0.67 | 0.76 |
| modelmania 2002 phase1 | community | 2 | 1/2 | 1/2 | 1.00 | 0.89 | 0.87 | 0.91 | 1.00 | 1.00 | 0.73 |
| tasks stock |  | 4 | 4/4 | 4/4 | 1.00 | 0.90 | 0.89 | 0.90 | 1.00 | 0.67 | 0.82 |
| modelmania 2001 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 0.65 | 0.73 | 0.87 | 1.00 | 0.79 | 0.71 |
| tasks snapfit_box |  | 1 | 1/1 | 1/1 | 1.00 | 0.80 | 0.67 | 0.80 | 1.00 | 0.67 | 0.69 |
| modelmania 2014 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 0.80 | 0.73 | 0.79 | 1.00 | 0.75 | 0.69 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | – | 0.99 |
| modelmania 2023 phase1 | official | 2 | 2/2 | 2/2 | 1.00 | 0.74 | 0.65 | 0.74 | 1.00 | 0.76 | 0.65 |
| modelmania 2023 phase2 | official | 2 | 2/2 | 2/2 | 1.00 | 0.74 | 0.65 | 0.74 | 1.00 | 0.76 | 0.65 |
| tasks hose_adapter_m24 |  | 1 | 0/1 | 0/1 | – | 0.70 | 0.40 | 0.70 | 1.00 | 0.71 | 0.45 |
| modelmania 2026 phase1 | official | 2 | 2/2 | 2/2 | 1.00 | 0.63 | 0.57 | 0.63 | 1.00 | 0.81 | 0.53 |
| modelmania 2026 phase2 | official | 2 | 2/2 | 2/2 | 1.00 | 0.63 | 0.57 | 0.63 | 1.00 | 0.81 | 0.53 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2016 phase1 | community | 2 | 2/2 | 2/2 | 1.00 | 0.49 | 0.51 | 0.49 | 1.00 | 1.00 | 0.55 |
| modelmania 2003 phase1 | community | 2 | 2/2 | 1/2 | 2.00 | 2.86 | 1.48 | 2.85 | 1.00 | 2.50 | 1.51 |
| modelmania 2020 phase1 | community | 2 | 2/2 | 1/2 | 2.00 | 2.43 | 1.31 | 2.42 | 1.00 | 2.19 | 2.31 |
| modelmania 2008 phase1 | community | 2 | 2/2 | 1/2 | 2.00 | 1.26 | 0.89 | 1.26 | 1.00 | 1.33 | 0.80 |
| modelmania 2008 phase2 | community | 2 | 2/2 | 1/2 | 2.00 | 1.26 | 0.89 | 1.26 | 1.00 | 1.33 | 0.80 |
| modelmania 2010 phase1 | official | 2 | 2/2 | 1/2 | 2.00 | 0.95 | 0.95 | 0.95 | 1.00 | 0.73 | 0.90 |
| modelmania 2004 phase2 | community | 2 | 1/2 | 0/2 | – | 1.44 | 0.88 | 1.43 | 1.00 | 1.25 | 0.95 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | – | 0.65 |
