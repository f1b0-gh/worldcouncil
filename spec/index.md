---
okf_version: "0.3"
---

# worldcouncil specifications

[World v2](mandate.md) adds renewal, political costs and a temporary caretaker council. Run the public checks from the repository root with Rust alone.

```sh
cargo test --locked --test mandate
cargo run --locked --bin dst -- mandate
cargo run --locked --release --bin dst -- balance
```

The [observed case](mandate-case.json) is generated through the same transitions used by the game. The [predicate](mandate.json) specifies policy costs, a loss of authority, recovery, renewal and initial warming. With access to the private Atka CLI, run `atka evaluate spec/mandate.json mandate spec/mandate-case.json`.

[Comparisons, the river district and the atlas](futures.md) describe the original experiments. The archived three-port comparison and atlas retain World v1. The [opening exercise](port-term.md) uses World v2. The river district and pinned comparisons use the current campaign’s edition.

[World v1](world.md) defines the common climate, regional supplies, policy order and bilateral transfers. The following commands check the rising-emissions Shared essentials campaign with the Atka CLI described below.

```sh
cargo build --locked --release --bin dst
target/release/dst world > target/world.json
atka evaluate spec/world.json annual target/world.json
atka evaluate spec/world.json annual spec/world-drought.json
atka evaluate spec/world.json annual spec/wrong-trade.json
target/release/dst world-record 7 | target/release/dst replay
target/release/dst world-sweep 4096
```

Require 75 accepted rows, one accepted 2098 fixture and one violation at row zero for the extra imported kilotonne. The Rust test checks that the fixture comes from the actual campaign.

[Can the 2035 council still afford its plan?](handover.md) follows one decision from the 2025 opening through two retirements. [Replay and recovery](replay.md) specifies how to repeat those decisions across interruptions.

[Climate and EcoDyco](ecodyco.md) defines the basin's production, carbon and heat accounts. It includes a 75-year Atka check and a negative control that charges the gas allowance instead of actual use.

## Water trial

[World v3](water.md) adds a restoration reserve and caps the river bonus. Run `cargo test --locked --test water` to check the opening, restoration, clearing, both lessons and the 2100 verdicts. With access to Atka, the first check below accepts 75 rows. The second rejects the missing reserve at row zero.

```sh
cargo run --locked --release --bin dst -- water > target/water.json
atka evaluate spec/water.json water target/water.json
atka evaluate spec/water.json water spec/wrong-water.json
```

## Running the checks

Run `cargo test --locked` from the project root to compare the Rust simulation with the published examples. The game and Rust tests run independently of Atka.

Run `cargo test --locked --test predicates` to evaluate all thirteen published JSON predicates and nine negative controls with Rust. This check supports the scalar expressions used here. It reads the saved depth observations, which the council tests regenerate separately. It checks the other predicates against fresh Rust observations.

Running the Atka compiler or its own evaluator requires access to the separate private Atka project. These examples use `atka-obligations/2` and `evaluate`, checked with revision `35865bddf8310caec67b32b89f7685ccdc878db3`. If you have Atka checked out alongside worldcouncil, run these commands from the worldcouncil root.

```sh
(cd ../atka && cargo build --locked -p atka --bin atka)
export PATH="$PWD/../atka/target/debug:$PATH"
atka evaluate spec/edition1.json handover spec/handover.json
atka evaluate spec/recovery.json retry spec/interruptions.json
atka evaluate spec/ecodyco.json annual spec/basin-opening.json
```

Expect three handover rows, three recovery rows and one basin opening, all with zero violations. Each specification also includes a deliberately invalid row. The handover observations can be reproduced in the playable delta. The interruption examples cover the Rust session with a simulated store.

[Annual balances, climate and receipt cases](editions.md) describe the cross-edition checks.


## Check observations from Rust

The test suite compares generated observations with the reviewed fixtures. To run Atka directly on new observations, build the Rust runner. The commands below replace three reports in `target/`. In a shell with `atka` on its path, run

```sh
cargo build --locked --bin dst
target/debug/dst handover > target/handover.json
target/debug/dst retry > target/interruptions.json
target/debug/dst basin > target/basin.json
atka evaluate spec/edition1.json handover target/handover.json
atka evaluate spec/recovery.json retry target/interruptions.json
atka evaluate spec/ecodyco.json annual target/basin.json
```

Check for three handover rows, three recovery rows and 75 annual basin rows, all with zero violations. A valid Atka invocation can return exit status zero even when a row violates a predicate. Use the negative controls in the individual specifications to exercise this distinction.

## Which choices matter?

The [schedule search](search.md) separates deterministic training from validation on 2,000 different weather seeds. The [port renewal check](port-term.md) compares building, renewing and letting a port expire under World v2. Run `cargo test --locked --test review` for both. With Atka installed, the first evaluation below accepts one row and the second rejects row zero.

```sh
cargo run --locked --release --bin dst -- port-term > target/term.json
atka evaluate spec/port-term.json term target/term.json
atka evaluate spec/port-term.json term spec/wrong-port-term.json
```

The [strategy comparison](depth.md) checks nine rules, the cost of giving up a project, and the difference between a policy and a decision made with hindsight. Run `cargo test --locked --test council` for the public checks. With Atka, evaluate `atka evaluate spec/depth.json depth spec/depth-case.json`. Replace the final file with `spec/wrong-depth.json` to see one violation.

## Check the experiments

[The 2055 Basin decision](renewal.md) compares port renewal with field restoration, then tests two orders for rebuilding the port. Run `cargo test --locked --test renewal` to check the fixed histories and 400 weather seeds per policy.

With the same Atka CLI, evaluate observations from the Rust runner. The [reviewed pair](ports-case.json) and [wrong explanation](wrong-freight.json) differ only in the two sources of the shortage.

```sh
cargo build --locked --release --bins
for name in ports renewal river atlas
do
  target/release/dst "$name" > "target/$name.json"
  atka evaluate "spec/$name.json" "$name" "target/$name.json"
done
atka evaluate spec/ports.json ports spec/wrong-freight.json
atka evaluate spec/renewal.json renewal spec/wrong-renewal.json
target/release/dst inventory < spec/inventory-input.json > target/inventory.json
atka evaluate spec/inventory.json inventory target/inventory.json
target/release/dst futures-record 7 | target/release/dst replay
target/release/dst paired-sweep 4096
target/release/dst advice 4096
```

Require one accepted observation for each of the two guided exercises, 75 river rows, 32 atlas trials and one inventory row. Require exactly one violation at row zero for each incorrect explanation. The Rust experiment tests in `tests/futures.rs` exercise invalid histories, mismatched weather, delayed deliveries, changes to recorded observations and double counting.

For a complete trace with a changed year or event, run `target/release/dst minimize < failing.json > target/witness.json`, then `target/release/dst reproduce < target/witness.json`. The reduced file keeps the seed, identities and first differing observation. Reproduction regenerates the preceding history and checks the failure path. Missing rows, changed inputs, foreign model digests and matching histories are ineligible for reduction.
