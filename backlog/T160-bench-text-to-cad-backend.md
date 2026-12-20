---
id: T160
title: Bench backend text-to-cad (build123d + its agent skills) as a third competitor
status: ready
priority: 2
depends: []
touches: [bench]
---

## Goal
text-to-cad (https://www.texttocad.dev/, GitHub earthtojake/text-to-cad, MIT, ~29k stars)
is the most popular agent CAD kit: skills and a `cad` CLI for Claude Code, Codex and others,
parts as build123d scripts on OCCT, warm worker server, STEP/STL/3MF/GLB/DXF export, slicing
through OrcaSlicer. It publishes no benchmark. Our bench compares cadai with bare build123d;
text-to-cad is build123d plus a tuned agent harness, so it is the stronger baseline. Beating
it is the real claim for the README.

## Acceptance criteria
- A third bench backend `text-to-cad`: the agent session gets text-to-cad installed as its
  docs describe (pinned version or commit, recorded in the result rows), and the task prompt
  is the same as for the other backends. Scoring, references and tiers are unchanged.
- Name clash: text-to-cad installs a CLI called `cad`, as cadai does. Each backend session
  runs with its own PATH so the agent can only reach its own `cad`; a check proves the
  cadai session cannot see the text-to-cad binary and the reverse.
- `bench.sh --backends cadai,build123d,text-to-cad` (default stays the current pair until the
  owner changes it); result rows carry the backend; `advantage` reports cadai vs each other
  backend (success, tokens, tool calls, wall).
- Harness checks run with the fake agent (rule 9): three backends, PATH isolation, report.
- Research first: install steps, what the skills inject into context (token cost at start),
  license of the skills text (MIT: keep the notice if any file is vendored; prefer installing
  at run time over vendoring).

## Research
(empty)

## Result
(empty)
