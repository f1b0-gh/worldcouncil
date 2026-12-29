---
type: Specification
title: Which decision changed the outcome?
---

# Which decision changed the outcome?

## world.ports_v1

A comparison has two independent positions. Each consists of adopted decisions and an optional draft. Validate and replay them using the [annual rules](world.md) and, for v2 campaigns, the [mandate rules](mandate.md). A complete history cannot accept another draft. Project unfinished histories by applying the draft once and holding operating policies thereafter. Compare only histories with the same edition, outside pathway and weather seed. A pin copies the current draft. Preview, undo and adoption inside a comparison affect only the editable branch. Switching sides preserves the inspected year and region. Returning to the original restores its draft and journal. Downloads always describe the original adopted decisions.

The World v1 reference pair uses rising outside emissions, fixed seasons and the fifteen Shared essentials plans. Replace only the three projects of 2050 with holds. Require identical histories through 2049, one different council, common operating rules and unchanged weather draws. Independently clear every directed food route in sender order from available surplus, unmet demand and capacity. Match each received amount, including zero, and reconcile both local balances. Attribute local consumption to current harvest first, then usable stored grain, then imports. In 2098 Delta households need 3,632 kt. Harvest supplies 2,104 kt on both paths. Ports allow 1,234 kt to arrive, plus 294 kt of usable reserves from 310 kt stored. Without ports 1,200 kt arrives and stores are empty. The gap is 328 kt. The [pair predicate](ports.json) must reject [misattribution to freight alone](wrong-freight.json).

The first food shipment difference is 2064. The first essential shortage without ports is 2089. Use zero for an absent year in the Atka row. Keep shortages legal in the branch accounts. In weather trials use each integer seed for both branches and count lower, tied and higher cumulative food gaps with ports. Record infeasible branches outside that denominator.

## world.river_v1

The optional Delta water district uses residual runoff after the selected campaign’s ecological reservation and all existing irrigation. It cannot change the original harvest or spend a region's industrial stocks. A separate inventory consists of 600 tonnes of dismantled steel in the Delta and 900 tonnes at Foundry Basin. A shipment debits up to 300 tonnes at departure and becomes usable two years later. Recover up to 120 tonnes from opening scrap each year. Fabricating a sluice ties up 600 tonnes for two years before ten years of service. At expiry a single 120 tonne repair exchanges worn components for five more years. Otherwise retirement releases 600 tonnes as scrap. A replacement has to be fabricated again. Record metal in both yards, on the route, under construction, in operation and awaiting recovery. Never spend the same steel twice.

After existing uses, route the remaining water through an upstream intake, a reservoir and a downstream settlement to the estuary. Track incoming and closing storage, withdrawals, releases and outlet flow in GL. Only the residual reaches the estuary. Compare wet and dry years. A restored bank needs five seasons to connect to the floodplain. Measure the effect on estuary habitat with and without a passable channel.

Calculate two distributions of identical physical deliveries and work costs across households, growers, industrial workers and estuary communities. Show each group's service, cost and support. Three votes sustain the project. Changing the allocation rule alone must preserve construction, material and hydrological accounts. The [river predicate](river.json) compares annual physical balances and charges.

## world.atlas_v1

Evaluate public, predeclared World v1 construction schedules for technology, sufficiency and conservation. Each adviser sees only the opening conditions and published policy choices. The evaluator supplies matching weather after plans are committed. The player's chosen priority determines the ranking. Count infeasible plans. Show a competing strategy and a trial where the recommendation loses on a measure, or explicitly report a tie or no observed counterexample. Validate the [trial accounting](atlas.json) against the full requested seed range. Never silently substitute a different policy.

The [replay boundary](replay.md) applies to all experiments. A reduced failure must reproduce the first changed observation under the same seed. Reject a matching trace, an unknown experiment or a changed model identity as a candidate for reduction.

## world.inventory_v1

Before a fourth region enters a campaign, test the 2025 emissions boundary. The opening region group contributes four whole MtC on the reference path. Each additional region has a unique, stable lowercase ID, a nonzero reference budget in MtC and a realized contribution in tonnes of carbon. Debit the total reference budget once from the original outside amount. Reject duplicate or existing regions, overdraw and arithmetic overflow. Add actual emissions to the existing regional combustion before rounding, then carry any remainder. The reference sum must stay 11,500 MtC. The [inventory check](inventory.json) compares annual input plus carry with releases and the adjusted outside budget. The audit never creates a fourth region in a saved game.

## Interpreting the district accounts

Ship steel starting on the chosen council date until the foundry yard empties. Recover opening scrap and receive due deliveries before each build. Retirement scrap becomes available next year. A dismantled or absent gate releases all reservoir water. Upstream intake takes a quarter of residual flow, up to 50 GL. A gate stores up to 200 GL from flows exceeding 140 GL and releases up to 80 GL to cover deficits below that level. The settlement takes up to 80 GL. Add half the Delta habitat score to half the outlet flow capped at 60 GL. Add 20 for a connected bank and cap the result at 100. Truncate integer fractions separately.

Each GL consumed in the district earns one service credit. Add half the habitat score. Workdays equal one fifth of committed steel, one twentieth of retired steel and one thirtieth of shipments, plus 40 days at restoration, 12 per year in service and eight more with fish passage. Public benefits split 30/25/20/25 percent and work splits 25/25/30/20. Concession shares are 15/35/40/10 and 35/20/10/35 respectively. Apply the first three shares to households, growers and industry, assigning rounding remainders to the estuary. To vote yes, each group requires credits covering workdays plus 12, 12, 10 and 10 respectively. The vote measures support without cancelling the scheduled works. These rates are fictional.

Technology uses Build for demand. Sufficiency uses Shared essentials. Conservation follows sufficiency and restores land in 2055 and 2060. Rank the total of the selected measure over matched trials, maximizing habitat and minimizing other measures. Exclude an unmatched seed for every strategy and record the refusal. Prefer a counterexample on the selected measure before showing a trade-off on another measure. The seed used for each trial is the integer itself, starting at zero.
