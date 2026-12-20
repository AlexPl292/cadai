# Language density

Measured in task T132 (https://github.com/AlexPl292/cadai/issues/132). The check is
`evals/tests/language_density.rs`, part of the gate.

- The golden corpus (25 parts) is 1224 tokens in cadai vs 2236 in build123d: 0.547 of
  build123d (0.70 without Python imports).
- CadQuery on 4 parts: cadai is 0.84 of it.
- The gate holds density at or below 0.8.
- Decision: no language change. The bench token gap is input tokens (1.19–1.41×); output
  tokens are 1.01×, so the code the model writes is not the lever.

Limits: chars/4 is a proxy, not a real tokenizer; the corpus is the 25 golden parts only
(no ModelMania-sized models); the CadQuery/OpenSCAD comparison covers 4 and 2 parts.
