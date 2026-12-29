---
type: Specification
title: Which council choices change the outcome?
---

# Which council choices change the outcome?

## world.depth_v2

Use [World v2](mandate.md), rising outside emissions and seeds starting at zero. Run every rule on every seed through 2099. Select proposals before weather is drawn. At each council replace only unavailable regional projects with Hold. Never change the operating policy in response to future events. Record the number of histories with at least one such substitution. Check every accepted journal against the annual balances, mandates and bilateral freight limits.

The first three rules use the [renewal schedules](renewal.md). The fourth uses Build for demand. For the other five, start from Shared essentials and apply one change throughout. Always conserve, never conserve, prohibit gas, close trade, or hold every project.

## What counts as a win?

- **Provision** counts histories with no food or household power gap anywhere.
- **Habitat** credits the highest closing habitat among rules that met needs on that seed.
- **Transition** credits the lowest cumulative regional carbon among rules that met needs and closed with support of at least 40 in every region. This is the existing threshold for ordinary construction capacity.

All tied rules get credit. These are diagnostic comparisons. The game has no binding victory condition. A rule dominates another in the aggregate only if it does at least as well on all eight measures and strictly better on at least one. Maximize clear histories, final habitat and the lowest closing regional support. Minimize food and power deficits, regional emissions, years with a shortage and regional caretaker appointments. Sum each measure across equal samples. A 2099 caretaker appointment counts at handover.

## Recovery and hindsight

Group the two restoration histories by seed. The four counts are mutually exclusive and cover all seeds. Count how often both orders fail with a first gap before the changed works enter service in 2076. A later choice cannot prevent an earlier gap. That leaves other decisions and subsequent recovery open.

The best single provision count cannot exceed the number of seeds for which at least one rule succeeds. The latter is an upper bound obtained with hindsight. Likewise sum the best habitat on each successful seed and compare it with each rule's sum on its successful seeds. Never use these hindsight results to choose a project in the game.

## Single changes

Use up to the first 32 matching seeds. In each of 15 terms compare the baseline against eight separate changes. Cancel one scheduled regional project, toggle sharing, toggle conservation, or set one of gas, recycling or hydro investment to zero. Later proposals and the refusal rule stay the same. Count changed outcomes, lost successes and gained successes separately. Equal outcomes on this sample leave other policies, timing and local impacts untested.

The [Atka predicate](depth.json) checks input bounds, sample size, the hindsight ceiling and recovery bounds. It accepts the [400-seed observation](depth-case.json) and rejects [an impossible hindsight result](wrong-depth.json). The Rust tests in `tests/council.rs` check the partition, individual changes, policy totals and the five-year briefing.
