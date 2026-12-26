# Shipment Contract — Event Schema Reference

> **Architecture note:** Navin uses a **Hash-and-Emit** pattern. Heavy payloads (GPS traces,
> sensor readings, dispute evidence, milestone metadata) are stored **off-chain**. The contract
> emits only the `shipment_id`, relevant identifiers, and a `BytesN<32>` SHA-256 hash of the
> full payload. The backend indexer verifies integrity by re-hashing the stored payload and
> comparing it against the emitted hash.

---

## Table of Contents

1. [Event Format](#event-format)
2. [Soroban Type Reference](#soroban-type-reference)
3. [Events Index](#events-index)
4. [Shipment Lifecycle Events](#shipment-lifecycle-events)
   - [shipment_created](#shipment_created)
   - [status_updated](#status_updated)
   - [milestone_recorded](#milestone_recorded)
   - [delivery_success](#delivery_success)
   - [shipment_cancelled](#shipment_cancelled)
   - [shipment_expired](#shipment_expired)
   - [shipment_archived](#shipment_archived)
5. [Escrow Events](#escrow-events)
   - [escrow_deposited](#escrow_deposited)
   - [escrow_released](#escrow_released)
   - [escrow_refunded](#escrow_refunded)
   - [milestone_payment_released](#milestone_payment_released)
   - [platform_fee_collected](#platform_fee_collected)
   - [escrow_frozen](#escrow_frozen)
6. [Carrier Events](#carrier-events)
   - [carrier_handoff](#carrier_handoff)
   - [shipment_dependency_added](#shipment_dependency_added)
   - [condition_breach](#condition_breach)
   - [carrier_breach](#carrier_breach)
   - [carrier_dispute_loss](#carrier_dispute_loss)
   - [carrier_late_delivery](#carrier_late_delivery)
   - [carrier_on_time_delivery](#carrier_on_time_delivery)
   - [carrier_handoff_completed](#carrier_handoff_completed)
   - [carrier_milestone_rate](#carrier_milestone_rate)
   - [carrier_suspended](#carrier_suspended)
   - [carrier_reactivated](#carrier_reactivated)
   - [delivery_confirmed](#delivery_confirmed)
   - [geofence_event](#geofence_event)
   - [eta_updated](#eta_updated)
7. [Dispute Events](#dispute-events)
   - [dispute_raised](#dispute_raised)
   - [dispute_resolved](#dispute_resolved)
   - [evidence_added](#evidence_added)
8. [Admin Events](#admin-events)
   - [admin_proposed](#admin_proposed)
   - [admin_transferred](#admin_transferred)
   - [admin_transfer_cancelled](#admin_transfer_cancelled)
   - [contract_upgraded](#contract_upgraded)
   - [migration_reported](#migration_reported)
   - [contract_paused](#contract_paused)
   - [contract_unpaused](#contract_unpaused)
   - [force_cancelled](#force_cancelled)
   - [force_released](#force_released)
   - [force_refunded](#force_refunded)
   - [fee_config_updated](#fee_config_updated)
   - [proposal_digest](#proposal_digest)
   - [proposal_created](#proposal_created)
   - [config_updated](#config_updated)
   - [quota_set](#quota_set)
   - [init](#init)
   - [set_limit](#set_limit)
   - [set_cmp_limit](#set_cmp_limit)
   - [circuit_breaker_opened](#circuit_breaker_opened)
   - [circuit_breaker_reset](#circuit_breaker_reset)
9. [RBAC and Audit Events](#rbac-and-audit-events)
   - [role_revoked](#role_revoked)
   - [role_changed](#role_changed)
   - [add_wl](#add_wl)
   - [rm_wl](#rm_wl)
   - [audit_role_assigned](#audit_role_assigned)
   - [audit_role_revoked](#audit_role_revoked)
   - [audit_role_suspended](#audit_role_suspended)
   - [audit_role_reactivated](#audit_role_reactivated)
   - [audit_admin_transferred](#audit_admin_transferred)
   - [audit_carrier_whitelisted](#audit_carrier_whitelisted)
   - [audit_carrier_unwhitelisted](#audit_carrier_unwhitelisted)
   - [audit_company_suspended](#audit_company_suspended)
   - [audit_company_reactivated](#audit_company_reactivated)
   - [audit_carrier_suspended](#audit_carrier_suspended)
   - [audit_carrier_reactivated](#audit_carrier_reactivated)
10. [Multisig Events](#multisig-events)
    - [ms_init](#ms_init)
    - [approve](#approve-multisig)
    - [executed](#executed)
11. [Notification Events](#notification-events)

- [notification](#notification)

12. [Lifecycle Sequence Diagrams](#lifecycle-sequence-diagrams)
13. [TypeScript Type Definitions](#typescript-type-definitions)

---

## Event Format

All events are published via the Soroban SDK's `env.events().publish()` method:

- **Shipment Contract:** `topic: (Symbol,)` — single descriptive symbol for stream filtering.
- **Token Contract:** `topic: (Symbol::new(name), Symbol::new(EVENT_SCHEMA_VERSION_STR))` — 2-element topic tuple carrying the event name symbol and schema version string (e.g., `"v1"`), as defined in [`contracts/token/src/event_topics.rs`](../contracts/token/src/event_topics.rs). Movement events additionally emit a SEP-41-shaped event with address topics (see below).

```
data:   (field1, field2, ...)    — tuple of typed payload fields
```

### SEP-41 token events (#1292)

Token balance movements now also publish standard SEP-41 events alongside the
legacy versioned (`v1`) events. The legacy event is published last for each
operation; indexers must decode **one** shape, not sum both.

| Event      | Topics                       | Data                                     |
| ---------- | ---------------------------- | ---------------------------------------- |
| `transfer` | `["transfer", from, to]`     | `amount: i128`                           |
| `approve`  | `["approve", from, spender]` | `(amount: i128, expiration_ledger: u32)` |
| `mint`     | `["mint", to]`               | `amount: i128`                           |
| `burn`     | `["burn", from]`             | `amount: i128`                           |

`transfer_from` and `batch_transfer` legs emit `transfer`; `burn_from` and
`admin_burn` emit `burn`; `increase_allowance`/`decrease_allowance` emit
`approve` with the resulting allowance. Initialization emits `mint` for the
initial supply, so a SEP-41 indexer can reconstruct balances from these events
alone.

When subscribing to Horizon's event stream, filter by `contract_id` and the `topic[0]` symbol
to receive only the relevant event type.

### Schema Version and Idempotency

Most shipment contract events — including every shipment lifecycle and escrow
event documented below — carry **no** schema metadata. Their payload ends with
the last field listed in their table.

Only the following RBAC / admin events append three trailing metadata fields
after their own payload:

| Topic            | Emitter                               | Own payload fields                                                                                            |
| ---------------- | ------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `add_wl`         | `emit_whitelist_added`                | `company: Address`, `carrier: Address`                                                                        |
| `rm_wl`          | `emit_whitelist_removed`              | `company: Address`, `carrier: Address`                                                                        |
| `ms_init`        | `emit_multisig_initialized`           | `admin_count: u32`, `threshold: u32`                                                                          |
| `approve`        | `emit_proposal_approved`              | `proposal_id: u64`, `approver: Address`, `approval_count: u32`                                                |
| `executed`       | `emit_proposal_executed`              | `proposal_id: u64`, `action: AdminAction`                                                                     |
| `config_updated` | `emit_circuit_breaker_config_updated` | `"circuit_breaker": Symbol`, `failure_threshold: u32`, `recovery_timeout: u64`, `half_open_max_requests: u32` |

The trailing fields are, in order:

1. `schema_version: u32` — current value is `2` (`EVENT_SCHEMA_VERSION`)
2. `event_counter: u64` — a **contract-wide** counter (`GlobalEventCount`) shared
   by all of the events above. It increases by one for every such event, is not
   scoped to any shipment, and never saturates: the contract fails with
   `CounterOverflow` rather than reuse a value.
3. `idempotency_key: BytesN<32>` — SHA-256 over the canonical preimage
   `domain_len (u32 BE) || domain || event_counter (u64 BE, in the shipment_id slot) || topic_len (u32 BE) || topic || low 32 bits of event_counter (u32 BE)`,
   where `domain` is `0x07` (RBAC) for `add_wl` / `rm_wl` and `0x06` (admin)
   for the others. Because the counter is unique, two emitted events never
   share a key.

> **Note:** the `config_updated` topic is also used by `emit_config_updated`
> (`(admin, new_config)`), which carries no trailing metadata. Distinguish the
> two by payload length or by the leading `"circuit_breaker"` symbol.

This enables safe parser upgrades and indexer deduplication during contract evolution.

### Migration Guidance (v1 -> v2)

1. Keep legacy decoders for historical events without `schema_version`.
2. For the events listed above, branch parser logic by `schema_version`.
3. Use `idempotency_key` as the primary dedup key for those events. Events
   without one can be deduplicated by `(ledger, transaction hash, event index)`.
4. Older deployments emitted `event_counter` as a `u32`; accept either width when decoding.
5. During rollout, allow mixed payloads in the same stream window (older blocks vs new blocks).

---

## Soroban Type Reference

| Soroban Type       | Horizon JSON representation       | Notes                                           |
| ------------------ | --------------------------------- | ----------------------------------------------- |
| `u64`              | `{"u64": "1234"}`                 | Shipment IDs, timestamps, amounts               |
| `i128`             | `{"i128": {"hi": 0, "lo": 1000}}` | Escrow amounts in stroops (1 XLM = 10⁷ stroops) |
| `Address`          | `{"address": "G…"}`               | Stellar account or contract address             |
| `BytesN<32>`       | `{"bytes": "hex…"}`               | 32-byte SHA-256 hash (64 hex chars)             |
| `Symbol`           | `{"symbol": "…"}`                 | Short string identifier (max 32 chars)          |
| `ShipmentStatus`   | `"Created"` etc. (variant name)   | Enum variant name as string (not numeric index) |
| `BreachType`       | `"TemperatureHigh"` etc.          | Enum variant name as string                     |
| `NotificationType` | `"ShipmentCreated"` etc.          | Enum variant name as string                     |

### ShipmentStatus Variants

| Variant name         | Description                                      |
| -------------------- | ------------------------------------------------ |
| `Created`            | Shipment registered, not yet picked up           |
| `InTransit`          | En route between checkpoints                     |
| `AtCheckpoint`       | At an intermediate checkpoint                    |
| `PartiallyDelivered` | Partially delivered and partially settled        |
| `Delivered`          | Delivered to receiver                            |
| `Disputed`           | Under active dispute                             |
| `Cancelled`          | Cancelled (terminal)                             |
| `PartiallyRefunded`  | Partially refunded after dispute or cancellation |

### BreachType Variants

| Variant name      | Description                           |
| ----------------- | ------------------------------------- |
| `TemperatureHigh` | Temperature exceeded upper limit      |
| `TemperatureLow`  | Temperature dropped below lower limit |
| `HumidityHigh`    | Humidity exceeded upper limit         |
| `Impact`          | Physical shock or drop detected       |
| `TamperDetected`  | Tamper detection triggered            |

### NotificationType Variants

| Variant name          | Description                                      |
| --------------------- | ------------------------------------------------ |
| `ShipmentCreated`     | New shipment was created                         |
| `StatusChanged`       | Shipment status transitioned                     |
| `DeliveryConfirmed`   | Delivery confirmed by receiver                   |
| `EscrowReleased`      | Escrowed funds released to carrier               |
| `DisputeRaised`       | A dispute was opened                             |
| `DisputeResolved`     | A dispute was resolved                           |
| `DeadlineApproaching` | Shipment deadline is near                        |
| `CarrierHandoff`      | Carrier handoff occurred — ownership transferred |

---

## Events Index

| Event symbol           | Category  | Emitted by (contract function)                                                |
| ---------------------- | --------- | ----------------------------------------------------------------------------- |
| `shipment_created`     | Lifecycle | `create_shipment`, `create_shipments_batch`                                   |
| `status_updated`       | Lifecycle | `update_status`                                                               |
| `milestone_recorded`   | Lifecycle | `record_milestone`, `carrier_handoff`                                         |
| `delivery_success`     | Lifecycle | `confirm_delivery`                                                            |
| `shipment_cancelled`   | Lifecycle | `cancel_shipment`, `refund_escrow` (when it moves a `Created` shipment to `Cancelled`) |
| `shipment_expired`     | Lifecycle | `check_deadline`                                                              |
| `shipment_archived`    | Lifecycle | `archive_shipment`                                                            |
| `metadata_updated`     | Lifecycle | `set_shipment_metadata`                                                       |
| `escrow_deposited`     | Escrow    | `deposit_escrow`                                                              |
| `escrow_released`      | Escrow    | `confirm_delivery`, `cancel_shipment`, `resolve_dispute`, `multi_sig_execute` |
| `escrow_refunded`      | Escrow    | `cancel_shipment`, `resolve_dispute`, `check_deadline`, `multi_sig_execute`   |
| `proof_mint_failed`    | Escrow    | Final settlement — see [proof_mint_failed](#proof_mint_failed)                |
| `carrier_handoff`      | Carrier   | `carrier_handoff`                                                             |
| `shipment_dependency_added` | Lifecycle | `add_shipment_dependency`                                                |
| `dep_removed`          | Lifecycle | `remove_shipment_dependency`                                                  |
| `condition_breach`     | Carrier   | `report_condition_breach`                                                     |
| `carrier_breach`       | Carrier   | `report_condition_breach`                                                     |
| `carrier_dispute_loss` | Carrier   | `resolve_dispute`                                                             |
| `dispute_raised`       | Dispute   | `raise_dispute`                                                               |
| `admin_proposed`       | Admin     | `propose_admin`                                                               |
| `admin_transferred`    | Admin     | `accept_admin`, `multi_sig_execute`                                           |
| `admin_transfer_cancelled` | Admin | `cancel_admin_transfer`                                                      |
| `contract_upgraded`    | Admin     | `upgrade_contract`, `multi_sig_execute`                                       |
| `migration_reported`   | Admin     | `upgrade`                                                                      |
| `contract_paused`      | Admin     | `pause`                                                                         |
| `contract_unpaused`    | Admin     | `unpause`                                                                       |
| `force_cancelled`      | Admin     | `force_cancel_shipment`                                                         |
| `force_released`       | Admin     | `execute_proposal`                                                              |
| `force_refunded`       | Admin     | `execute_proposal`                                                              |
| `fee_config_updated`   | Admin     | `set_platform_fee`                                                              |
| `proposal_digest`      | Admin     | `propose_action`                                                                |
| `proposal_created`     | Admin     | `propose_action`, `propose_action_with_salt`                                   |
| `config_updated`       | Admin     | `update_config`, `configure_settlement_nft`, `set_circuit_breaker_config`      |
| `quota_set`            | Admin     | `set_creation_quota`                                                            |
| `init`                 | Admin     | `initialize`                                                                  |
| `set_limit`            | Admin     | `set_shipment_limit`                                                          |
| `set_cmp_limit`        | Admin     | `set_company_shipment_limit`                                                  |
| `company_limit_removed` | Admin    | `remove_company_shipment_limit`                                               |
| `circuit_breaker_opened` | Admin   | `trip_circuit_breaker`; any escrow token transfer whose failure reaches the breaker threshold |
| `circuit_breaker_reset` | Admin    | `reset_circuit_breaker`                                                       |
| `milestone_payment_released` | Escrow | `record_milestone`, `record_milestones_batch`, `release_milestone_payment` |
| `platform_fee_collected` | Escrow  | `deposit_escrow`                                                               |
| `escrow_frozen`        | Escrow    | `update_status`, `raise_dispute`                                               |
| `dispute_resolved`     | Dispute   | `resolve_dispute`                                                              |
| `evidence_added`       | Dispute   | `add_dispute_evidence`                                                         |
| `carrier_late_delivery` | Carrier  | `confirm_delivery`, `confirm_partial_delivery`                                |
| `carrier_on_time_delivery` | Carrier | `confirm_delivery`, `confirm_partial_delivery`                               |
| `carrier_handoff_completed` | Carrier | `handoff_shipment`                                                            |
| `carrier_milestone_rate` | Carrier  | `confirm_delivery`, `confirm_partial_delivery`                                |
| `carrier_suspended`    | Carrier   | `suspend_carrier`                                                              |
| `carrier_reactivated`  | Carrier   | `reactivate_carrier`                                                           |
| `delivery_confirmed`  | Carrier   | `confirm_delivery`, `confirm_partial_delivery`                                |
| `geofence_event`       | Carrier   | `report_geofence_event`                                                        |
| `eta_updated`          | Carrier   | `update_eta`                                                                   |
| `role_revoked`         | RBAC      | `revoke_role`                                                                  |
| `role_changed`         | RBAC      | `add_company`, `add_carrier`, `add_guardian`, `add_operator`, `revoke_role`, `suspend_role`, `reactivate_role`, `suspend_company`, `reactivate_company` |
| `add_wl`               | RBAC      | `add_carrier_to_whitelist`                                                     |
| `rm_wl`                | RBAC      | `remove_carrier_from_whitelist`                                                |
| `audit_role_assigned`  | Audit     | `add_company`, `add_carrier`, `add_guardian`, `add_operator`                  |
| `audit_role_revoked`   | Audit     | `revoke_role`                                                                  |
| `audit_role_suspended` | Audit     | `suspend_role`                                                                 |
| `audit_role_reactivated` | Audit   | `reactivate_role`                                                              |
| `audit_admin_transferred` | Audit  | `accept_admin_transfer`                                                       |
| `audit_carrier_whitelisted` | Audit | `add_carrier_to_whitelist`                                                    |
| `audit_carrier_unwhitelisted` | Audit | `remove_carrier_from_whitelist`                                               |
| `audit_company_suspended` | Audit  | `suspend_company`                                                              |
| `audit_company_reactivated` | Audit | `reactivate_company`                                                          |
| `audit_carrier_suspended` | Audit   | `suspend_carrier`                                                              |
| `audit_carrier_reactivated` | Audit | `reactivate_carrier`                                                          |
| `audit_cleanup`        | Audit     | `cleanup_audit_logs`                                                           |
| `ms_init`              | Multisig  | `init_multisig`                                                                |
| `approve`              | Multisig  | `approve_action`                                                               |
| `executed`             | Multisig  | `execute_proposal`                                                             |
| `notification`         | System    | Multiple — see the [emission map](#notification-emission-map)                 |

---

## Shipment Lifecycle Events

### `shipment_created`

Emitted when a company registers a new shipment on-chain.

**Topic:** `"shipment_created"`
**Emitted by:** `create_shipment`, `create_shipments_batch`
**Caller role:** Company

| #   | Field         | Soroban Type     | Description                                            |
| --- | ------------- | ---------------- | ------------------------------------------------------ |
| 1   | `shipment_id` | `u64`            | Unique on-chain shipment identifier (auto-incremented) |
| 2   | `status`      | `ShipmentStatus` | Always `Created`                                       |
| 3   | `data_hash`   | `BytesN<32>`     | SHA-256 hash of the full off-chain shipment payload    |
| 4   | `timestamp`   | `u64`            | Ledger timestamp (Unix seconds) at creation            |
| 5   | `actor`       | `Address`        | Company (sender) address that created the shipment     |

**Backend action:** Create the initial shipment record in the database; link `shipment_id` to the off-chain payload.
**Frontend action:** Display real-time shipment creation notification.

**Co-emitted events:** Two `notification` events are published in the same transaction — one to the `receiver` and one to the `carrier` — both with `NotificationType::ShipmentCreated`.

---

### `status_updated`

Emitted on every valid lifecycle state transition.

**Topic:** `"status_updated"`
**Emitted by:** `update_status`
**Caller role:** Carrier or Admin

| #   | Field         | Soroban Type     | Description                                          |
| --- | ------------- | ---------------- | ---------------------------------------------------- |
| 1   | `shipment_id` | `u64`            | Shipment whose status changed                        |
| 2   | `status`      | `ShipmentStatus` | New lifecycle state after the transition             |
| 3   | `data_hash`   | `BytesN<32>`     | SHA-256 hash of the updated off-chain status payload |
| 4   | `timestamp`   | `u64`            | Ledger timestamp (Unix seconds) of the transition    |
| 5   | `actor`       | `Address`        | Address that performed the transition                |

> The previous status is **not** emitted; indexers that need it must track the
> last `status` seen for each `shipment_id`.

**Valid transitions** are enforced by the contract's `is_valid_transition()` logic:

```
Created ──► InTransit ──┬──► AtCheckpoint ──┬──► InTransit (loop)
                        │                   │
                        └───► PartiallyDelivered ──┐
                        │                          │
                        └───► Delivered ◄─────────┴─ PartiallyDelivered
                        │
                        └───► Disputed ──┐
                                         ├──► Cancelled
                                         └──► PartiallyRefunded

Also:
- Any non-terminal, non-Cancelled state ──► Disputed
- Any non-terminal, non-Disputed state ──► Cancelled
```

**Backend action:** Update shipment status in DB and trigger webhooks.
**Frontend action:** Refresh shipment timeline in the tracking UI.

**Co-emitted events:** Two `notification` events (to `sender` and `receiver`) with `NotificationType::StatusChanged`, plus one to the `carrier` with the same type.

---

### `milestone_recorded`

Emitted when a carrier reports a transit checkpoint. The full milestone payload (GPS, temperature, photos) lives off-chain; only its hash is published.

**Topic:** `"milestone_recorded"`
**Emitted by:** `record_milestone`, `handoff_shipment`
**Caller role:** Carrier

| #   | Field         | Soroban Type     | Description                                                   |
| --- | ------------- | ---------------- | ------------------------------------------------------------- |
| 1   | `shipment_id` | `u64`            | Shipment this milestone belongs to                            |
| 2   | `status`      | `ShipmentStatus` | Current shipment status at the time of the milestone |
| 3   | `data_hash`   | `BytesN<32>`     | SHA-256 hash of the full off-chain milestone payload          |
| 4   | `timestamp`   | `u64`            | Ledger timestamp (Unix seconds) when the milestone was recorded |
| 5   | `reporter`    | `Address`        | Carrier address that recorded the milestone                     |
| 6   | `checkpoint`  | `Symbol`         | Human-readable checkpoint name (e.g. `"warehouse"`, `"port"`)   |

**Backend action:** Store the full milestone record and verify hash integrity.
**Frontend action:** Add a new point to the shipment tracking map.

> **Note:** During a `handoff_shipment`, a milestone is automatically recorded with the checkpoint symbol set to `"handoff"` to mark the custody transfer point in the timeline.

---

### `delivery_success`

Emitted when the receiver confirms that a shipment has been successfully delivered. Used by the analytics pipeline to compute carrier punctuality metrics.

**Topic:** `"delivery_success"`
**Emitted by:** `confirm_delivery`
**Caller role:** Receiver

| #   | Field           | Soroban Type     | Description                                 |
| --- | --------------- | ---------------- | ------------------------------------------- |
| 1   | `shipment_id`   | `u64`            | Shipment that was delivered                 |
| 2   | `status`        | `ShipmentStatus` | Always `Delivered`                          |
| 3   | `data_hash`     | `BytesN<32>`     | Always 32 zero bytes (no off-chain payload) |
| 4   | `delivery_time` | `u64`            | Ledger timestamp (Unix seconds) at delivery |
| 5   | `carrier`       | `Address`        | Carrier that completed the delivery         |

**Backend action:** Increment the carrier's on-time delivery counter in the reputation index. If `delivery_time ≤ shipment.deadline`, this counts as an on-time delivery.

**Co-emitted events:**

- `escrow_released` — escrowed funds (or milestone portion) paid to carrier
- Two `notification` events (to `sender` and `carrier`) with `NotificationType::DeliveryConfirmed`

---

### `shipment_cancelled`

Emitted when a company or admin cancels a shipment.

**Topic:** `"shipment_cancelled"`
**Emitted by:** `cancel_shipment`, `refund_escrow` (when it is what transitions a `Created` shipment to `Cancelled` — not emitted again if the shipment was already `Cancelled`)
**Caller role:** Company (own shipments) or Admin

| #   | Field         | Soroban Type     | Description                                                        |
| --- | ------------- | ---------------- | ------------------------------------------------------------------ |
| 1   | `shipment_id` | `u64`            | Cancelled shipment identifier                                      |
| 2   | `status`      | `ShipmentStatus` | Always `Cancelled`                                                 |
| 3   | `reason_hash` | `BytesN<32>`     | SHA-256 hash of the off-chain cancellation reason (zero on expiry) |
| 4   | `timestamp`   | `u64`            | Ledger timestamp (Unix seconds) of the cancellation                |
| 5   | `caller`      | `Address`        | Company or Admin that cancelled (the contract address on expiry)   |

**Backend action:** Mark shipment as cancelled; refund any escrowed funds to the company.

**Co-emitted events:** `escrow_refunded` (if escrow was held). `cancel_shipment` also emits a `StatusChanged` `notification` carrying `reason_hash` to the receiver and the carrier, whether or not escrow was held.

---

### `shipment_expired`

Emitted when a shipment misses its deadline and is auto-cancelled via the `check_deadline` function.

**Topic:** `"shipment_expired"`
**Emitted by:** `check_deadline`
**Caller role:** Anyone (permissionless) — the function checks `now > shipment.deadline`

| #   | Field         | Soroban Type     | Description                                                                                              |
| --- | ------------- | ---------------- | -------------------------------------------------------------------------------------------------------- |
| 1   | `shipment_id` | `u64`            | Expired shipment identifier                                                                              |
| 2   | `status`      | `ShipmentStatus` | Always `Cancelled`                                                                                       |
| 3   | `data_hash`   | `BytesN<32>`     | Payload hash: SHA-256 of `topic.to_xdr() \|\| shipment_id (u64 BE) \|\| actor.to_xdr() \|\| 0 (i128 BE)` |
| 4   | `timestamp`   | `u64`            | Ledger timestamp (Unix seconds) at expiry                                                                |
| 5   | `actor`       | `Address`        | The shipment contract's own address                                                                      |

**Backend action:** Mark shipment expired/cancelled; trigger refund flow.

**Co-emitted events:** `escrow_refunded` (if escrow was held), `shipment_cancelled`, and a `StatusChanged` `notification` (zero hash) to the sender and the carrier.

---

### `shipment_archived`

Emitted when a terminal (finalized `Delivered` or `Cancelled`) shipment is moved from persistent to temporary storage.

**Topic:** `"shipment_archived"`
**Emitted by:** `archive_shipment`
**Caller role:** Admin

| #   | Field         | Soroban Type | Description                                 |
| --- | ------------- | ------------ | ------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Archived shipment identifier                |
| 2   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) at archival |

**Backend action:** Mark the shipment as archived; reads now come from temporary storage until its TTL lapses, so keep the indexed copy as the long-term record.

---

### `metadata_updated`

Emitted when a key/value metadata pair is set on a shipment.

**Topic:** `"metadata_updated"`
**Emitted by:** `set_shipment_metadata`

| #   | Field         | Soroban Type | Description                              |
| --- | ------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment whose metadata changed          |
| 2   | `caller`      | `Address`    | Address that set the metadata            |
| 3   | `key`         | `Symbol`     | Metadata key                             |
| 4   | `value`       | `Symbol`     | New value stored under `key`             |

**Backend action:** Update the indexed metadata map for the shipment.

---

## Escrow Events

All three escrow events share one layout. Their `data_hash` is computed
on-chain from the event fields (the payload lives entirely on-chain):
SHA-256 of `topic.to_xdr() || shipment_id (u64 BE) || actor.to_xdr() || amount (i128 BE)`,
optionally followed by `milestone.to_xdr()` when the event is `milestone_payment_released`.

### `escrow_deposited`

Emitted when a company or admin deposits funds into escrow for a shipment.

**Topic:** `"escrow_deposited"`
**Emitted by:** `deposit_escrow`
**Caller role:** Company or Admin

| #   | Field         | Soroban Type | Description                                                |
| --- | ------------- | ------------ | ---------------------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment this escrow belongs to                            |
| 2   | `status`      | (unused)     | Reserved slot (kept for schema compatibility)              |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of `topic \|\| shipment_id \|\| actor \|\| amount` |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) of the deposit             |
| 5   | `actor`       | `Address`    | Company address that deposited funds                       |
| 6   | `amount`      | `i128`       | Amount (in stroops) deposited into escrow                  |

**Backend action:** Record the deposit and update the shipment's escrow balance.

**Co-emitted events:** `platform_fee_collected` (the protocol's share of the deposit).

---

### `escrow_released`

Emitted when escrowed funds are released to the carrier after successful delivery or other settlement.

**Topic:** `"escrow_released"`
**Emitted by:** `confirm_delivery`, `cancel_shipment`, `resolve_dispute`, `execute_proposal`
**Caller role:** Receiver (for delivery), Company/Admin (for cancellation or dispute resolution)

| #   | Field         | Soroban Type | Description                                                |
| --- | ------------- | ------------ | ---------------------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment whose escrow was released                         |
| 2   | `status`      | (unused)     | Reserved slot (kept for schema compatibility)              |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of `topic \|\| shipment_id \|\| actor \|\| amount` |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) at release                 |
| 5   | `actor`       | `Address`    | Carrier address receiving the funds                        |
| 6   | `amount`      | `i128`       | Amount (in stroops) released to the carrier                |

**Backend action:** Decrement the shipment's escrow balance; credit the carrier's account.

---

### `escrow_refunded`

Emitted when escrowed funds are returned to the company after cancellation or dispute resolution.

**Topic:** `"escrow_refunded"`
**Emitted by:** `cancel_shipment`, `resolve_dispute`, `check_deadline`, `execute_proposal`
**Caller role:** Company/Admin (for cancellation or dispute resolution), Contract (for deadline expiry)

| #   | Field         | Soroban Type | Description                                                |
| --- | ------------- | ------------ | ---------------------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment whose escrow was refunded                         |
| 2   | `status`      | (unused)     | Reserved slot (kept for schema compatibility)              |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of `topic \|\| shipment_id \|\| actor \|\| amount` |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) at refund                  |
| 5   | `actor`       | `Address`    | Company address receiving the refund                       |
| 6   | `amount`      | `i128`       | Amount (in stroops) refunded to the company                |

**Backend action:** Decrement the shipment's escrow balance; credit the company's account.

---

### `milestone_payment_released`

Emitted when escrow is released for a specific milestone checkpoint.

**Topic:** `"milestone_payment_released"`
**Emitted by:** `record_milestone`, `release_milestone_payment`

| #   | Field         | Soroban Type | Description                                                               |
| --- | ------------- | ------------ | ------------------------------------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment this milestone belongs to                                        |
| 2   | `status`      | (unused)     | Reserved slot (kept for schema compatibility)                             |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of `topic \|\| shipment_id \|\| actor \|\| amount \|\| milestone` |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) at release                                |
| 5   | `actor`       | `Address`    | Carrier address receiving the milestone payment                           |
| 6   | `milestone`   | `Symbol`     | Checkpoint name that triggered this release                               |
| 7   | `amount`      | `i128`       | Amount (in stroops) released for this milestone                           |

**Backend action:** Update the shipment's paid milestones list; apply revenue recognition rules.

---

### `platform_fee_collected`

Emitted alongside every `escrow_deposited` to track platform revenue.

**Topic:** `"platform_fee_collected"`
**Emitted by:** `deposit_escrow`

| #   | Field         | Soroban Type | Description                                                |
| --- | ------------- | ------------ | ---------------------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment this fee is associated with                       |
| 2   | `status`      | (unused)     | Reserved slot (kept for schema compatibility)              |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of `topic \|\| shipment_id \|\| actor \|\| amount` |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) at collection              |
| 5   | `actor`       | `Address`    | Platform treasury address (from FeeConfig)                 |
| 6   | `amount`      | `i128`       | Fee amount (in stroops) collected                          |

**Backend action:** Accrue platform revenue; reconcile against `FeeConfig::fee_bps`.

---

### `escrow_frozen`

Emitted when escrow is frozen due to a dispute or other safety mechanism.

**Topic:** `"escrow_frozen"`
**Emitted by:** `update_status` (when raising a dispute), `raise_dispute`

| #   | Field         | Soroban Type         | Description                                   |
| --- | ------------- | -------------------- | --------------------------------------------- |
| 1   | `shipment_id` | `u64`                | Shipment whose escrow was frozen              |
| 2   | `reason`      | `EscrowFreezeReason` | Reason code (e.g., `DisputeRaised`)           |
| 3   | `timestamp`   | `u64`                | Ledger timestamp (Unix seconds) at freeze     |
| 4   | `actor`       | `Address`            | Address that triggered the freeze (if manual) |

**Backend action:** Lock down the shipment; prevent further escrow operations until resolved.

---

### `proof_mint_failed`

Emitted when the settlement-proof NFT could not be minted for a final settlement. The settlement itself still completes; only the proof is missing.

**Topic:** `"proof_mint_failed"`
**Emitted by:** any final `Release` or `Refund` settlement (`complete_settlement`), when a settlement NFT contract is configured

| #   | Field           | Soroban Type | Description                                 |
| --- | --------------- | ------------ | ------------------------------------------- |
| 1   | `shipment_id`   | `u64`        | Shipment that was settled                   |
| 2   | `settlement_id` | `u64`        | Settlement record whose proof failed        |
| 3   | `recipient`     | `Address`    | Address that should have received the proof |
| 4   | `timestamp`     | `u64`        | Ledger timestamp (Unix seconds)             |

**Backend action:** Record that this settlement has no on-chain proof; do not treat it as a failed settlement. The contract does not retry the mint.

---

## Carrier Events

### `carrier_handoff`

Emitted when shipment ownership transfers to a new carrier.

**Topic:** `"carrier_handoff"`
**Emitted by:** `handoff_shipment`

| #   | Field          | Soroban Type | Description                                    |
| --- | -------------- | ------------ | ---------------------------------------------- |
| 1   | `shipment_id`  | `u64`        | Shipment being handed off                      |
| 2   | `old_carrier`  | `Address`    | Previous carrier address                       |
| 3   | `new_carrier`  | `Address`    | New carrier address                            |
| 4   | `handoff_hash` | `BytesN<32>` | SHA-256 hash of the handoff metadata           |
| 5   | `timestamp`    | `u64`        | Ledger timestamp (Unix seconds) of the handoff |
| 6   | `actor`        | `Address`    | Address that authorized the handoff (sender)   |

**Backend action:** Update the shipment's carrier and log the handoff for audit.

**Co-emitted events:** A `milestone_recorded` event with checkpoint `"handoff"` and four `notification` events (`sender`, `receiver`, `old_carrier`, `new_carrier`) with `NotificationType::CarrierHandoff`.

---

## Shipment Dependency Events

### `shipment_dependency_added`

Emitted when a company chains a shipment behind a prerequisite via `add_shipment_dependency`. Once added, `dependent_id` cannot advance to `InTransit` until `prereq_id` reaches `Delivered`.

**Topic:** `"shipment_dependency_added"`
**Emitted by:** `add_shipment_dependency`
**Caller role:** Company (must own both shipments)

| #   | Field          | Soroban Type | Description                                   |
| --- | -------------- | ------------ | ---------------------------------------------- |
| 1   | `dependent_id` | `u64`        | The shipment that is now gated                 |
| 2   | `prereq_id`    | `u64`        | The shipment that must reach `Delivered` first |
| 3   | `company`      | `Address`    | Company that added the dependency              |

**Backend action:** Record the dependency edge so the gating relationship is queryable off-chain too (the on-chain getter is `get_shipment_prerequisites`).

---

### `dep_removed`

Emitted when a company removes a dependency added with `add_shipment_dependency`, so `dependent_id` is no longer gated on `prereq_id`.

**Topic:** `"dep_removed"`
**Emitted by:** `remove_shipment_dependency`
**Caller role:** Company (must own the dependent shipment)

| #   | Field          | Soroban Type | Description                              |
| --- | -------------- | ------------ | ---------------------------------------- |
| 1   | `dependent_id` | `u64`        | The shipment that is no longer gated     |
| 2   | `prereq_id`    | `u64`        | The prerequisite that was removed        |
| 3   | `company`      | `Address`    | Company that removed the dependency      |

**Backend action:** Delete the dependency edge from the off-chain graph.

---

### `condition_breach`

Emitted when a carrier reports that sensor conditions were violated.

**Topic:** `"condition_breach"`
**Emitted by:** `report_condition_breach`

| #   | Field         | Soroban Type | Description                                          |
| --- | ------------- | ------------ | ---------------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment where breach occurred                       |
| 2   | `breach`      | `BreachType` | Type of breach (e.g., `TemperatureHigh`)             |
| 3   | `severity`    | `Severity`   | Severity level (`Low`, `Medium`, `High`, `Critical`) |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) of the breach        |
| 5   | `reporter`    | `Address`    | Carrier that reported the breach                     |

**Backend action:** Store condition violations in the shipment's compliance log; trigger alerts if severity is high.

---

### `carrier_breach`

Emitted when a carrier is found responsible for damaging or mishandling the shipment.

**Topic:** `"carrier_breach"`
**Emitted by:** `report_condition_breach`

| #   | Field         | Soroban Type | Description                                     |
| --- | ------------- | ------------ | ----------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment involved in the breach                 |
| 2   | `carrier`     | `Address`    | Carrier address held responsible                |
| 3   | `breach`      | `BreachType` | Nature of the breach                            |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) of the event    |
| 5   | `reporter`    | `Address`    | Address that reported the breach (may be admin) |

**Backend action:** Flag the carrier in the reputation system; apply any configured penalties.

---

### `carrier_dispute_loss`

Emitted when a carrier loses a dispute.

**Topic:** `"carrier_dispute_loss"`
**Emitted by:** `resolve_dispute`

| #   | Field            | Soroban Type | Description                              |
| --- | ---------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id`    | `u64`        | Shipment involved in the dispute         |
| 2   | `carrier`        | `Address`    | Carrier that lost the dispute            |
| 3   | `penalty_amount` | `i128`       | Escrow amount forfeited by the carrier   |
| 4   | `timestamp`      | `u64`        | Ledger timestamp (Unix seconds) at event |
| 5   | `arbiter`        | `Address`    | Admin that resolved the dispute          |

**Backend action:** Decrement carrier reputation; apply penalties to future disputes with this carrier.

---

### `carrier_late_delivery`

Emitted when a shipment is confirmed delivered after the deadline.

**Topic:** `"carrier_late_delivery"`
**Emitted by:** `confirm_delivery`, `confirm_partial_delivery`

| #   | Field          | Soroban Type | Description                                |
| --- | -------------- | ------------ | ------------------------------------------ |
| 1   | `shipment_id`  | `u64`        | Shipment delivered late                    |
| 2   | `carrier`      | `Address`    | Carrier address                            |
| 3   | `deadline`     | `u64`        | Original deadline (Unix seconds)           |
| 4   | `delivered_at` | `u64`        | Actual delivery time (Unix seconds)        |
| 5   | `delay`        | `u64`        | Delay in seconds (delivered_at - deadline) |

**Backend action:** Update carrier lateness metrics; apply any configured penalties.

---

### `carrier_on_time_delivery`

Emitted when a shipment is confirmed delivered on or before the deadline.

**Topic:** `"carrier_on_time_delivery"`
**Emitted by:** `confirm_delivery`, `confirm_partial_delivery`

| #   | Field          | Soroban Type | Description                   |
| --- | -------------- | ------------ | ----------------------------- |
| 1   | `shipment_id`  | `u64`        | Shipment delivered on time    |
| 2   | `carrier`      | `Address`    | Carrier address               |
| 3   | `deadline`     | `u64`        | Deadline (Unix seconds)       |
| 4   | `delivered_at` | `u64`        | Delivery time (Unix seconds)  |
| 5   | `bonus`        | `i128`       | Bonus amount awarded (if any) |

**Backend action:** Increment carrier on-time metrics; apply reputation boost.

---

### `carrier_handoff_completed`

Emitted when a carrier completes their portion of transport and hands off.

**Topic:** `"carrier_handoff_completed"`
**Emitted by:** `handoff_shipment`

| #   | Field         | Soroban Type | Description                              |
| --- | ------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment being handed off                |
| 2   | `carrier`     | `Address`    | Carrier completing their leg             |
| 3   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds)          |
| 4   | `distance`    | `u64`        | Distance covered (optional, 0 if unused) |
| 5   | `duration`    | `u64`        | Duration of this leg (optional, seconds) |

**Backend action:** Close out this carrier's leg; prepare for the next carrier's performance tracking.

---

### `admin_transfer_cancelled`

Emitted when the current admin withdraws a pending admin role transfer before it is accepted — e.g. because it was proposed to the wrong address, or the proposed address may have been compromised.

**Topic:** `"admin_transfer_cancelled"`
**Emitted by:** `cancel_admin_transfer`
**Caller role:** Admin

| #   | Field                       | Soroban Type | Description                                  |
| --- | --------------------------- | ------------ | --------------------------------------------- |
| 1   | `admin`                     | `Address`    | Admin that cancelled the transfer              |
| 2   | `cancelled_proposed_admin`  | `Address`    | The proposed admin address that is no longer pending |

**Backend action:** Clear any record of the pending admin transfer.

---

### `carrier_milestone_rate`

Emitted on delivery to record how completely the carrier reported checkpoint milestones.

**Topic:** `"carrier_milestone_rate"`
**Emitted by:** `confirm_delivery`, `confirm_partial_delivery`

| #   | Field              | Soroban Type | Description                                |
| --- | ------------------ | ------------ | ------------------------------------------ |
| 1   | `carrier`          | `Address`    | Carrier address                            |
| 2   | `shipment_id`      | `u64`        | Shipment that was delivered                |
| 3   | `milestones_hit`   | `u32`        | Number of milestones recorded              |
| 4   | `total_milestones` | `u32`        | Total expected milestones for the shipment |

**Backend action:** Update carrier milestone performance metrics; track consistency.

---

### `carrier_suspended`

Emitted when a carrier is suspended by an admin.

**Topic:** `"carrier_suspended"`
**Emitted by:** `suspend_carrier`

| #   | Field       | Soroban Type | Description                              |
| --- | ----------- | ------------ | ---------------------------------------- |
| 1   | `carrier`   | `Address`    | Carrier address                          |
| 2   | `admin`     | `Address`    | Admin that suspended the carrier         |
| 3   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) at event |
| 4   | `reason`    | `Symbol`     | Reason for suspension (e.g., `"breach"`) |

**Backend action:** Mark the carrier as inactive; prevent new shipment assignments.

---

### `carrier_reactivated`

Emitted when a suspended carrier is reinstated.

**Topic:** `"carrier_reactivated"`
**Emitted by:** `reactivate_carrier`

| #   | Field       | Soroban Type | Description                              |
| --- | ----------- | ------------ | ---------------------------------------- |
| 1   | `carrier`   | `Address`    | Carrier address                          |
| 2   | `admin`     | `Address`    | Admin that reactivated the carrier       |
| 3   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) at event |

**Backend action:** Remove the carrier's inactive flag; allow new shipment assignments.

### `proposal_cancelled`

**Topic tuple:** `(Symbol("proposal_cancelled"),)`
**Emitted by:** `cancel_proposal`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `proposal_id` | `u64` | Cancelled proposal |
| 2 | `cancelled_by` | `Address` | Address whose call completed the cancellation |
| 3 | `schema_version` | `u32` | Event schema version (`2`) |
| 4 | `event_counter` | `u64` | Monotonic global event counter |
| 5 | `idempotency_key` | `BytesN<32>` | Deterministic event idempotency key |

---

### `delivery_confirmed`

Emitted when delivery is confirmed (regardless of whether it's on time or partial).

**Topic:** `"delivery_confirmed"`
**Emitted by:** `confirm_delivery`, `confirm_partial_delivery`

| #   | Field               | Soroban Type | Description                              |
| --- | ------------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id`       | `u64`        | Shipment delivered                       |
| 2   | `receiver`          | `Address`    | Receiver address                         |
| 3   | `carrier`           | `Address`    | Carrier that completed delivery          |
| 4   | `timestamp`         | `u64`        | Ledger timestamp (Unix seconds) at event |
| 5   | `confirmation_hash` | `BytesN<32>` | SHA-256 of proof-of-delivery document    |

**Backend action:** Mark shipment as delivered in DB; trigger fulfillment workflow.

---

### `geofence_event`

Emitted when a carrier reports entry/exit from a geofence zone.

**Topic:** `"geofence_event"`
**Emitted by:** `report_geofence_event`

| #   | Field         | Soroban Type | Description                                     |
| --- | ------------- | ------------ | ----------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment tracking this geofence event           |
| 2   | `zone_id`     | `Symbol`     | Identifier of the geofence zone                 |
| 3   | `event_type`  | (tracked)    | Type: `ZoneEntry`, `ZoneExit`, `RouteDeviation` |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds)                 |
| 5   | `reporter`    | `Address`    | Carrier reporting the event                     |

**Backend action:** Update real-time location tracking; check against expected routes.

---

### `eta_updated`

Emitted when a carrier provides an updated estimated time of arrival.

**Topic:** `"eta_updated"`
**Emitted by:** `update_eta`

| #   | Field         | Soroban Type | Description                                   |
| --- | ------------- | ------------ | --------------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment being tracked                        |
| 2   | `status`      | (unused)     | Reserved slot (kept for schema compatibility) |
| 3   | `data_hash`   | `BytesN<32>` | Reserved slot (kept for schema compatibility) |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) at update     |
| 5   | `reporter`    | `Address`    | Carrier providing the ETA                     |
| 6   | `new_eta`     | `u64`        | New estimated arrival time (Unix seconds)     |

**Backend action:** Publish updated ETA to tracking dashboard; notify stakeholders if significant change.

---

## Dispute Events

### `dispute_raised`

Emitted when a receiver or carrier initiates a dispute over a shipment.

**Topic:** `"dispute_raised"`
**Emitted by:** `raise_dispute`

| #   | Field         | Soroban Type | Description                              |
| --- | ------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment under dispute                   |
| 2   | `raiser`      | `Address`    | Address that raised the dispute          |
| 3   | `reason_hash` | `BytesN<32>` | SHA-256 of the dispute reason document   |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds) at raise |

**Backend action:** Create a dispute record; freeze escrow pending resolution.

**Co-emitted events:** `escrow_frozen` and three `notification` events (`sender`, `receiver`, `carrier`) with `NotificationType::DisputeRaised`.

---

### `dispute_resolved`

Emitted when an admin resolves an open dispute.

**Topic:** `"dispute_resolved"`
**Emitted by:** `resolve_dispute`

| #   | Field         | Soroban Type        | Description                                                     |
| --- | ------------- | ------------------- | --------------------------------------------------------------- |
| 1   | `shipment_id` | `u64`               | Shipment whose dispute was resolved                             |
| 2   | `resolution`  | `DisputeResolution` | Outcome: `ReleaseToCarrier`, `RefundToCompany`, `PartialRefund` |
| 3   | `reason_hash` | `BytesN<32>`        | SHA-256 of admin's resolution justification                     |
| 4   | `timestamp`   | `u64`               | Ledger timestamp (Unix seconds) at resolution                   |
| 5   | `admin`       | `Address`           | Admin that resolved the dispute                                 |

**Backend action:** Apply the resolution (funds release or refund); close the dispute record.

**Co-emitted events:** `escrow_released` or `escrow_refunded` (depending on resolution) and three `notification` events with `NotificationType::DisputeResolved`.

---

### `evidence_added`

Emitted when a party submits evidence in support of their dispute position.

**Topic:** `"evidence_added"`
**Emitted by:** `add_dispute_evidence`

| #   | Field           | Soroban Type | Description                                     |
| --- | --------------- | ------------ | ----------------------------------------------- |
| 1   | `shipment_id`   | `u64`        | Shipment under dispute                          |
| 2   | `submitter`     | `Address`    | Party that submitted the evidence               |
| 3   | `index`         | `u32`        | Zero-based index the evidence was stored at     |
| 4   | `evidence_hash` | `BytesN<32>` | SHA-256 of the evidence document                |
| 5   | `timestamp`     | `u64`        | Ledger timestamp (Unix seconds) at submission   |

The same submitter and timestamp are stored on-chain as an `EvidenceRecord { hash, submitter, timestamp }` and can be read in pages with `get_dispute_evidence_records(shipment_id, offset, limit)` (at most `MAX_BATCH_QUERY_SIZE` records per call, in submission order). Entries stored before records were introduced read back with `submitter: None` and `timestamp: 0`.

**Backend action:** Append to the shipment's evidence chain; update dispute timeline.

---

## Admin Events

### `admin_proposed` (deprecated, use `proposal_digest`)

Emitted when a new admin is proposed (pre-multisig).

**Topic:** `"admin_proposed"`
**Emitted by:** `propose_action`

> **Note:** This is deprecated in favor of `proposal_digest`, which is emitted by the same `propose_action` function. Modern indexers should track `proposal_digest` instead for multi-sig proposal workflows.

---

### `admin_transferred`

Emitted when admin role is transferred via multisig execution.

**Topic:** `"admin_transferred"`
**Emitted by:** `accept_admin_transfer`, `execute_proposal`

| #   | Field       | Soroban Type | Description                                 |
| --- | ----------- | ------------ | ------------------------------------------- |
| 1   | `old_admin` | `Address`    | Previous admin address                      |
| 2   | `new_admin` | `Address`    | New admin address                           |
| 3   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) at transfer |

**Backend action:** Update admin access logs; revoke old admin's privileges.

**Co-emitted events:** `audit_admin_transferred` (with metadata).

---

### `contract_upgraded`

Emitted when the contract is upgraded to a new WASM hash.

**Topic:** `"contract_upgraded"`
**Emitted by:** `upgrade`, `execute_proposal`

| #   | Field       | Soroban Type | Description                                |
| --- | ----------- | ------------ | ------------------------------------------ |
| 1   | `old_hash`  | `BytesN<32>` | Previous contract WASM hash                |
| 2   | `new_hash`  | `BytesN<32>` | New contract WASM hash                     |
| 3   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) at upgrade |
| 4   | `admin`     | `Address`    | Admin that authorized the upgrade          |

**Backend action:** Log the upgrade; validate that the new hash is known and approved.

**Co-emitted events:** `migration_reported` (details the data-layer migration).

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `shipment_id` | `u64` | Shipment whose ETA changed |
| 2 | `status` | `ShipmentStatus` | Current shipment status at the time of the update |
| 3 | `data_hash` | `BytesN<32>` | Hash of the off-chain ETA data |
| 4 | `timestamp` | `u64` | Ledger timestamp of the update |
| 5 | `actor` | `Address` | Carrier updating the ETA |
| 6 | `new_eta` | `u64` | New estimated arrival timestamp |

### `migration_reported`

Emitted after `upgrade` to document data-layer migrations.

**Topic:** `"migration_reported"`
**Emitted by:** `upgrade`

| #   | Field                | Soroban Type | Description                                  |
| --- | -------------------- | ------------ | -------------------------------------------- |
| 1   | `current_version`    | `u32`        | Contract version before migration            |
| 2   | `target_version`     | `u32`        | Contract version after migration             |
| 3   | `affected_shipments` | `u64`        | Number of shipments affected or migrated     |
| 4   | `timestamp`          | `u64`        | Ledger timestamp (Unix seconds) at migration |

**Backend action:** Correlate with `contract_upgraded`; reindex affected shipments if needed.

---

### `contract_paused`

Emitted when an admin pauses the contract.

**Topic:** `"contract_paused"`
**Emitted by:** `pause`

| #   | Field       | Soroban Type | Description                              |
| --- | ----------- | ------------ | ---------------------------------------- |
| 1   | `admin`     | `Address`    | Admin that paused the contract           |
| 2   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) at pause |
| 3   | `reason`    | `Symbol`     | Reason for pause (e.g., `"maintenance"`) |

**Backend action:** Stop accepting new transactions; alert users.

---

### `contract_unpaused`

Emitted when an admin unpauses the contract.

**Topic:** `"contract_unpaused"`
**Emitted by:** `unpause`

| #   | Field       | Soroban Type | Description                                |
| --- | ----------- | ------------ | ------------------------------------------ |
| 1   | `admin`     | `Address`    | Admin that unpaused the contract           |
| 2   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) at unpause |

**Backend action:** Resume accepting transactions; notify users of restoration.

---

### `force_cancelled`

Emitted when an admin force-cancels a shipment.

**Topic:** `"force_cancelled"`
**Emitted by:** `force_cancel_shipment`

| #   | Field         | Soroban Type | Description                              |
| --- | ------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id` | `u64`        | Force-cancelled shipment                 |
| 2   | `status`      | (unused)     | Reserved slot                            |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of admin's reason document       |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds)          |
| 5   | `admin`       | `Address`    | Admin that issued the force cancellation |
| 6   | `amount`      | `i128`       | Escrow amount being handled              |

**Backend action:** Cancel shipment and log admin override; audit trail record created.

**Co-emitted events:** `shipment_cancelled`, `escrow_refunded` (if escrow was held), and a `StatusChanged` `notification` carrying the reason hash to the sender, the receiver and the carrier.

---

### `force_released`

Emitted when an admin executes a proposal to force-release escrow.

**Topic:** `"force_released"`
**Emitted by:** `execute_proposal`

| #   | Field         | Soroban Type | Description                              |
| --- | ------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment whose escrow was force-released |
| 2   | `status`      | (unused)     | Reserved slot                            |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of admin's justification         |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds)          |
| 5   | `admin`       | `Address`    | Admin authorizing the force release      |
| 6   | `amount`      | `i128`       | Escrow amount released to carrier        |

**Backend action:** Mark the override in audit logs; notify parties.

---

### `force_refunded`

Emitted when an admin executes a proposal to force-refund escrow.

**Topic:** `"force_refunded"`
**Emitted by:** `execute_proposal`

| #   | Field         | Soroban Type | Description                              |
| --- | ------------- | ------------ | ---------------------------------------- |
| 1   | `shipment_id` | `u64`        | Shipment whose escrow was force-refunded |
| 2   | `status`      | (unused)     | Reserved slot                            |
| 3   | `data_hash`   | `BytesN<32>` | SHA-256 of admin's justification         |
| 4   | `timestamp`   | `u64`        | Ledger timestamp (Unix seconds)          |
| 5   | `admin`       | `Address`    | Admin authorizing the force refund       |
| 6   | `amount`      | `i128`       | Escrow amount refunded to company        |

**Backend action:** Mark the override in audit logs; reconcile company account.

---

### `fee_config_updated`

Emitted when the platform fee configuration changes.

**Topic:** `"fee_config_updated"`
**Emitted by:** `set_platform_fee`

| #   | Field       | Soroban Type | Description                               |
| --- | ----------- | ------------ | ----------------------------------------- |
| 1   | `fee_bps`   | `u32`        | New fee (basis points, e.g., 100 = 1%)    |
| 2   | `treasury`  | `Address`    | Destination for collected fees            |
| 3   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) of update |
| 4   | `admin`     | `Address`    | Admin that made the change                |

**Backend action:** Update fee calculations for future shipments; log config audit trail.

---

### `proposal_digest`

Emitted when a new multi-sig proposal is created.

**Topic:** `"proposal_digest"`
**Emitted by:** `propose_action`

| #   | Field           | Soroban Type | Description                            |
| --- | --------------- | ------------ | -------------------------------------- |
| 1   | `proposal_id`   | `u64`        | Unique proposal identifier             |
| 2   | `proposer`      | `Address`    | Admin that created the proposal        |
| 3   | `action_digest` | `BytesN<32>` | SHA-256 of the proposed action         |
| 4   | `expires_at`    | `u64`        | Ledger timestamp when proposal expires |
| 5   | `timestamp`     | `u64`        | Ledger timestamp at proposal creation  |

**Backend action:** Log the proposal for audit; display on admin dashboard.

---

### `proposal_created`

Emitted alongside `proposal_digest` when a multisig proposal is created. Unlike the digest (which can't be reversed), this carries the proposer, the action itself, and the expiry, so a signer who missed the off-chain notice can still see what is pending and decide whether to act.

**Topic tuple:** `(Symbol("proposal_created"),)`
**Emitted by:** `propose_action`, `propose_action_with_salt`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `proposal_id` | `u64` | Unique proposal identifier |
| 2 | `proposer` | `Address` | Admin that created the proposal |
| 3 | `action` | `AdminAction` | The proposed action |
| 4 | `expires_at` | `u64` | Ledger timestamp when the proposal expires |

**Backend action:** Index pending proposals so signers can be notified without needing to reverse a digest.

---

### `config_updated`

Emitted when contract configuration changes. Two payload shapes share this topic; the second field tells them apart.

**Topic tuple:** `(Symbol("config_updated"),)`
**Emitted by:** `update_config`, `configure_settlement_nft`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `admin` | `Address` | Admin that made the update |
| 2 | `config` | `ContractConfig` | The full configuration after the update |

**Emitted by:** `set_circuit_breaker_config`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `admin` | `Address` | Admin that changed the circuit breaker configuration |
| 2 | `config_type` | `Symbol` | Always `"circuit_breaker"` |
| 3 | `failure_threshold` | `u32` | Failures before opening the breaker |
| 4 | `recovery_timeout` | `u64` | Recovery timeout in seconds |
| 5 | `half_open_max_requests` | `u32` | Requests allowed while half-open |
| 6 | `schema_version` | `u32` | Event schema version (`2`) |
| 7 | `event_counter` | `u64` | Monotonic global event counter |
| 8 | `idempotency_key` | `BytesN<32>` | Deterministic event idempotency key |

**Backend action:** Reload configuration; adjust runtime behavior accordingly.

---

### `circuit_breaker_opened`

**Topic tuple:** `(Symbol("circuit_breaker_opened"),)`
**Emitted by:** `trip_circuit_breaker` (via `manual_trip`)

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `failure_count` | `u32` | Current consecutive failure count |
| 2 | `timestamp` | `u64` | Ledger timestamp when the breaker was opened |
| 3 | `admin` | `Address` | Admin that opened the breaker |

**Backend action:** Mark the shipment settlement path as halted until reset.

---

### `role_revoked`

Emitted when an admin revokes a role from an address.

**Topic tuple:** `(Symbol("role_revoked"),)`
**Emitted by:** `revoke_role` (and `remove_guardian` / `remove_operator`, which delegate to it)

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `admin` | `Address` | Admin that revoked the role |
| 2 | `target` | `Address` | Address that lost the role |
| 3 | `role` | `Role` | Role that was revoked |

**Backend action:** Remove the role from the address in the access-control index.

---

### `role_changed`

Emitted on every role assignment, revocation, suspension and reactivation, so indexers can follow the complete RBAC history from one stream.

**Topic tuple:** `(Symbol("role_changed"),)`
**Emitted by:** `add_company`, `add_carrier`, `add_guardian`, `add_operator`, `revoke_role`, `suspend_role`, `reactivate_role`, `suspend_company`, `reactivate_company`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `action` | `RoleChangeAction` | `Assigned`, `Revoked`, `Suspended` or `Reactivated` |
| 2 | `admin` | `Address` | Admin that made the change |
| 3 | `target` | `Address` | Address whose role changed |
| 4 | `role` | `Role` | Role affected by the change |
| 5 | `timestamp` | `u64` | Ledger timestamp (Unix seconds) of the change |

**Backend action:** Append to the RBAC history; update the address's current role state.

---

### `quota_set`

Emitted when the creation quota (rate limit) is updated.

**Topic tuple:** `(Symbol("quota_set"),)`
**Emitted by:** `set_creation_quota`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `admin` | `Address` | Admin that set the quota |
| 2 | `max_per_window` | `u32` | Maximum shipments per quota window |
| 3 | `window_seconds` | `u64` | Duration of the quota window (seconds) |

**Backend action:** Update the rate limit shown to companies.

---

### `add_wl`

**Topic tuple:** `(Symbol("add_wl"),)`
**Emitted by:** `add_carrier_to_whitelist`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `company` | `Address` | Company adding a carrier |
| 2 | `carrier` | `Address` | Carrier added to the whitelist |
| 3 | `schema_version` | `u32` | Event schema version (`2`) |
| 4 | `event_counter` | `u64` | Monotonic global event counter |
| 5 | `idempotency_key` | `BytesN<32>` | Deterministic event idempotency key |

### `rm_wl`

**Topic tuple:** `(Symbol("rm_wl"),)`
**Emitted by:** `remove_carrier_from_whitelist`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `company` | `Address` | Company removing a carrier |
| 2 | `carrier` | `Address` | Carrier removed from the whitelist |
| 3 | `schema_version` | `u32` | Event schema version (`2`) |
| 4 | `event_counter` | `u64` | Monotonic global event counter |
| 5 | `idempotency_key` | `BytesN<32>` | Deterministic event idempotency key |

### `audit_role_assigned`

**Topic tuple:** `(Symbol("audit_role_assigned"),)`
**Emitted by:** `add_company`, `add_carrier`, `add_guardian`, `add_operator`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `entry_id` | `u64` | Audit entry ID |
| 2 | `actor` | `Address` | Admin that performed the assignment |
| 3 | `target` | `Address` | Address that received the role |
| 4 | `role` | `Role` | Role that was assigned |
| 5 | `timestamp` | `u64` | Ledger timestamp of the assignment |

### `audit_role_revoked`

**Topic tuple:** `(Symbol("audit_role_revoked"),)`
**Emitted by:** `revoke_role`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `entry_id` | `u64` | Audit entry ID |
| 2 | `actor` | `Address` | Admin that performed the revocation |
| 3 | `target` | `Address` | Address that lost the role |
| 4 | `role` | `Role` | Role that was revoked |
| 5 | `timestamp` | `u64` | Ledger timestamp of the revocation |

### `audit_role_suspended`

**Topic tuple:** `(Symbol("audit_role_suspended"),)`
**Emitted by:** `suspend_role`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `entry_id` | `u64` | Audit entry ID |
| 2 | `actor` | `Address` | Admin that performed the suspension |
| 3 | `target` | `Address` | Address whose role was suspended |
| 4 | `role` | `Role` | Role that was suspended |
| 5 | `timestamp` | `u64` | Ledger timestamp of the suspension |

### `audit_role_reactivated`

**Topic tuple:** `(Symbol("audit_role_reactivated"),)`
**Emitted by:** `reactivate_role`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `entry_id` | `u64` | Audit entry ID |
| 2 | `actor` | `Address` | Admin that performed the reactivation |
| 3 | `target` | `Address` | Address whose role was reactivated |
| 4 | `role` | `Role` | Role that was reactivated |
| 5 | `timestamp` | `u64` | Ledger timestamp of the reactivation |

### `audit_admin_transferred`

**Topic tuple:** `(Symbol("audit_admin_transferred"),)`
**Emitted by:** `accept_admin_transfer`

### `audit_carrier_whitelisted`

**Topic tuple:** `(Symbol("audit_carrier_whitelisted"),)`
**Emitted by:** `add_carrier_to_whitelist`

### `audit_carrier_unwhitelisted`

**Topic tuple:** `(Symbol("audit_carrier_unwhitelisted"),)`
**Emitted by:** `remove_carrier_from_whitelist`

### `audit_company_suspended`

**Topic tuple:** `(Symbol("audit_company_suspended"),)`
**Emitted by:** `suspend_company`

### `audit_company_reactivated`

**Topic tuple:** `(Symbol("audit_company_reactivated"),)`
**Emitted by:** `reactivate_company`

### `audit_carrier_suspended`

**Topic tuple:** `(Symbol("audit_carrier_suspended"),)`
**Emitted by:** `suspend_carrier`

### `audit_carrier_reactivated`

**Topic tuple:** `(Symbol("audit_carrier_reactivated"),)`
**Emitted by:** `reactivate_carrier`

All twelve audit topics use the same payload order: `entry_id: u64`,
`actor: Address`, `target: Address`, `role: Role`, `timestamp: u64`. The topic name
identifies the audit action; there is no separate action field in the payload.

The common payload tuple is `(entry_id, actor, target, role, timestamp)`.

### `audit_cleanup`

**Topic tuple:** `(Symbol("audit_cleanup"),)`
**Emitted by:** `cleanup_audit_logs` (only when at least one entry was removed)

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `entry_id` | `u64` | Live audit entry count after the cleanup |
| 2 | `actor` | `Address` | Admin that ran the cleanup |
| 3 | `target` | `Address` | Same as `actor` |
| 4 | `role` | `Role` | Always `Unassigned` |
| 5 | `timestamp` | `u64` | Ledger timestamp of the cleanup |

**Backend action:** Drop mirrored audit entries older than the cleanup cutoff so the off-chain log matches on-chain state.

### `ms_init`

**Topic tuple:** `(Symbol("ms_init"),)`
**Emitted by:** `init_multisig`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `admin_count` | `u32` | Number of configured multisig admins |
| 2 | `threshold` | `u32` | Approvals required to execute a proposal |
| 3 | `schema_version` | `u32` | Event schema version (`2`) |
| 4 | `event_counter` | `u64` | Monotonic global event counter |
| 5 | `idempotency_key` | `BytesN<32>` | Deterministic event idempotency key |

### `approve` (multisig)

The shipment contract's multisig approval topic is also named `approve`; it is distinct
from the token contract's allowance-approval event below.

**Topic tuple:** `(Symbol("approve"),)`
**Emitted by:** `approve_action`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `proposal_id` | `u64` | Proposal receiving approval |
| 2 | `approver` | `Address` | Admin approving the proposal |
| 3 | `approval_count` | `u32` | Current number of approvals |
| 4 | `schema_version` | `u32` | Event schema version (`2`) |
| 5 | `event_counter` | `u64` | Monotonic global event counter |
| 6 | `idempotency_key` | `BytesN<32>` | Deterministic event idempotency key |

### `executed`

**Topic tuple:** `(Symbol("executed"),)`
**Emitted by:** `execute_proposal`

| # | Field | Soroban Type | Description |
|---|---|---|---|
| 1 | `proposal_id` | `u64` | Executed proposal |
| 2 | `action` | `AdminAction` | Executed multisig action |
| 3 | `schema_version` | `u32` | Event schema version (`2`) |
| 4 | `event_counter` | `u64` | Monotonic global event counter |
| 5 | `idempotency_key` | `BytesN<32>` | Deterministic event idempotency key |

---

## Lifecycle Sequence Diagram

### Happy Path (Shipment Created → Delivered)

```mermaid
sequenceDiagram
    actor Company
    actor Carrier
    actor Receiver
    participant Contract
    participant Horizon as Stellar Horizon
    participant Backend as Express Indexer

    Company->>Contract: create_shipment(receiver, carrier, data_hash, milestones, deadline)
    Contract-->>Horizon: emit shipment_created(shipment_id, sender, receiver, data_hash)
    Contract-->>Horizon: emit notification(receiver, ShipmentCreated, shipment_id, data_hash)
    Contract-->>Horizon: emit notification(carrier, ShipmentCreated, shipment_id, data_hash)
    Horizon-->>Backend: index shipment_created → create DB record
    Horizon-->>Backend: index notification → dispatch alerts

    Company->>Contract: deposit_escrow(shipment_id, amount)
    Contract-->>Horizon: emit escrow_deposited(shipment_id, from, amount)
    Horizon-->>Backend: index escrow_deposited → update escrow ledger

    Carrier->>Contract: update_status(shipment_id, InTransit, data_hash)
    Contract-->>Horizon: emit status_updated(shipment_id, Created, InTransit, data_hash)
    Contract-->>Horizon: emit notification(sender, StatusChanged, ...)
    Contract-->>Horizon: emit notification(receiver, StatusChanged, ...)
    Horizon-->>Backend: index status_updated → update shipment record

    Carrier->>Contract: record_milestone(shipment_id, "warehouse", data_hash)
    Contract-->>Horizon: emit milestone_recorded(shipment_id, "warehouse", data_hash, carrier)
    Horizon-->>Backend: index milestone_recorded → store milestone + verify hash

    Carrier->>Contract: update_status(shipment_id, AtCheckpoint, data_hash)
    Contract-->>Horizon: emit status_updated(shipment_id, InTransit, AtCheckpoint, data_hash)
    Horizon-->>Backend: index status_updated

    Carrier->>Contract: update_status(shipment_id, InTransit, data_hash)
    Contract-->>Horizon: emit status_updated(shipment_id, AtCheckpoint, InTransit, data_hash)
    Horizon-->>Backend: index status_updated

    Carrier->>Contract: update_status(shipment_id, Delivered, data_hash)
    Contract-->>Horizon: emit status_updated(shipment_id, InTransit, Delivered, data_hash)
    Horizon-->>Backend: index status_updated

    Receiver->>Contract: confirm_delivery(shipment_id, proof_hash)
    Contract-->>Horizon: emit delivery_success(carrier, shipment_id, delivery_time)
    Contract-->>Horizon: emit escrow_released(shipment_id, carrier, amount)
    Contract-->>Horizon: emit notification(sender, DeliveryConfirmed, ...)
    Contract-->>Horizon: emit notification(receiver, DeliveryConfirmed, ...)
    Horizon-->>Backend: index delivery_success → update carrier reputation
    Horizon-->>Backend: index escrow_released → finalize payment
```

---

### Dispute Path

```mermaid
sequenceDiagram
    actor Company
    actor Admin
    participant Contract
    participant Horizon as Stellar Horizon
    participant Backend as Express Indexer

    Company->>Contract: raise_dispute(shipment_id, reason_hash)
    Contract-->>Horizon: emit dispute_raised(shipment_id, raised_by, reason_hash)
    Contract-->>Horizon: emit notification(sender, DisputeRaised, ...)
    Contract-->>Horizon: emit notification(receiver, DisputeRaised, ...)
    Contract-->>Horizon: emit notification(carrier, DisputeRaised, ...)
    Horizon-->>Backend: index dispute_raised → open dispute case, alert admin

    Admin->>Contract: resolve_dispute(shipment_id, RefundToCompany)
    Contract-->>Horizon: emit escrow_refunded(shipment_id, company, amount)
    Contract-->>Horizon: emit carrier_dispute_loss(carrier, shipment_id)
    Contract-->>Horizon: emit notification(sender, DisputeResolved, ...)
    Contract-->>Horizon: emit notification(receiver, DisputeResolved, ...)
    Contract-->>Horizon: emit notification(carrier, DisputeResolved, ...)
    Horizon-->>Backend: index escrow_refunded → refund company
    Horizon-->>Backend: index carrier_dispute_loss → penalise carrier reputation
```

---

### Condition Breach Path

```mermaid
sequenceDiagram
    actor Carrier
    participant Contract
    participant Horizon as Stellar Horizon
    participant Backend as Express Indexer

    Carrier->>Contract: report_condition_breach(shipment_id, TemperatureHigh, data_hash)
    Contract-->>Horizon: emit condition_breach(shipment_id, carrier, TemperatureHigh, data_hash)
    Contract-->>Horizon: emit carrier_breach(carrier, shipment_id, TemperatureHigh)
    Horizon-->>Backend: index condition_breach → record breach, trigger company alert
    Horizon-->>Backend: index carrier_breach → increment carrier breach counter
```

---

### Carrier Handoff Path

```mermaid
sequenceDiagram
    actor CarrierA
    participant Contract
    participant Horizon as Stellar Horizon
    participant Backend as Express Indexer

    CarrierA->>Contract: carrier_handoff(shipment_id, new_carrier, handoff_hash)
    Contract-->>Horizon: emit carrier_handoff(shipment_id, from_carrier, to_carrier, handoff_hash)
    Contract-->>Horizon: emit milestone_recorded(shipment_id, "handoff", handoff_hash, from_carrier)
    Horizon-->>Backend: index carrier_handoff → update carrier assignment
    Horizon-->>Backend: index milestone_recorded → add handoff point to timeline
```

---

### Expiry Path

```mermaid
sequenceDiagram
    actor Anyone
    participant Contract
    participant Horizon as Stellar Horizon
    participant Backend as Express Indexer

    Anyone->>Contract: expire_shipment(shipment_id)
    Note over Contract: Validates now > shipment.deadline
    Contract-->>Horizon: emit shipment_expired(shipment_id)
    Contract-->>Horizon: emit escrow_refunded(shipment_id, company, amount)
    Horizon-->>Backend: index shipment_expired → mark cancelled
    Horizon-->>Backend: index escrow_refunded → refund company
```

---

## TypeScript Type Definitions

These types describe the decoded event payloads as they appear after parsing Stellar Horizon's event stream for this contract.

```typescript
// ─── Soroban Primitive Aliases ────────────────────────────────────────────────

/** Stellar account or contract address (G… or C… prefixed) */
type StellarAddress = string;

/** u64 encoded as a decimal string to avoid JS integer overflow */
type U64 = string;

/** i128 encoded as a bigint */
type I128 = bigint;

/** 32-byte SHA-256 hash, hex-encoded (64 characters) */
type Hash32 = string;

// ─── Enum Types ───────────────────────────────────────────────────────────────

type ShipmentStatus =
  | "Created"
  | "InTransit"
  | "AtCheckpoint"
  | "Delivered"
  | "Disputed"
  | "Cancelled";

type BreachType =
  | "TemperatureHigh"
  | "TemperatureLow"
  | "HumidityHigh"
  | "Impact"
  | "TamperDetected";

type Severity = "Low" | "Medium" | "High" | "Critical";

type NotificationType =
  | "ShipmentCreated"
  | "StatusChanged"
  | "DeliveryConfirmed"
  | "EscrowReleased"
  | "DisputeRaised"
  | "DisputeResolved"
  | "DeadlineApproaching";

type Role = "Company" | "Carrier" | "Guardian" | "Operator" | "Unassigned";

type RoleChangeAction = "Assigned" | "Revoked" | "Suspended" | "Reactivated";

type DisputeResolution = "ReleaseToCarrier" | "RefundToCompany" | "PartialRefund";

type EscrowFreezeReason =
  | "DisputeRaised"
  | "CarrierSuspended"
  | "CompanySuspended"
  | "ContractPaused"
  | "CircuitBreakerOpen";

type GeofenceEvent = "ZoneEntry" | "ZoneExit" | "RouteDeviation";

type AdminAction =
  | { Upgrade: Hash32 }
  | { TransferAdmin: StellarAddress }
  | { ForceRelease: [U64, Hash32] }
  | { ForceRefund: [U64, Hash32] };

interface ContractConfig {
  shipmentTtlThreshold: number;
  shipmentTtlExtension: number;
  minStatusUpdateInterval: U64;
  batchOperationLimit: number;
  maxMetadataEntries: number;
  defaultShipmentLimit: number;
  multisigMinAdmins: number;
  multisigMaxAdmins: number;
  proposalExpirySeconds: U64;
  deadlineGraceSeconds: U64;
  idempotencyWindowSeconds: U64;
  autoDisputeBreach: boolean;
  maxMilestonesPerShipment: number;
  maxNotesPerShipment: number;
  maxEvidencePerDispute: number;
  maxBreachesPerShipment: number;
  creationQuotaMax: number;
  creationQuotaWindowSeconds: U64;
  autoMintNft: boolean;
}

// ─── Shipment Lifecycle Event Payloads ───────────────────────────────────────
//
// Lifecycle and escrow events share the prefix
// (shipment_id, status, data_hash, timestamp, actor) and carry no
// schema_version / event_counter / idempotency_key suffix.

interface ShipmentCreatedEvent {
  topic: "shipment_created";
  shipmentId: U64;
  status: "Created";
  dataHash: Hash32;
  timestamp: U64; // Unix timestamp in seconds
  actor: StellarAddress; // company (sender)
}

interface StatusUpdatedEvent {
  topic: "status_updated";
  shipmentId: U64;
  status: ShipmentStatus; // new status; the previous one is not emitted
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
}

interface MilestoneRecordedEvent {
  topic: "milestone_recorded";
  shipmentId: U64;
  status: "InTransit";
  dataHash: Hash32;
  timestamp: U64;
  reporter: StellarAddress;
  checkpoint: string; // Soroban Symbol — e.g. "warehouse", "port", "handoff"
}

interface DeliverySuccessEvent {
  topic: "delivery_success";
  shipmentId: U64;
  status: "Delivered";
  dataHash: Hash32; // always 32 zero bytes
  deliveryTime: U64; // Unix timestamp in seconds
  carrier: StellarAddress;
}

interface ShipmentCancelledEvent {
  topic: "shipment_cancelled";
  shipmentId: U64;
  status: "Cancelled";
  reasonHash: Hash32;
  timestamp: U64;
  caller: StellarAddress;
}

interface ShipmentExpiredEvent {
  topic: "shipment_expired";
  shipmentId: U64;
  status: "Cancelled";
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress; // the shipment contract's own address
}

// ─── Escrow Event Payloads ────────────────────────────────────────────────────

interface EscrowDepositedEvent {
  topic: "escrow_deposited";
  shipmentId: U64;
  status: "Created";
  dataHash: Hash32;
  timestamp: U64;
  from: StellarAddress;
  amount: I128; // net escrow amount in stroops (excludes platform fee); divide by 1e7 for XLM
}

interface EscrowReleasedEvent {
  topic: "escrow_released";
  shipmentId: U64;
  status: "Delivered";
  dataHash: Hash32;
  timestamp: U64;
  to: StellarAddress;
  amount: I128;
}

interface EscrowRefundedEvent {
  topic: "escrow_refunded";
  shipmentId: U64;
  status: "Cancelled";
  dataHash: Hash32;
  timestamp: U64;
  to: StellarAddress;
  amount: I128;
}

// ─── Carrier Event Payloads ───────────────────────────────────────────────────

interface CarrierHandoffEvent {
  topic: "carrier_handoff";
  shipmentId: U64;
  fromCarrier: StellarAddress;
  toCarrier: StellarAddress;
  handoffHash: Hash32;
}

interface ConditionBreachEvent {
  topic: "condition_breach";
  shipmentId: U64;
  carrier: StellarAddress;
  breachType: BreachType;
  severity: Severity;
  dataHash: Hash32;
}

interface CarrierBreachEvent {
  topic: "carrier_breach";
  carrier: StellarAddress;
  shipmentId: U64;
  breachType: BreachType;
  severity: Severity;
}

interface CarrierDisputeLossEvent {
  topic: "carrier_dispute_loss";
  carrier: StellarAddress;
  shipmentId: U64;
}

// ─── Dispute Event Payloads ───────────────────────────────────────────────────

interface DisputeRaisedEvent {
  topic: "dispute_raised";
  shipmentId: U64;
  raisedBy: StellarAddress;
  reasonHash: Hash32;
}

// ─── Admin Event Payloads ─────────────────────────────────────────────────────

interface AdminProposedEvent {
  topic: "admin_proposed";
  currentAdmin: StellarAddress;
  proposedAdmin: StellarAddress;
}

interface AdminTransferredEvent {
  topic: "admin_transferred";
  oldAdmin: StellarAddress;
  newAdmin: StellarAddress;
}

interface ContractUpgradedEvent {
  topic: "contract_upgraded";
  admin: StellarAddress;
  newWasmHash: Hash32;
  version: number; // u32
}

interface ContractInitializedEvent {
  topic: "init";
  admin: StellarAddress;
  tokenContract: StellarAddress;
}

interface ShipmentLimitUpdatedEvent {
  topic: "set_limit";
  admin: StellarAddress;
  limit: number;
}

interface CompanyShipmentLimitUpdatedEvent {
  topic: "set_cmp_limit";
  admin: StellarAddress;
  company: StellarAddress;
  limit: number;
}

// ─── Notification Event Payload ───────────────────────────────────────────────

interface NotificationEvent {
  topic: "notification";
  recipient: StellarAddress;
  notificationType: NotificationType;
  shipmentId: U64;
  dataHash: Hash32;
}

// ─── Additional Shipment Event Payloads ──────────────────────────────────────

interface MilestonePaymentReleasedEvent {
  topic: "milestone_payment_released";
  shipmentId: U64;
  status: ShipmentStatus;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
  milestone: string;
  amount: I128;
}

interface PlatformFeeCollectedEvent {
  topic: "platform_fee_collected";
  shipmentId: U64;
  status: ShipmentStatus;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
  amount: I128;
}

interface EscrowFrozenEvent {
  topic: "escrow_frozen";
  shipmentId: U64;
  reason: EscrowFreezeReason;
  caller: StellarAddress;
  timestamp: U64;
}

interface DisputeResolvedEvent {
  topic: "dispute_resolved";
  shipmentId: U64;
  resolution: DisputeResolution;
  reasonHash: Hash32;
  admin: StellarAddress;
}

interface EvidenceAddedEvent {
  topic: "evidence_added";
  shipmentId: U64;
  submittedBy: StellarAddress;
  index: number;
  evidenceHash: Hash32;
}

interface CarrierLateDeliveryEvent {
  topic: "carrier_late_delivery";
  carrier: StellarAddress;
  shipmentId: U64;
  deadline: U64;
  actualDeliveryTime: U64;
}

interface CarrierOnTimeDeliveryEvent {
  topic: "carrier_on_time_delivery";
  carrier: StellarAddress;
  shipmentId: U64;
}

interface CarrierHandoffCompletedEvent {
  topic: "carrier_handoff_completed";
  fromCarrier: StellarAddress;
  toCarrier: StellarAddress;
  shipmentId: U64;
}

interface CarrierMilestoneRateEvent {
  topic: "carrier_milestone_rate";
  carrier: StellarAddress;
  shipmentId: U64;
  milestonesHit: number;
  totalMilestones: number;
}

interface CarrierSuspendedEvent {
  topic: "carrier_suspended";
  admin: StellarAddress;
  carrier: StellarAddress;
}

interface CarrierReactivatedEvent {
  topic: "carrier_reactivated";
  admin: StellarAddress;
  carrier: StellarAddress;
}

interface DeliveryConfirmedEvent {
  topic: "delivery_confirmed";
  shipmentId: U64;
  status: ShipmentStatus;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
}

interface GeofenceReportedEvent {
  topic: "geofence_event";
  shipmentId: U64;
  zoneType: GeofenceEvent;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
}

interface EtaUpdatedEvent {
  topic: "eta_updated";
  shipmentId: U64;
  status: ShipmentStatus;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
  newEta: U64;
}

interface MigrationReportedEvent {
  topic: "migration_reported";
  currentVersion: number;
  targetVersion: number;
  affectedShipments: U64;
}

interface ContractPausedEvent {
  topic: "contract_paused";
  admin: StellarAddress;
  timestamp: U64;
}

interface ContractUnpausedEvent {
  topic: "contract_unpaused";
  admin: StellarAddress;
  timestamp: U64;
}

interface ForceCancelledEvent {
  topic: "force_cancelled";
  shipmentId: U64;
  status: ShipmentStatus;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
  escrowRefunded: I128;
}

interface ForceReleasedEvent {
  topic: "force_released";
  shipmentId: U64;
  status: ShipmentStatus;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
  escrowReleased: I128;
}

interface ForceRefundedEvent {
  topic: "force_refunded";
  shipmentId: U64;
  status: ShipmentStatus;
  dataHash: Hash32;
  timestamp: U64;
  actor: StellarAddress;
  escrowRefunded: I128;
}

interface FeeConfigUpdatedEvent {
  topic: "fee_config_updated";
  admin: StellarAddress;
  feeBps: number;
  treasury: StellarAddress;
}

interface ProposalDigestEvent {
  topic: "proposal_digest";
  proposalId: U64;
  digest: Hash32;
  computedAt: U64;
}

interface ContractConfigUpdatedEvent {
  topic: "config_updated";
  admin: StellarAddress;
  newConfig: ContractConfig;
}

interface CircuitBreakerConfigUpdatedEvent {
  topic: "config_updated";
  configType: "circuit_breaker";
  failureThreshold: number;
  recoveryTimeout: U64;
  halfOpenMaxRequests: number;
  schemaVersion: number;
  eventCounter: number;
  idempotencyKey: Hash32;
}

interface QuotaSetEvent {
  topic: "quota_set";
  company: StellarAddress;
  count: number;
  windowStart: U64;
}

interface RoleRevokedEvent {
  topic: "role_revoked";
  admin: StellarAddress;
  target: StellarAddress;
  role: Role;
}

interface RoleChangedEvent {
  topic: "role_changed";
  action: RoleChangeAction;
  admin: StellarAddress;
  target: StellarAddress;
  role: Role;
  timestamp: U64;
}

interface WhitelistAddedEvent {
  topic: "add_wl";
  company: StellarAddress;
  carrier: StellarAddress;
  schemaVersion: number;
  eventCounter: number;
  idempotencyKey: Hash32;
}

interface WhitelistRemovedEvent {
  topic: "rm_wl";
  company: StellarAddress;
  carrier: StellarAddress;
  schemaVersion: number;
  eventCounter: number;
  idempotencyKey: Hash32;
}

interface AuditEvent {
  entryId: U64;
  actor: StellarAddress;
  target: StellarAddress;
  timestamp: U64;
}

interface AuditRoleAssignedEvent extends AuditEvent {
  topic: "audit_role_assigned";
}

interface AuditRoleRevokedEvent extends AuditEvent {
  topic: "audit_role_revoked";
}

interface AuditRoleSuspendedEvent extends AuditEvent {
  topic: "audit_role_suspended";
}

interface AuditRoleReactivatedEvent extends AuditEvent {
  topic: "audit_role_reactivated";
}

interface AuditAdminTransferredEvent extends AuditEvent {
  topic: "audit_admin_transferred";
}

interface AuditCarrierWhitelistedEvent extends AuditEvent {
  topic: "audit_carrier_whitelisted";
}

interface AuditCarrierUnwhitelistedEvent extends AuditEvent {
  topic: "audit_carrier_unwhitelisted";
}

interface AuditCompanySuspendedEvent extends AuditEvent {
  topic: "audit_company_suspended";
}

interface AuditCompanyReactivatedEvent extends AuditEvent {
  topic: "audit_company_reactivated";
}

interface AuditCarrierSuspendedEvent extends AuditEvent {
  topic: "audit_carrier_suspended";
}

interface AuditCarrierReactivatedEvent extends AuditEvent {
  topic: "audit_carrier_reactivated";
}

interface MultisigInitializedEvent {
  topic: "ms_init";
  adminCount: number;
  threshold: number;
  schemaVersion: number;
  eventCounter: number;
  idempotencyKey: Hash32;
}

interface MultisigApprovalEvent {
  topic: "approve";
  proposalId: U64;
  approver: StellarAddress;
  approvalCount: number;
  schemaVersion: number;
  eventCounter: number;
  idempotencyKey: Hash32;
}

interface ProposalExecutedEvent {
  topic: "executed";
  proposalId: U64;
  action: AdminAction;
  schemaVersion: number;
  eventCounter: number;
  idempotencyKey: Hash32;
}

// ─── Union of All Events ──────────────────────────────────────────────────────

type NavinContractEvent =
  | ShipmentCreatedEvent
  | StatusUpdatedEvent
  | MilestoneRecordedEvent
  | DeliverySuccessEvent
  | ShipmentCancelledEvent
  | ShipmentExpiredEvent
  | EscrowDepositedEvent
  | EscrowReleasedEvent
  | EscrowRefundedEvent
  | CarrierHandoffEvent
  | ConditionBreachEvent
  | CarrierBreachEvent
  | CarrierDisputeLossEvent
  | DisputeRaisedEvent
  | AdminProposedEvent
  | AdminTransferredEvent
  | ContractUpgradedEvent
  | ContractInitializedEvent
  | ShipmentLimitUpdatedEvent
  | CompanyShipmentLimitUpdatedEvent
  | NotificationEvent
  | MilestonePaymentReleasedEvent
  | PlatformFeeCollectedEvent
  | EscrowFrozenEvent
  | DisputeResolvedEvent
  | EvidenceAddedEvent
  | CarrierLateDeliveryEvent
  | CarrierOnTimeDeliveryEvent
  | CarrierHandoffCompletedEvent
  | CarrierMilestoneRateEvent
  | CarrierSuspendedEvent
  | CarrierReactivatedEvent
  | DeliveryConfirmedEvent
  | GeofenceReportedEvent
  | EtaUpdatedEvent
  | MigrationReportedEvent
  | ContractPausedEvent
  | ContractUnpausedEvent
  | ForceCancelledEvent
  | ForceReleasedEvent
  | ForceRefundedEvent
  | FeeConfigUpdatedEvent
  | ProposalDigestEvent
  | ContractConfigUpdatedEvent
  | CircuitBreakerConfigUpdatedEvent
  | QuotaSetEvent
  | RoleRevokedEvent
  | RoleChangedEvent
  | WhitelistAddedEvent
  | WhitelistRemovedEvent
  | AuditRoleAssignedEvent
  | AuditRoleRevokedEvent
  | AuditRoleSuspendedEvent
  | AuditRoleReactivatedEvent
  | AuditAdminTransferredEvent
  | AuditCarrierWhitelistedEvent
  | AuditCarrierUnwhitelistedEvent
  | AuditCompanySuspendedEvent
  | AuditCompanyReactivatedEvent
  | AuditCarrierSuspendedEvent
  | AuditCarrierReactivatedEvent
  | MultisigInitializedEvent
  | MultisigApprovalEvent
  | ProposalExecutedEvent;

// ─── Horizon Stream Parser Helper ─────────────────────────────────────────────

/**
 * Parses a raw Horizon contract event into a typed NavinContractEvent.
 * The `topic[0]` symbol is used as the discriminator.
 *
 * @example
 * const stream = await server.getEvents({ contractId });
 * for (const raw of stream.records) {
 *   const event = parseNavinEvent(raw);
 *   if (event.topic === "shipment_created") {
 *     console.log("New shipment:", event.shipmentId);
 *   }
 * }
 */
function parseNavinEvent(raw: {
  topic: unknown[];
  value: unknown;
}): NavinContractEvent {
  const topic = (raw.topic[0] as { symbol: string }).symbol;
  // Map raw XDR/JSON value fields to the typed interface based on topic.
  // Implementation depends on your Soroban SDK version and XDR decoding library.
  throw new Error(`parseNavinEvent: implement decoding for topic "${topic}"`);
}
```

---

# Token Contract — Event Schema Reference

The token contract (`navin-token`) emits events for all transfer, supply, and administrative operations. This section documents each event type.

---

### `init`

Emitted when the contract is initialized.

**Topic:** `"init"`
**Emitted by:** `initialize`

| #   | Field            | Soroban Type | Description                         |
| --- | ---------------- | ------------ | ----------------------------------- |
| 1   | `admin`          | `Address`    | Admin address set at initialization |
| 2   | `token_contract` | `Address`    | Token contract for escrow payments  |

**Backend action:** Log contract initialization; verify all configuration was applied.

---

### `set_limit`

Emitted when the global shipment limit is updated.

**Topic:** `"set_limit"`
**Emitted by:** `set_shipment_limit`

| #   | Field       | Soroban Type | Description                               |
| --- | ----------- | ------------ | ----------------------------------------- |
| 1   | `admin`     | `Address`    | Admin that set the limit                  |
| 2   | `limit`     | `u32`        | New global shipment limit                 |

**Backend action:** Apply new limit to future shipment creation requests.

---

### `set_cmp_limit`

Emitted when a per-company shipment limit is updated.

**Topic:** `"set_cmp_limit"`
**Emitted by:** `set_company_shipment_limit`

| #   | Field       | Soroban Type | Description                               |
| --- | ----------- | ------------ | ----------------------------------------- |
| 1   | `admin`     | `Address`    | Admin that set the limit                  |
| 2   | `company`   | `Address`    | Company address                           |
| 3   | `limit`     | `u32`        | New company-specific limit                |

**Backend action:** Store company-specific quota; apply to this company's future shipments.

---

### `company_limit_removed`

Emitted when a per-company shipment limit is removed, so the company falls back to the global limit.

**Topic:** `"company_limit_removed"`
**Emitted by:** `remove_company_shipment_limit`

| #   | Field     | Soroban Type | Description                         |
| --- | --------- | ------------ | ----------------------------------- |
| 1   | `admin`   | `Address`    | Admin that removed the limit        |
| 2   | `company` | `Address`    | Company whose override was removed  |

**Backend action:** Drop the company-specific quota; apply the global limit from now on.

---

### `circuit_breaker_opened`

Emitted when the token-transfer circuit breaker trips to the open state, either because consecutive token transfer failures reached the configured threshold or because an admin tripped it manually. While open, escrow token transfers are rejected until the recovery timeout elapses or an admin resets the breaker.

**Topic:** `"circuit_breaker_opened"`
**Emitted by:** `trip_circuit_breaker` (admin manual trip); any escrow token transfer whose failure brings the consecutive-failure count to the threshold (automatic trip)
**Hash domain:** `compute_idempotency_key` resolves this topic to the admin domain (`0x06`)

| #   | Field           | Soroban Type | Description                                            |
| --- | --------------- | ------------ | ------------------------------------------------------ |
| 1   | `failure_count` | `u32`        | Consecutive failures recorded when the breaker tripped |
| 2   | `timestamp`     | `u64`        | Ledger timestamp (Unix seconds) at the trip            |

**Backend action:** Alert operators; pause UI flows that move escrow funds until the breaker closes.

---

### `circuit_breaker_reset`

Emitted when an admin manually resets the circuit breaker to the closed state.

**Topic:** `"circuit_breaker_reset"`
**Emitted by:** `reset_circuit_breaker`
**Hash domain:** `compute_idempotency_key` resolves this topic to the admin domain (`0x06`)

| #   | Field       | Soroban Type | Description                                 |
| --- | ----------- | ------------ | ------------------------------------------- |
| 1   | `admin`     | `Address`    | Admin that reset the breaker                |
| 2   | `timestamp` | `u64`        | Ledger timestamp (Unix seconds) at reset    |

**Backend action:** Clear the operator alert; resume escrow flows.

---

## RBAC and Audit Events

(Abbreviated for brevity; see events.rs for full details.)

| Event          | Emitted by                      | Description                           |
| -------------- | ------------------------------- | ------------------------------------- |
| `role_revoked` | `revoke_role`                   | Role removed from an address          |
| `role_changed` | Multiple role functions         | Role assigned, suspended, or restored |
| `add_wl`       | `add_carrier_to_whitelist`      | Carrier whitelisted for a company     |
| `rm_wl`        | `remove_carrier_from_whitelist` | Carrier removed from whitelist        |
| Audit events   | Various                         | Full change history (see lib.rs)      |

---

## Multisig Events

| Event      | Emitted by         | Description                             |
| ---------- | ------------------ | --------------------------------------- |
| `ms_init`  | `init_multisig`    | Multi-sig admin list initialized        |
| `approve`  | `approve_action`   | Admin approved a proposal               |
| `executed` | `execute_proposal` | Proposal reached threshold and executed |

---

## Notification Events

### `notification`

Emitted whenever a shipment event impacts a party (sender, receiver, carrier, admin).

**Topic:** `"notification"`
**Emitted by:** Multiple (see `emit_notification` calls in lib.rs)

| #   | Field               | Soroban Type       | Description                                   |
| --- | ------------------- | ------------------ | --------------------------------------------- |
| 1   | `recipient`         | `Address`          | Party being notified (sender, receiver, etc.) |
| 2   | `notification_type` | `NotificationType` | Reason for the notification                   |
| 3   | `shipment_id`       | `u64`              | Affected shipment                             |
| 4   | `data_hash`         | `BytesN<32>`       | Context hash (usually the main event's hash)  |
| 5   | `timestamp`         | `u64`              | Ledger timestamp (Unix seconds) at event      |

**Recipient Map:** Each notification type may target different parties:

| Notification Type     | Recipients                                 |
| --------------------- | ------------------------------------------ |
| `ShipmentCreated`     | Receiver, Carrier                          |
| `StatusChanged`       | Sender, Receiver, Carrier                  |
| `DeliveryConfirmed`   | **Sender, Carrier** (not receiver)         |
| `EscrowReleased`      | Sender, Carrier                            |
| `DisputeRaised`       | Sender, Receiver, Carrier                  |
| `DisputeResolved`     | Sender, Receiver, Carrier                  |
| `DeadlineApproaching` | Sender, Carrier                            |
| `CarrierHandoff`      | Sender, Receiver, Old Carrier, New Carrier |

#### Notification emission map

Which contract functions emit `notification`, with what type, and to whom:

| Function                                       | Notification Type     | Recipients                                 |
| ---------------------------------------------- | --------------------- | ------------------------------------------ |
| `create_shipment`, `create_shipments_batch`    | `ShipmentCreated`     | Receiver, Carrier                          |
| `update_status`                                | `StatusChanged`       | Sender, Receiver, Carrier                  |
| `raise_dispute`, `report_condition_breach`     | `StatusChanged`       | Sender, Receiver, Carrier                  |
| `confirm_delivery`, `confirm_partial_delivery` | `DeliveryConfirmed`   | Sender, Carrier                            |
| `release_escrow`                               | `EscrowReleased`      | Sender, Carrier                            |
| `resolve_dispute`                              | `DisputeResolved`     | Sender, Receiver, Carrier                  |
| `handoff_shipment`                             | `CarrierHandoff`      | Sender, Receiver, Old Carrier, New Carrier |
| `cancel_shipment`                              | `StatusChanged`       | Receiver, Carrier                          |
| `force_cancel_shipment`                        | `StatusChanged`       | Sender, Receiver, Carrier                  |
| `check_deadline_warning`                       | `DeadlineApproaching` | Sender, Carrier                            |
| `check_deadline` (expiry auto-cancel)          | `StatusChanged`       | Sender, Carrier                            |

`cancel_shipment` and `force_cancel_shipment` pass the cancellation `reason_hash` as `data_hash`; `check_deadline` passes the zero hash. `cancel_shipment` does not notify the sender because the sender (or the admin acting for them) is the one cancelling; `force_cancel_shipment` is an admin override, so the sender is notified as well. Both emit the same notifications whether or not escrow was held.

**Backend action:** Dispatch to push notification service; email gateway; audit log.
**Frontend action:** Display real-time alert; refresh shipment status.

---

## Lifecycle Sequence Diagrams

### Happy Path: Shipment Creation to On-Time Delivery

```
┌──────┐          ┌──────────┐          ┌────────┐          ┌──────────┐
│Sender│          │ Contract │          │Receiver│          │  Carrier │
└──────┘          └──────────┘          └────────┘          └──────────┘
   │                   │                     │                    │
   │  create_shipment  │                     │                    │
   │──────────────────▶│                     │                    │
   │                   │ ✓ shipment_created  │                    │
   │                   ├────────────────────▶│                    │
   │                   │ ✓ notification      │                    │
   │                   ├────────────────────▶│                    │
   │                   │ ✓ shipment_created  │                    │
   │                   ├─────────────────────────────────────────▶│
   │                   │ ✓ notification      │                    │
   │                   ├─────────────────────────────────────────▶│
   │                   │                     │                    │
   │                   │          update_status(InTransit)        │
   │                   │◀────────────────────────────────────────┤
   │                   │ ✓ status_updated    │                    │
   │                   ├────────────────────▶│                    │
   │                   │ ✓ notification      │                    │
   │                   ├────────────────────▶│                    │
   │                   │ ✓ notification      │                    │
   │                   ├─────────────────────────────────────────▶│
   │                   │                     │                    │
   │                   │       confirm_delivery                   │
   │                   │◀────────────────────────────────────────┤
   │                   │ ✓ delivery_success  │                    │
   │                   │ ✓ escrow_released   │                    │
   │                   │ ✓ carrier_on_time   │                    │
   │                   │ ✓ notification      │                    │
   │                   ├────────────────────▶│                    │
   │                   │ ✓ notification      │                    │
   │                   ├─────────────────────────────────────────▶│
   │                   │                     │                    │
```

### Dispute Path: Shipment Under Dispute to Resolution

```
┌──────┐          ┌──────────┐          ┌────────┐          ┌────────┐          ┌──────────┐
│Sender│          │ Contract │          │Receiver│          │ Carrier│          │  Admin   │
└──────┘          └──────────┘          └────────┘          └────────┘          └──────────┘
   │                   │                     │                    │                    │
   │  create_shipment  │                     │                    │                    │
   │──────────────────▶│                     │                    │                    │
   │                   │ ✓ shipment_created  │                    │                    │
   │                   │ ✓ notifications     │                    │                    │
   │                   ├────────────────────▶├───────────────────▶│                    │
   │                   │                     │                    │                    │
   │                   │          update_status(InTransit)        │                    │
   │                   │◀────────────────────────────────────────┤                    │
   │                   │ ✓ status_updated    │                    │                    │
   │                   │ ✓ notifications     │                    │                    │
   │                   ├────────────────────▶├───────────────────▶│                    │
   │                   │                     │                    │                    │
   │                   │            raise_dispute                 │                    │
   │                   │◀────────────────────────────────────────┤                    │
   │                   │ ✓ dispute_raised    │                    │                    │
   │                   │ ✓ escrow_frozen     │                    │                    │
   │                   │ ✓ notifications     │                    │                    │
   │                   ├────────────────────▶├───────────────────▶│                    │
   │                   │                     │                    │                    │
   │                   │  add_dispute_evidence                    │                    │
   │                   │◀────────────────────────────────────────┤                    │
   │                   │ ✓ evidence_added    │                    │                    │
   │                   │                     │                    │                    │
   │                   │            resolve_dispute               │                    │
   │                   │─────────────────────────────────────────────────────────────▶│
   │                   │                     │                    │                    │
   │                   │ ✓ dispute_resolved  │                    │                    │
   │                   │ ✓ escrow_released   │                    │                    │
   │                   │ ✓ notifications     │                    │                    │
   │                   ├────────────────────▶├───────────────────▶│                    │
   │                   │                     │                    │                    │
```

### Deadline Expiry Path

```
┌──────┐          ┌──────────┐          ┌────────┐          ┌────────┐          ┌─────────┐
│Sender│          │ Contract │          │Receiver│          │ Carrier│          │ Indexer │
└──────┘          └──────────┘          └────────┘          └────────┘          └─────────┘
   │                   │                     │                    │                    │
   │  create_shipment  │                     │                    │                    │
   │──────────────────▶│                     │                    │                    │
   │                   │ ✓ shipment_created  │                    │                    │
   │                   │ ✓ notifications     │                    │                    │
   │                   ├────────────────────▶├───────────────────▶│                    │
   │                   │                     │                    │                    │
   │                   │          [time passes beyond deadline]   │                    │
   │                   │                     │                    │                    │
   │                   │            check_deadline (from indexer) │                    │
   │                   │◀─────────────────────────────────────────────────────────────┤
   │                   │ ✓ shipment_expired  │                    │                    │
   │                   │ ✓ shipment_cancelled│                    │                    │
   │                   │ ✓ escrow_refunded   │                    │                    │
   │ ✓ notification (sender)                 │                    │                    │
   │◀──────────────────┤                     │                    │                    │
   │                   │ ✓ notification (carrier) │               │                    │
   │                   ├─────────────────────────────────────────▶│                    │
```

---

## TypeScript Type Definitions

### ShipmentStatus

```typescript
enum ShipmentStatus {
  Created = "Created",
  InTransit = "InTransit",
  AtCheckpoint = "AtCheckpoint",
  PartiallyDelivered = "PartiallyDelivered",
  Delivered = "Delivered",
  Disputed = "Disputed",
  Cancelled = "Cancelled",
  PartiallyRefunded = "PartiallyRefunded",
}
```

### BreachType

```typescript
enum BreachType {
  TemperatureHigh = "TemperatureHigh",
  TemperatureLow = "TemperatureLow",
  HumidityHigh = "HumidityHigh",
  Impact = "Impact",
  TamperDetected = "TamperDetected",
}
```

### NotificationType

```typescript
enum NotificationType {
  ShipmentCreated = "ShipmentCreated",
  StatusChanged = "StatusChanged",
  DeliveryConfirmed = "DeliveryConfirmed",
  EscrowReleased = "EscrowReleased",
  DisputeRaised = "DisputeRaised",
  DisputeResolved = "DisputeResolved",
  DeadlineApproaching = "DeadlineApproaching",
  CarrierHandoff = "CarrierHandoff",
}
```

### Event Record (TypeScript)

```typescript
interface EventRecord {
  topic: string;
  data: {
    shipment_id?: u64;
    status?: ShipmentStatus;
    data_hash?: BytesN<32>;
    timestamp: u64;
    actor?: Address;
    amount?: i128;
    // ... other event-specific fields
  };
  ledger: u32;
  created_at: string; // ISO 8601
}
```
