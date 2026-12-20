---
id: T145
title: max_fillet(edges) and the largest radius in fillet errors
status: done
priority: 4
depends: []
---

## Goal
Users and agents guess fillet radii and retry (CadQuery #1067; `docs/research-complaints.md`,
opportunity 10). cadai can find the largest radius that works for a selection (bisection on the
kernel, with the deadline of T138 when it exists) and say it.

## Acceptance criteria
- `max_fillet(edges, tol=...)` returns the largest working radius (number), within the tolerance.
- A failed fillet error states "largest radius that works here: R≈x" when it can be found within
  a small time budget; otherwise it says it could not.
- Checks: box edge with a neighbouring face of width w → max radius = w (formula); slot end
  (full round) → half width; error text contains the radius. Existing fillet checks stay green.

## Research
- Probes with `cad eval` (Homebrew OCCT 7.9.3): box 10 × 20 × 30, one edge along Z: R9.9999
  works, R10 fails (limit = narrower face width). Bar 40 × 10 × 5, both end edges: R4.9999
  works, R5 fails (limit = half width). The four Z edges of the box: limit 5 (rounds meet on
  the 10 wide faces). T074 tangent contact: fails at every radius down to 0.003.
- `max_fillet(edges, tol=0.01)` (also `part.max_fillet(edges)`, `edges.max_fillet()`): the
  same sharp-edge filter and errors as `fillet`. Search: upper bound 2 × the largest bbox size
  of the part (must fail), halve down to `tol` until a radius works, then bisect until
  hi − lo ≤ tol. Returns lo (a radius that works; the true limit is in [lo, lo + tol)).
  `tol` ≤ 0 or below 1e-6 × part size (unbounded probe count) is an error. No working radius
  is an error, not a number. Time: the run's T138 window covers every probe.
- Fillet error note: every failed `fillet` (after the selection checks) gets a sentence
  "The largest radius that works here: R≈x." x is rounded down to 2 significant digits,
  bisection to 1 % of the radius, probes from r/2 down to r/1024, at most 2 s wall clock
  (checked between probes). Not found: "cadai could not find a radius that works here (...)".
  A probe stopped by the run's time window ends the search.
- Rejected: a note only on the generic errors (the overlap/side-wall/end-wall errors are the
  common ones and already name subset limits; the whole-selection limit is what the agent
  retries with); chamfer (not asked; same code path, could follow later); a per-search
  deadline scope (T138 scopes nest with the outer window winning, so a shorter inner limit
  is not available; the wall-clock check between probes bounds it).
- Edge cases: monotonicity is assumed (a radius below one that works works too); a selection
  that works even at 2 × part size is an error naming that.

## Result
- Built: `max_fillet(part, edges, tol=0.01)` (aliases `max_radius`, `largest_fillet`; also
  `edges.max_fillet()`). Halves from 2 × part size down to 1e-6 × part size, then bisects to
  `tol`; returns a radius that works, at most `tol` below the limit. Errors: tol ≤ 0 or finer
  than 1e-6 × part size, no sharp edge, no working radius, works even at 2 × part size.
- Every failed `fillet` (kernel reached) ends its message with "The largest radius that works
  here: R≈x." (2 significant digits, rounded down; bisection to 1 %, probes r/2 … r/1024,
  2 s wall clock) or "cadai could not find a radius that works here (...)".
- Numbers: box edge (w = 10) → 9.99–10; slot end (w = 10) → 4.99–5; four box edges → 5.
  `max_fillet.rs`: 15 checks (13 + 2 review checks).
- Review: 3 minor, all fixed: misplaced doc comment; radii below 5e-5 printed as "R≈0" (now
  2 significant digits); a `tol` coarser than the limit tried no radius (halving floor is now
  independent of `tol`).
- Known limits: assumes a radius below one that works works too; no `max_chamfer`; a single
  probe can only be cut short by the run's time window, not by the 2 s note budget.
