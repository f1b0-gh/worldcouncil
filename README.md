# worldcouncil

[Play worldcouncil](https://f1b0-gh.github.io/worldcouncil/) · [Download the offline game](https://github.com/f1b0-gh/worldcouncil/raw/refs/heads/main/worldcouncil-offline.zip) · [Field guide](knowledge/world.md) · [Scenario results](BALANCE.md) · [Architecture](ARCHITECTURE.md) · [Specifications](spec/index.md) · [Credits](#credits-and-sources)

**Can three regions keep everyone fed and powered through 2099?**

Foundry Basin starts 815 kilotonnes short of food. Its neighbours have enough to help. Sharing their harvest solves the immediate problem. Decades later, a drought can leave people hungry while grain sits across the water. Whether that grain arrives depends on the ports earlier councils built.

worldcouncil is a climate strategy game. Every five years, choose one project per region or save its construction capacity. Set common rules for energy, recycling, conservation and trade. Follow the shipments, reserves and habitat changes that the next council will inherit.

[Play in your browser](https://f1b0-gh.github.io/worldcouncil/) or unpack the [offline game](worldcouncil-offline.zip) and open `world/index.html`. The simulation runs on your device. Download your decisions before closing the campaign tab. You can load the same file online or offline.

## What worldcouncil demonstrates

Like [Tell](https://github.com/f1b0-gh/tell), worldcouncil demonstrates other [f1b0-gh projects](https://github.com/f1b0-gh) through decisions you can replay. Choose **The 2050 port decision** and then **Compare the two histories**. Both councils face the same drought in 2098. Why does one run short of grain?

- **Astrok** brings the [field guide](knowledge/world.md#compare-two-histories) into the game. Open **Guide** to see how ports change freight capacity. The [Astrok integration](https://github.com/f1b0-gh/astrok) builds the guide from the same Markdown you can download and read offline.
- **Atka** checks the explanation against both food accounts. The [port specification](spec/futures.md#worldports_v1) counts the extra grain already in storage separately from extra imports that year. The [check](spec/ports.json) rejects an explanation that credits freight alone, even when the total is right.

The [Rust simulator](src/dst/futures.rs) replays both histories with identical weather and verifies each shipment. Run `cargo test --locked --test futures ports_isolate_one_decision_and_identify_both_sources` to check the example with Rust alone.

## Govern a shared world

The three regions share an atmosphere. You have fifteen decisions from 2025 to the handover in 2100. Choose **Return to my campaign** to leave the port exercise.

1. Select **Foundry Basin**. Its opening harvest falls short by 815 kt. Turn on **Share surplus food and power** and follow the shipments on the map.
2. Try **Drip irrigation** in the Delta and **Hardier crops** in the Basin. Inspect the 2098 drought. The projection holds operating rules fixed after the draft and adds no further projects.
3. Adopt a plan or undo it. Download decisions to resume later. **Load file** accepts both the current `worldcouncil-v1.json` and earlier `world-v1.json` downloads. The campaign stays separate from the delta's browser save.
4. Choose **Rising** outside emissions before adopting any decisions. Under **Scenarios**, compare **Shared essentials** and **Build for demand**. Inspect the same drought in each. The first strategy covers all food and household power requirements. The second leaves 2,239 kt of food unmet in 2098.

The [consistency review](BALANCE.md#world-consistency-review) explains why the original delta has an unavoidable late drought shortage and how the new rules change the result. The [world specification](spec/world.md) documents the units, carbon budget, food and energy transfers and limits of the model.

## Compare the futures you could leave behind

The four experiments above the map preserve your campaign, including the draft. **Return to my campaign** brings you back to the same year and region. Downloads always contain your original adopted decisions.

| Choose | Try this |
| --- | --- |
| **The 2050 port decision** | Predict what happens in the 2098 drought. Switch histories at the same year. Compare grain in store with imports and use the exercise to check your explanation. |
| **Pin my plan** | Change a project on the alternate side. Adopt or undo a council. Inspect the first change in shipments and the two food accounts side by side. |
| **River district** | Start the gate in 2025 and inspect the first overhaul in 2037. Disable steel imports, then compare repair with replacement. Redistribute the same service credits and labour to see who supports the works. |
| **Strategy atlas** | Rank three strategies on 32 matching weather seeds. Change the priority from food to habitat and open a trial where the leading strategy loses on another measure. |

The [matched results](BALANCE.md#paired-weather-trials) show how the rankings change with 4,096 seeds. The [experiment specification](spec/futures.md) explains the independent district inventory, voting rules and emissions boundary.

## The Inheritance of Water

Choose [Delta](https://f1b0-gh.github.io/worldcouncil/delta/) for a [shorter game](knowledge/delta.md). The delta can feed itself today. Its oldest wind farm retires in four years. Replacing it takes metal. The mines draw from the irrigation canals. Recycling uses less power, but the next load of scrap is still turning in the wind.

Edition 1 covers six councils from 2025 to 2055. Adopted delta plans are saved in this browser. Reloading discards unadopted edits. Starting a new delta campaign replaces that save.

1. Look at the projected delta and the first retirement date. The initial outlook shows what happens with no new investment.
2. Select **Coastal wind** and try **Mine ore**, then **Recycle scrap**. Watch food production and the next council's material stock. The first investment uses three units of existing metal.
3. Try **Return the tide**. A field leaves production immediately. It takes five years to become mature marsh. Decide whether future fisheries and water retention justify today's loss of farmland.
4. Choose how much gas the grid may burn and who gets electricity first during shortages. The outlook flags the first shortfall. Open **Follow one year through the delta** to see why it happened and compare all five annual balances.
5. Adopt a plan. The next council's votes and construction choices depend on what happened. **Undo plan** reopens the prior package. While planning, open **What does this plan leave behind in 2055?** to project current policies without further projects. At the final handover it shows the actual outcome.

At handover, compare unmet food and household power needs, surviving habitat, emissions, public support and remaining resources. A council can cut carbon to zero and still leave a severe social crisis. A thriving economy can exhaust its ore. The game gives the player responsibility for weighing those outcomes.

## Try a climate campaign

Open **Change campaign**. Choose declining, steady or rising outside emissions and a handover in 2055 or 2100. Leave the weather seed blank to repeat the five fixed seasons, or use the same integer in two campaigns to hold the weather constant. The [climate guide](knowledge/climate.md) explains the sector scaling and heat thresholds.

## Compare climate and EcoDyco policies

Choose [EcoDyco](https://f1b0-gh.github.io/worldcouncil/ecodyco/) and **Pin this run**. Move metal recovery to 75% and hydro investment to 90%, then **Run 75 years**. Compare housing in 2026 and 2054. Switch the chart to sector emissions or surface warming. The [annual accounts](knowledge/ecodyco.md) explain how materials, recycling, gas and river energy constrain each other. The basin leaves the delta save alone.

The basin builds on [DyCo’s original EcoDyco model](https://github.com/dyco-uparis/EcoDyco). The economy can order more housing than the available metal, timber and power can deliver. Our [Rust implementation](src/ecodyco/mod.rs) offers constant orders or adaptive Solow demand. The [shared climate model](src/climate.rs) takes actual combustion plus outside emissions. Opening heat controls river energy. See the [basin results](BALANCE.md#basin-results) for matched scenarios.

## Why this is a planning game

worldcouncil's central mechanic is **inheritance**. An investment changes the set of plans that future councils can afford. Closing a mine may protect farms but leave no metal for the next wind farm. A policy that saves fuel can leave too little political support to pass the next package. A restored estuary changes what the same farm system can produce.

Try to pass **Coastal wind** and **Food cooperatives** together in 2035. Build wind and restore a field in 2025, then build wind again in 2030. Recycle scrap and serve households first throughout. With gas banned, the grid can power only seven of ten fields after each retirement. By 2035 the council has three votes. Repeat with a four-unit gas limit and it has the four votes it needs. Both councils inherit the same five ready metal and four open plots. [Trace the two harvests that changed the vote.](spec/handover.md)

The regions are fictional. World v1 anchors the opening carbon account to a [global budget](spec/world.md#global-carbon-budget). Later climate responses and regional impacts remain illustrative. Habitat scores track local conditions and fisheries.

## Before the Heatwave

Open [Before the Heatwave](https://f1b0-gh.github.io/worldcouncil/experiments/heatwave/) or `experiments/heatwave/index.html` in the unpacked game. In this [standalone exercise](experiments/heatwave/README.md), two communities need power lines and you are two reels of copper short. Order an inspection, lose the reply and try to withdraw the order. The journal shows when the council can spend the money again. All purchases are simulated.

## How the game works

The [architecture guide](ARCHITECTURE.md) follows a council decision from the browser into Rust, explains what each game saves and shows how to reproduce the 2098 grain shortage.

The [Rust engine](src/world/mod.rs) applies each council decision and computes the annual accounts. The [Astrok interface](src/ui/World.astro) sends commands to a [local worker](src/ui/worker.js) and displays the results. [Atka specifications](spec/index.md) state what a player should observe, including which investments survive a handover.

Deterministic simulation testing (DST) starts with the code that runs the game. The native runner, browser WebAssembly and tests use the same Rust transitions. A replay can repeat the weather, council decisions and even the moment a save was interrupted. The [recovery example](spec/replay.md) checks that retrying one adoption advances the council just once.

## Credits and sources

**Original EcoDyco model.** The [DyCo team](https://dyco.lied.univ-paris-diderot.fr/) at LIED (Université Paris Cité and CNRS) developed [EcoDyco](https://github.com/dyco-uparis/EcoDyco). Their [manual](https://dyco.lied.univ-paris-diderot.fr/EcoDyco/) explains how finite stocks, energy flows and production recipes limit how much of an order can be filled. Éric Herbert, Gaël Giraud, Aurélie Louis-Napoléon and Christophe Goupil describe the model in [Macroeconomic dynamics in a finite world based on thermodynamic potential](https://pmc.ncbi.nlm.nih.gov/articles/PMC10590417/) (*Scientific Reports*, 2023).

DyCo distributes the original Python software under [GPL v3 or later](https://github.com/dyco-uparis/EcoDyco#licence). worldcouncil independently implements selected equations in Rust. The [basin specification](spec/ecodyco.md) documents the assumptions we chose for the fictional basin, including how it extracts resources, allocates power and responds to warming.

- **Game design.** [Half-Earth Socialism](https://www.half.earth/about) inspired the way the interface brings food, biodiversity and political choices together. The [game credits](https://www.half.earth/credits) name Francis Tseng as developer and Son La Pham as designer. The game draws on the book by Drew Pendergrass and Troy Vettese.
- **Climate data.** The Global Carbon Project’s [*Global Carbon Budget 2025*](https://essd.copernicus.org/articles/18/3211/2026/), by Pierre Friedlingstein and colleagues, supplies the emissions and atmospheric growth estimates for the [opening carbon account](spec/world.md#global-carbon-budget). Later years follow the game's assumptions.
- **Other f1b0-gh projects.** [Tell](https://github.com/f1b0-gh/tell) inspired the comparison of two endings after changing one decision. [Astrok](https://github.com/f1b0-gh/astrok) publishes the field guides. [Atka](spec/index.md) checks the simulation against executable specifications.

## Build and check the game

Use Rust with the `wasm32-wasip1` target and Node 26 for the Astrok site. The native engine and its tests require only Rust. From the project root run

```sh
rustup target add wasm32-wasip1
npm ci
npm run build
cargo test --locked
```

Open `dist/world/index.html` for the three-region campaign or `dist/index.html` for the delta. All four pages work offline. Each embeds the WebAssembly engine, worker, drawings and field guides. Keep the whole `dist/` directory together for the links between games and the downloadable Markdown sources. Local saves require browser storage. A different browser, origin or file location can have a separate save.

The [GitHub Pages workflow](.github/workflows/pages.yml) tests and publishes `main` on each push. To reproduce the hosted layout, run `npm run build -- --base /worldcouncil/` and serve `dist/` under `/worldcouncil/`. The campaign opens at the site root and the delta at `delta/`.

### Replay an experiment

The [native runner](src/main.rs) reads one JSON request per line on standard input. The [browser worker](src/ui/worker.js) transports the same requests. For example, try the first council with recycling.

```sh
echo '{"kind":"trace","commands":[{"projects":["wind"],"policy":{"mill":"recycle","cap":8,"first":"homes"}}]}' | cargo run --quiet --locked --bin worldcouncil
```

The five annual balances show a one-unit food shortfall in 2028. The 2030 council inherits five ready metal and two scrap. Each response includes the affordable project masks described in the [reference fixtures](tests/fixtures/README.md).

The [DST runner](src/dst.rs) accepts a seed and records decisions, storage interruptions and observations. The default tests exercise 256 campaigns. To reproduce a single history and the wider sweep, run

```sh
cargo build --locked --release --bin dst
target/release/dst case 6 | target/release/dst replay
target/release/dst sweep 4096
```

### Replay the three-region campaign

The [Rust world engine](src/world/mod.rs) accepts a campaign journal. Use the same input in native Rust and WASI. For example, from the project root run

```sh
cargo build --locked --release --bins
echo '{"kind":"world"}' | target/release/worldcouncil
echo '{"kind":"world","action":{"type":"example","pathway":"rise","conserve":true}}' | target/release/worldcouncil
target/release/dst world-report
target/release/dst world-record 7 | target/release/dst replay
target/release/dst world-sweep 4096
```

Feed a browser download to `target/release/worldcouncil < worldcouncil-v1.json`. The response contains the adopted campaign and all 75 annual views, including projected years. To submit another choice, send the same campaign and an `action` with `type` set to `preview` or `adopt` and a `plan` in the shape of the returned `view.draft`. The `undo` action needs no plan. The [DST record](src/dst/world.rs) includes detailed physical accounts, seed, versions, model digest and Atka digest.

### Run the models directly

Build both Rust executables. The first request runs the climate model alone. The second runs the coupled basin. `climateTrace` accepts consecutive years from 2025. `ecodyco` accepts one or more periods totalling 1–75 years. Each policy applies for its full period.

```sh
cargo build --locked --release --bins
echo '{"kind":"climateTrace","emissions":[{"year":2025,"sectorMtc":1200,"outsideMtc":8300}]}' | target/release/worldcouncil
echo '{"kind":"ecodyco","experiment":{"pathway":"steady","economy":"solow","periods":[{"years":75,"policy":{"gasLimit":16,"recyclePct":25,"hydroPct":50}}]}}' | target/release/worldcouncil
target/release/dst basin-case 6 | target/release/worldcouncil
target/release/dst basin-record 6 | target/release/dst replay
target/release/dst basin-sweep 4096
```

To replay a downloaded basin run, pass its file to `target/release/worldcouncil < basin-v1.json`. Read `view.years` for the annual accounts. In the climate-only response read `years`. A row is labelled with the year of production, with closing temperatures and the opening pressure. All numerical results use the [specified integer units](spec/ecodyco.md).

`basin-case` expands a seed into editable input. `basin-record` also captures the model and Atka digests, generator version, schedule and annual observations. Pipe a record to `dst replay` to check every field against a fresh run.

With Wasmtime installed, compare the reference inputs, climate histories and coupled runs against native Rust after the site build.

```sh
target/release/dst requests | wasmtime run target/wasm32-wasip1/release/worldcouncil.wasm | target/release/dst compare
```

Expect 296 matching replies. See the [Atka checks](spec/index.md) for the handover, interrupted-save, basin, world and experiment contracts. The comparisons test implementation consistency. They cannot establish the accuracy of long-term climate projections or how easily a new player understands the game.
