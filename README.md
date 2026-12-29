# worldcouncil

**Would you build a port in 2050?** Foundry Basin depends on grain from its neighbours. Your port lasts 30 years. In 2075 you get a second vote. Compare shipments to find out who goes hungry when the port closes.

[Play the 2050 port decision](https://f1b0-gh.github.io/worldcouncil/) · [Download the offline game](https://github.com/f1b0-gh/worldcouncil/raw/refs/heads/main/worldcouncil-offline.zip)

worldcouncil is a climate strategy game and a demo of [f1b0-gh projects](https://github.com/f1b0-gh). Like [Tell](https://github.com/f1b0-gh/tell), it lets you change a decision and compare the consequences. [Astrok](https://github.com/f1b0-gh/astrok) turns the [field guide](knowledge/world.md) into documentation you can read inside the game.

## Your first campaign

After the port lesson, [try the 2055 Basin decision](https://f1b0-gh.github.io/worldcouncil/#basin). Can you restore a field and still feed everyone by changing the order of two later projects?

Choose **Return to my campaign** to play your own council. You have fifteen five-year terms to feed and power three regions while protecting their habitats. Start by sharing food with Foundry Basin. Check what happens to its next council if you leave the routes closed.

- Sharing and conservation cost political support. Prolonged hunger can suspend local construction for a term.
- Works expire after 30 years. Renew a port early at half price or spend that term restoring a field. **Pin my plan** lets you try both.
- Regional emissions respond to your decisions. The rest of the world drives most of the warming. Population growth slows during shortages. The simulation omits deaths and migration.

The default campaign and its lessons use **World v2**. The strategy atlas and older v1 journals retain their original rules. At your final council, check which works, reserves, habitats and public support you leave in 2100. The browser saves your campaign and draft locally when storage is available. Download adopted decisions to continue on another device. For offline play, unpack the ZIP and open `world/index.html`.

[Try the World v3 water rules](https://f1b0-gh.github.io/worldcouncil/?edition=v3) in a separate save. Restoring a field reserves 20 GL per year before irrigation. Try the 2055 Basin decision in each edition and see what happens in 2099. The 2100 report judges each region’s readiness and explains the verdict. The [water study](BALANCE.md#world-v3-water-trial) compares seven plans under three emissions pathways.

For a first playtest, [start a temporary campaign](https://f1b0-gh.github.io/worldcouncil/#playtest). Follow the prompts through the port exercise, two councils and the Basin decision. Your existing save stays untouched. You can download your notes before leaving.

## How the game works

The same [Rust engine](src/world/mod.rs) runs natively and in the browser via WebAssembly. Deterministic simulation tests replay weather, decisions and transfers. Check the [port exercise](tests/review.rs), [Basin decision](tests/renewal.rs) and [campaign rules](tests/mandate.rs) with `cargo test --locked`. The [balance study](BALANCE.md#can-early-restoration-beat-maintenance) compares an optimized schedule with Shared essentials on 2,000 weather seeds. Try the [early restoration plan](examples/early-restoration.json) with **Load file**.

[Architecture](ARCHITECTURE.md) · [Specifications](spec/index.md) · [Replay instructions](REPLAY.md) · [Other games and guides](knowledge/index.md)

## Build and check the game

The published archive uses Rust 1.99.1 with the `wasm32-wasip1` target and Node 26 for the Astrok site. The native engine and its tests require only Rust. From the project root run

```sh
rustup target add wasm32-wasip1
npm ci --ignore-scripts
npm run build
cargo test --locked
```

Open `dist/world/index.html` for the three-region campaign or `dist/index.html` for the delta. All four pages work offline. Each embeds the WebAssembly engine, worker, drawings and field guides. Keep the whole `dist/` directory together for the links between games and the downloadable Markdown sources. Local saves require browser storage. A different browser, origin or file location can have a separate save.

The [GitHub Pages workflow](.github/workflows/pages.yml) tests and publishes `main` on each push. To reproduce the hosted layout, run `npm run build -- --base /worldcouncil/` and serve `dist/` under `/worldcouncil/`. The campaign opens at the site root and the delta at `delta/`.

## Credits and sources

**Original EcoDyco model.** The [DyCo team](https://dyco.lied.univ-paris-diderot.fr/) at LIED (Université Paris Cité and CNRS) developed [EcoDyco](https://github.com/dyco-uparis/EcoDyco). Their [manual](https://dyco.lied.univ-paris-diderot.fr/EcoDyco/) explains how finite stocks, energy flows and production recipes limit how much of an order can be filled. Éric Herbert, Gaël Giraud, Aurélie Louis-Napoléon and Christophe Goupil describe the model in [Macroeconomic dynamics in a finite world based on thermodynamic potential](https://pmc.ncbi.nlm.nih.gov/articles/PMC10590417/) (*Scientific Reports*, 2023).

DyCo distributes the original Python software under [GPL v3 or later](https://github.com/dyco-uparis/EcoDyco#licence). worldcouncil independently implements selected equations in Rust. The [basin specification](spec/ecodyco.md) documents the assumptions we chose for the fictional basin, including how it extracts resources, allocates power and responds to warming.

- **Game design.** [Half-Earth Socialism](https://www.half.earth/about) inspired the way the interface brings food, biodiversity and political choices together. The [game credits](https://www.half.earth/credits) name Francis Tseng as developer and Son La Pham as designer. The game draws on the book by Drew Pendergrass and Troy Vettese.
- **Climate data.** The Global Carbon Project’s [*Global Carbon Budget 2025*](https://essd.copernicus.org/articles/18/3211/2026/), by Pierre Friedlingstein and colleagues, supplies the emissions and atmospheric growth estimates for the [opening carbon account](spec/world.md#global-carbon-budget). World v2 uses the 2025 human-induced warming estimate from [Forster and colleagues](https://essd.copernicus.org/articles/18/3889/2026/) as its initial temperature anomaly.
- **Other f1b0-gh projects.** [Tell](https://github.com/f1b0-gh/tell) inspired the comparison of two endings after changing one decision. [Astrok](https://github.com/f1b0-gh/astrok) publishes the field guides.

## License

worldcouncil is released under the [Apache License 2.0](LICENSE). The referenced projects retain their own licenses.
