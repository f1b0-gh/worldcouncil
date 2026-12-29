---
type: Specification
title: How much water does restoration reserve?
---

# How much water does restoration reserve?

World v3 is a separate trial of the [World v2](mandate.md) rules. Open a journal with `edition` set to `v3`. Keep climate, energy, trade, costs, support and service lives unchanged. An omitted edition in an explicit journal still selects World v1. The default opening remains World v2.

## Water before irrigation

1. Each full 4,000 km² of mature habitat adds 100 GL to local annual flow, up to 100 GL in total. The same calculation in v1 and v2 has no cap. Drought and heat still reduce available flow. Upstream hydropower uses the gross flow.
2. Reserve up to 100 GL for ecosystems. Each 1,000 km² restored by a council then claims 20 GL per year. Original habitat has no such claim. Include the new claim in the year of the vote. When water runs out, report the actual allocation separately from the request.
3. Irrigate from what remains. The downstream river district receives only the Delta’s unallocated flow. At every harvest check that ecosystems, actual restoration use, irrigation and residual discharge sum to river flow.
4. Restoration takes land out of farming after the first harvest. The land matures at the five-year handover and keeps its claim. Clearing uses restored habitat first. That zone still receives its share in the clearing year, then its claim ends. Clearing original habitat cannot create a credit against future restoration.

The [annual observations](water-case.json) follow two Delta votes in 2025 and 2030. The [predicate](water.json) checks the first claim, water accounting, flow cap and observed bounds. The [negative control](wrong-water.json) drops the opening allocation. The independent Rust observer also reconstructs the claim count from the journal, checks actual dry-year withdrawals and audits downstream storage.

## Exercises and handover

With a v3 campaign the port and [Basin](renewal.md) lessons replay the original schedules under these water rules. The port histories contain no restoration. In the Basin the 2055 restoration competes with irrigation through 2099. The [weather comparison](water-weather.json) uses the same seeds and refusal policy as the v2 lesson. Both editions accept a source choice in the port lesson or a detailed answer with year and trade quantities.

In v2 and v3, judge each region using its last five annual accounts and the successor state in 2100. A caretaker handover or three or more years of unmet food or household power gives **Rebuild**. With fewer such years, give **Fragile** for any shortage, support below 40, missing irrigation, neither grain nor a port, or a work due in 2105 with under 0.5 capacity. Otherwise give **Ready**. The report lists the first applicable reason. Preview and adoption use the same test. The verdict does not alter annual balances or the definition of a shortage-free campaign.

## Search protocol

Start with Shared essentials under rising emissions. Choose one additional restoration for each of six rounds. Inspect terms 2025–2090, then regions in display order. Limit additions to two in the Delta and three in each other region because habitat scoring saturates at 8,000 km². These limits apply only to this study. Keep the chosen fields and make two chronological passes over the other decisions. At each term try toggling conservation, then try Hold, irrigation, seeds, retrofit, wind, grain storage and port in each remaining slot.

Keep schedules legal in fixed seasons. On variable weather hold only an unavailable local project. Evaluate fixed seasons and seeds 70000–70015. First maximize histories meeting all needs, then minimize the sum of numeric food and power deficits, maximize aggregate final habitat, minimize blocked projects and minimize regional carbon. The deficit tie-break weights one kt and one GWh equally by design. Keep the first equal schedule. This is a local search.

Freeze the [seven schedules](water-plans.json) before testing. Repeat each one on the same 2,000 weather seeds 90000–91999 under rising, steady and declining emissions. Also test the published eight-restoration v2 plan under v3 rising emissions. The [results](water-results.json) report fixed-season habitat and shortages, flexible successes, flexible successes with all planned restorations, strict successes and refusals. Each validation history must satisfy the independent balance and route observers.
