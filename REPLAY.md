# Reproduce worldcouncil experiments

[Build the game](README.md#build-and-check-the-game) before comparing the native and WebAssembly engines. The Rust commands below run independently of the browser. The browser test requires Chrome, a matching chromedriver and curl on your path.

```sh
cargo test --locked --test browser -- --ignored
```

The [test](tests/browser.rs) opens the built offline game with a fresh profile. At a width of 390 pixels it checks that the port exercise and campaign decisions appear before the map. It plays both exercises, verifies the optional note download and restores a draft and an adoption across reloads. It checks comparison, undo, the 2100 handover, loading the early restoration file and recovery from a malformed save. It also starts a fresh playtest with a completed save in place and verifies the original campaign survives two trial adoptions.

## Observe a first playthrough

Open [the temporary playtest](https://f1b0-gh.github.io/worldcouncil/#playtest), or open `world/index.html#playtest` from the extracted archive. A new page starts from 2025 and ignores the regular save. Follow the three prompts without reloading. The first vote chooses whether to build. The second vote always starts from the built port. Pick a source for the extra grain. You can also open the optional numeric exercise. The summary reveals the first shortage date after an explanation attempt. The Basin asks for a year before offering a comparison of the two orders.

Ask the player to explain each choice before giving a hint. In the campaign, listen for a distinction between the last adopted term and the draft. After the last choice, ask whether the outcome will hold under different weather. Let the player decide whether to share a copy of **Keep playtest notes**. The download includes entered text. Record any verbal help separately. Automated runs check controls and calculations. Only human sessions can show whether the player understood them.

## Refresh the offline archive

The Pages workflow compares every unpacked file with a clean build. To update the archive on Linux with Node 26 and the standard Rustup paths, run

```sh
export RUSTUP_TOOLCHAIN=1.101.0
rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal --component rust-src --target wasm32-wasip1
npm ci --ignore-scripts
npm run build
(cd dist && zip -qr - .) > worldcouncil-offline.zip
```

## Replay a Delta experiment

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

## Replay the three-region campaign

The [Rust world engine](src/world/mod.rs) accepts a campaign journal. Use the same input in native Rust and WASI. For example, from the project root run

```sh
cargo build --locked --release --bins
echo '{"kind":"world"}' | target/release/worldcouncil
echo '{"kind":"world","action":{"type":"example","pathway":"rise","conserve":true}}' | target/release/worldcouncil
target/release/dst balance
target/release/dst mandate-record 7 | target/release/dst replay
target/release/dst world-report
target/release/dst world-record 7 | target/release/dst replay
target/release/dst world-sweep 4096
```

The default request starts World v2. The balance command compares v1 and v2. The older `world-report` and `world-record` commands keep the v1 scenarios, while `mandate-record` generates a v2 history. The sweep checks all three editions per seed.

Feed a browser download to `target/release/worldcouncil < worldcouncil-v2.json`. The response contains the adopted campaign and all 75 annual views, including projected years. To submit another choice, send the same campaign and an `action` with `type` set to `preview` or `adopt` and a `plan` in the shape of the returned `view.draft`. The `undo` action needs no plan. The [DST record](src/dst/world.rs) includes detailed physical accounts, seed, versions, model digest and specification digest.

## Replay the water trial

Open [World v3](https://f1b0-gh.github.io/worldcouncil/?edition=v3) or use `world/index.html?edition=v3` offline. This save is separate from the regular campaign. Add `#playtest` to skip reading or writing either save. Use the same names in the native API.

```sh
cargo build --locked --release --bins
echo '{"kind":"world","campaign":{"edition":"v3","pathway":"rise","plans":[]}}' | target/release/worldcouncil
echo '{"kind":"explore","task":{"type":"renewal","edition":"v3","phase":"review","side":1}}' | target/release/worldcouncil
target/release/dst water-record 7 | target/release/dst replay
target/release/dst water
target/release/dst water-basin
cargo test --locked --test water --test predicates
target/release/dst water-search > target/water-plans.json
cmp target/water-plans.json spec/water-plans.json
target/release/dst water-validate < target/water-plans.json | jq -S . > target/water-results.json
jq -S . spec/water-results.json | cmp - target/water-results.json
```

The [search protocol](spec/water.md) separates training and validation. Select any schedule by its index from zero to six and wrap it as a player file. For example, run `jq -c '{kind:"world",campaign:.[2]}' spec/water-plans.json > target/two-fields.json`. Choose **Load file** in the trial to inspect it.

## Replay the 2050 port decision

```sh
echo '{"kind":"explore","task":{"type":"harbor","phase":"vote","side":1}}' | target/release/worldcouncil
echo '{"kind":"explore","task":{"type":"harbor","phase":"review","side":0}}' | target/release/worldcouncil
target/release/dst port-term
cargo test --locked --test predicates
```

The World v2 vote compares building (0) with holding (1). The review compares renewing in 2075 (0) with letting the port expire (1). Check the [observed histories](spec/port-term-case.json) and the [public predicate tests](tests/predicates.rs) with Rust alone. The older `dst ports` command reproduces the World v1 freight experiment.

## Search for a schedule

```sh
cargo build --locked --release --bins
target/release/dst optimize > target/plan.json
cmp target/plan.json examples/early-restoration.json
target/release/dst validate < target/plan.json
target/release/worldcouncil < target/plan.json
cargo test --locked --release --test review
cargo test --locked --release --test review optimize_without -- --ignored
```

The [search protocol](spec/search.md) fixes the training seeds and tie order. Validation takes a single complete World v2 journal with rising outside emissions and fixed seasons. It replays the candidate and Shared essentials on the same 2,000 held-out weather seeds and reports both refusal rules. Compare with the [saved results](spec/search-results.json). The last command retrains from scratch. To inspect the [frozen plan](examples/early-restoration.json) in the browser, save the raw JSON and choose **Load file**, then undo a council to change a project.

## Replay the 2055 Basin decision

Build both release binaries as above. The first request returns the 2055 choices. The second shows the restored field with the port built first.

```sh
echo '{"kind":"explore","task":{"type":"renewal","phase":"brief"}}' | target/release/worldcouncil
echo '{"kind":"explore","task":{"type":"renewal","phase":"review","side":1}}' | target/release/worldcouncil
target/release/dst renewal
target/release/dst renewal-sweep 400
cargo test --locked --test renewal
```

For `decision`, side 0 renews the port and side 1 restores the field. For `review`, both restore the field. Side 0 builds wind first and side 1 builds the port first. Each side replays all fifteen plans. The [fixed observation](spec/renewal-case.json) includes a separate idle control. The [weather comparison](spec/renewal-weather.json) reports seeds 0–399, the first refused project on each interrupted schedule and the first skipped project under the adaptive rule. The [Rust tests](tests/renewal.rs) regenerate both files and check the displayed accounts.

## Check the strategy comparison

```sh
cargo build --locked --release --bin dst
target/release/dst depth 400
cargo test --locked --test council
```

The [runner](src/dst/depth.rs) accepts 1–4,096 seeds. For 400 seeds it checks 3,600 histories under nine rules, then 3,840 more with single changes. Inspect `policies` for totals and dominance, `councils` for individual changes, and `exampleSeeds` for the first witness in each recovery group. The [specification](spec/depth.md) defines the metrics. To check a fresh run with Atka and jq, run

```sh
target/release/dst depth 400 | jq .observations > target/depth.json
atka evaluate spec/depth.json depth target/depth.json
atka evaluate spec/depth.json depth spec/wrong-depth.json
```

Expect one valid row, then one violation. The incorrect row claims that perfect foresight achieves fewer successful games than a single policy.

## Run the models directly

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

`basin-case` expands a seed into editable input. `basin-record` also captures the model and specification digests, generator version, schedule and annual observations. Pipe a record to `dst replay` to check every field against a fresh run.

With Wasmtime installed, compare the reference inputs, climate histories and coupled runs against native Rust after the site build.

```sh
target/release/dst requests | wasmtime run target/wasm32-wasip1/release/worldcouncil.wasm | target/release/dst compare
```

Expect 316 matching replies. See the [specification checks](spec/index.md) for the handover, interrupted-save, basin, world and experiment contracts. The comparisons test implementation consistency. They cannot establish the accuracy of long-term climate projections or how easily a new player understands the game.
