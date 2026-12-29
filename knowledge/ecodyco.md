---
type: Guide
title: How the basin turns orders into production
---

## Compare two policies

Pin the first run. Raise metal recovery from 25% to 75%, direct 90% of energy investment to hydro and run again. Inspect 2026 and 2054. The recyclers compete with builders for power immediately. Metal returned to the reserve affects extraction from the following year.

Each run starts in 2025 and ends at the opening of 2100. The year slider shows one year's flows and closing stocks. The chart follows the selected measure through all 75 years. The dashed order line belongs to the current run. When it coincides with output, all orders for that good were filled. The pinned line shows the other run's actual result.

**Constant orders** keep asking for four units of housing and three of transit each year. **Solow** adjusts the next order using what was delivered, investment, workers and productivity. A small gap can mean that the economy has already reduced its orders. Check delivered quantities as well.

## What production costs

One unit of housing takes one metal, two timber and three power. Transit takes two metal, one timber and four power. Recovery takes one power per unit of metal. Its order is a share of the metal used and lost in the preceding year. When resources run short, both construction orders shrink proportionally. Recycling shares the power shortage and can use power left over when construction runs out of material.

Each stock has a reserve, ready inventory and waste. Extracting from a depleted reserve takes more effort. Pushing too hard increases losses faster than production. The net capacity column shows the most a producer could extract this year. Effort takes time to adjust, so delivered material can fall below that capacity. Timber regrows naturally. Recovered metal returns to the reserve. Gas waste stays unavailable.

Each producer reinvests one fifth of actual use. Energy investment is shared between hydro and gas. Equipment loses 4% of its capital each year. Hydro runs first and can store five power units. A gas limit restricts combustion. It gives no guarantee that enough gas can be extracted.

## The climate loop

This fictional basin represents many similar producers. Every gas unit burned corresponds to 100 megatonnes of carbon (MtC) across that sector. Fractions below one MtC carry into later years. Other sectors start at 8,300 MtC a year. By 2055 their rate reaches zero, stays at 8,300 or rises to 12,200, then stays fixed.

Atmospheric carbon changes heat retention. The surface and deep ocean respond at different speeds. Warming is measured relative to a preindustrial baseline. Each 0.30 °C above the opening 1.20 °C anomaly reduces the next year's incoming river energy by four percentage points, up to 80%. This can mean more gas burned, fewer deliveries or both.

Basin v1 uses the EcoDyco stock, flow, recipe and Solow equations with worldcouncil's own settings. Use these scenarios to explore assumptions. They do not predict real outcomes. Download the replay input to repeat the run in the native Rust engine.
