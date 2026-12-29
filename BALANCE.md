# Testing worldcouncil as a system

[Play offline](README.md) · [World v2 rules](spec/mandate.md) · [World v2 checks](tests/mandate.rs) · [Delta rules](RULES.md) · [Delta checks](tests/reference.rs)

## World v3 water trial

[Play the separate water trial](https://f1b0-gh.github.io/worldcouncil/?edition=v3) · [Water rules](spec/water.md) · [Replay](REPLAY.md#replay-the-water-trial)

In v2, adding habitat can increase the flow available to farms. In v3 the bonus stops at 100 GL. A restored zone claims 20 GL each year before irrigation, beginning in the year of the vote. This is a game design assumption. The model gives every zone the same annual claim, including wet and dry years.

**Can a council still restore most fields safely?** The [eight-field v2 schedule](examples/early-restoration.json) under v3 rising emissions misses 7,019 kt of food in fixed seasons and clears zero of 2,000 weather histories. The unchanged maintenance schedule clears 1,994. Both schedules meet fixed-season household power needs.

A [deterministic local search](src/dst/water.rs) starts with Shared essentials and adds one restoration at a time. An exploratory search concentrated five fields in the Delta. Its habitat score stops increasing after two. To compare additional habitat, the measured search limits each region to the area that can earn points. Only the optimizer has this limit. It adjusts conservation and other construction as well. Each row represents a whole schedule.

The [seven frozen plans](spec/water-plans.json) used fixed seasons and 16 training seeds under rising emissions. Validation replays the same plans on 2,000 other seeds (90000–91999) per outside pathway. The default count replaces a blocked regional project with Hold. **Strict** stops the campaign on the first refusal. All flexible successes also completed every scheduled restoration. The habitat and food columns use fixed seasons under rising emissions.

| Restored zones | Habitat / 300 | Food gap · kt | Rising clear | Rising strict | Steady clear | Declining clear |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 142 | 0 | 1,994 | 1,987 | 2,000 | 2,000 |
| 1 | 159 | 0 | 1,984 | 1,942 | 2,000 | 2,000 |
| 2 | 177 | 0 | 1,952 | 1,763 | 2,000 | 2,000 |
| 3 | 190 | 0 | 1,147 | 1,055 | 1,584 | 1,584 |
| 4 | 203 | 43 | 554 | 524 | 2,000 | 2,000 |
| 5 | 218 | 108 | 170 | 119 | 1,386 | 1,386 |
| 6 | 232 | 2,413 | 54 | 41 | 1,386 | 1,386 |

**Why do four fields sometimes beat three?** Two decisions differ. The four-field plan conserves in 2025 and replaces the Basin’s 2045 wind project with restoration. In a follow-up on the same seeds, switching on conservation in the three-field schedule raised its steady and declining successes to 2,000 each. Switching it off in the four-field schedule lowered both to 1,584. Under rising emissions, with both conserving in 2025, the three-field plan clears 1,440 and the four-field plan clears 554. The [original results](spec/water-results.json) still report the schedules selected before validation. Better plans can exist. These experiments do not establish an optimum or measure player enjoyment.

Repeat the follow-up with the same runner. The fourth and fifth entries are the plans with three and four fields.

```sh
jq -c '.[3].plans[0].sufficiency=true | .[4].plans[0].sufficiency=false' spec/water-plans.json | target/release/dst water-validate
```

**What do the lessons teach?** The opening contains no restoration and keeps the same port and freight results. In the 2055 Basin lesson, putting wind first leaves a cumulative 1,109 kt food gap. Port first covers the 2079 gap, then leaves 43 kt unmet in 2099. The [400 strict trials](spec/water-weather.json) yield 397 successes for renewal, 26 for wind first and 140 for port first. The amended port-first rule clears 142. Those trials use seeds 0–399 and a different schedule from the search above.

The 2100 readiness verdict is a separate handover measure. For example, under rising emissions and fixed seasons, the Basin inherits irrigation and earns **Ready** with the last Shared essentials renewal. If that regional slot stays idle, it earns **Fragile**. Both meet needs through 2099. The [Rust tests](tests/water.rs) check both outcomes.

## World v2 decisions

The regular campaign starts with World v2. The independent DST checks cover three editions on 4,096 seeds each, totalling 12,288 campaigns and 2,764,800 regional years. Reproduce them with `cargo run --locked --release --bin dst -- world-sweep 4096`. The port lesson uses v2. The archived freight comparison and atlas preserve v1. Run `cargo run --locked --release --bin dst -- balance` to repeat the [matched experiments](src/dst/balance.rs). The following results measure specific schedules. They do not measure player skill or rule out a better strategy.

### Can early restoration beat maintenance?

**Yes, when the council can skip a blocked project.** Restoring in 2055 exposes a real risk for that particular schedule. It does not establish a general trade-off between habitat and food security. The [Rust search](src/dst/search.rs) found a schedule with eight restorations, six before 2050. In Foundry Basin the first three councils all restore fields. The plan also changes conservation and the timing of other works. This comparison cannot isolate the effect of land use alone.

We selected the [early restoration plan](examples/early-restoration.json) using fixed seasons and 16 training seeds (10000–10015). We froze it before comparing both schedules under rising outside emissions on the same 2,000 other seeds (50000–51999). Both meet all food and household power needs in fixed seasons.

| Plan | Fixed habitat / 300 | Fixed regional emissions · MtC | Fixed support in each region | Clear if blocked projects skipped | Strict clear | Strict shortages | Strict refusals |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Shared essentials | 142 | 66.973 | 40 | 1,986 | 1,977 | 14 | 9 |
| Early restoration | 267 | 62.053 | 50 | 2,000 | 1,964 | 0 | 36 |

A strict run stops at the first unavailable project. That rule reverses the ranking. The flexible rule holds only the affected regional slot and keeps the remaining schedule. For example, on seed 50047 the Delta lacks capacity for the 2095 port in the early plan. Holding that slot protects provision through 2099 but leaves a different inheritance. Shared essentials first misses a need in 2099 on seed 50066.

The [validation report](spec/search-results.json) also records habitat minima, cumulative carbon and minimum support across regions. After maximizing habitat, the search rewards higher support in the least supportive region. The game has no final support bonus. Its construction rules already slow replenishment below 40. This is a local search over a limited set of decisions. Neither the search nor the weather sample establishes a global optimum. [Repeat the search and validation](REPLAY.md#search-for-a-schedule).

### Why would restoring a field prevent hunger?

After validation, we changed just the Delta’s **2045 restoration** to Hold. The two versions meet all needs in fixed seasons. On the same 2,000 weather seeds, the amended schedule drops from 2,000 to **883** clear histories when blocked projects are skipped. The other 1,117 have shortages. With strict enforcement, 419 clear, 513 finish with shortages and 1,068 stop on refusal. These are follow-up comparisons on known seeds.

| River Delta, fixed seasons | Restore in 2045 | Hold in 2045 |
| --- | ---: | ---: |
| 2049 harvest · kt | 3,780 | 4,173 |
| Mature habitat in 2050 · km² | 8,000 | 7,000 |
| River flow in 2089 · GL | 700 | 600 |
| 2089 harvest including fish · kt | 3,870 | 3,498 |

The [regional equations](src/world/region.rs) add 100 GL of annual river flow per full 4,000 km² of mature habitat. At 8,000 km² the Delta crosses a threshold. In 2089 it can irrigate all 9,000 km² of remaining fields, while the larger farm area on the other path can irrigate only 8,333 km². Habitat also supports fish. A field costs food early and can improve both food and habitat later. This sharp water benefit is a game assumption. On seed 50002, holding the Delta slot leaves **Foundry Basin** 45 kt short in 2089, before the next council can refuse construction. The [regression test](tests/review.rs) checks both histories.

Early restoration and Shared essentials differ in one conservation vote, in 2060. Keeping conservation on that term with the optimized projects lowers fixed final support from 50 to 40 in each region. All 2,000 flexible runs still meet needs. Strict successes rise from 1,964 to 1,969. The extra support is visible at handover but carries little incentive in this case.

Reproduce each single change independently with the release runner and jq.

```sh
jq -c '.campaign.plans[4].projects[0]="hold"' examples/early-restoration.json | target/release/dst validate
jq -c '.campaign.plans[7].sufficiency=true' examples/early-restoration.json | target/release/dst validate
```

### Fixed schedules and controls

**Can a player finish building by 2050?** For seeds 0–599, shuffle the six v1 Shared essentials projects with Fisher–Yates. Each region uses that same order, then holds for nine terms. Keep trade and conservation on. Draw one gas limit from 0–24 TWh and two percentages from 0–100 for recovery and hydro investment per history. Use the fixed seasons. Replay exactly the same proposals under both editions. This independent protocol allows reproduction without the original reviewer’s random draws.

| Outside emissions | Edition | All needs met | Shortages | Plan refused |
| --- | --- | ---: | ---: | ---: |
| Steady | v1 | 426 | 113 | 61 |
| Steady | v2 | 0 | 518 | 82 |
| Rising | v1 | 425 | 113 | 62 |
| Rising | v2 | 0 | 518 | 82 |

A refusal means a project in the prescribed schedule became unavailable. The player can choose a different project or hold. These trials stop at refusal and never count it as a completed game. A completed game counts as clear only if all three regions meet household power and food needs in every year.

**Does habitat compete with maintenance?** In v1 under rising emissions, adding habitat restoration in every region in 2055, 2060 and 2065 raises final habitat from 145 to 270 out of 300 with fixed seasons. Both plans meet needs across all 400 weather seeds. In v2 the same continuous policies erode support and the three rounds of restoration become infeasible on all 400 seeds.

The v2 [Shared essentials schedule](src/world/report.rs) invests in wind and freight early in the Basin, water and crops elsewhere. It relaxes conservation in five terms to rebuild support and renews infrastructure before expiry. Hold the full fixed-season schedule constant across weather seeds 0–399. Compare it with an alternative that restores a field in each region in 2040 instead of funding two granaries and improved Basin crops.

| Outside emissions | Plan | All needs met | Shortages | Refused | Fixed-season habitat / 300 | Fixed-season emissions MtC |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Steady | Maintenance | 400 | 0 | 0 | 149 | 65.909 |
| Steady | Restore in 2040 | 231 | 169 | 0 | 192 | 65.556 |
| Rising | Maintenance | 397 | 0 | 3 | 142 | 66.973 |
| Rising | Restore in 2040 | 53 | 44 | 303 | 183 | 66.480 |

Both choices meet all needs in the separate fixed seasons. Restoration improves habitat and reduces emissions in that example. The alternative loses reliability under variable weather. These choices do not establish an optimum. The support costs, caretaker threshold and service lives are design assumptions that still need player testing.

**What happens after hunger?** The isolated v1 Basin could reach 2099 with a harvest of 74 kt for 4,369 kt of demand, zero support and full construction capacity under steady emissions. In v2, five severe years in the idle opening term put the Basin under caretaker control in 2030. It can build again in 2035. The [mandate case](spec/mandate-case.json) checks both handovers. Hardship slows population growth. The model omits migration and mortality.

**What can regional emissions change?** World v2 starts at 1.37 °C above 1850–1900, using the estimated human contribution for 2025 from [Forster et al.](https://essd.copernicus.org/articles/18/3889/2026/). The steady idle case closes 2034 at 1.641291 °C, a rise of about 0.27 °C in ten ticks. The historical human-induced rate for 2016–2025 provides a comparison only. The game’s deep ocean state and future response remain illustrative. Under rising emissions, the two v2 fixed-season examples in the table end just 0.000001 °C apart. The map highlights regional carbon emissions and labels warming as global context.

### The 2055 Basin decision

[Play the comparison](https://f1b0-gh.github.io/worldcouncil/#basin) before reading the outcomes. This trial changes one region. Foundry Basin has 3 capacity in 2055, enough for either a 0.5 renewal or a 1.5 restoration. Only one project fits. Its port expires in 2060. All other regions follow **Shared essentials** under rising emissions.

| Basin schedule | Fixed food gap · kt | Final habitat / 300 | Regional emissions · MtC | Needs met | Shortages | Refused |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Renew in 2055 | 0 | 142 | 66.973 | 397 | 0 | 3 |
| Restore in 2055, wind in 2075, port in 2080 | 664 | 155 | 66.701 | 75 | 321 | 4 |
| Restore in 2055, port in 2075, wind in 2080 | 0 | 155 | 66.820 | 305 | 92 | 3 |

The first three measurements use fixed seasons. All schedules meet electricity needs. After restoration with wind first, the only food shortage occurs in 2079. The Basin needs 4,620 kt, harvests 2,110 kt and has no usable stores. The Delta sends 646 kt and the Highlands send 1,200 kt, leaving 664 kt unmet. Leaving the 2055 slot idle produces a different gap of 690 kt.

Switching the order keeps both harvests identical through 2075. The port enters service in 2076. In 2079 the same 2,110 kt harvest now receives 2,300 kt from the Highlands and 210 kt from the Delta. This closes the gap and preserves the 13 extra habitat points. Building wind later raises cumulative emissions by about 0.119 MtC.

The last three columns use [the same 400 weather seeds](spec/renewal-weather.json) per schedule. A refusal stops the trial at the first infeasible project. The Delta lacks capacity for a port renewal in 2095 on seeds 172, 233 and 299. With wind first after restoration, a caretaker council also blocks the Basin port in 2080 on seed 274.

A fourth rule uses only current council information. After restoration it advances the port in 2075 if absent and affordable, swaps wind into 2080 and skips unavailable projects in each region. It advances the port on all 400 seeds and skips the three Delta renewals. **308** games meet needs and **92** have shortages. Handling refusals lets those three campaigns finish. The remaining shortages show the limits of this particular recovery. [Reproduce the study](REPLAY.md#replay-the-2055-basin-decision).

### Can one strategy win on every measure?

The [strategic depth study](spec/depth.md) compares nine rules on seeds 0–399 under rising emissions. Each rule uses Hold whenever a scheduled regional project is unavailable. An amended history finishes and counts toward its actual outcome. The earlier fixed schedules stop on refusal, so their counts differ.

| Rule | All needs met | Amended histories | Habitat wins | Transition wins |
| --- | ---: | ---: | ---: | ---: |
| Shared essentials with maintenance | 400 | 3 | 92 | 182 |
| Restore, wind first | 76 | 4 | 76 | 16 |
| Restore, port first | 308 | 3 | 308 | 202 |
| Build for demand | 0 | 224 | 0 | 0 |
| Always conserve | 0 | 400 | 0 | 0 |
| Never conserve | 0 | 393 | 0 | 0 |
| No gas | 0 | 400 | 0 | 0 |
| No sharing | 0 | 400 | 0 | 0 |
| No projects | 0 | 0 | 0 | 0 |

Habitat and transition wins require a complete campaign without shortages. Habitat rewards the highest final score. Transition rewards the lowest total regional emissions with every region at 40 or more support at handover. Ties share credit. The last five rules each change one aspect of maintenance.

**Within these nine rules**, maintenance meets needs on every seed after skipping three blocked Delta renewals. Advancing the port after restoration preserves more habitat and wins the transition comparison more often. On the eight aggregate measures in the specification, port first dominates wind first. Wind first still earns 16 transition wins on individual seeds. A rule that could choose after seeing each entire history could match maintenance on provision and reach 61,384 total habitat points, up from 57,380 for maintenance. That extra 10.01 points per game assumes perfect information.

**When is the second chance too late?** Both restoration orders work on 76 seeds. Port first alone works on 232. Neither works on 92 and wind first alone never works. On all 92 common failures the first shortage predates service in 2076. The 2075 swap cannot prevent that earlier loss. Seeds 4, 0 and 1 are the first examples of the three populated groups respectively. Other interventions remain untested.

**Do late decisions matter?** For each council we changed one of eight decisions at a time on the first 32 seeds. Of 120 changes, 48 turned at least one successful history into a shortage and 12 left all tracked measures unchanged throughout this sample. In 2075, dropping the scheduled project in the Delta, Basin or Highlands caused shortages on 32, 31 and 32 seeds respectively. In 2095, dropping any one regional project left the measured outcomes unchanged on all 32 seeds. Closing trade or reversing conservation that term caused shortages on all 32. The 2099 cutoff limits what a late project can affect. [Reproduce the 7,440 histories](REPLAY.md#check-the-strategy-comparison).

**What changes in 2100?** The preceding measurements stop at the 2099 harvest. With fixed seasons and rising emissions, Shared essentials leaves five active works per region. Holding all three 2095 slots leaves four each. The two ports and Basin irrigation renewed in 2095 would have lasted until 2125. Restore a Highland field in that slot instead and its 1,000 km² matures at handover. The [handover test](tests/review.rs) checks the preview, adopted outcome and ageing without simulating an extra harvest. The report makes that difference visible without assigning a value to future yields.

## World consistency review

The original delta and basin were internally balanced experiments with separate clocks, inventories and sector multipliers. With steady outside emissions and fixed weather, the idle delta burned three units in 2025 at 200 MtC per unit. The basin burned twelve at 100 MtC per unit. Adding each to the same assumed 8,300 MtC outside pathway gave different totals of 8.9 and 9.5 GtC. Adding those two totals together would count the outside world twice.

The [three-region campaign](knowledge/world.md) addresses the following issues in a separate edition. The older exercises retain their rules and save formats.

| Question | World v1 treatment | Remaining limit |
| --- | --- | --- |
| Which atmosphere does a region inherit? | One world clock, one opening pressure and one closing climate transition each year | The rest of the planet follows a prescribed pathway |
| Do resources balance? | Three sets of stock sheets, physical units, bilateral food and electricity deliveries, grain and power storage | No material trade, prices, transmission losses or international markets |
| Do needs follow population? | The same regional population drives food, home power and labour. Earlier shortages slow growth | No age structure, mortality or explicit migration |
| How does the ecosystem respond? | Mature area, restoration delay, timber extraction, warming and low flows affect habitat or fisheries | Habitat is a proxy. Each catchment has its own runoff |
| What can a council change? | Irrigation, seed, retrofits, ports, storage, wind, conservation, trade and land use | Construction costs use service capacity. Individual buildings have no demolition schedule |

### Why the old delta cannot meet both needs in 2098

In the fixed dry season of 2098, demand after food cooperatives is `30 + 14 − 3 = 41`. Home power after passive cooling is `8 + 7 + pressure − 2`. Give the delta every upgrade, eight gas units, an idle mill and free reallocation of all 24 plots. Even allow more wind sites than earlier councils could build. The [upper-bound test](tests/world.rs) enumerates the wind and marsh counts and uses every remaining plot for crops subject to water and power.

| Opening pressure | Optimistic food supply while meeting home power | Shortfall against 41 |
| ---: | ---: | ---: |
| 0 | 40 | 1 |
| 1 | 38 | 3 |
| 4 | 32 | 9 |
| 5 | 32 | 9 |

Even with zero heat pressure, four wind sites, eight marsh and twelve working fields yield 36 crop units and four fish units. No allocation does better while meeting household power. This proves an unavoidable choice in the old fixed-weather rules. It says nothing about a particular real watershed. The new edition uses different units and opening regions. Its numerical deficits cannot be subtracted from the old teaching units.

### World v1 comparisons

Run `cargo run --locked --release --bin dst -- world-report` for the [nine input histories](src/world/report.rs) and their results. Each row covers 2025–2099 with the same five-season cycle and regional offsets. Totals include all three regions. The power gap measures unmet household electricity. The temperature is the 2099 closing global anomaly.

| Outside | Policy | Food gap kt | Power gap GWh | Food traded kt | 2098 food gap kt | Regional emissions MtC | Warming °C |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Declining | Hold, isolated | 173,819 | 0 | 0 | 4,023 | 89.582 | 1.416 |
| Declining | Shared essentials | 0 | 0 | 7,502 | 0 | 74.885 | 1.416 |
| Declining | Build for demand | 0 | 0 | 30,552 | 0 | 74.915 | 1.416 |
| Steady | Hold, isolated | 286,833 | 44,229 | 0 | 7,165 | 90.047 | 2.624 |
| Steady | Shared essentials | 0 | 0 | 31,646 | 0 | 76.982 | 2.624 |
| Steady | Build for demand | 0 | 0 | 59,625 | 0 | 77.176 | 2.624 |
| Rising | Hold, isolated | 312,131 | 83,037 | 0 | 7,592 | 90.548 | 2.945 |
| Rising | Shared essentials | 0 | 0 | 51,289 | 0 | 76.209 | 2.945 |
| Rising | Build for demand | 7,626 | 0 | 77,721 | 2,239 | 77.311 | 2.945 |

The isolated control uses no projects, 25% recovery, 50% hydro investment and a 16 TWh regional gas cap. Both examples open trade, retain that cap, request 65% recovery and direct 80% of energy investment to hydro. Each council commissions the same project in all three regions. Shared essentials enables conservation and builds irrigation, improved crops, retrofits, wind, granaries and ports in that order. Build for demand keeps standard consumption and builds crops, irrigation, wind, granaries, ports and retrofits. After six councils, both hold capacity for the remaining nine. The examples change multiple policies together.

**Isolate freight capacity.** Under rising outside emissions, the Shared essentials plan moves 2,272 kt in 2098 and meets all essential orders. Replace only the port projects with holds. The link limit stays at 1,200 kt and a 328 kt shortage remains. This is a concrete case where available supply and deliverable supply differ.

**Scale matters.** The [2025 opening budget](spec/world.md#global-carbon-budget) uses the [Global Carbon Budget 2025](https://essd.copernicus.org/articles/18/3211/2026/) as an anchor. The three regions contain 30 million people at opening. Their emissions affect global temperature very little at the precision displayed. Outside emissions dominate the global response. The scenarios show a much larger effect on local shortages. Only the opening budget is calibrated.

**Reproducibility.** The [world Atka contract](spec/world.json) checks 75 annual observations from the rising Shared essentials case. The [seeded runner](src/dst/world.rs) separately exercised 4,096 campaigns, 307,200 years and 921,600 regional years, including legal histories with shortages. The two successful fixed-weather strategies under steady emissions establish feasibility for those inputs only.

## Paired weather trials

For the archived World v1 freight comparison, start with **Shared essentials** and rising outside emissions. In one history exchange only the 2050 port projects for holds. Use the same seed on both sides, then repeat for seeds 0 through 4,095. All 4,096 pairs completed. Building ports reduced cumulative unmet food by 258–15,364 kt per campaign. No trials tied or worsened on that measure. With ports, 4,085 histories met every essential need. Without them, none did. Reproduce the [paired report](experiments/paired-weather.json) with `target/release/dst paired-sweep 4096`.

The fixed seasons are a separate case. The first shipment difference occurs in 2064 and the first unmet need without ports in 2089. In 2098 the Delta needs 3,632 kt and harvests 2,104 kt on each path. The port history adds 310 kt of opening grain less 16 kt spoilage and 1,234 kt of imports. The alternative has empty stores and imports 1,200 kt. **The difference is 294 kt of usable grain and 34 kt of extra imports.** The [Atka case](spec/ports-case.json) checks both, including the first affected years.

### Strategy atlas

The atlas applies the same weather to three fixed construction schedules under the selected outside pathway. Under rising emissions, sufficiency covers all food orders in the first 32 seeds. Conservation leaves 152 kt unmet on seed 4. In the [larger report](experiments/atlas-rising.json), conservation has the smallest average shortage despite leaving more individual campaigns with a gap.

| Strategy | Trials with a gap | Food shortfall over 4,096 trials · kt | Largest individual gap · kt | Closing habitat · out of 300 |
| --- | ---: | ---: | ---: | ---: |
| Conservation | 12 | 2,306 | 619 | 234 |
| Sufficiency | 11 | 4,535 | 806 | 145 |
| Technology | 4,096 | 37,279,146 | 17,632 | 145 |

Run `target/release/dst advice 4096`. The ranking uses total shortfall. On seed 434 conservation meets every order while sufficiency misses 35 kt. The reverse occurs on seed 4. None of the three plans missed household power or was refused in this sample. These frequencies describe the game's weather generator.

### Downstream water and steel

Replay the fixed-season rising Shared essentials history. Open **River district** and leave imports, restoration and passage on. Start in 2025. All three rows use the same residual flow after irrigation and the ecological reservation. The district uses a separate 1,500 tonne stock of salvage. Recovered components can pass through several builds, so cumulative steel use can exceed that inventory.

| Gate policy | Years active | Steel committed · t | Settlement · GL | Estuary outlet · GL | Public majority years | Concession majority years |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Repair once per gate | 65 | 3,480 | 4,220 | 5,525 | 47 | 37 |
| Replace at expiry | 61 | 4,200 | 4,200 | 5,545 | 45 | 36 |
| No gate | 0 | 0 | 3,665 | 6,080 | 54 | 40 |

The first gate opens in 2027. In 2030 the district receives 540 GL and the estuary receives 410 GL. In 2043 both flows reach zero. Repair uses 120 tonnes in 2037. The first settlement difference from replacement occurs in 2038. Without imports, the gate retires in 2037 and the yard needs five years of scrap recovery to start a new one.

In 2033 the utility allocates 123 service credits and 20 workdays. All four groups support it. Under concession, industrial workers gain 25 credits and pay four fewer workdays. Growers and industry vote yes. Households and estuary communities vote no. Physical output is identical. The [district rules](spec/futures.md#interpreting-the-district-accounts) define this advisory vote.

## Climate boundaries

The [opening reference](spec/world.md#global-carbon-budget) is 11,500 MtC input and 4,400 MtC atmospheric growth. The default opening matches both by construction. Its 425.615 ppm close falls 0.025 ppm below the 425.64 ppm annual mean used as a scale reference. Those observations cover different time intervals. The comparison cannot validate the response through 2099.

Across the nine fixed-season histories, closing concentration ranges from 378.892 to 641.088 ppm and warming from 1.416 to 2.945 °C. With the outside pathway held fixed, the largest concentration difference among strategies is 0.003 ppm. These ranges describe the game scenarios.

The [candidate inventory](spec/inventory-input.json) reallocates a hypothetical 10 MtC from the outside account. The residual drops to 11,486 MtC and the reference sum stays 11,500 MtC. Actual releases of 9,500,000 tC plus the original 4,111,800 tC give 13 whole MtC plus a carry of 611,800 tC. Adding the residual gives a climate input of 11,499 MtC this year.

## What changes the trajectory?

The following are exact outputs from the local teaching model. They compare identical initial stocks, a fixed sequence of seasons and the same demand schedule. The six councils act in 2025, 2030, 2035, 2040, 2045 and 2050.

| Thirty-year operating path | Food gap | Household power gap | Carbon | Ore left | Support in 2055 |
| --- | ---: | ---: | ---: | ---: | ---: |
| No projects, idle mill, gas allowed | 545 | 89 | 120 | 22 | 0 |
| New wind each council, mine ore | 69 | 0 | 58 | 0 | 60 |
| New wind each council, recycle scrap | 21 | 0 | 31 | 22 | 98 |
| Wind, tidal restoration and food cooperatives | 5 | 0 | 16 | 22 | 100 |
| No projects or gas, households first | 759 | 94 | 0 | 22 | 0 |
| No projects or gas, farms first | 350 | 241 | 0 | 22 | 0 |

Gaps are sums of annual unmet units. Carbon counts fuel units burned. Rows one through four allow up to eight gas units per year and prioritize households. The fourth row uses recycling throughout, restores one field in 2025 and adds food cooperatives in 2035. The final two rows leave the mill idle.

### Three findings worth challenging

**Mining can produce more ready metal and less food.** The two wind programs build the same assets. Mining takes water from fields and uses additional power as the ore stock declines. In 2055 the mining path holds eight ready metal and 21 scrap. The recycling path has four ready metal and three scrap, with 22 ore still underground. Both retain nine installed metal. The metal account closes at 38 in each case.

**Annual limits have a political afterlife.** With Coastal wind and Return the tide in 2025 and Coastal wind again in 2030, a gas ban leaves support at 69 in 2035. Allowing up to eight yields 83. The first council has three votes and the second has four. That single vote determines whether wind and a food cooperative can be authorized together. The result depends on the assumed support thresholds.

**Rationing distributes scarcity.** In the last two rows the same zero-gas rule and the same physical capacity produce very different food and household power gaps. Reporting only emissions would conceal the choice. Neither run measures health effects, nutritional adequacy or distribution between actual households.

## Reproduce the trajectories

Run from the project root with Rust. The [fixed observations](tests/fixtures/README.md) include all six paths above and two shorter histories for the vote check. Each row gives the ordered input, last five annual balances, end state and affordable bundles.

```sh
cargo test --locked --test reference
cargo run --locked --bin dst -- handover
```

The test suite checks all 64 opening project subsets under 18 operating regimes. Of 1,152 combinations, 288 are admissible and 864 are rejected. It also checks 256 deterministic campaigns for accounting errors. These paths test implementation behavior. They are not independent samples of real ecosystems.

## Climate campaign results

These runs hold the original five seasons fixed, leave the mill idle, serve households first, allow eight gas units per year and invest in nothing. All burn the initial 120 local gas units. The representative sector emits 200 MtC per local unit. The remaining emissions come from the selected outside pathway. Run `cargo run --locked --bin dst -- climate` for the [full accounts](src/dst.rs).

| Outside emissions | Handover | Food gap | Household power gap | CO₂ (ppm) | Surface anomaly (°C) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Declining | 2055 | 548 | 79 | 438.879 | 1.740 |
| Steady | 2055 | 548 | 91 | 484.910 | 1.975 |
| Rising | 2055 | 551 | 91 | 506.536 | 2.078 |
| Declining | 2100 | 2,258 | 519 | 401.706 | 1.596 |
| Steady | 2100 | 2,258 | 616 | 543.066 | 2.468 |
| Rising | 2100 | 2,261 | 653 | 609.481 | 2.805 |

**First difference.** In all three climate runs the opening temperature crosses 1.50 °C by 2031. That year the grid faces one extra unit of cooling demand and the river loses one unit of flow. Edition 1 first reaches the equivalent local pressure in 2035. The climate campaigns use only the temperature rule.

**Pulse check.** Add eight local fuel units in 2025 to a control with zero local combustion. The surface responds that year and the deep ocean first differs in 2026. Only the rising outside pathway crosses a different local pressure threshold during these 75 years, affecting production inputs in 2075. The [test](src/climate.rs) also checks the fixed-point forcing calculation against a floating-point logarithm from 280 to 1,000 ppm.

The [Rust climate model](src/climate.rs) uses the same [annual calculation](spec/world.md#annual-climate-calculation) in the delta, basin and three-region campaign. Each experiment has its own opening inventory and emissions scale.

## Basin results

The [EcoDyco basin](knowledge/ecodyco.md) begins in 2025 with four housing orders and three transit orders. Hold the annual gas limit at 16, demand at Solow and outside emissions at 8,300 MtC a year. Vary only the shares of metal waste requested for recovery and power investment directed to hydro. Each row shows annual housing deliveries, the metal reserve after 2054, gas burned from 2025 through 2054 and the closing temperature anomaly. The [basin specification](spec/ecodyco.md) defines the units.

| Recovery | Hydro investment | Housing 2026 | Housing 2054 | Metal left | Gas burned | Warming (°C) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 25% | 50% | 4.033 | 0.666 | 463.536 | 231.385 | 1.9714 |
| 75% | 50% | 3.403 | 1.549 | 697.814 | 307.253 | 1.9863 |
| 25% | 90% | 4.033 | 0.672 | 464.234 | 179.202 | 1.9607 |
| 75% | 90% | 3.449 | 2.235 | 687.764 | 254.001 | 1.9756 |

In 2026 more recovery leaves less electricity for construction. By 2054 the extra metal supports higher output. With 75% recovery, shifting investment toward hydro raises 2054 deliveries while reducing cumulative gas use. Compared with the opening policy, this combination still burns more gas. A collapsing economy can look good on an emissions chart.

**Isolate the climate feedback.** Keep the first row's policy and compare steady with declining outside emissions. In 2043 the first basin reaches pressure two while the second stays at one. With identical opening hydro capital the warmer basin needs 2.219 gas units against 1.740. The [Rust tests](tests/ecodyco.rs) check this first divergence and compare the integer climate response against a separate floating-point heat calculation. These tests do not establish that the basin describes a real economy.

## Replay and recovery checks

The [Rust DST runner](src/dst.rs) used seeds 0 through 4,095 with generator and scheduler version 1. Across 201,855 simulated years it exercised 35,188 rejected investment packages, 17,624 late preview deliveries and 8,171 failed storage writes. The runner retried each adoption and checked for exactly one additional durable decision. Reproduce the sweep with `cargo run --locked --release --bin dst -- sweep 4096`.

The [basin runner](src/dst/basin.rs) exercised 4,096 seeds over 307,200 years. Each history has 15 five-year policy periods. Replaying the same commands as 75 single years preserved every output. The [Atka checks](spec/ecodyco.md) accepted all 75 baseline rows and rejected the altered combustion account.

The 316 cross-target comparisons cover 64 opening packages, 40 reference delta prefixes, 108 heatwave prefixes, 63 climate prefixes, seven basin runs, one climate-only pulse history, four World v1 cases, eight World v2 cases, one World v3 case and twenty experiment requests. Separate offline browser checks interrupted delta adoption before the write, after the write and before display confirmation. Each reload reached 2030 with one plan. A refused write left the opening intact until a successful retry. These tests exercise the local journal and simulated interruptions. They cannot establish resilience to hardware failure.

## Limits of the delta results

- The limited horizon favors assets whose costs or retirements fall after the selected handover.
- Seven mature marsh plots generate one more annual food unit than six, but water retention improves only at eight. Those thresholds affect the value of restoration.
- An active mill runs whenever it can, even if ready metal is already abundant. Continuous extraction can be wasteful by construction.
- Each unit of scrap yields one full unit of reusable metal. This assumption favors recycling.
- Heat thresholds and voting rules are fictional. A single support score represents the whole delta.
