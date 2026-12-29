# Delta rules · Edition 1

[Play](index.html) · [Engine](src/delta.rs) · [Test cases](tests/reference.rs)

## What is inherited

The opening year is 2025. Six five-year plans run through the end of 2054. The 2055 boundary is the final handover. There are no hidden draws. Comparing policies preserves weather and demand assumptions.

| Stock | Opening composition | Conservation rule |
| --- | --- | --- |
| 24 plots | 11 fields, 6 mature marsh, 4 open, 3 wind sites | Fields + mature marsh + restoring marsh + wind sites + open plots = 24 |
| 38 metal | 22 ore, 4 ready, 3 scrap, 9 installed in wind | Ore + ready + scrap + installed in all assets = 38 |
| 120 fuel units | 120 gas, zero cumulative carbon | Gas left + units burned = 120 |

The carbon identity counts fuel burned under a one-to-one teaching convention. It does not model molecular mass or atmospheric sinks. Annual water and electricity are flows. Food and household power deficits accumulate as measures of hardship. A good harvest cannot retroactively feed a household.

Support starts at 65 on a 0–100 scale. Below 40, a council can spend two votes. From 40 through 74 it gets three. At 75 and above it gets four. Unused votes expire at the handover.

## Projects

A council may select each project once per plan. Votes, ready metal and plots must all be available at the start. Reject an infeasible package as a whole. Project order has no effect. Output from a future year cannot pay for today's investment.

| Project | Votes | Metal | Immediate commitment and delayed effect |
| --- | ---: | ---: | --- |
| Coastal wind | 2 | 3 | One open plot yields 4 annual power for 20 years. Retirement returns the plot and turns installed metal into scrap. |
| Return the tide | 1 | 0 | Convert one field to young marsh. It matures after five annual ticks. |
| Extend the terraces | 1 | 0 | Convert an open plot to a field. If none were open at the start, reclaim one mature marsh. |
| Shared canals | 2 | 2 | Irrigate up to two extra fields whenever at least one unit of farm water is available. |
| Passive cooling | 2 | 2 | Reduce annual household power demand by two. |
| Food cooperatives | 2 | 1 | Reduce annual harvest needed by three through lower waste. |

The last three upgrades are permanent in this edition. The three inherited wind farms retire as 2029, 2034 and 2039 begin. A farm built in 2025 supplies the years 2025–2044 and retires as 2045 begins. Retirement precedes a council at the same boundary. The freed plot can be used immediately. Scrap must pass through the metal works before construction can use it.

If wind and terraces both require the last open plot, the joint request fails. Neither can silently displace protected land. Keep this explicit land rule when implementing alternative allocation policies.

## Annual sequence

All quantities are nonnegative integers. Division below rounds down. Let `t` be the number of years elapsed since 2025. The same five-year season pattern repeats. A higher stress level represents a dry season.

### 1. Read the inherited environment

```text
seasonal stress   = [0, 1, 0, 4, 2][t mod 5]
heat pressure     = floor(previous cumulative carbon / 50)
river flow        = max(0, 12 − seasonal stress − heat pressure + floor(mature marsh / 4))
renewable power   = 4 + 4 × active wind sites
power ceiling     = renewable power + min(annual gas limit, gas left)
```

The basic four power units represent an existing renewable supply. A council chooses a gas limit of zero, four or eight. Actual combustion occurs only for demand beyond renewable supply.

### 2. Operate the metal works

An idle works takes nothing. Mining converts one ore to one ready metal, using two water and two power. When twelve or fewer ore units remain at the start of processing, the same output takes four power. Recycling converts one scrap to one ready metal with one power. The mill runs at most once per year, ahead of other sectors. If the required stock, water or power is missing, it makes no transfer and takes no inputs.

### 3. Allocate power and water

Households require `8 + floor(t / 10) + heat pressure` power, less two with passive cooling. Farms draw on the river after mining. One available water unit permits one field, with a bonus of up to two fields from shared canals when farm water is positive. Land always bounds production.

Each working field also needs one power. After the mill, supply the priority sector up to its feasible demand, then supply the other from what remains. An irrigated plot without power cannot produce. The fuel bill is the excess of actual power used over renewable power, floored at zero.

### 4. Turn flows into services and political consequences

```text
food supplied  = 3 × working fields + max(0, mature marsh − 4)
food required  = 30 + floor(t / 5) − cooperative savings
food gap       = max(0, food required − food supplied)
power gap      = household demand − household power supplied
support change = 2 − min(8, food gap) − 2 × power gap − habitat penalty
```

Cooperative savings equal three with the upgrade and zero otherwise. The habitat penalty is one below five mature marsh plots and zero otherwise. Clamp support to 0–100. Burn the used gas and add it to cumulative carbon. Crossing a threshold affects heat pressure next year. Retire wind farms due at the new boundary. At a council boundary, mature the plots restored at the start of the plan.

### 5. Show which options survived

Enumerate the nonempty combinations of the six projects. Exclude permanent upgrades already in service. Compare the feasible sets for the next council under the draft and under continued current policies with no new projects. Count each distinct package once. Completed upgrades are excluded from both comparison sets. The comparison is local to the next handover. It does not value each option equally or measure all reachable long-term futures.

## Two useful checks by hand

**The first dry season.** Without changes, 2028 has 12 − 4 + 1 = 9 water. Eleven fields exist but nine work. They grow 27 food and the marsh supplies two more. Demand is 30. One food unit goes unmet even though the grid has enough power. The following boundary retires a wind farm.

**A political threshold.** Recycle scrap, prioritize homes and adopt Coastal wind plus Return the tide in 2025, then Coastal wind in 2030. With gas capped at eight, support reaches 83 in 2035. The four-vote package of Coastal wind and Food cooperatives fits. With gas banned throughout, support reaches 69 and only three votes are available. Both transitions can be inspected with the same physical opening.

## Relationship to EcoDyco

The [EcoDyco manual](https://dyco.lied.univ-paris-diderot.fr/EcoDyco/) describes an economy that requests production from a finite physical system. worldcouncil uses that question to organize the annual calculation. The following choices are specific to the delta.

| Concept | Implemented in this edition | Open work |
| --- | --- | --- |
| Economic demand and physical supply | Household and food demand are calculated independently of what the grid and farms deliver. | Derive demand and productive investment from alternative economic models. |
| Material stocks and flows | Metal moves among ore, ready stock, assets and scrap. Power and river flow expire each year. | Add material quality, residue, explicit external exchanges and physical units. |
| Requirements for production | Each operation draws specified material, water or electricity inputs. A shortage limits throughput. | Express recipes as data, and model competition across industries and regions. |
| Extraction and recycling | The marginal power cost of extraction rises once ore is depleted past a threshold. Recycling costs energy and depends on retired assets. | Explore continuous dissipation, response lags and non-unit recovery yields. |

The formulas above are original game rules. No EcoDyco source, parameter files or output trajectories are included. No numerical correspondence with EcoDyco has been tested. Any later comparison must name the source equations, map units and boundaries explicitly, and publish differences.
