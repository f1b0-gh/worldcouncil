# Reference observations

Captured from the original Edition 1 engines before the Rust port. Each line is a separate JSON object. Preserve these records when changing the implementation.

- `opening.jsonl` contains costs and refusal reasons for all 64 opening subsets in project order.
- `delta.jsonl` contains all 40 plan prefixes from the six published trajectories and two shorter vote checks. Each row includes the last five annual observations and the complete closing state. Each legal package is a bit mask in the original project order, starting with wind at bit zero.
- `heatwave.jsonl` contains all 108 legal prefixes for both hidden conditions. It records the public state, resource accounts and coverage. Narrative wording is excluded.

Original engine SHA-256 digests

```text
ab50d432c36cc4da910091d80c2962884f90a8f92ec37862e28b83e65d726c9c  basin.js
dbdd92249742c2a5eb297b59fd28358f8034072fc5f6130bfc18625db86f0451  game.js
```
