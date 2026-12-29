---
type: Specification
title: Can three regions meet essential needs under one climate?
---

# Can three regions meet essential needs under one climate?

## world.annual_v1

World v1 is a separate, playable campaign. The council governs three fictional regions with a common clock, one global atmosphere, regional production and limited trade. The rest of the planet contributes a fixed emissions pathway. The regional population is the sum of those three regions only. The original delta, basin and heatwave exercises run independently. Never add emissions or inventory from those runs to World v1.

The opening is 2025. Fifteen five-year plans run through the end of 2099. The 2100 handover has no production tick. A plan selects one project or a hold per region and common rules for gas, investment, recovery, conservation and trade. A plan that cannot be funded fails as a whole. A preview computes five draft years, then continues the operating rules without additional projects. Adoption adds exactly the submitted plan to the journal. Undo reopens the last decision. Downloads include the pathway, optional weather seed and ordered adopted plans. All accounts are derived by replay.

## Opening inventory

| Region | People | Cropland km² | Habitat km² | Wind km² | Open km² | River base GL | Hydro factor |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| River Delta | 10,000,000 | 11,000 | 6,000 | 3,000 | 4,000 | 1,200 | 0.65 |
| Foundry Basin | 12,000,000 | 10,000 | 5,000 | 2,000 | 5,000 | 1,100 | 1.10 |
| Highlands | 8,000,000 | 14,000 | 5,000 | 4,000 | 1,000 | 1,650 | 1.35 |

Each has the [basin's opening stock sheets](ecodyco.md). A material tick is one kilotonne (kt) of metal or timber. Gas is measured as potential electricity in gigawatt-hours (GWh). Each region has 800,000 kt metal, 1,200,000 kt timber and 1,800,000 GWh gas equivalent across reserve, ready and waste. Waste is unavailable for new extraction until returned. Keep the three identities separate. Capital and service quantities are economic indices. They cannot be counted as physical tonnes. All regional factors, reserves, yields and conversion efficiencies are game assumptions.

## Annual order of operations

1. **Read the common opening.** All three regions read the previous closing surface anomaly. Pressure is the number of whole 0.30 °C steps above 1.20 °C, floored at zero. Fixed seasonal stress for the Delta repeats 0, 1, 0, 4, 2. Add two for the Basin and one for the Highlands, modulo five. An optional seed selects a common annual draw before applying the same regional offsets.
2. **Determine needs and water availability.** The population index counts hundreds of people and also drives the labour term in the Solow request law. Each region approaches 1.5 times its opening population with annual growth of `0.02 × population × (1 − population / ceiling)`. A shortage in the previous year halves growth. Use opening residents for current needs. Round household requirements up to the next whole kt or GWh. Food demand is 300 kg per person per year and home electricity is `800 + 100 × pressure` kWh per person per year. Conservation reduces waste to require 270 kg and reduces household power by 15%. Building retrofits multiply the resulting power demand by 0.75. These assumptions keep essential needs separate from the adaptive demand for housing and transit.
3. **Dispatch production.** River flow is the base plus 100 GL per complete 4,000 km² of mature habitat less 100 GL per unit of weather stress or pressure, floored at zero. Reserve the first 100 GL for ecosystems or all available flow if smaller. A GL is a billion litres. Non-consumptive hydro precedes farm withdrawals. Apply the [EcoDyco flow sheet](ecodyco.md) to incident energy of `200,000 GWh × hydro factor × river / (base + 100 GL)`. Add 4,000 GWh base supply and 4,000 GWh per wind zone. Dispatch base and wind, hydro and stored energy, then gas, limited by actual extraction, inventory and the cap. The cap is 0–24 TWh per region. One TWh equals 1,000 GWh. Reserve power for homes first, then water-feasible planting. Use the remainder in the common EcoDyco recipe allocator for housing, transit and metal recovery. Only actual hydro and gas use fund hydro and gas investment. The hydro share and recycling target range from 0 to 100%.
4. **Harvest and build.** Each 1,000 km² of crops requires 100 GL and 1,000 GWh. Drip irrigation lowers these to 60 GL and 750 GWh. Plant whole km² only, rounding the required inputs up. A fully planted zone produces 300 kt, or 390 kt with improved seed. Fisheries contribute `max(0, habitat km² − 4,000) × condition / 1,000` kt. Truncate crop and fish outputs independently. Use the opening land mix. Commission projects after this harvest.
5. **Clear trade, then store surpluses.** Deduct 5% of opening grain, rounded up, for spoilage. Meet local needs first. If sharing is enabled, send excess harvest and usable reserves to unmet food orders. Send unused wind, base and spilled hydro to unserved households. Energy imports cannot restart industry or planting this year. Start with sender `year modulo 3` in the order Delta, Basin, Highlands and visit the two following recipients cyclically. Each directed link carries at most 1,200 kt of food and 4,000 GWh per year. A pair of active freight ports raises its food limit to 3,000 kt. Debit and credit each shipment once. No relaying or transport losses. Granaries can carry 2,500 kt per region to the next year. Record unstoreable surplus and curtailment explicitly.
6. **Update the inheritance.** Each region starts with 2.5 construction capacity, capped at three. Each project costs one, paid out of the opening balance. Each year 10% of actual housing and transit service units replenish capacity, falling to 5% below 40 support. Support starts at 65. Add two, subtract the food deficit fraction times 20 and home deficit fraction times 15, rounding penalties up separately. Subtract one more below 35 habitat points. Clamp to 0–100. Housing and transit are service flows. Projects spend accumulated construction capacity. This edition has no separate physical inventory of buildings or demolition.
7. **Advance the atmosphere once.** Sum actual regional combustion and land releases before rounding. Apply the residual outside pathway once. Update the common climate, then expose the closing anomaly for all three regions next year.

### Land and habitat

Wind moves 1,000 km² from open land to wind. Restoration moves 1,000 km² of cropland into recovery. It joins mature habitat at the next council boundary. Expansion moves 1,000 km² of habitat to fields and transfers 100,000 tC to the atmosphere. Each region's land carbon store starts with 100,000 tC per original habitat zone. Restored land earns no automatic carbon credit. Once that initial store is exhausted expansion is unavailable. The five land categories must total 24,000 km² in each region.

The habitat score is opening condition scaled by mature area up to 8,000 km². Condition starts at 85. Its annual target is `55 + min(8,000, mature km²) / 160 − 3 × pressure − gross timber kt / 2,500`. Reduce the target by 15 if ecological flow falls below 100 GL. Clamp to 0–100. Condition approaches that target by at most two points of recovery or four points of decline each year. This is a habitat proxy with fisheries feedback. It does not estimate species abundance or extinction.

### Global carbon budget

The [Global Carbon Budget 2025](https://essd.copernicus.org/articles/18/3211/2026/) estimated 11.5 GtC of 2025 human emissions and 4.4 GtC of atmospheric growth. It reported a global annual mean near 425.64 ppm and an increase near 2.1 ppm. Use their difference, 423.54 ppm, as an opening proxy. The game compares one annual step with those scales. An annual mean differs from an instantaneous January concentration.

Start with 304,305 MtC of excess carbon. Persistent, slow and fast pools contain 64,805, 112,500 and 127,000 MtC. The [common climate equations](#annual-climate-calculation) remove 750 and 6,350 MtC from the slow and fast pools in the first year. An 11,500 MtC input therefore increases atmospheric carbon by 4,400 MtC. At 2,120 MtC per ppm above 280 ppm the first close is 425.615 ppm. The pool partition fits that opening balance only. Later uptake, heat response and impacts remain illustrative.

Each GWh of actual gas use emits 100 tC across the three regions, with one common conversion. The fixed-season default opening emits 4,111,800 tC. Reserve four whole MtC of the 11,500 MtC budget for the explicit regions, leaving 11,496 MtC outside. Carry the remaining 111,800 tC into 2026. Never adjust outside emissions in response to a different plan. The remaining outside pathway either stays level, declines linearly to zero by 2055, or rises by 130 MtC a year until 2055. Use that final rate thereafter. With zero combustion and no land release in 2025, the atmosphere receives 11,496 MtC.

### Annual climate calculation

The Rust climate model uses separate opening inventories for the [three-region campaign](#global-carbon-budget) and the [delta and basin experiments](editions.md#climatepulse). The same calculation advances each experiment by one year.

1. Move 1/150 of the opening slow carbon pool and 1/20 of the fast pool into the sink. Allocate 20% of new emissions to the persistent pool, 30% to the slow pool and the remainder to the fast pool. Each 2,120 MtC in the three pools adds one ppm to a baseline of 280 ppm.
2. For the resulting concentration `C` in ppm, calculate total forcing `F = 5.35 × ln(C / 280) + 0.5` in W/m². The final term represents other forcing. The engine approximates the logarithm with a 24-term series.
3. Use the same opening surface and deep ocean anomalies `S` and `D` for both heat updates. They start at 1.20 °C and 0.30 °C. Transfer `Q = 0.7 × (S − D)` W/m² to the ocean. The surface changes by `(F − 1.2 × S − Q) / 8` and the deep ocean by `Q / 100`. Each full 0.30 °C above 1.20 °C adds one unit of pressure the following year.

The engine stores whole MtC, thousandths of a ppm, millionths of a kelvin and millionths of a watt per square metre. Integer division truncates toward zero. The [pulse check](editions.md#climatepulse) tests the timing of the response.

### Verification contract

[The Atka property](world.json) targets **Shared essentials with rising outside emissions and fixed seasons**. Require three regions, the 72,000 km² footprint, fixed resource totals, bounded water use, balanced food and power, matching transfers, one pressure value, population bounds, carbon closure and zero essential shortages. For all 75 years atmospheric excess plus uptake must equal opening excess plus cumulative inputs. Cumulative regional releases in tC must equal the sector contribution already reported in MtC multiplied by a million plus the carry. The no-shortage predicate belongs to this witness strategy. Other strategies may fail.

For the [2098 observation](world-drought.json), require 2,272 kt shipped and received. The [negative control](wrong-trade.json) creates one extra kt on arrival. It must fail at row zero. The [Atka instructions](index.md) explain how to run these checks. Rust separately verifies annual chronology, individual reservoirs, openings, link capacities, stored amounts, per-region deliveries, climate inputs and replay. A passing fixture cannot establish that every weather seed is survivable.
