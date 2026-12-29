---
type: Specification
title: Can the Basin restore a field and still feed everyone?
---

# Can the Basin restore a field and still feed everyone?

## world.renewal_v2

Start from [World v2](mandate.md), rising outside emissions and the complete 15-term Shared essentials schedule. All differences concern Foundry Basin. Keep the operating policies, seasons and other regions' projects fixed. The opening shows the last port renewal window and two affordable choices. Start the comparison in 2055. Show the ledger for the inspected year. Withhold the first shortage date and its explanation until the player finds it or asks for the answer.

| Schedule | 2055 | 2075 | 2080 |
| --- | --- | --- | --- |
| Renew | Renew the port | Wind | Port |
| Restore | Restore one field | Wind | Port |
| Reschedule | Restore one field | Port | Wind |

In the first comparison the histories must agree through 2054. In the second, compare the two restoration histories from the same state through 2074. Both choices cost one unit and installation follows the harvest, so all 51 annual accounts through 2075 still agree. The new port or extra wind first appears in the 2076 account. A switch of side keeps the inspected year and region. Returning restores the original campaign, draft and selection. Study choices never enter the player's autosave or journal.

The [predicate](renewal.json) checks the [fixed-season observation](renewal-case.json). Capacity and project costs use thousandths of a unit. Require all needs met with renewal and rescheduling. The unchanged order after restoration first leaves a gap in 2079. Charge consumption against harvest, usable stores and actual deliveries. Distinguish the effect of restoration from leaving the entire 2055 slot idle. In a separate hold control the gap is 690 kt. Reject the [incorrect explanation](wrong-renewal.json) that charges that gap to restoration.

For seeded trials, commit schedules before drawing weather. For each proposal stop at the first unavailable project, recording seed, council year, region, work and reason. Count completed histories with shortages separately. The fourth policy starts from restoration. At the 2075 council, move the port ahead of wind if the Basin has no active port and can build one. At every council hold only unavailable local projects. Never use a future harvest or a projected loss to make this choice. Report the first substitution separately from refusals. The [weather trials](renewal-weather.json) measure these rules on shared seeds. Run `cargo test --locked --test renewal` to regenerate the observations.
