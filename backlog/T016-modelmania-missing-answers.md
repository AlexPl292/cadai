---
id: T016
title: ModelMania - fill the missing official answers
status: done
priority: 9
depends: [T013]
---

## Goal
T013 found official mass/volume answers only for Phase 1 of 2009, 2010, 2011, 2013 and 2019. Phase 2 is unscorable in every year. The north-star metric (T014) needs more scorable phases. Find the remaining official answers without guessing.

## Acceptance criteria
- Verify both 2026 masses against the official video and record timestamps, readiness, status and README counts. Keep T013 checks green.

## Original scope (remaining years tracked by T028)
- 2021–2026: read the official solution / winners videos (listed in `bench/modelmania/manifest.json`), e.g. by captions or frames. Each value found goes to `answers` with the video URL and timestamp.
- 2000–2008, 2012, 2014–2018, 2020: check the solution videos again for a Mass Properties dialog; record found values the same way.
- Community package: not available. Checked 2026-12-17 in the owner's browser: the 2018 post was migrated from the old Jive forum to 3DSwym without its attachment (no attachment element on the page, images broken). Do not spend time on it. If a copy ever appears in `bench/modelmania/data/community/`, cross-check every answer and record disagreements in the manifest.
- `benchmark_ready` and `status` updated; the counts in `bench/modelmania/README.md` updated.
- The T013 checks (`evals/tests/modelmania.rs`) stay green; no answer comes from cadai.

## Research
- Split by year because the remaining 21 video searches include long live streams and frame scans. Start with 2026 for a complete two-phase benchmark. English automatic captions identify the recap at 10:23, but can misread decimals. Check the slide before accepting either value. No local community directory.
- In T013 the 2014–2020 agent fetched captions and frames with yt-dlp + ffmpeg; the 2021–2026 agent was denied yt-dlp by the session's permission check. Decide the tool path first; if it is not allowed, mark the video part blocked with the reason.

## Result
Verified 300.90 g and 248.21 g on the 2026 results slide at 10:25. One complete year, 26 partial. T028 covers the earlier videos.
