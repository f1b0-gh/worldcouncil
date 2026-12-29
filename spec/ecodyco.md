---
type: Specification
title: Can the basin fill its orders within its physical limits?
---

# Can the basin fill its orders within its physical limits?

Basin v1 uses the [EcoDyco manual, appendices B–E](https://dyco.lied.univ-paris-diderot.fr/EcoDyco/) for the physical sheets, recipe matrix and adaptive Solow law. The manual leaves choices about potentials, adjustment, allocation and economic laws to the modeler. This is an independent Rust implementation for one fictional basin. It does not import Python, reproduce upstream datasets or aim at numerical parity with every variant.

## ecodyco.annual_v1

Begin in 2025. Apply one to 75 consecutive annual commands, with a fixed outside emissions path and either constant or Solow demand. The browser uses one policy throughout. A native or WASI request may change the policy at each period boundary. A period lasts at least one year. Reject a total beyond 75, a gas limit above 24, a share outside 0–100%, a legacy pathway or an injected reservoir. A failed request yields no successor.

Use thousandths of a unit for resources, power, capital, effort, labour and goods. The gas limit in each policy is in whole units. Coefficients and potentials are in millionths. Round down nonnegative transfers. The carbon and heat module uses whole MtC, thousandths of a ppm, microkelvin and microwatts per square metre. Heat changes truncate toward zero.

### Stock opening

| Resource | Reserve H | Ready S | Waste L | Effort | Capital K₀ | Friction R₀ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Metal | 770 | 3 | 27 | 11 | 50 | 0.012 |
| Timber | 1,120 | 3 | 77 | 12 | 55 | 0.012 |
| Gas | 1,720 | 4 | 76 | 14 | 60 | 0.008 |

1. Keep the total `T = H + S + L` constant on each sheet. Use convex `ΠH = (1 + (H/T)²)/2` and concave `ΠL = (1 − (1 − L/T)²)/2`. Compute `D = ΠH − ΠL`. These quadratic curves satisfy the manual's endpoint conditions. The [upstream implementation](https://github.com/dyco-uparis/EcoDyco) also illustrates a logarithmic alternative. Use its inverse-capital resistance relationship `R = R₀ K₀/K + 0.000004`.
2. Net output at effort I is `G = D I − R I²`. Effort cannot exceed the smaller of `D/(2R)` and `H/ΠH`. At an unconstrained peak the output is `D²/(4R)`. Select the least representable effort that meets the net target, or the peak when infeasible. For D = 1 and R = 0.01, a target of 16 requires effort 20. A target of 26 yields 25 at effort 50.
3. For this annual controller the target is the positive part of requested inputs plus a quarter-year inventory buffer less S. Close half the gap between opening and desired effort each year and clamp to the current peak. Gross withdrawal is `ΠH I`. Loss is rounded gross less rounded net. Both ready inventory and new net extraction can be used this year.
4. Regenerate timber by `0.18 L (1 − exp(−2L/T))`, using the decaying exponential convention in the upstream model. Order metal recovery as a share of the preceding year's losses plus use, initially zero. Returns cannot exceed opening waste. They enter H for the next year. Gas has no return flow.
5. For each sheet require `H′ + gross = H + returns`, `S′ + use = S + G` and `L′ + returns = L + loss + use`. Goods are treated as services. The material used goes to waste in the same annual account.

### Energy, production and demand

Start with hydro capital 60, empty storage and opening heat pressure zero. Incident river energy is 200 times `1 − 0.04 min(pressure,20)`. Capture 60% over the installed fraction `min(Khydro/600,1)`. The gas sheet receives the residual power request after opening storage and hydro, bounded by the combustion limit. Dispatch hydro first. Carry up to five unused hydro units and record any spill.

| Output | Metal | Timber | Power | Initial request |
| --- | ---: | ---: | ---: | ---: |
| Housing | 1 | 2 | 3 | 4 |
| Transit | 2 | 1 | 4 | 3 |
| Metal recovery | 0 | 0 | 1 | 0 |

For each input with positive orders compute available divided by requested. Scale both goods by the smallest ratio, capped at one. Exact ties favour the first constraint in metal, timber, power order. Recovery uses up to its order from the remaining power. This shares a power shortfall and allows additional recovery when another resource binds.

Each sheet loses 4% of opening capital. Invest 20% of actual material use in that resource. Split 20% of actual power use between hydro and gas according to the policy. Total capital K is the sum of all four sheets. Under constant demand, repeat the initial goods orders. Under Solow use initial productivity A = 1 and labour N = 100. Advance A by 1% and N by `0.02 N (1 − N/150)` each year. For each good separately, multiply **actual deliveries** by `sqrt((K′/K)(A′/A)(N′/N))` for the next request. This is the manual's adaptive Cobb–Douglas law with capital elasticity ½. Use an integer square root after forming the squared request.

### Climate coupling

Only burned gas contributes to sector emissions. One unit represents 100 MtC across similar producers. Carry the remaining tenths of an MtC into the next year. This scenario replaces the delta sector. Never add emissions from both. The common climate transition accepts one dated pair of sector and outside emissions per year, starting in 2025. Refuse missing or repeated years, negative emissions and concentrations beyond 1,000 ppm. Apply the [pulse and carbon balance](editions.md) to both callers. Take the opening pressure before applying this year's emissions.

### Observations and controls

For the reviewed baseline use steady outside emissions, Solow orders, a gas limit of 16, 25% recovery and 50% hydro investment. In 2025 the two goods need 10 metal, 11 timber and 24 power. Hydro contributes 12. Combustion adds 1,200 MtC to 8,300 MtC outside emissions. Opening excess of 296,800 MtC plus emissions gives 306,300 MtC across pools and sink. The first 3,132 MtC of uptake leave 303,168 MtC in the atmosphere above baseline. The concentration is 423.003 ppm. For 2026 the orders are 4.033 housing and 3.024 transit.

[The Atka property](ecodyco.json) compares annual stock totals, power supply and disposition, storage capacity, combustion limit, goods requested and delivered, recovery energy, cumulative carbon and lagged pressure. The observer derives combustion from gas use and reported carbon from atmospheric inputs plus the fractional carry. The [negative control](wrong-carbon.json) substitutes the permitted gas quantity for actual combustion. It must fail at row zero.

```sh
cargo build --locked --release --bin dst
target/release/dst basin > target/basin.json
atka evaluate spec/ecodyco.json annual spec/basin-opening.json
atka evaluate spec/ecodyco.json annual target/basin.json
atka evaluate spec/ecodyco.json annual spec/wrong-carbon.json
target/release/dst basin-sweep 4096
```

Require one accepted [opening](basin-opening.json), 75 accepted generated rows and one rejected control. Inspect the reports even on a successful exit. Atka evaluates supplied observations only. Rust separately verifies the dates, individual transfers, thermal feedback, independent heat integration, order changes and replay after splitting five-year policies into annual commands.
