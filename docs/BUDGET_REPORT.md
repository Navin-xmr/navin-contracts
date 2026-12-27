# Soroban Budget Baseline Report

Contract: **shipment**
SDK version: **soroban-sdk 22.0.7**
Captured: **2026-12-26**
Baseline commit: `993ee9adbb2be614ca55c5d894c8af2101a493b3`

> The benchmark module was unwired from the crate by a merge on 2026-10-02 (#933),
> so these thresholds were not enforced between then and this re-baseline. Costs
> grew 2-12x over that period (`create_shipments_batch` the most, from 1.7M to
> 21.4M CPU for 10 items).

> This report is tied to the commit hash above, not to any feature branch.
> Regenerate and update both the date and commit hash whenever the baseline
> figures below are refreshed.

---

## How to regenerate this report

```sh
cargo test --package shipment budget_bench -- --nocapture 2>&1 \
  | grep '^\[budget\]' \
  | column -t
```

The test suite writes one `[budget]` line per operation to stdout.
Redirect output and paste the table below.

CI enforces the same thresholds automatically via `cargo test --package shipment budget_bench -- --nocapture`.
Any operation that regresses by more than 20% for either CPU or memory fails the job; a 10% drift prints a review warning and should be triaged before merge.

---

## Baseline figures

> **Note:** These figures were captured at the commit hash listed above by
> running `cargo test --package shipment budget_bench -- --nocapture`. They
> are a baseline, not placeholders — when you regenerate this report, replace
> both the values below and the "Baseline commit" line above. Values will
> vary slightly between machines; what matters is the *delta* between
> releases on the same machine.

| Operation | CPU instructions | Memory bytes |
|-----------|-----------------|--------------|
| `initialize` | 252,177 | 23,007 |
| `create_shipment` (single) | 1,937,515 | 208,507 |
| `create_shipments_batch` (10 items) | 21,439,390 | 4,158,349 |
| `update_status` (Created → InTransit) | 1,057,335 | 141,774 |
| `deposit_escrow` | 1,671,055 | 221,195 |
| `confirm_delivery` (InTransit → Delivered) | 1,147,373 | 138,632 |
| `release_escrow` | 1,424,881 | 194,375 |
| `refund_escrow` | 1,714,763 | 213,712 |
| `raise_dispute` | 786,555 | 110,421 |
| `resolve_dispute` (RefundToCompany) | 2,063,065 | 261,917 |
| `record_milestone` (single) | 1,037,091 | 119,996 |
| `cancel_shipment` | 956,202 | 111,689 |
| `handoff_shipment` | 1,288,786 | 128,577 |

---

## Network limits (Soroban v22)

| Resource | Limit |
|----------|-------|
| CPU instructions per transaction | 100,000,000 |
| Memory bytes per transaction | 41,943,040 (40 MiB) |

All operations must remain below these limits or the transaction is rejected
at the network level.

---

## Interpreting budget deltas

When comparing a new run against this baseline:

| Delta | Action |
|-------|--------|
| ±5 % | Noise — no action needed |
| ±10 % | Review the diff of the hot-path function before merging |
| > +20 % | Must be explained in the PR description; consider optimisation |
| > +50 % | Block the merge; investigate and rewrite the hot path |

### Common causes of CPU regressions

- Adding a `Vec::iter()` loop inside a hot path (O(n) per call)
- Extra storage reads (`env.storage().get()`) per invocation
- New `env.events().publish()` calls (each costs ~10 k instructions)
- Increased `BytesN` or `Symbol` allocations

### Common causes of memory regressions

- Cloning large `Vec` or `Map` values instead of borrowing
- Building intermediate `Vec<T>` just to discard them
- Storing large byte payloads on-chain (use the hash-and-emit pattern)

---

## Re-run cadence

Re-run and commit an updated table:

1. Before cutting a release branch
2. After any change to `lib.rs`, `storage.rs`, or `events.rs`
3. After upgrading the `soroban-sdk` dependency

---

## Schema compatibility

Schema compatibility expectations are covered by the checked-in preservation
tests in [`contracts/shipment/src/preservation_property_tests.rs`](../contracts/shipment/src/preservation_property_tests.rs).

They guard:
- `NavinError` discriminant values (71 variants, codes 1–71)
- `ShipmentStatus` FSM transition table
- All enum variant sets (`Role`, `BreachType`, `GeofenceEvent`, `DisputeResolution`, `NotificationType`, `AdminAction`)
- Struct field names and types (`Shipment`, `ShipmentInput`, `ContractMetadata`, `Analytics`)
- Event topic strings (`shipment_created`, `status_updated`, `escrow_deposited`, …)
- Public query function existence

Any intentional breaking change must:

1. Update the relevant `compat_*` test to the new expectation.
2. Include a comment explaining why the break is necessary.
3. Bump the contract version in the PR.
