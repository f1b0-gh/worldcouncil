# Before the Heatwave

[worldcouncil](../../README.md) · [Field guide](../../knowledge/heatwave.md) · [Receipt rules](../../spec/editions.md#heatwavereceipt)

The river is low. In two days the valley expects its first heatwave. The waterworks and the food cooperative both need new power lines. You have the money and the crews for both. You are two reels of copper short.

**Which service gets a permanent line first? Will you bet the other on a certificate?**

## Play the opening

Unpack the [offline game](../../worldcouncil-offline.zip) and open `experiments/heatwave/index.html` in a browser. If you [build from source](../../README.md#build-and-check-the-game), open `dist/experiments/heatwave/index.html`. Keep the tab open to compare endings. Reloading starts a new valley.

1. Reserve a permanent line for one site. Check which resources are still free.
2. Give the regional buyer one specific order. A mobile generator protects the other service for 48 hours. An inspection could clear two old reels for a second permanent line. You can also keep the money.
3. Before sending the order, try withdrawing the mandate. In another run, lose the reply and withdraw **after** sending. Recover the original receipt. Compare the cost and the remaining options.
4. Sign off on the works. Choose **Try another path** to return to the same opening, including the same hidden condition of the copper. Compare the two outcomes. The journal also lets you branch from an intermediate decision.

The [Rust engine](../../src/heatwave.rs) runs offline as WebAssembly. It simulates the buyer, supplier and lost reply in one tab. All payments are fictional. The exercise leaves the other campaigns unchanged.

## What the player governs

You chair a regional council. You set priorities, assign resources and specify what a buyer may commit. A contractor accepts orders, an inspector assesses material and crews build what the plan allows. These responsibilities stay separate even when one person plays all the decisions.

The aim is to leave the valley with a defensible plan. The ending shows each service's coverage, spending and remaining materials. A player who values resilience beyond the next two days may prefer a different plan from one who needs a guarantee today. There is no universal score.

### Opening inventory

| Resource | Available | Waterworks | Cold store |
| --- | ---: | ---: | ---: |
| Public budget | €100,000 | €50,000 | €45,000 |
| Certified copper | 10 reels | 6 | 6 |
| Installation crews | 2 | 1 | 1 |
| Construction allowance | 50 t CO₂e | 20 | 25 |

Two more reels are physically present in a sealed store. They cannot be allocated until certified. The opening fixes their condition. Half of the possible opening seeds yield a usable pair. This is a teaching assumption. The inspector reports the condition and cannot change it.

The buyer has one emergency order for up to €5,000. Either intervention costs the full amount. Its contractor supplies its own equipment and staff. The construction allowance covers permanent lines only. The generator's operating emissions and fuel supply are outside this small scenario. All prices and quantities are fictional.

| Intervention | What it buys | What can go wrong |
| --- | --- | --- |
| Certify the spare reels | An inspection and a finding | An adverse finding still costs €5,000. |
| Hire a generator | 48 hours of backup for the other site | The site remains unprotected after the rental. |
| Keep the reserve | No external commitment | Only the first site has coverage. |

A successful inspection makes the second line possible. The council still decides whether to build it. A negative finding leaves the two reels in quarantine. The player may try to preview an infeasible second line and see the exact shortage.

### What changes when you confirm

- A preview spends nothing. Reserving the first line holds its money, copper, crew and construction allowance together.
- Issuing the emergency mandate reserves €5,000. Withdrawing before dispatch releases the money and closes the emergency window for this run.
- In this exercise the supplier accepts at dispatch. A lost reply leaves the buyer uncertain. The money remains held until recovery. Withdrawing then prevents new work under that mandate while the already accepted order can still settle.
- The receipt establishes the cost. The inspection finding or generator delivery establishes the operational result. These are separate observations even when returned together.
- Final sign-off completes the selected lines. Crews become available again. Installed copper stays in the works, and construction emissions use the allowance. The demo assumes approved construction succeeds.

Across every decision, free, reserved and installed copper plus the quarantined pair total twelve reels. A usable finding moves existing copper into the certified inventory. The same €5,000 cannot be both freely available and committed to an unresolved order.

### A worked comparison

Give the waterworks priority. That leaves €50,000 and four certified reels free. In one branch hire the generator. Both services have coverage through the heatwave, one permanently, for €55,000. In another branch buy the inspection. If it passes, build both lines for exactly €100,000 including the inspection. If it fails, €55,000 buys one permanent line and knowledge of the defect.

Replay keeps the valley fixed. A player who saw an inspection result in another branch may remember it. An adviser evaluating the original choice must use only the information available at that decision.

## Check every ending

The [Rust test](../../tests/reference.rs) replays all 108 legal decision prefixes against the [reference observations](../../tests/fixtures/README.md). It checks that 18 paths end with defective copper and 24 with usable copper. Together they produce nine distinct outcome cards. A normal order and an order recovered after a lost reply can lead to the same card.

Run this command from the project root.

```sh
cargo test --locked --test reference heatwave_every_prefix
```
