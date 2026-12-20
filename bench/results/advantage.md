# cadai vs build123d: paired bench results

Runs: 2026-12-18, 2026-12-18-1554, 2026-12-18-2023, 2026-12-19-0342, 2026-12-19-1101, 2026-12-19-1926, 2026-12-20-1404.

A pair is one task or ModelMania year that both backends ran in the same run. Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. A cost ratio covers only the pairs where both sides recorded it (older ModelMania runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.

## Totals

| group | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|
| tasks | 45 | 43/45 | 43/45 | 1.00 | 1.17 | 1.01 | 1.17 | 1.00 | 1.22 | 0.88 |
| modelmania | 33 | 39/45 | 39/45 | 1.00 | 1.15 | 0.89 | 1.20 | 1.00 | 0.97 | 0.98 |
| modelmania official | 10 | 13/14 | 13/14 | 1.00 | 1.07 | 0.84 | 1.06 | 1.00 | 0.92 | 0.90 |
| modelmania community | 14 | 15/17 | 16/17 | 0.94 | 1.25 | 0.93 | 1.21 | 1.00 | 1.23 | 0.92 |
| modelmania untiered | 10 | 11/14 | 10/14 | 1.10 | – | – | 1.34 | 1.00 | – | 1.14 |
| all | 78 | 82/90 | 82/90 | 1.00 | 1.16 | 0.92 | 1.19 | 1.00 | 1.03 | 0.96 |

## Units, worst for cadai first

| unit | tier | pairs | success cadai | success build123d | success ratio | input tokens | output tokens | tokens | turns | tool calls | wall |
|---|---|---|---|---|---|---|---|---|---|---|---|
| modelmania 2009 phase1 | official | 1 | 0/1 | 1/1 | 0.00 | 1.64 | 1.13 | 1.64 | 1.00 | – | 0.91 |
| modelmania 2002 phase1 | community | 1 | 0/1 | 1/1 | 0.00 | – | – | 0.94 | 1.00 | – | 0.76 |
| modelmania 2003 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 2.72 | 1.63 | 2.71 | 1.00 | – | 1.68 |
| modelmania 2023 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2023 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 2.70 | 1.00 | – | 1.68 |
| modelmania 2015 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 2.61 | 1.96 | 2.60 | 1.00 | – | 1.97 |
| modelmania 2013 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 2.13 | 1.17 | 2.12 | 1.00 | – | 1.27 |
| modelmania 2020 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 2.01 | 1.26 | 2.01 | 1.00 | 1.89 | 2.11 |
| modelmania 2019 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 1.95 | 1.07 | 1.95 | 1.00 | 2.00 | 1.25 |
| modelmania 2019 phase2 | community | 1 | 1/1 | 1/1 | 1.00 | 1.95 | 1.07 | 1.95 | 1.00 | 2.00 | 1.25 |
| modelmania 2009 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.81 | 1.00 | – | 1.26 |
| modelmania 2025 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2025 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.75 | 1.00 | – | 1.63 |
| modelmania 2011 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 1.62 | 1.12 | 1.62 | 1.00 | – | 1.32 |
| modelmania 2004 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 1.58 | 0.82 | 1.57 | 1.00 | – | 0.92 |
| modelmania 2004 phase2 | community | 1 | 0/1 | 0/1 | – | 1.58 | 0.82 | 1.57 | 1.00 | – | 0.92 |
| tasks pipe_elbow |  | 3 | 3/3 | 3/3 | 1.00 | 1.46 | 1.17 | 1.46 | 1.00 | 1.67 | 0.99 |
| tasks face_sketch_block |  | 3 | 3/3 | 3/3 | 1.00 | 1.46 | 1.07 | 1.46 | 1.00 | 1.67 | 1.00 |
| modelmania 2022 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.41 | 1.00 | – | 1.41 |
| tasks hole_plate |  | 3 | 3/3 | 3/3 | 1.00 | 1.37 | 0.87 | 1.36 | 1.00 | 1.00 | 0.91 |
| tasks l_bracket_countersunk |  | 1 | 1/1 | 1/1 | 1.00 | 1.37 | 0.98 | 1.36 | 1.00 | 1.67 | 0.92 |
| tasks rounded_block |  | 3 | 3/3 | 3/3 | 1.00 | 1.35 | 1.28 | 1.35 | 1.00 | 1.33 | 0.98 |
| modelmania 2011 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.32 | 1.00 | – | 1.39 |
| tasks shelled_box |  | 3 | 3/3 | 3/3 | 1.00 | 1.26 | 0.93 | 1.26 | 1.00 | 1.00 | 0.91 |
| modelmania 2010 phase1 |  | 1 | 0/1 | 0/1 | – | – | – | 1.26 | 1.00 | – | 1.44 |
| tasks l_bracket |  | 3 | 3/3 | 3/3 | 1.00 | 1.23 | 1.17 | 1.23 | 1.00 | 1.33 | 0.93 |
| tasks plate_with_holes |  | 3 | 3/3 | 3/3 | 1.00 | 1.23 | 1.12 | 1.23 | 1.00 | 1.67 | 1.01 |
| tasks slot_plate |  | 3 | 3/3 | 3/3 | 1.00 | 1.15 | 1.01 | 1.15 | 1.00 | 1.67 | 0.81 |
| tasks stepped_shaft |  | 3 | 3/3 | 3/3 | 1.00 | 1.15 | 1.06 | 1.14 | 1.00 | 1.00 | 0.85 |
| tasks pin |  | 3 | 3/3 | 3/3 | 1.00 | 1.14 | 0.99 | 1.14 | 1.00 | 0.67 | 0.87 |
| modelmania 2008 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 1.15 | 0.81 | 1.14 | 1.00 | – | 0.68 |
| modelmania 2008 phase2 | community | 1 | 1/1 | 1/1 | 1.00 | 1.15 | 0.81 | 1.14 | 1.00 | – | 0.68 |
| tasks filleted_plate |  | 3 | 3/3 | 3/3 | 1.00 | 1.13 | 1.18 | 1.13 | 1.00 | 1.67 | 0.89 |
| modelmania 2001 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | – | – | 1.11 | 1.00 | – | 0.90 |
| tasks chamfered_block |  | 3 | 3/3 | 3/3 | 1.00 | 1.04 | 0.99 | 1.04 | 1.00 | 0.67 | 0.79 |
| modelmania 2014 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 1.00 | 0.78 | 0.99 | 1.00 | – | 0.68 |
| modelmania 2024 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 0.97 | 0.65 | 0.97 | 1.00 | 1.07 | 0.63 |
| modelmania 2024 phase2 | official | 1 | 1/1 | 1/1 | 1.00 | 0.97 | 0.65 | 0.97 | 1.00 | 1.07 | 0.63 |
| tasks flanged_bushing |  | 3 | 3/3 | 3/3 | 1.00 | 0.96 | 0.79 | 0.96 | 1.00 | 0.67 | 0.77 |
| tasks stock |  | 3 | 3/3 | 3/3 | 1.00 | 0.94 | 0.93 | 0.94 | 1.00 | 0.67 | 0.87 |
| modelmania 2021 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 0.91 | 0.81 | 0.91 | 1.00 | 0.90 | 0.93 |
| modelmania 2007 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 0.90 | 0.65 | 0.89 | 1.00 | – | 0.78 |
| tasks speaker-wall-mount |  | 2 | 0/2 | 0/2 | – | 0.86 | 0.93 | 0.86 | 1.00 | – | 0.80 |
| modelmania 2017 phase2 | community | 1 | 1/1 | 1/1 | 1.00 | 0.81 | 0.75 | 0.81 | 1.00 | – | 0.65 |
| modelmania 2025 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 0.80 | 0.81 | 0.80 | 1.00 | 0.86 | 0.70 |
| modelmania 2025 phase2 | official | 1 | 1/1 | 1/1 | 1.00 | 0.80 | 0.81 | 0.80 | 1.00 | 0.86 | 0.70 |
| modelmania 2018 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 0.79 | 0.76 | 0.79 | 1.00 | 0.89 | 0.73 |
| modelmania 2018 phase2 | community | 1 | 1/1 | 1/1 | 1.00 | 0.79 | 0.76 | 0.79 | 1.00 | 0.89 | 0.73 |
| modelmania 2024 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2024 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.77 | 1.00 | – | 0.69 |
| modelmania 2022 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 0.76 | 0.65 | 0.76 | 1.00 | 0.80 | 0.99 |
| modelmania 2019 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.74 | 1.00 | – | 0.99 |
| modelmania 2023 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 0.67 | 0.51 | 0.67 | 1.00 | 0.71 | 0.61 |
| modelmania 2023 phase2 | official | 1 | 1/1 | 1/1 | 1.00 | 0.67 | 0.51 | 0.67 | 1.00 | 0.71 | 0.61 |
| modelmania 2026 phase1 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase2 |  | 1 | 1/1 | 1/1 | 1.00 | – | – | 0.57 | 1.00 | – | 0.64 |
| modelmania 2026 phase1 | official | 1 | 1/1 | 1/1 | 1.00 | 0.52 | 0.51 | 0.52 | 1.00 | 0.69 | 0.47 |
| modelmania 2026 phase2 | official | 1 | 1/1 | 1/1 | 1.00 | 0.52 | 0.51 | 0.52 | 1.00 | 0.69 | 0.47 |
| modelmania 2016 phase1 | community | 1 | 1/1 | 1/1 | 1.00 | 0.32 | 0.45 | 0.32 | 1.00 | – | 0.44 |
| modelmania 2010 phase1 | official | 1 | 1/1 | 0/1 | – | 1.71 | 1.49 | 1.71 | 1.00 | – | 1.57 |
| modelmania 2013 phase1 |  | 1 | 1/1 | 0/1 | – | – | – | 1.15 | 1.00 | – | 0.65 |
