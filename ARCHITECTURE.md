# worldcouncil architecture

[Play](https://f1b0-gh.github.io/worldcouncil/) · [Build locally](README.md#build-and-check-the-game) · [Specifications](spec/index.md) · [Scenario results](BALANCE.md)

**How can the council inspect 2098 while it is still 2025?** The browser keeps the decisions you adopted. Rust replays those decisions, tries the draft on a copy and projects the remaining years. Moving the timeline reads the results of that calculation. It cannot change the council’s history.

## From a click to a decision

The Astrok interface sends one request at a time to a local Web Worker. Rust checks the whole plan before the interface accepts a replacement campaign.

```mermaid
sequenceDiagram
    accTitle: Adopting a five-year plan
    accDescr: The page sends a campaign and draft to its worker. Rust replays the decisions and either returns a new campaign or refuses the plan. Refusal leaves the page's journal unchanged.
    participant UI as Campaign page
    participant W as Web Worker
    participant R as Rust in WebAssembly
    UI->>W: postMessage with campaign and plan
    W->>R: JSON line on WASI stdin
    Note over R: Replay decisions and<br/>check all three projects
    alt Plan accepted
        R-->>W: New campaign and accounts on stdout
        W-->>UI: postMessage with view
        Note over UI: Replace journal and<br/>refresh download
    else Plan refused
        R-->>W: Error on stdout
        W-->>UI: postMessage with reason
        Note over UI: Keep the previous journal
    end
```

- [World.astro](src/ui/World.astro) defines the controls. [world.js](src/ui/world.js) submits the current campaign and a typed action. [transport.js](src/ui/transport.js) disables input while the worker is busy.
- The [worker](src/ui/worker.js) compiles the embedded WebAssembly module once and creates a fresh instance per request. Its WASI adapter supplies byte streams. The simulation has no access to the browser’s storage, clock or network.
- The [Rust entry point](src/main.rs) reads one JSON request per line, up to 256 KiB including the newline. The [protocol](src/protocol.rs) selects the operation by `kind`. A terminal running `worldcouncil` uses that same entry point without the worker.
- For a `world` request, [`resolve`](src/world/view.rs) reconstructs the campaign. [`World::council`](src/world/mod.rs) checks land, capacity and prior construction in all three regions before running five annual steps. If one region cannot build its project, Rust refuses the whole plan.

### What changes the journal?

Try **Drip irrigation** in River Delta in 2025. The interface disables a new fixed project until its last term of service. The [browser action test](tests/world.rs) also sends a duplicate request directly to Rust to verify that the engine enforces the rule.

| Action | Adopted plans | Current council | What appears on the timeline |
| --- | ---: | ---: | --- |
| Preview irrigation | 0 | 2025 | The draft covers 2025–2029. Later councils hold construction capacity and keep the operating rules. |
| Adopt that draft | 1 | 2030 | The same 75 annual results. The first five years now belong to the adopted history. |
| Try to adopt irrigation again | 1 | 2030 | The project already exists. The previous view remains in place. |
| Undo the adoption | 0 | 2025 | The original irrigation draft reopens with its preview. |

A complete campaign contains fifteen plans. The last production year is 2099. The 2100 handover has no extra harvest or climate step.

## Editions and mandates

A fresh `{"kind":"world"}` request creates [World v2](spec/mandate.md). The [protocol](src/protocol.rs) handles this separately from an explicit campaign without an edition, which always means [World v1](spec/world.md). The port and Basin lessons inherit the regular v2 or trial v3 rules. The strategy atlas retains its v1 histories. A pinned comparison and the river district inherit the player’s edition. Rust rejects comparisons across editions, pathways or weather seeds.

The [World v3 trial](spec/water.md) keeps the v2 clock and economy. The [region](src/world/region.rs) counts new habitat claims separately from original land. A vote adds the new water claim immediately. The land changes after harvest. The ecological reserve has priority, then restored zones and irrigation. The [district](src/futures/river.rs) sees the residual. The [world observer](src/dst/world.rs) rebuilds the claim count and capped runoff from the journal and the [district observer](src/dst/futures.rs) checks that the same water cannot be spent downstream.

The regional [mandate](src/world/region.rs) counts five-year terms of service for fixed works and each new turbine site. A renewal resets the clock and occupies the local project slot. At handover, expiring wind releases its land. An expiring granary can release its final batch once. The closing inventory determines what the next harvest can use.

After transfers, the region updates support and counts years with at least 10% unmet food. Three such years in a term trigger one caretaker term with zero opening capacity. Operating rules still apply. The following handover restores at least one unit of capacity. The [DST observer](src/dst/world.rs) reconstructs support, construction credit, caretaker terms, wind sites and active ports from the journal and annual accounts.

## One year across three regions

[`World::tick`](src/world/mod.rs) owns the calendar and the one shared atmosphere. Each region owns its land, industry and inventories. The order of operations determines which resources can be used this year.

1. **Read the opening climate.** All regions use the same heat pressure. A fixed seasonal cycle or a seeded annual draw supplies the weather, with a different offset for each region.
2. **Produce locally.** [`Region::produce`](src/world/region.rs) reserves ecological flow and computes household and farm demand. [`Industry::produce`](src/ecodyco/mod.rs) dispatches power and allocates materials. Households and feasible planting have priority over industrial orders. The first harvest uses the old land and equipment. Construction follows that harvest.
3. **Settle trade.** [`Trade::settle`](src/world/mod.rs) moves food and electricity from surplus to unmet demand when sharing is enabled. Each shipment has a sender, receiver and limit. Imported power can cover household needs. It cannot restart that year’s planting. Regions then close their grain accounts and update support.
4. **Advance climate once.** Add regional combustion and land releases in tonnes of carbon. Pass whole megatonnes to [`Climate::step`](src/climate.rs), carry the remainder forward and add the outside pathway once. The closing temperature affects next year’s demand and river flow. [`Year::audit`](src/world/mod.rs) checks the accounts before the step returns.

The [v1 specification](spec/world.md) gives the units, opening carbon budget and annual equations. A shortage is a possible outcome. A shipment that creates grain is an accounting error.

### Where EcoDyco fits

The standalone basin and the three regional economies share the same Rust industry calculation. [Stock accounts](src/ecodyco/stock.rs) track reserves, usable inventory and waste. [Production recipes](src/ecodyco/economy.rs) determine how many orders the available metal, timber and power can fill. Adaptive demand uses actual deliveries to set the next orders.

The basin supplies its own river energy, demand law and emissions scale. The world supplies regional runoff, wind, household and farm loads, and population. Each experiment starts with its own carbon inventory. Adding their climate outputs together would count the outside world twice. See the [original EcoDyco credits](README.md#credits-and-sources), [basin equations](spec/ecodyco.md) and [consistency review](BALANCE.md#world-consistency-review).

## What survives a reload?

| Game | Rust entry point | State and recovery |
| --- | --- | --- |
| Three regions | [`world`](src/world/view.rs) | Browser storage holds the campaign and draft. A `worldcouncil-v2.json` download contains the edition, outside pathway, optional weather seed and ordered adopted plans. Loading replays them from 2025. Drafts and projected balances stay out of the file. |
| Delta | [`open`, `delta`, `finish`](src/session.rs) | The browser keeps an adopted journal in local storage and an interrupted adoption ticket in session storage. Unadopted edits disappear on reload. |
| EcoDyco basin | [`ecodyco`](src/ecodyco/mod.rs) | The current and pinned runs stay in the tab. The [basin interface](src/ui/ecodyco.js) downloads replay input as `basin-v1.json`. The native runner can recompute its annual accounts. |
| Before the Heatwave | [`valley`, `heat`](src/heatwave.rs) | A new valley takes a browser-supplied seed. Branches replay the same hidden copper condition. Reloading starts a new valley. Orders and receipts are simulated. |

**Why does the delta need a second message?** Adopting a delta plan changes browser storage. Rust first returns a proposed write and a ticket identifying the decision, parent history, revision and plan. The [browser transport](src/ui/transport.js) records the ticket, checks the previous journal and attempts the write. It reports success or failure through `finish`. Rust exposes the new session only on success.

If the tab reloads between those steps, `open` receives the saved journal and pending ticket. An exact retry of a recorded decision returns the existing result. Reusing the ID for a different plan fails. The [recovery specification](spec/replay.md) covers interruptions before and after the write. The browser still depends on storage availability.

The [world interface](src/ui/world.js) writes the accepted campaign and draft under `worldcouncil.world`. The `?edition=v3` trial uses `worldcouncil.world.v3` and a separate browser lock. File imports preserve the recorded edition and direct players to the right save slot. It checks for a changed value before writing, using a browser lock when available. It excludes alternate histories and projections. On reload, Rust replays adopted plans and validates the draft. An unreadable save remains in place until explicit discard. Failed writes and conflicting tabs trigger a warning and leave file export available. Only the delta uses the separate retry ticket protocol.

## Council briefings and temporary trials

The [Rust view](src/world/view.rs) derives two five-year reports from the same annual records. The last adopted term ends at the current state. The draft ends at the projected successor. Each report includes regional deficits, food flows, severe years and the construction rights that pass to the next council. The [Astrok panel](src/ui/Council.astro) switches reports without advancing the simulation. The [map](src/ui/Atlas.astro) and land strip show the inspected harvest. A striped timeline block indicates a term with at least one shortage.

In 2095 the resolver also returns a draft `handover`. After adoption it returns the same report marked final. Final grain, industrial stocks and support come from the closing 2099 accounts. The [successor region](src/world/region.rs) supplies capacity, authority, mature land and works still active in 2100. A renewal resets age. A work due in 2100 is already gone. The readiness verdict uses only the closing term and successor, following the [handover rules](spec/water.md). There are exactly 75 climate steps.

Opening `#playtest` starts a fresh campaign in memory using the edition selected by the URL. The adapter bypasses the regular campaign save on both read and write. The [study controls](src/ui/studies.js) retain first choices, attempts, hints and up to 200 accepted campaign actions per page load. Additional actions increment an omitted count. Downloads require a click and contain no browser identifier. Reloading clears the notes. Loading an example records its selection. A draft action in a pinned comparison stays outside this history.

## Trace the 2050 port decision

The [comparison interface](src/ui/studies.js) keeps the original campaign and draft while it sends `explore` requests. The [World v2 lesson](src/futures/harbor.rs) creates three journals. The first pair differs only in the Basin’s 2050 vote. Building puts a port in service in 2051. Both options deliver the same amount through 2074. Holding leaves a shortage in 2079. The next comparison always starts from the built port. Renewing in 2075 extends service to 2105. Without renewal the port closes in 2080.

In 2086 the Basin needs 4,239 kt, harvests 2,024 kt and has no grain in reserve. With the expired port, the Highlands send 1,200 kt and the Delta 797 kt. Renewal allows the Highlands to send 2,215 kt, displacing the Delta’s shipment. Of the extra 1,015 kt, only 218 kt closes a shortage. The [observer](src/dst/futures.rs) reconstructs the flows and checks the [renewal contract](spec/port-term.md).

### Archived World v1 comparison

[`futures::ports`](src/futures/mod.rs) builds two complete histories with the same seasons and rising outside emissions. In the second history, all three regions hold capacity instead of building ports in 2050. Both histories use the same world engine.

Food shipments first differ in 2064. The first shortage without ports occurs in 2089. In the 2098 drought, River Delta has the same need and harvest on both paths. The table measures food in kilotonnes (kt).

| River Delta food account in 2098 | With ports | Without ports |
| --- | ---: | ---: |
| Need | 3,632 kt | 3,632 kt |
| Harvest | 2,104 kt | 2,104 kt |
| Opening grain after spoilage | 294 kt | 0 kt |
| Imports | 1,234 kt | 1,200 kt |
| **Unmet need** | **0 kt** | **328 kt** |

Only 34 kt of the difference came across the water that year. The other 294 kt came from 310 kt in storage less 16 kt lost to spoilage. The [freight observer](src/dst/futures.rs) reconstructs each route from available food, local demand and link limits. The [Atka predicate](spec/ports.json) checks both sources of the difference and rejects the [freight-only explanation](spec/wrong-freight.json).

The other experiments have distinct inputs. **Pin my plan** compares an editable alternative with a fixed copy under matching weather. The [river district](src/futures/river.rs) takes residual runoff from the projection and uses a separate steel inventory. Its advisory votes and withdrawals cannot alter the campaign. The [strategy atlas](src/futures/atlas.rs) starts in 2025 and evaluates three schedules on the same 32 weather seeds.

## Trace the 2055 Basin decision

The [renewal exercise](src/futures/renewal.rs) builds three complete journals in the selected lesson edition from the same **Shared essentials** schedule. The opening replays six terms and returns the port deadline, capacity and prices. The first choice compares a renewal with a restored field. The next comparison keeps the field and exchanges the 2075 and 2080 projects. Both comparisons use the existing world resolver and food ledger. Changing sides selects a different history for the same year and region.

[Astrok](src/ui/Renewal.astro) displays the outcomes computed by the WASI worker. The weather table comes from the corresponding [v2](spec/renewal-weather.json) or [v3](spec/water-weather.json) snapshot so the browser can show the results offline without replaying 1,600 campaigns. The [DST observer](src/dst/renewal.rs) regenerates it from council decisions, using the same project constraints as the campaign. The [test](tests/renewal.rs) checks every count and recorded refusal.

The browser keeps the original campaign view, draft, year and region while either exercise is open. Returning restores them without writing a save. Players can download a copy of the in-memory notes as a separate JSON file. The game has no telemetry endpoint.

## Replay and verification

Deterministic simulation testing (DST) drives the production Rust operations. [Random draws](src/lib.rs) use a seed, stream and counter. Looking at a preview cannot consume the next year’s weather. The [DST runner](src/bin/dst.rs) can record a history, regenerate it and identify the first differing observation.

Run these commands from the repository root with Rust installed.

```sh
cargo test --locked --test world invalid_plans_and_replayed_browser_actions
cargo test --locked --test futures ports_isolate_one_decision_and_identify_both_sources
cargo build --locked --release --bin dst
target/release/dst port-term
target/release/dst mandate-record 7 | target/release/dst replay
```

The port report should match [the reviewed observation](spec/port-term-case.json). The final command should return `{"matched":true}`. A World DST record includes the campaign, seed, generator and scheduler versions, model and specification digests, and annual observations. The smaller player download contains the inputs needed to play again.

The [Rust tests](tests/mandate.rs) compare observations with public fixtures. The [public predicate tests](tests/predicates.rs) evaluate the JSON expressions used in these contracts. The full [Atka CLI](spec/index.md) requires separate access.

The [schedule optimizer](src/dst/search.rs) tries project replacements and conservation changes using fixed seasons and 16 training seeds. It exports a playable campaign. The validation command reads the frozen journal and compares it with maintenance on a separate set of 2,000 seeds. Both policies use the production transitions and the independent route and annual balance checks.

The [native and WebAssembly comparison](REPLAY.md#run-the-models-directly) checks that the two builds agree on the same requests. The [scenario results](BALANCE.md) document what the model can establish and where its assumptions limit interpretation.

## How the game ships

[`npm run build`](package.json) compiles the Rust executable for `wasm32-wasip1` and builds static pages with Astro and Astrok. [Engine.astro](src/ui/Engine.astro) embeds the binary, worker and transport in each page. [Guide.astro](src/ui/Guide.astro) renders the [Markdown field guides](knowledge/index.md) and links to their downloadable sources.

The [routes](src/pages/%5B...game%5D.astro) preserve the offline entry points. The downloaded campaign opens at `world/index.html` and the delta at `index.html`. The [Pages workflow](.github/workflows/pages.yml) runs the Rust tests, compares the unpacked ZIP byte for byte with a fresh offline build, plays the [browser test](tests/browser.rs), then builds with the repository base path, checks routes and guide files and publishes `dist/`. The hosted campaign opens at [the site root](https://f1b0-gh.github.io/worldcouncil/) and the delta at [`delta/`](https://f1b0-gh.github.io/worldcouncil/delta/). Both run the simulation on the player’s device.
