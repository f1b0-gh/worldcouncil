---
type: Specification
title: Can the 2035 council still afford its plan?
---

# Can the 2035 council still afford its plan?

Start each run at the Edition 1 opening in 2025 with fixed seasons. Recycle scrap and serve homes first throughout. Choose a single annual gas limit for both councils.

1. Adopt Coastal wind and Return the tide in 2025.
2. Adopt Coastal wind in 2030.
3. Before investing in 2035, ask whether Coastal wind and Food cooperatives fit together. Record the result of the eligibility check without spending resources.

| Annual limit | Food gap in 2029 | Food gap in 2034 | Total gas burned | Support | Votes | Package fits |
| ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 0 | 7 | 7 | 0 | 69 | 3 | No |
| 4 | 0 | 0 | 6 | 83 | 4 | Yes |
| 8 | 0 | 0 | 6 | 83 | 4 | Yes |

After each retirement, the grid needs three units of gas to power all ten fields. Without gas it powers seven. In 2029 that leaves 21 units of crops plus two from fishing against a need of 30. In 2034 the mature marsh adds another unit of fish and demand rises by one. Both years cost the gas-free council seven support points relative to the other councils.

The bundle needs four votes, four ready metal and one open plot. Every run reaches 2035 with five ready metal and four open plots. Only the vote budget can block this bundle. The middle row catches a model that burns all the gas it is allowed to use.

## Check the observations

The Atka property `handover` in [edition1.json](edition1.json) applies to these three histories only. Each [observation](handover.json) records the opening decision input `cap`, the annual shortfalls and the 2035 results. The Rust observer in `src/dst.rs` reads `eligible` from the actual package decision and `burned` from cumulative combustion. Never populate them from the expected answers.

From the project root, with an Atka CLI that supports `evaluate`, run

```sh
atka evaluate spec/edition1.json handover spec/handover.json
atka evaluate spec/edition1.json handover spec/wrong-vote.json
```

The first report must cover all three rows with zero violations. The [negative control](wrong-vote.json) grants the package with only three votes. Require exactly one violation at row zero. Check the report even when the process exits successfully. Atka evaluates the supplied observations. The runner must separately establish their origin and verify that all three gas limits were exercised.
