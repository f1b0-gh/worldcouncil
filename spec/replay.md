---
type: Specification
title: Does a lost reply advance the council twice?
---

# Does a lost reply advance the council twice?

The Rust session in `src/session.rs` stores adopted decisions separately from the transient draft. A browser tab keeps the exact pending adoption until the save completes. Reloading that tab retries the interrupted adoption against the latest journal. The DST runner in `src/dst.rs` drives the same operations with a simulated store.

Start a new 2025 campaign. Use the first plan from [the handover comparison](handover.md) with a gas limit of four. Give it decision ID 1 and bind it to the opening history. Preview it, then request adoption. A single atomic save records the adopted plan and the outcome for its decision ID. Confirm adoption only after that save commits.

## Interruptions under deterministic simulation testing

The Rust scheduler stops the session at the selected point, discards volatile memory and reloads the durable history. It retries the original request twice with its original parent and decision ID. The store succeeds on subsequent requests.

| Interruption point | Year on reload | Adopted plans on reload | New commits across both retries | Final year |
| --- | ---: | ---: | ---: | ---: |
| 0 · Before the write commits | 2025 | 0 | 1 | 2030 |
| 1 · After commit, before the worker sees success | 2030 | 1 | 0 | 2030 |
| 2 · After the worker sees success, before the UI receives it | 2030 | 1 | 0 | 2030 |

Read the year and plan count from the recovered session. Count new durable commits in the store, including any duplicate with identical bytes. Compare the second retry's result to the first and the final annual balances to an uninterrupted control. Reusing the ID with a changed gas limit must return a conflict and leave the save unchanged.

## Atka checks

The [recovery predicate](recovery.json) checks the observable counts, years, returned outcome and conflict. The [example rows](interruptions.json) and [double commit](double-commit.json) are specification fixtures. They are independent of any storage implementation.

```sh
atka evaluate spec/recovery.json retry spec/interruptions.json
atka evaluate spec/recovery.json retry spec/double-commit.json
```

Require three checked rows and zero violations for the examples. The negative control adds a second commit while returning the correct year. Require one violation at row zero. The Rust tests check all three interruption points and compare the recovered history with an uninterrupted control. Browser storage failures and real hardware failures require separate evidence.

## Replay boundaries

- Reopen a delta journal saved before the game was renamed to worldcouncil. Its content identity and parent chain must still match. Retry the pending decision and apply the same [recovery checks](recovery.json). Verify archived delta, basin and World v1 traces against the renamed engine, including their recorded identities. A change to a recorded value must still fail replay.
- Replay the same recorded inputs on native Rust and browser WebAssembly. Stop at the first differing event, year or field. Replay must never contact real storage or external services.
- Repeat with an extra preview and a rejected package before adoption. The adopted history, annual weather and resulting balances must match the control.
- Deliver a stale preview after the new draft. The session must keep the new draft, refuse adoption of the stale revision and preserve the original save.
- Undo the successful adoption. Reopen the original draft at 2025 with the original weather. A new adoption on this branch uses a fresh decision ID.
