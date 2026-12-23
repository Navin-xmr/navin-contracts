#![no_std]
#![allow(clippy::duplicated_attributes)]

#[cfg(test)]
extern crate alloc;

use soroban_sdk::auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation};
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, xdr::ToXdr, Address, BytesN, Env, IntoVal,
    Map, Symbol, Vec,
};

// `audit`, `consistency`, `diagnostics` and `error_map` stay `pub` (issue
// #1064). The `#[contracttype]` values of `audit`, `consistency` and
// `error_map` (`AuditLogEntry`, `ConsistencyViolation`, `ContractErrorInfo`)
// are returned by `NavinShipment` entry points and so by the public generated
// `NavinShipmentClient`; private modules would trip `private_interfaces`.
// `diagnostics` has no production caller yet, so a private module would trip
// `dead_code` in non-test builds.
pub mod audit;
mod circuit_breaker;
mod config;
/// Cross-shipment consistency verification.
///
/// This was declared behind `#[cfg(test)]`, so `check_shipment_invariants`,
/// `check_batch_consistency` and `check_all_consistency` compiled only in test
/// builds and were absent from the deployed contract — an admin tool that could
/// never be called in the environment it exists to audit. Its own
/// `test_consistency.rs` passed the whole time, which is why the gap survived.
///
/// Registered unconditionally rather than deleted because every dependency it
/// names still exists: all five `storage::` functions it calls
/// (`get_shipment`, `get_escrow`, `get_shipment_count`, `get_shipment_counter`,
/// `get_status_count`) are present in `storage.rs`. That is what separates this
/// module from the other orphaned files in this crate, whose dependencies were
/// removed outright rather than merely left unwired.
pub mod consistency;
/// Storage-health diagnostics.
///
/// This file was previously an orphan: `has_orphaned_counters` called
/// storage helpers that did not exist, so the module was left unwired and
/// never compiled. The helpers now inspect the current `DataKey` schema, so
/// the module is registered unconditionally — the same rationale as
/// `consistency`.
pub mod diagnostics;
pub mod error_map;
mod errors;
mod event_topics;
mod events;
pub mod proposals;
mod storage;
#[cfg(test)]
mod test_archived_getters;
mod test_dependency_resolution;
mod test_dispute_freeze_clear;
#[cfg(test)]
mod test_audit_trail;
#[cfg(test)]
mod test_auth_guardians;
#[cfg(test)]
mod test_config_multisig;
#[cfg(test)]
mod test_creation_whitelist;
#[cfg(test)]
mod test_cross_contract_integration;
#[cfg(test)]
mod test_delivery_escrow;
#[cfg(test)]
// mod test_error_codes; // temp
#[cfg(test)]
mod test_handoff_breach;
#[cfg(test)]
pub mod test_helpers;
#[cfg(test)]
mod test_initialization;
#[cfg(test)]
mod test_mixed_token_shipments;
#[cfg(test)]
mod test_module_visibility;
#[cfg(test)]
mod test_multisig;
#[cfg(test)]
mod test_roles_events;
#[cfg(test)]
mod test_status_escrow_queries;
#[cfg(test)]
mod test_upgrade_migration;
#[cfg(test)]
mod test_validation_edge;
#[cfg(test)]
mod test_zero_amount_escrow;

#[cfg(test)]
mod test_event_fixtures;
#[cfg(test)]
mod test_finalization;
#[cfg(test)]
mod test_hash_emit_vectors;
#[cfg(test)]
mod test_token_compatibility;
mod types;
mod validation;

#[contracttype]
enum SettlementProofKey {
    Minted(u64),
}

#[cfg(test)]
mod test_admin_pause_guards;
#[cfg(test)]
mod test_auth_matrix;
#[cfg(test)]
mod test_carrier_relationship;
#[cfg(test)]
mod test_creation_quota;
#[cfg(test)]
mod test_escrow_arithmetic;
#[cfg(test)]
mod test_milestone_payout_order;
#[cfg(test)]
mod test_multisig_reinit_guard;
#[cfg(test)]
mod test_panic_free_invariants;
#[cfg(test)]
mod test_proposal_digest;
#[cfg(test)]
mod test_refund_escrow_ttl;
#[cfg(test)]
mod test_require_auth_for_args;
#[cfg(test)]
mod test_settlement;
#[cfg(test)]
mod test_settlement_machine;
#[cfg(test)]
mod test_signature_argument_ordering;
#[cfg(test)]
mod test_storage_key_registry;
#[cfg(test)]
mod test_symbol_validation;
#[cfg(test)]
mod test_utils;

#[cfg(test)]
mod test_batch_too_large;
#[cfg(test)]
mod test_invalid_config;
#[cfg(test)]
mod test_invalid_shipment_deadline;
#[cfg(test)]
mod test_invalid_shipment_participants;
#[cfg(test)]
mod test_milestone_sum_invalid;
#[cfg(test)]
mod test_whitelist_multicompany;

#[cfg(test)]
mod test_auth;
#[cfg(test)]
mod test_auto_dispute;
#[cfg(test)]
mod test_batch_queries;
#[cfg(test)]
mod test_circuit_breaker_reset;
#[cfg(test)]
mod test_issues_1401_1400_1399_1398;
#[cfg(test)]
mod test_consistency;
#[cfg(test)]
mod test_counter_overflow;
#[cfg(test)]
mod test_deadline_grace;
#[cfg(test)]
mod test_diagnostics;
#[cfg(test)]
mod test_hash_domain_separation;
#[cfg(test)]
mod test_invalid_shipment_input;
#[cfg(test)]
mod test_iot_verification;
#[cfg(test)]
mod test_pause;
#[cfg(test)]
mod test_performance;
#[cfg(test)]
mod test_precondition_guards;
#[cfg(test)]
mod test_reentrancy_guard;
#[cfg(test)]
mod test_rollback;
#[cfg(test)]
mod test_settlement_transitions;
#[cfg(test)]
mod test_shipment_dependencies;
#[cfg(test)]
mod test_suspension;
#[cfg(test)]
mod test_suspension_cascade;
#[cfg(test)]
mod test_ttl_coverage;
#[cfg(test)]
mod test_ttl_health;
#[cfg(test)]
mod test_verification;

#[cfg(test)]
mod e2e_test;
#[cfg(test)]
mod stress_test;
#[cfg(test)]
mod test_dispute_evidence;
mod test_shipment_dependencies;

#[cfg(test)]
mod test_instance_storage_bounded;

#[cfg(test)]
mod preservation_property_tests;
#[cfg(test)]
mod test_randomized_escrow_arithmetic;
#[cfg(test)]
mod test_randomized_escrow_lifecycle;
#[cfg(test)]
mod test_randomized_milestone_releases;
#[cfg(test)]
mod test_randomized_rbac_authorization;
#[cfg(test)]
mod test_randomized_role_assignment;
#[cfg(test)]
mod test_randomized_storage_operations;
#[cfg(test)]
mod test_randomized_ttl_management;
#[cfg(test)]
mod test_randomized_wallet_auth_integration;

pub use circuit_breaker::{CircuitBreakerConfig, CircuitBreakerState};
pub use config::*;
pub use errors::*;
pub use types::*;
pub use validation::*;

const MAX_BATCH_QUERY_SIZE: u32 = 50;

/// Maximum number of caller-supplied candidates inspected by
/// `list_company_carriers` in a single call (issue #1293).
const MAX_CARRIER_SCAN: u32 = 100;

/// Refresh the contract-wide instance storage TTL.
///
/// The admin set and the contract config live in instance storage, so an
/// active read keeps that entry alive and the contract stays operable.
fn extend_instance_ttl(env: &Env) {
    let max_ttl = env.storage().max_ttl();
    env.storage().instance().extend_ttl(max_ttl, max_ttl);
}

fn extend_shipment_ttl(env: &Env, shipment_id: u64) {
    let config = config::get_config(env);
    storage::extend_shipment_ttl(
        env,
        shipment_id,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
}

/// Extend TTL using already-cached threshold/extension values, avoiding a
/// redundant `get_config` storage read when called inside a batch loop.
#[inline]
fn extend_shipment_ttl_cached(env: &Env, shipment_id: u64, threshold: u32, extension: u32) {
    storage::extend_shipment_ttl(env, shipment_id, threshold, extension);
}

/// Resolve a shipment for read-only access, accepting both live and archived
/// shipments (issue #1288).
///
/// Archival moves the shipment from persistent to temporary storage. Every
/// getter uses this helper so an archived ID keeps the same read surface as a
/// live one; mutating entry points deliberately keep reading persistent
/// storage only and still reject archived shipments.
fn get_shipment_for_read(env: &Env, shipment_id: u64) -> Result<Shipment, NavinError> {
    storage::get_shipment_including_archived(env, shipment_id)
        .ok_or(NavinError::ShipmentNotFound)
}

/// Shared existence check for the status-hash read paths.
///
/// Accepts archived shipments too: the per-visit IoT status-hash log is
/// purged on archival (see `storage::purge_status_hashes`), so the lookup
/// falls through to `StatusHashNotFound`, but an archived shipment is still
/// a real shipment and reporting `ShipmentNotFound` for it would be
/// misleading. The delivery confirmation hash itself is *not* purged on
/// archival (#1377) and stays verifiable through `verify_delivery_proof`
/// for as long as the archived shipment record survives.
fn require_shipment_exists(env: &Env, shipment_id: u64) -> Result<(), NavinError> {
    if storage::get_shipment_including_archived(env, shipment_id).is_none() {
        return Err(NavinError::ShipmentNotFound);
    }
    Ok(())
}

/// Resolve one recorded status visit.
///
/// Backs `get_status_hash`, `verify_data_hash` and `assert_data_hash` so all
/// three agree on what counts as a missing shipment versus a missing visit.
fn status_hash_record(
    env: &Env,
    shipment_id: u64,
    status: &ShipmentStatus,
    visit_index: u32,
) -> Result<StatusHashRecord, NavinError> {
    require_initialized(env)?;
    require_shipment_exists(env, shipment_id)?;
    storage::find_status_hash(env, shipment_id, status, visit_index)
        .ok_or(NavinError::StatusHashNotFound)
}

/// Resolve the recorded proof-of-delivery confirmation hash.
///
/// Shared by `verify_delivery_proof` and `assert_delivery_hash` so both agree
/// on what counts as an undelivered shipment (missing confirmation hash).
fn confirmation_hash(env: &Env, shipment_id: u64) -> Result<BytesN<32>, NavinError> {
    storage::get_confirmation_hash(env, shipment_id).ok_or(NavinError::StatusHashNotFound)
}

/// Check that `nft_contract` can serve as the settlement proof NFT.
///
/// Shared by `configure_settlement_nft` and `update_config` (#1462): rejects
/// this shipment contract's own address with `InvalidConfig`, and returns
/// `NftConfigurationFailed` if the address does not expose `get_admin` or its
/// admin is not this shipment contract (so it could not mint proofs).
fn verify_settlement_nft(env: &Env, nft_contract: &Address) -> Result<(), NavinError> {
    let shipment_contract = env.current_contract_address();
    if *nft_contract == shipment_contract {
        return Err(NavinError::InvalidConfig);
    }

    let nft_admin = match env.try_invoke_contract::<Address, soroban_sdk::Error>(
        nft_contract,
        &Symbol::new(env, "get_admin"),
        Vec::new(env),
    ) {
        Ok(Ok(nft_admin)) => nft_admin,
        _ => return Err(NavinError::NftConfigurationFailed),
    };
    if nft_admin != shipment_contract {
        return Err(NavinError::NftConfigurationFailed);
    }
    Ok(())
}

/// Validate a shipment's payment milestone schedule at creation.
///
/// Shared by `create_shipment` and `create_shipments_batch`. Besides names,
/// duplicates and percentages, the schedule length is capped by
/// `max_milestones_per_shipment` (#1463): `record_milestone` and
/// `record_milestones_batch` refuse to record more checkpoints than that
/// limit, so a longer schedule could never be paid out in full. Ordinary
/// (non-payment) checkpoints draw on the same per-shipment budget, so a
/// schedule exactly at the limit leaves no room for them. The limit is only
/// checked here, at creation: lowering it later does not affect reads of
/// existing shipments.
fn validate_milestones(env: &Env, milestones: &Vec<(Symbol, u32)>) -> Result<(), NavinError> {
    if milestones.is_empty() {
        return Ok(());
    }

    // Reject schedules that could never be recorded in full. Runs before the
    // pairwise duplicate check so oversized input is rejected cheaply.
    if milestones.len() > config::get_config(env).max_milestones_per_shipment {
        return Err(NavinError::MilestoneLimitExceeded);
    }

    // Validate all milestone symbols for bounded usage
    validation::validate_milestone_symbols(env, milestones).map_err(|e| match e {
        NavinError::InvalidSymbol => NavinError::InvalidPaymentMilestoneName,
        other => other,
    })?;

    let mut total_percentage = 0;
    for milestone in milestones.iter() {
        // Reject invalid percentages (handled upstream, but guard here too).
        if milestone.1 > 100 {
            return Err(NavinError::InvalidPaymentMilestones);
        }
        total_percentage += milestone.1;
    }

    if total_percentage != 100 {
        return Err(NavinError::MilestoneSumInvalid);
    }

    Ok(())
}

pub(crate) fn persist_shipment(env: &Env, shipment: &Shipment) -> Result<(), NavinError> {
    validation::validate_shipment_invariants(shipment)?;
    storage::set_shipment(env, shipment);
    storage::set_escrow(env, shipment.id, shipment.escrow_amount);
    Ok(())
}

/// Shared dispute-opening helper used by every path that can move a shipment
/// into `ShipmentStatus::Disputed` (`update_status`, `raise_dispute` and
/// `report_condition_breach`).
///
/// Kept at module scope rather than inside the contract `impl` so it is a
/// plain free function: it is not a contract entrypoint and cannot be invoked
/// directly by external callers.
fn open_dispute(
    env: &Env,
    mut shipment: Shipment,
    caller: &Address,
    data_hash: &BytesN<32>,
) -> Result<(), NavinError> {
    let old_status = shipment.status.clone();
    shipment.status = ShipmentStatus::Disputed;
    shipment.data_hash = data_hash.clone();
    shipment.updated_at = env.ledger().timestamp();
    shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);

    if old_status != ShipmentStatus::Disputed {
        storage::decrement_status_count(env, &old_status);
        storage::increment_status_count(env, &ShipmentStatus::Disputed);
    }

    persist_shipment(env, &shipment)?;
    storage::set_escrow_freeze_reason(env, shipment.id, &EscrowFreezeReason::DisputeRaised);
    extend_shipment_ttl(env, shipment.id);

    events::emit_status_updated(
        env,
        shipment.id,
        &ShipmentStatus::Disputed,
        data_hash,
        caller,
    );
    events::emit_notification(
        env,
        &shipment.sender,
        NotificationType::StatusChanged,
        shipment.id,
        data_hash,
    );
    events::emit_notification(
        env,
        &shipment.receiver,
        NotificationType::StatusChanged,
        shipment.id,
        data_hash,
    );
    events::emit_notification(
        env,
        &shipment.carrier,
        NotificationType::StatusChanged,
        shipment.id,
        data_hash,
    );

    Ok(())
}

#[cfg_attr(not(any(test, fuzzing)), allow(dead_code))]
pub(crate) fn checked_add_i128(a: i128, b: i128) -> Result<i128, NavinError> {
    a.checked_add(b).ok_or(NavinError::ArithmeticError)
}

/// Check if an `Address` is the zero-address sentinel (all-zero XDR key bytes).
///
/// In Soroban, an `Address` wraps either an `Account` (Ed25519 public key) or a
/// `Contract` (SHA-256 hash).  This function checks whether the 32-byte key
/// portion of the XDR encoding is entirely zero, which is the Soroban equivalent
/// of an uninitialised / null address.
pub(crate) fn is_zero_address(env: &Env, addr: &Address) -> bool {
    let xdr = addr.to_xdr(env);
    let len = xdr.len();
    // An Account/Contract Address XDR is 40 bytes:
    //   bytes 0-3:  ScVal type tag (0x0A = ScAddress)
    //   bytes 4-7:  ScAddress discriminant (0 = Account, 1 = Contract)
    //   bytes 8-39: 32-byte key
    if len < 40 {
        return true;
    }
    for i in 8..40 {
        if xdr.get(i).unwrap_or(1) != 0 {
            return false;
        }
    }
    true
}

pub(crate) fn checked_sub_i128(a: i128, b: i128) -> Result<i128, NavinError> {
    a.checked_sub(b).ok_or(NavinError::ArithmeticError)
}

pub(crate) fn checked_sub_escrow(a: i128, b: i128) -> Result<i128, NavinError> {
    let res = a.checked_sub(b).ok_or(NavinError::ArithmeticError)?;
    if res < 0 {
        return Err(NavinError::ArithmeticError);
    }
    Ok(res)
}

/// Return whether the current ledger timestamp has reached or passed a
/// shipment's effective expiry boundary (`deadline + grace + pauses since
/// creation`). Time spent paused after shipment creation extends its deadline;
/// pauses completed before creation do not. This keeps expiry paused for the
/// duration in which delivery confirmation is disabled.
///
/// Shared by `check_deadline` and `deposit_escrow` so both enforce the exact
/// same expiry threshold and cannot drift apart (#1355).
fn is_shipment_expired(env: &Env, shipment: &Shipment) -> bool {
    let config = config::get_config(env);
    let paused_seconds_since_creation = storage::get_total_paused_seconds(env).saturating_sub(
        storage::get_shipment_paused_seconds_at_creation(env, shipment.id),
    );
    let expiry_threshold = shipment
        .deadline
        .saturating_add(config.deadline_grace_seconds)
        .saturating_add(paused_seconds_since_creation);
    env.ledger().timestamp() >= expiry_threshold
}

fn internal_release_escrow(
    env: &Env,
    shipment: &mut Shipment,
    amount: i128,
) -> Result<(), NavinError> {
    if amount <= 0 {
        return Ok(());
    }
    let actual_release = if amount > shipment.escrow_amount {
        shipment.escrow_amount
    } else {
        amount
    };

    if actual_release > 0 {
        let carrier = shipment.carrier.clone();
        // Report the shipment's actual status at release time (#1226).
        let status = shipment.status.clone();
        // Single escrow-moving primitive (#1224): settlement record, transfer,
        // completion, escrow decrement and the escrow_released event.
        settle_escrow_amount(
            env,
            shipment,
            &carrier,
            SettlementOperation::Release,
            actual_release,
            &status,
        )?;

        shipment.updated_at = env.ledger().timestamp();
        shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);
        persist_shipment(env, shipment)?;
    }
    Ok(())
}

/// Move `amount` of the shipment's escrow to `destination` through the full
/// settlement pipeline (create → transfer → complete) and emit the matching
/// escrow event. This is the **single** escrow-moving primitive: every path
/// that transfers escrowed tokens out of the contract must go through it
/// (#1224), so settlement records, NFT proof minting and escrow bookkeeping
/// can never be skipped.
///
/// Partial amounts are supported (used by dispute splits), and the escrow
/// balance is decremented by exactly `amount`. Status transitions, counters
/// and persistence are deliberately *not* handled here — that is
/// `apply_settlement_status`'s job.
fn settle_escrow_amount(
    env: &Env,
    shipment: &mut Shipment,
    destination: &Address,
    operation: SettlementOperation,
    amount: i128,
    status: &ShipmentStatus,
) -> Result<(), NavinError> {
    if amount <= 0 {
        return Ok(());
    }

    let token_contract = storage::get_token_contract(env).ok_or(NavinError::NotInitialized)?;
    let contract_address = env.current_contract_address();

    let settlement_id = create_settlement(
        env,
        shipment.id,
        operation.clone(),
        amount,
        &contract_address,
        destination,
    )?;

    invoke_token_transfer(env, &token_contract, &contract_address, destination, amount)?;

    let final_settlement = amount == shipment.escrow_amount;
    complete_settlement(env, settlement_id, shipment.id, final_settlement)?;

    shipment.escrow_amount = checked_sub_escrow(shipment.escrow_amount, amount)?;

    match operation {
        SettlementOperation::Release => {
            events::emit_escrow_released(env, shipment.id, destination, amount, status);
        }
        SettlementOperation::Refund => {
            events::emit_escrow_refunded(env, shipment.id, destination, amount, status);
        }
        SettlementOperation::Deposit | SettlementOperation::MilestonePayment => {
            // Not used for escrow-out settlement.
        }
    }
    Ok(())
}

/// Apply the status transition half of an escrow settlement: status counters,
/// active-shipment bookkeeping, finalization, persistence, escrow key
/// cleanup and the single TTL extension (#759).
///
/// The active-shipment count is decremented whenever the shipment leaves a
/// non-terminal state for `Cancelled`, `Delivered` or `PartiallyRefunded`
/// (all terminal for counting purposes), matching what every settlement
/// caller did inline before the #1224 unification.
pub(crate) fn apply_settlement_status(
    env: &Env,
    shipment: &mut Shipment,
    next_status: ShipmentStatus,
) -> Result<(), NavinError> {
    let old_status = shipment.status.clone();
    shipment.status = next_status.clone();
    shipment.updated_at = env.ledger().timestamp();
    shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);

    if old_status != next_status {
        storage::decrement_status_count(env, &old_status);
        storage::increment_status_count(env, &next_status);

        if old_status == ShipmentStatus::Disputed && next_status != ShipmentStatus::Disputed {
            storage::clear_escrow_freeze_reason(env, shipment.id);
        }

        if old_status != ShipmentStatus::Cancelled
            && (next_status == ShipmentStatus::Cancelled
                || next_status == ShipmentStatus::Delivered
                || next_status == ShipmentStatus::PartiallyRefunded)
        {
            storage::decrement_active_shipment_count(env, &shipment.sender);
        }
    }

    finalize_if_settled(env, shipment);
    persist_shipment(env, shipment)?;
    if shipment.escrow_amount == 0 {
        storage::remove_escrow_balance(env, shipment.id);
    }
    // Single TTL extension for refund_escrow and other settlement callers (#759).
    extend_shipment_ttl(env, shipment.id);

    Ok(())
}

/// Settle the shipment's **full** escrow balance to `destination` and move the
/// shipment to `next_status`. The canonical escrow-settlement entry point:
/// `settle_escrow_amount` (funds) + `apply_settlement_status` (lifecycle).
pub(crate) fn settle_escrow(
    env: &Env,
    shipment: &mut Shipment,
    destination: &Address,
    operation: SettlementOperation,
    next_status: ShipmentStatus,
) -> Result<(), NavinError> {
    let escrow_amount = shipment.escrow_amount;
    settle_escrow_amount(
        env,
        shipment,
        destination,
        operation,
        escrow_amount,
        &next_status,
    )?;
    apply_settlement_status(env, shipment, next_status)
}

/// Compute `value * multiplier / divisor` with checked arithmetic.
///
/// Returns `NavinError::ArithmeticError` exactly when
/// `value.checked_mul(multiplier)` followed by `checked_div(divisor)` would
/// return `None`, which covers:
/// - a zero `divisor`;
/// - a product that overflows `i128`;
/// - a product of `i128::MIN` divided by `-1`, whose true quotient
///   (`i128::MAX + 1`) is not representable. A plain `/` would panic here,
///   so this case is rejected as an arithmetic error instead.
///
/// The quotient truncates toward zero.
pub(crate) fn checked_mul_div_i128(
    value: i128,
    multiplier: i128,
    divisor: i128,
) -> Result<i128, NavinError> {
    if divisor == 0 {
        return Err(NavinError::ArithmeticError);
    }
    let product = value
        .checked_mul(multiplier)
        .ok_or(NavinError::ArithmeticError)?;
    product
        .checked_div(divisor)
        .ok_or(NavinError::ArithmeticError)
}

/// Fuzzing-only entry points into the escrow checked-arithmetic helpers.
///
/// These re-export the crate-private checked-math functions so the
/// `fuzz/` cargo-fuzz crate can drive them directly. Only compiled when
/// `cargo fuzz` sets `--cfg fuzzing`; never part of a normal build.
#[cfg(fuzzing)]
pub mod fuzz_api {
    use super::{checked_add_i128, checked_mul_div_i128, checked_sub_escrow, checked_sub_i128};
    use crate::errors::NavinError;

    pub fn add_i128(a: i128, b: i128) -> Result<i128, NavinError> {
        checked_add_i128(a, b)
    }

    pub fn sub_i128(a: i128, b: i128) -> Result<i128, NavinError> {
        checked_sub_i128(a, b)
    }

    pub fn sub_escrow(a: i128, b: i128) -> Result<i128, NavinError> {
        checked_sub_escrow(a, b)
    }

    pub fn mul_div_i128(value: i128, multiplier: i128, divisor: i128) -> Result<i128, NavinError> {
        checked_mul_div_i128(value, multiplier, divisor)
    }
}

fn with_reentrancy_lock<T, F>(env: &Env, operation: F) -> Result<T, NavinError>
where
    F: FnOnce() -> Result<T, NavinError>,
{
    if storage::is_reentrancy_locked(env) {
        return Err(NavinError::ReentrancyDetected);
    }

    storage::set_reentrancy_lock(env, true);
    let result = operation();
    storage::set_reentrancy_lock(env, false);
    result
}

fn effective_batch_query_limit(env: &Env) -> u32 {
    let _ = env;
    MAX_BATCH_QUERY_SIZE
}

pub(crate) fn finalize_if_settled(_env: &Env, shipment: &mut Shipment) {
    if shipment.status.is_terminal() && shipment.escrow_amount == 0 {
        shipment.finalized = true;
    }
}

/// Create a new settlement record and mark it as active for the shipment.
fn create_settlement(
    env: &Env,
    shipment_id: u64,
    operation: SettlementOperation,
    amount: i128,
    from: &Address,
    to: &Address,
) -> Result<u64, NavinError> {
    let settlement_id = storage::increment_settlement_counter(env)?;
    let settlement = SettlementRecord {
        settlement_id,
        shipment_id,
        operation,
        state: SettlementState::Pending,
        amount,
        from: from.clone(),
        to: to.clone(),
        initiated_at: env.ledger().timestamp(),
        completed_at: None,
        error_code: None,
    };
    storage::set_settlement(env, &settlement);
    storage::set_active_settlement(env, shipment_id, settlement_id);
    Ok(settlement_id)
}

/// Mark a settlement as completed.
///
/// # Settlement proof rules
/// * A settlement-proof NFT (when one is configured) is minted at most once
///   per shipment, for the *final* settlement: the Release or Refund that
///   leaves no escrow in the shipment (`final_settlement == true`).
/// * Partial settlements never mint: a partial milestone release or the first
///   leg of a split dispute payout would otherwise use up the single
///   per-shipment proof before the shipment is actually settled.
/// * Minting is best-effort. If the NFT contract is paused, upgraded or
///   broken, `proof_mint_failed` is emitted and the settlement still completes,
///   so escrow movement never depends on the NFT contract. There is no retry:
///   a failed final proof is not re-minted by a later settlement.
fn complete_settlement(
    env: &Env,
    settlement_id: u64,
    shipment_id: u64,
    final_settlement: bool,
) -> Result<(), NavinError> {
    let mut settlement =
        storage::get_settlement(env, settlement_id).ok_or(NavinError::ShipmentNotFound)?; // Reusing error for simplicity
    if final_settlement
        && matches!(
            &settlement.operation,
            SettlementOperation::Release | SettlementOperation::Refund
        )
    {
        mint_settlement_proof(env, &settlement);
    }
    settlement.state = SettlementState::Completed;
    settlement.completed_at = Some(env.ledger().timestamp());
    storage::set_settlement(env, &settlement);
    storage::clear_active_settlement(env, shipment_id);
    Ok(())
}

/// Best-effort mint of the settlement-proof NFT; never fails the settlement.
/// See [`complete_settlement`] for when this is called.
fn mint_settlement_proof(env: &Env, settlement: &SettlementRecord) {
    let config = config::get_config(env);
    // #1225 — `auto_mint_nft` is the master switch: when it is disabled the
    // mint is a no-op even if a settlement NFT contract is configured.
    if !config.auto_mint_nft {
        return;
    }
    let Some(nft_contract) = config.settlement_nft_contract_id else {
        return;
    };

    let proof_key = SettlementProofKey::Minted(settlement.shipment_id);
    if env.storage().persistent().has(&proof_key) {
        return;
    }

    let mut args: Vec<soroban_sdk::Val> = Vec::new(env);
    args.push_back(settlement.to.clone().into_val(env));
    args.push_back(settlement.shipment_id.into_val(env));
    authorize_nft_invocation(env, &nft_contract, Symbol::new(env, "mint"), &args);

    match env.try_invoke_contract::<u64, soroban_sdk::Error>(
        &nft_contract,
        &Symbol::new(env, "mint"),
        args,
    ) {
        Ok(Ok(token_id)) if token_id == settlement.shipment_id => {}
        _ => {
            events::emit_proof_mint_failed(
                env,
                settlement.shipment_id,
                settlement.settlement_id,
                &settlement.to,
            );
            return;
        }
    }

    env.storage().persistent().set(&proof_key, &true);
    env.storage().persistent().extend_ttl(
        &proof_key,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
}

fn authorize_nft_invocation(
    env: &Env,
    nft_contract: &Address,
    function: Symbol,
    args: &Vec<soroban_sdk::Val>,
) {
    let mut auth_entries = Vec::new(env);
    auth_entries.push_back(InvokerContractAuthEntry::Contract(SubContractInvocation {
        context: ContractContext {
            contract: nft_contract.clone(),
            fn_name: function,
            args: args.clone(),
        },
        sub_invocations: Vec::new(env),
    }));
    env.authorize_as_current_contract(auth_entries);
}

/// Mark a settlement as failed with an error code.
fn fail_settlement(
    env: &Env,
    settlement_id: u64,
    shipment_id: u64,
    error_code: u32,
) -> Result<(), NavinError> {
    let mut settlement =
        storage::get_settlement(env, settlement_id).ok_or(NavinError::SettlementNotFound)?;
    settlement.state = SettlementState::Failed;
    settlement.completed_at = Some(env.ledger().timestamp());
    settlement.error_code = Some(error_code);
    storage::set_settlement(env, &settlement);
    storage::clear_active_settlement(env, shipment_id);
    Ok(())
}

fn require_not_finalized(shipment: &Shipment) -> Result<(), NavinError> {
    if shipment.finalized {
        return Err(NavinError::ShipmentFinalized);
    }
    Ok(())
}

/// Centralized state machine guardrail for all shipment lifecycle transitions.
pub(crate) fn validate_shipment_transition(
    from: &ShipmentStatus,
    to: &ShipmentStatus,
) -> Result<(), NavinError> {
    if !from.is_valid_transition(to) {
        return Err(NavinError::InvalidStatus);
    }
    Ok(())
}

/// Build a 32-byte action hash from arbitrary bytes and check/set the idempotency window.
/// Returns `DuplicateAction` if the hash is already present in temporary storage.
fn check_idempotency(env: &Env, payload: soroban_sdk::Bytes) -> Result<(), NavinError> {
    let action_hash: BytesN<32> = env.crypto().sha256(&payload).into();
    if storage::has_idempotency_window(env, &action_hash) {
        return Err(NavinError::DuplicateAction);
    }
    let window = config::get_config(env).idempotency_window_seconds;
    storage::set_idempotency_window(env, &action_hash, window);
    Ok(())
}

#[derive(Copy, Clone)]
enum TokenOperation {
    Transfer,
    #[cfg(test)]
    Mint,
}

impl TokenOperation {
    fn symbol(self) -> Symbol {
        match self {
            TokenOperation::Transfer => symbol_short!("transfer"),
            #[cfg(test)]
            TokenOperation::Mint => symbol_short!("mint"),
        }
    }

    fn error(self) -> NavinError {
        match self {
            TokenOperation::Transfer => NavinError::TokenTransferFailed,
            #[cfg(test)]
            TokenOperation::Mint => NavinError::TokenMintFailed,
        }
    }
}

/// Validates that the token contract reports the expected number of decimal places (7).
///
/// The Navin contract assumes all amounts are expressed in the Stellar standard
/// unit where 1 token = 10_000_000 stroops (7 decimal places). Tokens returning
/// a different value from `decimals()` would cause mismatched amount calculations
/// in escrow operations, so they are rejected early.
///
/// # Errors
/// Returns `NavinError::InvalidTokenDecimals` if the token returns ≠ 7 decimals,
/// or if the call to the token contract fails (treated as an incompatible token).
fn validate_token_decimals(env: &Env, token_contract: &Address) -> Result<(), NavinError> {
    let args: Vec<soroban_sdk::Val> = Vec::new(env);
    let result = env.try_invoke_contract::<u32, soroban_sdk::Error>(
        token_contract,
        &Symbol::new(env, "decimals"),
        args,
    );
    match result {
        Ok(Ok(decimals)) if decimals == crate::types::EXPECTED_TOKEN_DECIMALS => Ok(()),
        _ => Err(NavinError::InvalidTokenDecimals),
    }
}

fn invoke_token_operation(
    env: &Env,
    token_contract: &Address,
    operation: TokenOperation,
    args: Vec<soroban_sdk::Val>,
) -> Result<(), NavinError> {
    match env.try_invoke_contract::<(), soroban_sdk::Error>(
        token_contract,
        &operation.symbol(),
        args,
    ) {
        Ok(Ok(())) => Ok(()),
        _ => Err(operation.error()),
    }
}

pub(crate) fn invoke_token_transfer(
    env: &Env,
    token_contract: &Address,
    from: &Address,
    to: &Address,
    amount: i128,
) -> Result<(), NavinError> {
    // Use the admin-configured thresholds, falling back to the built-in
    // default when none has been set.
    let cb_config = circuit_breaker::get_config(env);
    circuit_breaker::check_transfer_allowed(env, &cb_config)?;

    let mut args: soroban_sdk::Vec<soroban_sdk::Val> = Vec::new(env);
    args.push_back(from.clone().into_val(env));
    args.push_back(to.clone().into_val(env));
    args.push_back(amount.into_val(env));

    match invoke_token_operation(env, token_contract, TokenOperation::Transfer, args) {
        Ok(()) => {
            circuit_breaker::record_transfer_success(env);
            Ok(())
        }
        Err(e) => {
            circuit_breaker::record_transfer_failure(env, &cb_config);
            Err(e)
        }
    }
}

#[cfg(test)]
fn invoke_token_mint(
    env: &Env,
    token_contract: &Address,
    admin: &Address,
    to: &Address,
    amount: i128,
) -> Result<(), NavinError> {
    let mut args: soroban_sdk::Vec<soroban_sdk::Val> = Vec::new(env);
    args.push_back(admin.clone().into_val(env));
    args.push_back(to.clone().into_val(env));
    args.push_back(amount.into_val(env));
    invoke_token_operation(env, token_contract, TokenOperation::Mint, args)
}

pub(crate) fn require_initialized(env: &Env) -> Result<(), NavinError> {
    if !storage::is_initialized(env) {
        return Err(NavinError::NotInitialized);
    }
    // Instance storage contains the admin, configuration, pause state, and
    // other contract-wide records. Refresh its TTL on every normal entry
    // path so active contracts do not expire after the one-time initialize()
    // extension.
    let config = config::get_config(env);
    env.storage()
        .instance()
        .extend_ttl(config.shipment_ttl_threshold, config.shipment_ttl_extension);
    Ok(())
}

pub(crate) fn require_not_paused(env: &Env) -> Result<(), NavinError> {
    if storage::is_paused(env) {
        return Err(NavinError::ContractPaused);
    }
    Ok(())
}

fn require_admin_or_guardian(env: &Env, address: &Address) -> Result<(), NavinError> {
    require_initialized(env)?;
    if storage::get_admin(env) == *address {
        return Ok(());
    }
    if storage::has_role(env, address, &Role::Guardian)
        && !storage::is_role_suspended(env, address, &Role::Guardian)
    {
        return Ok(());
    }
    Err(NavinError::Unauthorized)
}

fn require_admin_or_operator(env: &Env, address: &Address) -> Result<(), NavinError> {
    require_initialized(env)?;
    if storage::get_admin(env) == *address {
        return Ok(());
    }
    if storage::has_role(env, address, &Role::Operator)
        && !storage::is_role_suspended(env, address, &Role::Operator)
    {
        return Ok(());
    }
    Err(NavinError::Unauthorized)
}

fn require_role(env: &Env, address: &Address, role: Role) -> Result<(), NavinError> {
    require_initialized(env)?;

    match role {
        Role::Company => {
            if storage::has_company_role(env, address) {
                // Check if role is suspended via generic role suspension
                if storage::is_role_suspended(env, address, &Role::Company) {
                    return Err(NavinError::Unauthorized);
                }
                // Check if company specifically is suspended
                if storage::is_company_suspended(env, address) {
                    return Err(NavinError::CompanySuspended);
                }
                Ok(())
            } else {
                Err(NavinError::Unauthorized)
            }
        }
        Role::Carrier => {
            if storage::has_carrier_role(env, address) {
                // Carrier suspension (via `suspend_carrier` or `suspend_role`)
                // always surfaces as `CarrierSuspended`.
                if storage::is_carrier_suspended(env, address) {
                    return Err(NavinError::CarrierSuspended);
                }
                Ok(())
            } else {
                Err(NavinError::Unauthorized)
            }
        }
        Role::Guardian => {
            if storage::has_role(env, address, &Role::Guardian) {
                if storage::is_role_suspended(env, address, &Role::Guardian) {
                    return Err(NavinError::Unauthorized);
                }
                Ok(())
            } else {
                Err(NavinError::Unauthorized)
            }
        }
        Role::Operator => {
            if storage::has_role(env, address, &Role::Operator) {
                if storage::is_role_suspended(env, address, &Role::Operator) {
                    return Err(NavinError::Unauthorized);
                }
                Ok(())
            } else {
                Err(NavinError::Unauthorized)
            }
        }
        Role::Unassigned => Err(NavinError::Unauthorized),
    }
}

fn require_active_company(env: &Env, company: &Address) -> Result<(), NavinError> {
    if storage::is_company_suspended(env, company) {
        return Err(NavinError::CompanySuspended);
    }
    // Also check generic role suspension for completeness
    if storage::is_role_suspended(env, company, &Role::Company) {
        return Err(NavinError::Unauthorized);
    }
    Ok(())
}

fn require_active_carrier(env: &Env, carrier: &Address) -> Result<(), NavinError> {
    if storage::is_carrier_suspended(env, carrier) {
        return Err(NavinError::CarrierSuspended);
    }
    Ok(())
}

/// Require that `caller` is the contract admin. Centralizes the repeated
/// `if storage::get_admin(&env) != admin { return Err(Unauthorized) }` pattern.
fn require_admin(env: &Env, caller: &Address) -> Result<(), NavinError> {
    if storage::get_admin(env) != *caller {
        return Err(NavinError::Unauthorized);
    }
    Ok(())
}

const MAX_DEPENDENCY_GRAPH_VISITS: u32 = 64;

fn would_create_cycle(env: &Env, dependent_id: u64, proposed_prereq_id: u64) -> bool {
    let mut visited = soroban_sdk::Vec::new(env);
    let mut stack = soroban_sdk::Vec::new(env);
    stack.push_back(proposed_prereq_id);

    while let Some(current) = stack.pop_back() {
        if current == dependent_id {
            return true;
        }

        let mut already_visited = false;
        for i in 0..visited.len() {
            if visited.get(i).unwrap() == current {
                already_visited = true;
                break;
            }
        }
        if already_visited {
            continue;
        }

        if visited.len() >= MAX_DEPENDENCY_GRAPH_VISITS {
            // Bound traversal; treat as cycle to avoid unbounded work.
            return true;
        }
        visited.push_back(current);

        let prereqs = storage::get_shipment_prerequisites(env, current);
        for i in 0..prereqs.len() {
            stack.push_back(prereqs.get(i).unwrap());
        }
    }

    false
}

/// XDR size of the longest Soroban `Symbol`: 4-byte type tag, 4-byte length
/// and up to 32 bytes of content.
const SYMBOL_XDR_MAX_LEN: usize = 8 + 32;

#[contract]
pub struct NavinShipment;

#[contractimpl]
impl NavinShipment {
    /// Return the structured metadata for a contract error code.
    ///
    /// This is useful for wallets, indexers, and off-chain tooling that need to
    /// classify an error without vendoring the crate source.
    pub fn get_error_info(env: Env, code: u32) -> crate::error_map::ContractErrorInfo {
        let _ = env;
        crate::error_map::get_error_info(code)
    }

    /// Set metadata key-value pair for a shipment. Only Company (sender) or Admin can set.
    /// Max 5 metadata entries allowed.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - The address attempting to set the metadata.
    /// * `shipment_id` - ID of the shipment.
    /// * `key` - The metadata key (max 32 chars).
    /// * `value` - The metadata value (max 32 chars).
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully set.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If the shipment doesn't exist.
    /// * `NavinError::Unauthorized` - If the caller is not the sender or admin.
    /// * `NavinError::MetadataLimitExceeded` - If adding would exceed the 5 key limit.
    ///
    /// # Examples
    /// ```rust
    /// // contract.set_shipment_metadata(&env, &caller, 1, &Symbol::new(&env, "weight"), &Symbol::new(&env, "kg_100"));
    /// ```
    pub fn set_shipment_metadata(
        env: Env,
        caller: Address,
        shipment_id: u64,
        key: Symbol,
        value: Symbol,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        // Validate metadata symbols for bounded usage before storage
        validation::validate_metadata_symbols(&env, &key, &value)?;

        let admin = storage::get_admin(&env);
        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;
        require_not_finalized(&shipment)?;
        // Only sender or admin can set
        if caller != shipment.sender && caller != admin {
            return Err(NavinError::Unauthorized);
        }
        // If caller is the company (sender), check for suspension
        if caller == shipment.sender {
            require_active_company(&env, &caller)?;
        }

        let mut metadata = storage::get_shipment_metadata(&env, shipment_id);
        if !metadata.contains_key(key.clone()) {
            let config = config::get_config(&env);
            if metadata.len() >= config.max_metadata_entries {
                return Err(NavinError::MetadataLimitExceeded);
            }
        }
        metadata.set(key.clone(), value.clone());
        storage::set_shipment_metadata(&env, shipment_id, &metadata);

        // Extend the shipment's TTL when metadata changes.
        extend_shipment_ttl(&env, shipment_id);

        // Emit event that metadata was updated.
        events::emit_metadata_updated(&env, shipment_id, &caller, &key, &value);

        shipment.updated_at = env.ledger().timestamp();
        shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);
        persist_shipment(&env, &shipment)?;
        Ok(())
    }

    /// Get all metadata entries stored for a shipment.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If the shipment doesn't exist.
    pub fn get_shipment_metadata(
        env: Env,
        shipment_id: u64,
    ) -> Result<Map<Symbol, Symbol>, NavinError> {
        require_initialized(&env)?;
        if storage::get_shipment_including_archived(&env, shipment_id).is_none() {
            return Err(NavinError::ShipmentNotFound);
        }
        Ok(storage::get_shipment_metadata(&env, shipment_id))
    }

    /// Get the current integration nonce for a shipment.
    ///
    /// Rule: each critical state-changing entrypoint (status transition,
    /// escrow deposit/release/refund, milestone payout, carrier handoff, or
    /// metadata update) increments `integration_nonce` by exactly 1 per call,
    /// regardless of whether escrow funds also move during that call.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - The current nonce.
    pub fn get_integration_nonce(env: Env, shipment_id: u64) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        let shipment = get_shipment_for_read(&env, shipment_id)?;
        Ok(shipment.integration_nonce)
    }

    /// Initialize the contract with an admin address and token contract address.
    /// Can only be called once. Sets the admin and shipment counter to 0.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - The address designated as the administrator.
    /// * `token_contract` - The address of the token contract used for escrow.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if initialized.
    ///
    /// # Errors
    /// * `NavinError::AlreadyInitialized` - If called when already initialized.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// let admin = Address::generate(&env);
    /// let token_contract = Address::generate(&env); // replace with deployed token address
    ///
    /// client.initialize(&admin, &token_contract);
    /// ```
    pub fn initialize(env: Env, admin: Address, token_contract: Address) -> Result<(), NavinError> {
        // Issue #748 — deploy and initialize are separate transactions, so
        // without this anyone can watch for an uninitialized contract and call
        // `initialize` with themselves as admin. `AlreadyInitialized` then
        // locks the real deployer out permanently, with no recovery path.
        //
        // Requiring auth from `admin` makes the caller prove control of the
        // address they are installing, which matches every other
        // admin-granting entry point (`transfer_admin`, `add_guardian`, ...).
        admin.require_auth();

        if storage::is_initialized(&env) {
            return Err(NavinError::AlreadyInitialized);
        }

        // Reject obviously invalid token addresses: the token contract must not be
        // the admin account or the shipment contract itself.
        if token_contract == admin || token_contract == env.current_contract_address() {
            return Err(NavinError::InvalidTokenAddress);
        }

        // Fail fast if the configured token is incompatible before the contract is
        // initialized for use. Mixed-token shipments still keep the existing
        // deposit-time validation for tokens introduced after setup.
        validate_token_decimals(&env, &token_contract)?;

        storage::set_admin(&env, &admin);
        storage::set_token_contract(&env, &token_contract);
        storage::set_shipment_counter(&env, 0);
        storage::set_version(&env, 1);
        storage::set_company_role(&env, &admin);

        // Initialize with default configuration
        let default_config = ContractConfig::default();
        config::set_config(&env, &default_config).map_err(|_| NavinError::InvalidConfig)?;

        events::emit_contract_initialized(&env, &admin, &token_contract);

        // Extend contract instance TTL to prevent premature archival
        let config = config::get_config(&env);
        env.storage()
            .instance()
            .extend_ttl(config.shipment_ttl_threshold, config.shipment_ttl_extension);

        Ok(())
    }

    /// Set the configurable limit on the number of active shipments a company can have.
    /// Only the admin can call this.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin address.
    /// * `limit` - The new active shipment limit.
    pub fn set_shipment_limit(env: Env, admin: Address, limit: u32) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        storage::set_shipment_limit(&env, limit)?;

        events::emit_shipment_limit_updated(&env, &admin, limit);

        Ok(())
    }

    /// Get the current shipment limit.
    pub fn get_shipment_limit(env: Env) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_shipment_limit(&env))
    }

    /// Set a company-specific active shipment limit override.
    pub fn set_company_shipment_limit(
        env: Env,
        admin: Address,
        company: Address,
        limit: u32,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        storage::set_company_shipment_limit(&env, &company, limit);
        events::emit_company_limit_updated(&env, &admin, &company, limit);
        Ok(())
    }

    /// Remove a company-specific shipment limit override.
    pub fn remove_company_shipment_limit(
        env: Env,
        admin: Address,
        company: Address,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();
        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }
        storage::remove_company_shipment_limit(&env, &company);
        events::emit_company_limit_removed(&env, &admin, &company);
        Ok(())
    }

    /// Get the explicit override, or `None` when the global limit applies.
    pub fn get_company_limit_override(
        env: Env,
        company: Address,
    ) -> Result<Option<u32>, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_company_shipment_limit(&env, &company))
    }

    /// Get effective shipment limit for a company (override or global fallback).
    pub fn get_effective_shipment_limit(env: Env, company: Address) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_effective_shipment_limit(&env, &company))
    }

    /// Get the current active shipment count for a company.
    pub fn get_active_shipment_count(env: Env, company: Address) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_active_shipment_count(&env, &company))
    }

    /// Get the contract admin address.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<Address, NavinError>` - The current admin address.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let admin = contract.get_admin(&env);
    /// ```
    pub fn get_admin(env: Env) -> Result<Address, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_admin(&env))
    }

    /// Get the contract version number.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - The version number of the contract.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let version = contract.get_version(&env);
    /// ```
    pub fn get_version(env: Env) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_version(&env))
    }

    /// Get the current hash algorithm version used for data verification.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - The hash algorithm version constant.
    pub fn get_hash_algo_version(env: Env) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        Ok(DEFAULT_HASH_ALGO)
    }

    /// Get the token decimals policy expected by escrow math normalization.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - Expected token decimals (7).
    pub fn get_expected_token_decimals(env: Env) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        Ok(crate::types::EXPECTED_TOKEN_DECIMALS)
    }

    /// Get on-chain metadata for this contract.
    /// Returns version, admin, shipment count, and initialization status.
    /// Read-only — no authentication required.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<ContractMetadata, NavinError>` - Snapshot of contract metadata.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let metadata = contract.get_contract_metadata(&env);
    /// ```
    pub fn get_contract_metadata(env: Env) -> Result<ContractMetadata, NavinError> {
        require_initialized(&env)?;
        Ok(ContractMetadata {
            version: storage::get_version(&env),
            admin: storage::get_admin(&env),
            shipment_count: storage::get_shipment_counter(&env),
            initialized: true,
            hash_algo_version: DEFAULT_HASH_ALGO,
        })
    }

    /// Get the current shipment counter.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<u64, NavinError>` - The total number of shipments created.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let count = contract.get_shipment_counter(&env);
    /// ```
    pub fn get_shipment_counter(env: Env) -> Result<u64, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_shipment_counter(&env))
    }

    /// Get aggregated analytics for the contract.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<Analytics, NavinError>` - Aggregated analytics data.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_analytics(env: Env) -> Result<Analytics, NavinError> {
        require_initialized(&env)?;

        Ok(Analytics {
            total_shipments: storage::get_shipment_counter(&env),
            total_escrow_volume: storage::get_total_escrow_volume(&env),
            total_disputes: storage::get_total_disputes(&env),
            created_count: storage::get_status_count(&env, &ShipmentStatus::Created),
            in_transit_count: storage::get_status_count(&env, &ShipmentStatus::InTransit),
            at_checkpoint_count: storage::get_status_count(&env, &ShipmentStatus::AtCheckpoint),
            partially_delivered_count: storage::get_status_count(
                &env,
                &ShipmentStatus::PartiallyDelivered,
            ),
            delivered_count: storage::get_status_count(&env, &ShipmentStatus::Delivered),
            disputed_count: storage::get_status_count(&env, &ShipmentStatus::Disputed),
            cancelled_count: storage::get_status_count(&env, &ShipmentStatus::Cancelled),
            partially_refunded_count: storage::get_status_count(
                &env,
                &ShipmentStatus::PartiallyRefunded,
            ),
        })
    }

    /// Retrieve a compact summary of shipment counts aggregated by status.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<ShipmentStatusSummary, NavinError>` - Summary of counts for all statuses.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_status_summary(env: Env) -> Result<ShipmentStatusSummary, NavinError> {
        require_initialized(&env)?;
        extend_instance_ttl(&env);
        Ok(ShipmentStatusSummary {
            created: storage::get_status_count(&env, &ShipmentStatus::Created),
            in_transit: storage::get_status_count(&env, &ShipmentStatus::InTransit),
            at_checkpoint: storage::get_status_count(&env, &ShipmentStatus::AtCheckpoint),
            partially_delivered: storage::get_status_count(
                &env,
                &ShipmentStatus::PartiallyDelivered,
            ),
            delivered: storage::get_status_count(&env, &ShipmentStatus::Delivered),
            disputed: storage::get_status_count(&env, &ShipmentStatus::Disputed),
            cancelled: storage::get_status_count(&env, &ShipmentStatus::Cancelled),
            partially_refunded: storage::get_status_count(&env, &ShipmentStatus::PartiallyRefunded),
        })
    }

    /// Retrieve the total number of non-terminal shipments currently tracked.
    ///
    /// Non-terminal shipments are those in one of the following states:
    /// 'Created', 'InTransit', 'AtCheckpoint', or 'PartiallyDelivered'.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<u64, NavinError>` - Total count of active (non-terminal) shipments.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_non_terminal_count(env: Env) -> Result<u64, NavinError> {
        require_initialized(&env)?;
        let count = storage::get_status_count(&env, &ShipmentStatus::Created)
            + storage::get_status_count(&env, &ShipmentStatus::InTransit)
            + storage::get_status_count(&env, &ShipmentStatus::AtCheckpoint)
            + storage::get_status_count(&env, &ShipmentStatus::PartiallyDelivered)
            + storage::get_status_count(&env, &ShipmentStatus::Disputed);
        Ok(count)
    }

    /// Get the deterministic SHA-256 checksum of critical config fields.
    ///
    /// This query exposes the config checksum to help indexers and operators
    /// detect unintended configuration drift. The checksum is computed from
    /// all config fields serialized in a fixed order and is automatically
    /// updated whenever the config changes.
    ///
    /// # Serialization Order
    /// Fields are serialized in declaration order:
    /// 1. shipment_ttl_threshold (u32)
    /// 2. shipment_ttl_extension (u32)
    /// 3. min_status_update_interval (u64)
    /// 4. batch_operation_limit (u32)
    /// 5. max_metadata_entries (u32)
    /// 6. default_shipment_limit (u32)
    /// 7. multisig_min_admins (u32)
    /// 8. multisig_max_admins (u32)
    /// 9. proposal_expiry_seconds (u64)
    /// 10. deadline_grace_seconds (u64)
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<BytesN<32>, NavinError>` - The SHA-256 checksum of the config.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let checksum = contract.get_config_checksum(&env)?;
    /// // Indexer can verify: checksum == sha256(serialized_config)
    /// ```
    pub fn get_config_checksum(env: Env) -> Result<BytesN<32>, NavinError> {
        require_initialized(&env)?;

        // Retrieve stored checksum, or compute it if not yet stored
        match config::get_config_checksum(&env) {
            Some(checksum) => Ok(checksum),
            None => {
                // Fallback: compute checksum from current config
                let current_config = config::get_config(&env);
                Ok(config::compute_config_checksum(&current_config, &env))
            }
        }
    }

    /// Compute the idempotency key for a shipment event.
    ///
    /// This helper enables off-chain indexers to recompute the same idempotency
    /// key that the contract emits in events. The key is used to deduplicate
    /// events during indexing and to protect against duplicate submissions of
    /// high-impact operations (e.g., dispute resolution).
    ///
    /// Canonical serialization order (matches `events::generate_idempotency_key`
    /// and the inlined computation below):
    /// which every emitter calls):
    /// 1. hash-domain tag for `event_type`, length-prefixed (see
    ///    `event_topics::hash_domain_for_symbol` / `hash_domain_for_event` for
    ///    the mapping off-chain indexers must mirror)
    /// 2. `shipment_id` as big-endian u64 (8 bytes)
    /// 3. `event_type`'s raw string bytes, length-prefixed (NOT its XDR
    ///    encoding, which carries an extra type-tag header)
    /// 4. `event_counter` as big-endian u32 (4 bytes)
    ///
    /// The domain tag binds each key to its event family, so an identical
    /// payload in two different families never yields the same key.
    ///
    /// The concatenated byte vector is hashed with SHA-256 to produce a
    /// 32-byte idempotency key.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The shipment identifier.
    /// * `event_type` - The event type symbol (e.g., "shipment_created").
    /// * `event_counter` - The per-shipment event counter value.
    ///
    /// # Returns
    /// * `BytesN<32>` - The idempotency key.
    ///
    /// # Examples
    /// ```rust
    /// let key = contract.compute_idempotency_key(&env, 1, Symbol::new(&env, "shipment_created"), 1);
    /// ```
    pub fn compute_idempotency_key(
        env: Env,
        shipment_id: u64,
        event_type: Symbol,
        event_counter: u32,
    ) -> Result<BytesN<32>, NavinError> {
        // Recover the topic's raw string bytes from its Symbol XDR encoding
        // (4-byte type tag + 4-byte length + content) so the preimage matches
        // the canonical idempotency key format byte-for-byte.
        let xdr = event_type.clone().to_xdr(&env);
        // Issue #1220 — a Soroban `Symbol` holds up to 32 characters, so its
        // XDR is an 8-byte header plus up to 32 bytes of content. The buffer
        // is sized for that maximum; the earlier 32-byte buffer only fit 24
        // characters and rejected six topics this contract emits.
        let mut raw = [0u8; SYMBOL_XDR_MAX_LEN];
        let src_len = (xdr.len() as usize).min(SYMBOL_XDR_MAX_LEN);
        for (i, byte) in xdr.iter().take(src_len).enumerate() {
            raw[i] = byte;
        }
        let char_count = u32::from_be_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;

        // Only malformed XDR can declare more content than was actually read.
        if src_len < 8 || 8 + char_count > src_len {
            return Err(NavinError::InvalidSymbolEncoding);
        }

        let topic_bytes = &raw[8..8 + char_count];
        let topic = core::str::from_utf8(topic_bytes).unwrap_or("");

        let domain = crate::event_topics::hash_domain_for_symbol(&env, &event_type);

        // Inline the idempotency key computation (previously in events::generate_idempotency_key).
        // Canonical serialization: length-prefixed domain || shipment_id || length-prefixed topic || event_counter
        let mut payload = soroban_sdk::Bytes::new(&env);

        let domain_bytes = domain.to_be_bytes();
        payload.append(&soroban_sdk::Bytes::from_array(
            &env,
            &(domain_bytes.len() as u32).to_be_bytes(),
        ));
        payload.append(&soroban_sdk::Bytes::from_slice(&env, &domain_bytes));

        payload.append(&soroban_sdk::Bytes::from_array(
            &env,
            &shipment_id.to_be_bytes(),
        ));

        payload.append(&soroban_sdk::Bytes::from_array(
            &env,
            &(topic.len() as u32).to_be_bytes(),
        ));
        payload.append(&soroban_sdk::Bytes::from_slice(&env, topic.as_bytes()));

        payload.append(&soroban_sdk::Bytes::from_array(
            &env,
            &event_counter.to_be_bytes(),
        ));

        Ok(env.crypto().sha256(&payload).into())
    }

    /// Add a carrier to a company's whitelist.
    /// Only the company can add carriers to their own whitelist.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `company` - The company's address acting as caller.
    /// * `carrier` - The carrier address to whitelist.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully registered.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // contract.add_carrier_to_whitelist(&env, &company, &carrier);
    /// ```
    pub fn add_carrier_to_whitelist(
        env: Env,
        company: Address,
        carrier: Address,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        company.require_auth();
        require_role(&env, &company, Role::Company)?;

        // Issue #539 — reject duplicate whitelist additions. Without this
        // check the storage write is silently idempotent and emits a
        // spurious `add_wl` event, making it impossible for off-chain
        // monitors to distinguish a re-add from a first-time add.
        if storage::is_carrier_whitelisted(&env, &company, &carrier) {
            return Err(NavinError::CarrierAlreadyWhitelisted);
        }

        storage::add_carrier_to_whitelist(&env, &company, &carrier);

        events::emit_whitelist_added(&env, &company, &carrier);

        audit::log_carrier_whitelisted(&env, &company, &company, &carrier)?;

        Ok(())
    }

    /// Remove a carrier from a company's whitelist.
    /// Only the company can remove carriers from their own whitelist.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `company` - The company address removing the carrier.
    /// * `carrier` - The carrier address to be removed.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully removed.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // contract.remove_carrier_from_whitelist(&env, &company, &carrier);
    /// ```
    pub fn remove_carrier_from_whitelist(
        env: Env,
        company: Address,
        carrier: Address,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        company.require_auth();
        require_role(&env, &company, Role::Company)?;

        // Check if carrier is actually whitelisted before removing (symmetry with add_carrier_to_whitelist)
        if !storage::is_carrier_whitelisted(&env, &company, &carrier) {
            return Err(NavinError::CarrierNotWhitelisted);
        }

        storage::remove_carrier_from_whitelist(&env, &company, &carrier);

        events::emit_whitelist_removed(&env, &company, &carrier);

        audit::log_carrier_unwhitelisted(&env, &company, &company, &carrier)?;

        Ok(())
    }

    /// Check if a carrier is whitelisted for a company.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `company` - The company address.
    /// * `carrier` - The carrier address in question.
    ///
    /// # Returns
    /// * `Result<bool, NavinError>` - True if the carrier is whitelisted.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let is_whitelisted = contract.is_carrier_whitelisted(&env, &company, &carrier);
    /// ```
    pub fn is_carrier_whitelisted(
        env: Env,
        company: Address,
        carrier: Address,
    ) -> Result<bool, NavinError> {
        require_initialized(&env)?;

        Ok(storage::is_carrier_whitelisted(&env, &company, &carrier))
    }

    /// Returns the role assigned to a given address.
    /// Returns Role::Unassigned if no role is assigned.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `address` - The address to check.
    ///
    /// # Returns
    /// * `Result<Role, NavinError>` - The role assigned to the address.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let role = contract.get_role(&env, &address);
    /// ```
    pub fn get_role(env: Env, address: Address) -> Result<Role, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_role(&env, &address).unwrap_or(Role::Unassigned))
    }

    /// Get all roles an address holds and their suspension state.
    ///
    /// Returns a vector of `RoleStatus` entries, one for each role the address
    /// holds. The order of the vector follows the order `Company`, `Carrier`,
    /// `Guardian`, `Operator`. An address with no roles returns an empty vector.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let roles = contract.get_roles(&env, &address);
    /// ```
    pub fn get_roles(env: Env, address: Address) -> Result<Vec<RoleStatus>, NavinError> {
        require_initialized(&env)?;
        let mut roles = Vec::new(&env);
        let roles_order = [Role::Company, Role::Carrier, Role::Guardian, Role::Operator];
        for role in roles_order.iter() {
            if storage::has_role(&env, &address, role) {
                let mut suspended = storage::is_role_suspended(&env, &address, role);
                if *role == Role::Company {
                    // Company suspension is separate from role suspension
                    let company_suspended = storage::is_company_suspended(&env, &address);
                    suspended = suspended || company_suspended;
                }
                roles.push_back(RoleStatus {
                    role: role.clone(),
                    suspended,
                });
            }
        }
        Ok(roles)
    }

    /// Allow admin to grant Company role.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the role grant.
    /// * `company` - The address receiving the company role.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful role assignment.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If called by a non-admin.
    ///
    /// # Examples
    /// ```rust
    /// // contract.add_company(&env, &admin, &new_company_addr);
    /// ```
    pub fn add_company(env: Env, admin: Address, company: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        require_admin_or_operator(&env, &admin)?;

        if storage::has_role(&env, &company, &Role::Company) {
            return Err(NavinError::RoleAlreadyAssigned);
        }

        storage::set_company_role(&env, &company);

        // Emit role history event
        events::emit_role_changed(
            &env,
            &RoleChangeAction::Assigned,
            &admin,
            &company,
            &Role::Company,
        );

        audit::log_role_assigned(&env, &admin, &company, &Role::Company)?;

        Ok(())
    }

    /// Allow admin to grant Carrier role.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the role grant.
    /// * `carrier` - The address receiving the carrier role.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful role assignment.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If called by a non-admin.
    ///
    /// # Examples
    /// ```rust
    /// // contract.add_carrier(&env, &admin, &new_carrier_addr);
    /// ```
    pub fn add_carrier(env: Env, admin: Address, carrier: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        require_admin_or_operator(&env, &admin)?;

        if storage::has_role(&env, &carrier, &Role::Carrier) {
            return Err(NavinError::RoleAlreadyAssigned);
        }

        storage::set_carrier_role(&env, &carrier);

        // Emit role history event
        events::emit_role_changed(
            &env,
            &RoleChangeAction::Assigned,
            &admin,
            &carrier,
            &Role::Carrier,
        );

        audit::log_role_assigned(&env, &admin, &carrier, &Role::Carrier)?;

        Ok(())
    }

    /// Allow admin to grant Guardian role.
    ///
    /// Use [`Self::remove_guardian`] to revoke the guardian role through the
    /// matching ergonomic endpoint.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the role grant.
    /// * `guardian` - The address receiving the guardian role.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful role assignment.
    ///
    /// # Examples
    /// ```rust
    /// // contract.add_guardian(&env, &admin, &guardian_addr);
    /// // contract.remove_guardian(&env, &admin, &guardian_addr);
    /// ```
    pub fn add_guardian(env: Env, admin: Address, guardian: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        require_admin(&env, &admin)?;

        if storage::has_role(&env, &guardian, &Role::Guardian) {
            return Err(NavinError::RoleAlreadyAssigned);
        }

        storage::set_role(&env, &guardian, &Role::Guardian);

        events::emit_role_changed(
            &env,
            &RoleChangeAction::Assigned,
            &admin,
            &guardian,
            &Role::Guardian,
        );

        audit::log_role_assigned(&env, &admin, &guardian, &Role::Guardian)?;

        Ok(())
    }

    /// Allow admin to grant Operator role.
    ///
    /// Use [`Self::remove_operator`] to revoke the operator role through the
    /// matching ergonomic endpoint.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the role grant.
    /// * `operator` - The address receiving the operator role.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful role assignment.
    ///
    /// # Examples
    /// ```rust
    /// // contract.add_operator(&env, &admin, &operator_addr);
    /// // contract.remove_operator(&env, &admin, &operator_addr);
    /// ```
    pub fn add_operator(env: Env, admin: Address, operator: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        require_admin(&env, &admin)?;

        if storage::has_role(&env, &operator, &Role::Operator) {
            return Err(NavinError::RoleAlreadyAssigned);
        }

        storage::set_role(&env, &operator, &Role::Operator);

        events::emit_role_changed(
            &env,
            &RoleChangeAction::Assigned,
            &admin,
            &operator,
            &Role::Operator,
        );

        audit::log_role_assigned(&env, &admin, &operator, &Role::Operator)?;

        Ok(())
    }

    /// Revoke a Guardian role using the ergonomic counterpart to [`Self::add_guardian`].
    ///
    /// This is a thin wrapper over [`Self::revoke_role`], so authorization,
    /// self-revocation protection, events, and behavior are identical to calling
    /// `revoke_role` directly for the guardian address.
    pub fn remove_guardian(env: Env, _admin: Address, guardian: Address) -> Result<(), NavinError> {
        // Check that the guardian address holds the Guardian role before revoking.
        // Without this check `remove_guardian(admin, some_company)` would silently
        // revoke that address's Company role.
        if !storage::has_role(&env, &guardian, &Role::Guardian) {
            return Err(NavinError::RoleMismatch);
        }
        Self::revoke_role(env, admin, guardian)
    }

    /// Revoke an Operator role using the ergonomic counterpart to [`Self::add_operator`].
    ///
    /// This is a thin wrapper over [`Self::revoke_role`], so authorization,
    /// self-revocation protection, events, and behavior are identical to calling
    /// `revoke_role` directly for the operator address.
    pub fn remove_operator(env: Env, _admin: Address, operator: Address) -> Result<(), NavinError> {
        // Check that the operator address holds the Operator role before revoking.
        // Without this check `remove_operator(admin, some_company)` would silently
        // revoke that address's Company role.
        if !storage::has_role(&env, &operator, &Role::Operator) {
            return Err(NavinError::RoleMismatch);
        }
        Self::revoke_role(env, admin, operator)
    }

    /// Suspend a carrier from carrier-only operations.
    ///
    /// Only the admin or an operator can call this function.
    ///
    /// This is equivalent to `suspend_role` on the carrier's `Carrier` role:
    /// both share one suspension flag, and carrier-gated calls by a suspended
    /// carrier fail with `NavinError::CarrierSuspended`.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ContractPaused` - If contract is paused.
    /// * `NavinError::Unauthorized` - If called by non-admin/operator or target is not a carrier.
    pub fn suspend_carrier(env: Env, admin: Address, carrier: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        // Works while paused — suspending a carrier only restricts carrier-gated
        // actions, does not grant or restore any role/access, so blocking it
        // protects nothing when the key is compromised.
        admin.require_auth();

        require_admin_or_operator(&env, &admin)?;

        if !storage::has_carrier_role(&env, &carrier) {
            return Err(NavinError::Unauthorized);
        }

        storage::suspend_carrier(&env, &carrier, &admin);
        events::emit_carrier_suspended(&env, &admin, &carrier);
        audit::log_carrier_suspended(&env, &admin, &carrier)?;
        Ok(())
    }

    /// Reactivate a previously suspended carrier.
    ///
    /// Only the admin or an operator can call this function.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ContractPaused` - If contract is paused.
    /// * `NavinError::Unauthorized` - If called by non-admin/operator, target is not a carrier, or target is not suspended.
    pub fn reactivate_carrier(
        env: Env,
        admin: Address,
        carrier: Address,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        require_admin_or_operator(&env, &admin)?;

        if !storage::has_carrier_role(&env, &carrier) {
            return Err(NavinError::Unauthorized);
        }

        if !storage::is_carrier_suspended(&env, &carrier) {
            return Err(NavinError::Unauthorized);
        }

        // Reject operator from lifting an admin-imposed suspension.
        // Admins can always lift suspensions; operators can only lift suspensions
        // they themselves imposed.
        let is_admin = storage::get_admin(&env) == admin;
        let suspension_admin_imposed =
            storage::is_carrier_suspended_by_admin(&env, &carrier, &storage::get_admin(&env));
        if !is_admin && suspension_admin_imposed {
            return Err(NavinError::Unauthorized);
        }

        storage::reactivate_carrier(&env, &carrier);
        events::emit_carrier_reactivated(&env, &admin, &carrier);
        audit::log_carrier_reactivated(&env, &admin, &carrier)?;
        Ok(())
    }

    /// Return whether a carrier is currently suspended.
    pub fn is_carrier_suspended(env: Env, carrier: Address) -> Result<bool, NavinError> {
        require_initialized(&env)?;
        Ok(storage::is_carrier_suspended(&env, &carrier))
    }

    /// Return whether a company is currently suspended.
    ///
    /// Mirrors `is_carrier_suspended` for the company side of the same
    /// suspension model. A suspended company cannot create shipments or
    /// deposit escrow.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `company` - The company address to query.
    ///
    /// # Returns
    /// * `Ok(true)` if the company has an active suspension (via
    ///   `CompanySuspended` or `suspend_role` with `Role::Company`).
    /// * `Ok(false)` if the company is active (or has never been added).
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn is_company_suspended(env: Env, company: Address) -> Result<bool, NavinError> {
        require_initialized(&env)?;
        Ok(storage::is_company_suspended_v2(&env, &company))
    }

    /// Query the audit trail for every role/permission change recorded against
    /// a specific address, whether it was the actor (e.g. the admin) or the
    /// target (e.g. the address whose role changed).
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `target` - The address to fetch audit entries for.
    ///
    /// # Returns
    /// * `Result<Vec<audit::AuditLogEntry>, NavinError>` - All entries recorded
    ///   with `target` as the affected address, oldest first.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn query_audit_history_for_target(
        env: Env,
        target: Address,
    ) -> Result<Vec<audit::AuditLogEntry>, NavinError> {
        require_initialized(&env)?;
        let start_id = audit::get_audit_entry_id_limit(&env)
            .saturating_sub(audit::MAX_AUDIT_LOG_ENTRIES as u64);
        Ok(audit::query_audit_history_for_target(
            &env,
            &target,
            start_id,
            audit::MAX_AUDIT_LOG_ENTRIES as u64,
        ))
    }

    /// Query the audit trail for every role/permission change performed by a
    /// specific actor (e.g. an admin who assigned, revoked, or suspended roles).
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `actor` - The address that performed the audited actions.
    ///
    /// # Returns
    /// * `Result<Vec<audit::AuditLogEntry>, NavinError>` - All entries recorded
    ///   with `actor` as the performing address, oldest first.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn query_audit_history_by_actor(
        env: Env,
        actor: Address,
    ) -> Result<Vec<audit::AuditLogEntry>, NavinError> {
        require_initialized(&env)?;
        let start_id = audit::get_audit_entry_id_limit(&env)
            .saturating_sub(audit::MAX_AUDIT_LOG_ENTRIES as u64);
        Ok(audit::query_audit_history_by_actor(
            &env,
            &actor,
            start_id,
            audit::MAX_AUDIT_LOG_ENTRIES as u64,
        ))
    }

    /// Query the audit trail for role/permission changes within a timestamp
    /// window, inclusive of both bounds.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `start_time` - Start timestamp (inclusive).
    /// * `end_time` - End timestamp (inclusive).
    ///
    /// # Returns
    /// * `Result<Vec<audit::AuditLogEntry>, NavinError>` - All entries whose
    ///   timestamp falls within `[start_time, end_time]`.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn query_audit_history(
        env: Env,
        start_time: u64,
        end_time: u64,
    ) -> Result<Vec<audit::AuditLogEntry>, NavinError> {
        require_initialized(&env)?;
        let start_id = audit::get_audit_entry_id_limit(&env)
            .saturating_sub(audit::MAX_AUDIT_LOG_ENTRIES as u64);
        Ok(audit::query_audit_history(
            &env,
            start_time,
            end_time,
            start_id,
            audit::MAX_AUDIT_LOG_ENTRIES as u64,
        ))
    }

    /// Run the shipment invariant checks over a related group of shipments and
    /// verify the group shares one sender and one creation timestamp. Admin only.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Admin address; must authorise the call.
    /// * `ids` - Shipment IDs that make up the batch.
    ///
    /// # Returns
    /// * `Result<Vec<consistency::ConsistencyViolation>, NavinError>` - Empty
    ///   when every shipment and the group as a whole are consistent.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If `caller` is not the admin.
    pub fn check_batch_consistency(
        env: Env,
        caller: Address,
        ids: Vec<u64>,
    ) -> Result<Vec<consistency::ConsistencyViolation>, NavinError> {
        require_initialized(&env)?;
        caller.require_auth();
        require_admin(&env, &caller)?;

        // Deduplicate while preserving order, then enforce the batch cap.
        let mut seen: Vec<u64> = Vec::new(&env);
        let mut unique_ids: Vec<u64> = Vec::new(&env);
        for id in ids.iter() {
            let already = seen.iter().any(|x| x == id);
            if !already {
                seen.push_back(id);
                unique_ids.push_back(id);
            }
        }
        if unique_ids.len() > MAX_BATCH_QUERY_SIZE {
            return Err(NavinError::BatchTooLarge);
        }

        Ok(consistency::check_batch_consistency(&env, &unique_ids))
    }

    /// Attach evidence to an active shipment dispute.
    ///
    /// Follows the contract's hash-and-emit model: the evidence document is
    /// held off-chain and only its SHA-256 hash is recorded, giving each
    /// submission a tamper-evident on-chain timestamp without storing the
    /// payload. Each entry is stored as an `EvidenceRecord` holding the hash,
    /// the submitting party and the ledger timestamp, readable through
    /// `get_dispute_evidence_records`. Entries are append-only and capped per
    /// shipment by `ContractConfig::max_evidence_per_dispute`.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Shipment sender, receiver or carrier.
    /// * `shipment_id` - ID of the disputed shipment.
    /// * `evidence_hash` - SHA-256 hash of the off-chain evidence document.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - Zero-based index the evidence was stored at.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If `evidence_hash` is all zeros.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    /// * `NavinError::Unauthorized` - If caller is not involved in the shipment.
    /// * `NavinError::InvalidStatus` - If the shipment is not currently `Disputed`.
    /// * `NavinError::EvidenceLimitExceeded` - If the dispute already holds
    ///   `max_evidence_per_dispute` entries.
    ///
    /// # Examples
    /// ```rust
    /// // let index = client.add_dispute_evidence(&receiver, &shipment_id, &evidence_hash);
    /// ```
    pub fn add_dispute_evidence(
        env: Env,
        caller: Address,
        shipment_id: u64,
        evidence_hash: BytesN<32>,
    ) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        validation::validate_hash(&evidence_hash)?;

        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        if caller != shipment.sender && caller != shipment.receiver && caller != shipment.carrier {
            return Err(NavinError::Unauthorized);
        }

        // A suspended company must not be able to build a dispute record.
        if caller == shipment.sender {
            require_active_company(&env, &caller)?;
        }

        // A suspended carrier must not be able to build a dispute record either.
        if caller == shipment.carrier {
            require_active_carrier(&env, &caller)?;
        }

        // Evidence only makes sense while a dispute is actually open; once an
        // admin has resolved it the record is closed.
        if shipment.status != ShipmentStatus::Disputed {
            return Err(NavinError::InvalidStatus);
        }

        // Same bound style as milestones and breaches: an admin-configurable
        // per-shipment cap on the persistent entries one dispute may create.
        let config = config::get_config(&env);
        // Per-party limit: each party may submit up to per_party entries,
        // where per_party = (max_evidence_per_dispute / 3).max(1). The total
        // cap still binds, so the overall dispute never exceeds max_evidence_per_dispute.
        let per_party = (config.max_evidence_per_dispute / 3).max(1);
        if storage::get_evidence_count(&env, shipment_id) >= config.max_evidence_per_dispute {
            return Err(NavinError::EvidenceLimitExceeded);
        }
        if storage::get_evidence_count_by(&env, shipment_id, &caller) >= per_party {
            return Err(NavinError::EvidenceLimitExceeded);
        }
        // A duplicate submission of the same hash from the same party is rejected.
        if storage::has_submitted_evidence(&env, shipment_id, &caller, &evidence_hash) {
            return Err(NavinError::EvidenceLimitExceeded);
        }

        let index = storage::append_evidence(&env, shipment_id, &caller, &evidence_hash);

        events::emit_evidence_added(
            &env,
            shipment_id,
            &caller,
            index,
            &evidence_hash,
            env.ledger().timestamp(),
        );

        Ok(index)
    }

    /// Read one evidence hash attached to a shipment's dispute.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    /// * `index` - Zero-based index of the evidence entry.
    ///
    /// # Returns
    /// * `Result<BytesN<32>, NavinError>` - The stored SHA-256 hash.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::EvidenceNotFound` - If no evidence exists at `index`.
    pub fn get_dispute_evidence(
        env: Env,
        shipment_id: u64,
        index: u32,
    ) -> Result<BytesN<32>, NavinError> {
        require_initialized(&env)?;
        storage::get_evidence(&env, shipment_id, index).ok_or(NavinError::EvidenceNotFound)
    }

    /// Read a page of evidence records attached to a shipment's dispute, in
    /// submission order.
    ///
    /// Each record carries the evidence hash, the party that submitted it and
    /// the ledger timestamp of the submission. Entries stored before records
    /// were introduced have `submitter: None` and `timestamp: 0`.
    ///
    /// `limit` is capped at the contract's batch query limit
    /// (`MAX_BATCH_QUERY_SIZE`). Returns an empty list if the dispute has no
    /// evidence or if `offset` is at or past the end.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    /// * `offset` - Zero-based index of the first record to return.
    /// * `limit` - Maximum number of records to return (capped at the batch query limit).
    ///
    /// # Returns
    /// * `Result<Vec<EvidenceRecord>, NavinError>` - Evidence records in
    ///   submission (index) order.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let records = client.get_dispute_evidence_records(&shipment_id, &0, &10);
    /// ```
    pub fn get_dispute_evidence_records(
        env: Env,
        shipment_id: u64,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<EvidenceRecord>, NavinError> {
        require_initialized(&env)?;

        let total = storage::get_evidence_count(&env, shipment_id);
        let capped_limit = limit.min(effective_batch_query_limit(&env));

        let mut records = Vec::new(&env);
        if offset >= total || capped_limit == 0 {
            return Ok(records);
        }

        let end = offset.saturating_add(capped_limit).min(total);
        for index in offset..end {
            if let Some(record) = storage::get_evidence_record(&env, shipment_id, index) {
                records.push_back(record);
            }
        }

        Ok(records)
    }

    /// Count the evidence entries attached to a shipment's dispute.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - Number of entries, `0` if none.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_dispute_evidence_count(env: Env, shipment_id: u64) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_evidence_count(&env, shipment_id))
    }

    /// Remove audit entries older than the provided timestamp.
    ///
    /// Only the contract admin can clean up audit history. Removed entries
    /// free capacity for future role and permission changes. Cleanup scans
    /// only live entries, so its work remains bounded by the audit cap.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin authorizing cleanup.
    /// * `before_timestamp` - Remove entries with an earlier timestamp.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - Number of entries removed.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not the contract admin.
    pub fn cleanup_audit_logs(
        env: Env,
        admin: Address,
        before_timestamp: u64,
    ) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        audit::cleanup_audit_logs(&env, &admin, before_timestamp)
    }

    /// Revoke a previously assigned role from an address.
    ///
    /// Only the admin can revoke roles. The admin cannot revoke their own role;
    /// use `transfer_admin` instead.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the revocation.
    /// * `target` - The address whose role is being revoked.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful role revocation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If called by a non-admin.
    /// * `NavinError::CannotSelfRevoke` - If admin tries to revoke their own role.
    ///
    /// # Examples
    /// ```rust
    /// // contract.revoke_role(&env, &admin, &target_addr);
    /// ```
    pub fn revoke_role(env: Env, admin: Address, target: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        // Works while paused — revoking roles only removes access, does not grant
        // or restore anything, so blocking it protects nothing when the key is
        // compromised.
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        if admin == target {
            return Err(NavinError::CannotSelfRevoke);
        }

        let current_role = storage::get_role(&env, &target).unwrap_or(Role::Unassigned);

        // Reject revocation of a target that holds no role.
        if current_role == Role::Unassigned {
            return Err(NavinError::RoleMismatch);
        }

        match current_role {
            Role::Company => {
                storage::revoke_role(&env, &target, &Role::Company)?;
                storage::reactivate_role(&env, &target, &Role::Company);
                storage::reactivate_company(&env, &target);
            }
            Role::Carrier => {
                storage::revoke_role(&env, &target, &Role::Carrier)?;
                storage::reactivate_role(&env, &target, &Role::Carrier);
            }
            Role::Guardian => {
                storage::revoke_role(&env, &target, &Role::Guardian)?;
                storage::reactivate_role(&env, &target, &Role::Guardian);
            }
            Role::Operator => {
                storage::revoke_role(&env, &target, &Role::Operator)?;
                storage::reactivate_role(&env, &target, &Role::Operator);
            }
            Role::Unassigned => {}
        }

        events::emit_role_revoked(&env, &admin, &target, &current_role);

        // Emit role history event for audit trail
        events::emit_role_changed(
            &env,
            &RoleChangeAction::Revoked,
            &admin,
            &target,
            &current_role,
        );

        audit::log_role_revoked(&env, &admin, &target, &current_role)?;

        Ok(())
    }

    /// Suspend one role of an address temporarily (e.g., for investigation or
    /// compliance review).
    ///
    /// Only the admin can suspend roles. Suspended addresses retain their role
    /// assignment but cannot perform actions gated on that role until
    /// reactivated.
    ///
    /// An address can hold several roles at once (each is its own
    /// `UserRole(address, role)` entry), so the caller names the role to
    /// suspend. Only that role is suspended; any other role the address holds
    /// stays active. To suspend every role, call this once per role.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the suspension.
    /// * `target` - The address whose role is being suspended.
    /// * `role` - The role to suspend.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful suspension.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If called by a non-admin.
    /// * `NavinError::CannotSelfRevoke` - If admin tries to suspend their own role.
    /// * `NavinError::RoleMismatch` - If `target` does not hold `role`.
    ///
    /// # Examples
    /// ```rust
    /// // contract.suspend_role(&env, &admin, &target_addr, &Role::Carrier);
    /// ```
    pub fn suspend_role(
        env: Env,
        admin: Address,
        target: Address,
        role: Role,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        // Works while paused — suspension only restricts actions, does not grant
        // or restore any role/access, so blocking it protects nothing when the key
        // is compromised.
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        if admin == target {
            return Err(NavinError::CannotSelfRevoke);
        }

        // Issue #1267 — act on the named role, not on whichever role
        // `storage::get_role` happens to return first for a multi-role address.
        if !storage::has_role(&env, &target, &role) {
            return Err(NavinError::RoleMismatch);
        }

        // Mark as suspended in storage
        storage::suspend_role(&env, &target, &role);

        // Emit role history event
        events::emit_role_changed(&env, &RoleChangeAction::Suspended, &admin, &target, &role);

        audit::log_role_suspended(&env, &admin, &target, &role)?;

        Ok(())
    }

    /// Reactivate one previously suspended role of an address.
    ///
    /// Only the admin can reactivate roles. This restores the address's
    /// ability to perform actions gated on `role`. Like [`Self::suspend_role`],
    /// it acts only on the named role; other roles of the address are left
    /// untouched.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the reactivation.
    /// * `target` - The address whose role is being reactivated.
    /// * `role` - The role to reactivate.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful reactivation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If called by a non-admin or `role` is not suspended.
    /// * `NavinError::RoleMismatch` - If `target` does not hold `role`.
    ///
    /// # Examples
    /// ```rust
    /// // contract.reactivate_role(&env, &admin, &target_addr, &Role::Carrier);
    /// ```
    pub fn reactivate_role(
        env: Env,
        admin: Address,
        target: Address,
        role: Role,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        if !storage::has_role(&env, &target, &role) {
            return Err(NavinError::RoleMismatch);
        }

        if !storage::is_role_suspended(&env, &target, &role) {
            return Err(NavinError::Unauthorized);
        }

        // Reactivate the role
        storage::reactivate_role(&env, &target, &role);

        // Emit role history event
        events::emit_role_changed(&env, &RoleChangeAction::Reactivated, &admin, &target, &role);

        audit::log_role_reactivated(&env, &admin, &target, &role)?;

        Ok(())
    }

    /// Suspend a company from creating or updating shipments.
    pub fn suspend_company(env: Env, admin: Address, company: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        // Works while paused — suspending a company only restricts company-gated
        // actions, does not grant or restore any role/access, so blocking it
        // protects nothing when the key is compromised.
        admin.require_auth();

        require_admin_or_operator(&env, &admin)?;

        if !storage::has_company_role(&env, &company) {
            return Err(NavinError::Unauthorized);
        }

        storage::suspend_company(&env, &company);

        // Emit role history event (reusing Reactive/Suspended for audit)
        events::emit_role_changed(
            &env,
            &RoleChangeAction::Suspended,
            &admin,
            &company,
            &Role::Company,
        );

        audit::log_company_suspended(&env, &admin, &company)?;

        Ok(())
    }

    /// Reactivate a suspended company.
    ///
    /// Only the admin or an operator can call this function.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ContractPaused` - If contract is paused.
    /// * `NavinError::Unauthorized` - If called by non-admin/operator, target is not a company, or target is not suspended.
    pub fn reactivate_company(
        env: Env,
        admin: Address,
        company: Address,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        require_admin_or_operator(&env, &admin)?;

        if !storage::has_company_role(&env, &company) {
            return Err(NavinError::Unauthorized);
        }

        if !storage::is_company_suspended(&env, &company) {
            return Err(NavinError::Unauthorized);
        }

        storage::reactivate_company(&env, &company);

        // Emit role history event
        events::emit_role_changed(
            &env,
            &RoleChangeAction::Reactivated,
            &admin,
            &company,
            &Role::Company,
        );

        audit::log_company_reactivated(&env, &admin, &company)?;

        Ok(())
    }

    /// Create a shipment and emit the shipment_created event.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `sender` - Company address creating the shipment.
    /// * `receiver` - Destination address for the shipment.
    /// * `carrier` - Carrier address assigned to the shipment.
    /// * `data_hash` - Off-chain data hash of shipment details.
    /// * `payment_milestones` - Schedule for escrow releases based on checkpoints.
    /// * `deadline` - Timestamp after which shipment is considered expired and can be auto-cancelled.
    ///
    /// # Returns
    /// * `Result<u64, NavinError>` - Newly created shipment ID.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - Contract not initialized.
    /// * `NavinError::Unauthorized` - Caller is not a Company.
    /// * `NavinError::InvalidShipmentParticipants` - Participants are not distinct.
    /// * `NavinError::InvalidHash` - `data_hash` is all zeros.
    /// * `NavinError::MilestoneSumInvalid` - Milestone percentages do not sum to 100%.
    /// * `NavinError::MilestoneLimitExceeded` - More payment milestones than `max_milestones_per_shipment`.
    /// * `NavinError::CounterOverflow` - Shipment counter overflow.
    /// * `NavinError::InvalidShipmentDeadline` - Deadline is not strictly in the future.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address, BytesN, Vec, Symbol};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// # let admin = Address::generate(&env);
    /// # let token = Address::generate(&env);
    /// # client.initialize(&admin, &token);
    /// # client.add_company(&admin, &admin);
    /// let sender = admin.clone();
    /// let receiver = Address::generate(&env);
    /// let carrier = Address::generate(&env);
    /// let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    /// let milestones: Vec<(Symbol, u32)> = Vec::new(&env); // no milestone splits
    /// let deadline = env.ledger().timestamp() + 86_400; // 1 day from now
    ///
    /// let shipment_id = client.create_shipment(
    ///     &sender, &receiver, &carrier, &data_hash, &milestones, &deadline,
    /// );
    /// assert_eq!(shipment_id, 1);
    /// ```
    pub fn create_shipment(
        env: Env,
        sender: Address,
        receiver: Address,
        carrier: Address,
        data_hash: BytesN<32>,
        payment_milestones: Vec<(Symbol, u32)>,
        deadline: u64,
    ) -> Result<u64, NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        sender.require_auth();
        require_role(&env, &sender, Role::Company)?;

        // Validate participant distinctness: sender, receiver, and carrier must all be different
        if sender == receiver || sender == carrier || receiver == carrier {
            return Err(NavinError::InvalidShipmentParticipants);
        }

        validate_milestones(&env, &payment_milestones)?;
        validate_hash(&data_hash)?;

        require_role(&env, &carrier, Role::Carrier)?;
        require_active_carrier(&env, &carrier)?;
        if !storage::is_carrier_whitelisted(&env, &sender, &carrier) {
            return Err(NavinError::Unauthorized);
        }

        // Idempotency: reject duplicate (sender, data_hash) within the window.
        let mut payload = soroban_sdk::Bytes::new(&env);
        payload.append(&sender.clone().to_xdr(&env));
        payload.append(&data_hash.clone().into());
        check_idempotency(&env, payload)?;

        let now = env.ledger().timestamp();
        validation::validate_deadline(&env, deadline)?;

        // Check company active shipment limit
        let current_active = storage::get_active_shipment_count(&env, &sender);
        let limit = storage::get_effective_shipment_limit(&env, &sender);
        if current_active >= limit {
            return Err(NavinError::ShipmentLimitReached);
        }

        // Check per-company creation quota window (issue #296).
        check_and_update_creation_quota(&env, &sender)?;

        let shipment_id = storage::get_shipment_counter(&env)
            .checked_add(1)
            .ok_or(NavinError::CounterOverflow)?;

        let shipment = Shipment {
            id: shipment_id,
            sender: sender.clone(),
            receiver: receiver.clone(),
            carrier,
            data_hash: data_hash.clone(),
            status: ShipmentStatus::Created,
            created_at: now,
            updated_at: now,
            escrow_amount: 0,
            total_escrow: 0,
            payment_milestones,
            paid_milestones: Vec::new(&env),
            milestones_completed: Vec::new(&env),
            deadline,
            integration_nonce: 0,
            finalized: false,
        };

        persist_shipment(&env, &shipment)?;
        storage::set_shipment_paused_seconds_at_creation(&env, shipment_id);
        storage::set_shipment_counter(&env, shipment_id);
        storage::increment_status_count(&env, &ShipmentStatus::Created);
        storage::increment_active_shipment_count(&env, &sender);
        extend_shipment_ttl(&env, shipment_id);

        events::emit_shipment_created(&env, shipment_id, &sender, &data_hash);
        events::emit_notification(
            &env,
            &receiver,
            NotificationType::ShipmentCreated,
            shipment_id,
            &data_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::ShipmentCreated,
            shipment_id,
            &data_hash,
        );

        Ok(shipment_id)
    }

    /// Create multiple shipments in a single atomic transaction.
    /// Limit: `batch_operation_limit` shipments per batch.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `sender` - Company address creating shipments.
    /// * `shipments` - Vector of shipment inputs.
    ///
    /// # Returns
    /// * `Result<Vec<u64>, NavinError>` - Vector of newly created shipment IDs.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller isn't a Company.
    /// * `NavinError::BatchTooLarge` - If more than `batch_operation_limit` shipments are submitted.
    /// * `NavinError::InvalidShipmentParticipants` - If sender, receiver, and carrier are not distinct for any shipment.
    /// * `NavinError::InvalidHash` - If any data_hash is all zeros.
    /// * `NavinError::MilestoneSumInvalid` - If payment milestones are invalid per item.
    /// * `NavinError::MilestoneLimitExceeded` - If an item has more payment milestones than `max_milestones_per_shipment`.
    /// * `NavinError::InvalidShipmentDeadline` - If the deadline is not strictly in the future.
    ///
    /// # Examples
    /// ```rust
    /// // let ids = contract.create_shipments_batch(&env, &sender, inputs_vec);
    /// ```
    pub fn create_shipments_batch(
        env: Env,
        sender: Address,
        shipments: Vec<ShipmentInput>,
    ) -> Result<Vec<u64>, NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        sender.require_auth();
        require_role(&env, &sender, Role::Company)?;

        let config = config::get_config(&env);
        if shipments.len() > config.batch_operation_limit {
            return Err(NavinError::BatchTooLarge);
        }

        let mut ids = Vec::new(&env);
        let now = env.ledger().timestamp();

        // Check batch size against limit
        let current_active = storage::get_active_shipment_count(&env, &sender);
        let limit = storage::get_effective_shipment_limit(&env, &sender);
        if current_active.saturating_add(shipments.len()) > limit {
            return Err(NavinError::ShipmentLimitReached);
        }

        // Reserve the whole batch against the per-company creation quota
        // (issue #296) through the same helper single creation uses, so the two
        // paths cannot diverge at the boundary.
        check_and_update_creation_quota_by(&env, &sender, shipments.len())?;

        for shipment_input in shipments.iter() {
            // Validate participant distinctness: sender, receiver, and carrier must all be different
            if shipment_input.receiver == shipment_input.carrier
                || sender == shipment_input.receiver
                || sender == shipment_input.carrier
            {
                return Err(NavinError::InvalidShipmentParticipants);
            }
            require_role(&env, &shipment_input.carrier, Role::Carrier)?;
            require_active_carrier(&env, &shipment_input.carrier)?;
            if !storage::is_carrier_whitelisted(&env, &sender, &shipment_input.carrier) {
                return Err(NavinError::Unauthorized);
            }
            validate_milestones(&env, &shipment_input.payment_milestones)?;
            validate_hash(&shipment_input.data_hash)?;

            validation::validate_deadline(&env, shipment_input.deadline)?;

            let shipment_id = storage::get_shipment_counter(&env)
                .checked_add(1)
                .ok_or(NavinError::CounterOverflow)?;

            let shipment = Shipment {
                id: shipment_id,
                sender: sender.clone(),
                receiver: shipment_input.receiver.clone(),
                carrier: shipment_input.carrier.clone(),
                data_hash: shipment_input.data_hash.clone(),
                status: ShipmentStatus::Created,
                created_at: now,
                updated_at: now,
                escrow_amount: 0,
                total_escrow: 0,
                payment_milestones: shipment_input.payment_milestones,
                paid_milestones: Vec::new(&env),
                milestones_completed: Vec::new(&env),
                deadline: shipment_input.deadline,
                integration_nonce: 0,
                finalized: false,
            };

            persist_shipment(&env, &shipment)?;
            storage::set_shipment_paused_seconds_at_creation(&env, shipment_id);
            storage::set_shipment_counter(&env, shipment_id);
            storage::increment_status_count(&env, &ShipmentStatus::Created);
            storage::increment_active_shipment_count(&env, &sender);
            // Use the cached-config variant to avoid re-reading config from storage per item.
            extend_shipment_ttl_cached(
                &env,
                shipment_id,
                config.shipment_ttl_threshold,
                config.shipment_ttl_extension,
            );

            events::emit_shipment_created(&env, shipment_id, &sender, &shipment_input.data_hash);
            events::emit_notification(
                &env,
                &shipment_input.receiver,
                NotificationType::ShipmentCreated,
                shipment_id,
                &shipment_input.data_hash,
            );
            events::emit_notification(
                &env,
                &shipment_input.carrier,
                NotificationType::ShipmentCreated,
                shipment_id,
                &shipment_input.data_hash,
            );
            ids.push_back(shipment_id);
        }

        Ok(ids)
    }

    /// Retrieve shipment details by ID.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment to fetch.
    ///
    /// # Returns
    /// * `Result<Shipment, NavinError>` - Reconstructed shipment struct.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    ///
    /// # Examples
    /// ```rust
    /// // let mut shipment = contract.get_shipment(&env, 1);
    /// ```
    pub fn get_shipment(env: Env, shipment_id: u64) -> Result<Shipment, NavinError> {
        require_initialized(&env)?;
        get_shipment_for_read(&env, shipment_id)
    }

    /// Retrieve an archived shipment directly from temporary storage by ID.
    ///
    /// All getters already fall back to archived storage, so this explicit
    /// accessor is mainly useful to integrators that want to distinguish a
    /// live shipment from one that has been archived (issue #1288).
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If no archived shipment has this ID.
    pub fn get_archived_shipment(env: Env, shipment_id: u64) -> Result<Shipment, NavinError> {
        require_initialized(&env)?;
        storage::get_archived_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)
    }

    /// Archive a shipment by moving it from persistent to temporary storage.
    /// This reduces state rent costs for completed shipments.
    /// Only admin can archive, and shipment must be in a terminal state
    /// (Delivered, Cancelled or PartiallyRefunded) **with its escrow fully
    /// settled** (`escrow_amount == 0`) — archiving a shipment that still
    /// holds escrow would strand funds behind an archived record (#1223).
    /// TTL is extended on write and on subsequent reads to prevent silent eviction.
    pub fn archive_shipment(env: Env, admin: Address, shipment_id: u64) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();
        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }
        // Only allow archiving terminal state shipments (must not be already archived)
        if storage::is_shipment_archived(&env, shipment_id) {
            return Err(NavinError::ShipmentAlreadyCompleted);
        }
        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;
        if shipment.status != ShipmentStatus::Delivered
            && shipment.status != ShipmentStatus::Cancelled
            && shipment.status != ShipmentStatus::PartiallyRefunded
        {
            return Err(NavinError::InvalidStatus);
        }
        // Refuse to archive while escrow is unsettled: the archived payload
        // would no longer be reachable for release/refund settlement.
        if shipment.escrow_amount != 0 {
            return Err(NavinError::EscrowLocked);
        }
        if shipment.status == ShipmentStatus::Delivered {
            storage::set_shipment_delivered_marker(&env, shipment_id);
        }
        storage::archive_shipment(&env, shipment_id, &shipment);
        // Purge status hashes for terminal states (including PartiallyRefunded) — cleanup list per issue #783
        storage::purge_archived_shipment_state(&env, shipment_id);
        events::emit_shipment_archived(&env, shipment_id, env.ledger().timestamp());
        Ok(())
    }

    /// Retrieve the immutable creator identity for a shipment.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<Address, NavinError>` - Address that originally created the shipment.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_shipment_creator(env: Env, shipment_id: u64) -> Result<Address, NavinError> {
        require_initialized(&env)?;
        let shipment = get_shipment_for_read(&env, shipment_id)?;
        Ok(shipment.sender)
    }

    /// Retrieve the immutable receiver identity for a shipment.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<Address, NavinError>` - Address designated as shipment receiver at creation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_shipment_receiver(env: Env, shipment_id: u64) -> Result<Address, NavinError> {
        require_initialized(&env)?;
        let shipment = get_shipment_for_read(&env, shipment_id)?;
        Ok(shipment.receiver)
    }

    /// Retrieve the creation timestamp for a shipment.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<u64, NavinError>` - Ledger timestamp of creation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_shipment_created_at(env: Env, shipment_id: u64) -> Result<u64, NavinError> {
        require_initialized(&env)?;
        let shipment = get_shipment_for_read(&env, shipment_id)?;
        Ok(shipment.created_at)
    }

    /// Retrieve the immutable sender (creator) identity for a shipment.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<Address, NavinError>` - Address that originally created the shipment.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_shipment_sender(env: Env, shipment_id: u64) -> Result<Address, NavinError> {
        require_initialized(&env)?;
        let shipment = get_shipment_for_read(&env, shipment_id)?;
        Ok(shipment.sender)
    }

    /// Retrieve the last update timestamp for a shipment.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<u64, NavinError>` - Ledger timestamp of the last update.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_shipment_updated_at(env: Env, shipment_id: u64) -> Result<u64, NavinError> {
        require_initialized(&env)?;
        let shipment = get_shipment_for_read(&env, shipment_id)?;
        Ok(shipment.updated_at)
    }

    /// Retrieve the carrier address assigned to a shipment.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<Address, NavinError>` - Address of the carrier assigned to the shipment.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_shipment_carrier(env: Env, shipment_id: u64) -> Result<Address, NavinError> {
        require_initialized(&env)?;
        let shipment = get_shipment_for_read(&env, shipment_id)?;
        Ok(shipment.carrier)
    }

    /// Retrieve the current lifecycle status for a shipment.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<ShipmentStatus, NavinError>` - Current status in the shipment lifecycle.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_shipment_status(env: Env, shipment_id: u64) -> Result<ShipmentStatus, NavinError> {
        require_initialized(&env)?;
        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;
        Ok(shipment.status)
    }

    /// Deposit escrow funds for a shipment.
    /// Only a Company can deposit, and the shipment must be in Created status.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `from` - Company address providing escrow.
    /// * `shipment_id` - Target shipment.
    /// * `amount` - Balance of tokens deposited into escrow.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful deposit.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller isn't a Company.
    /// * `NavinError::InvalidAmount` - If amount is zero, negative, or exceeds the maximum.
    /// * `NavinError::ShipmentNotFound` - If shipment is untracked.
    /// * `NavinError::InvalidStatus` - If shipment is not in `Created` status.
    /// * `NavinError::EscrowLocked` - If escrow is already deposited for shipment.
    /// * `NavinError::InvalidShipmentDeadline` - If the ledger timestamp has reached or
    ///   passed `deadline + deadline_grace_seconds` (the shipment has already expired).
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address, BytesN, Vec, Symbol};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// # let admin = Address::generate(&env);
    /// # let token = Address::generate(&env);
    /// # client.initialize(&admin, &token);
    /// # client.add_company(&admin, &admin);
    /// # let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    /// # let milestones: Vec<(Symbol, u32)> = Vec::new(&env);
    /// # let deadline = env.ledger().timestamp() + 86_400;
    /// # let receiver = Address::generate(&env);
    /// # let carrier = Address::generate(&env);
    /// # let shipment_id = client.create_shipment(&admin, &receiver, &carrier, &data_hash, &milestones, &deadline);
    /// // Deposit 5_000_000 stroops (0.5 tokens) into escrow for the shipment.
    /// // Only the shipment sender may deposit; it must authorize the direct
    /// // token transfer with its own `require_auth()` call.
    /// client.deposit_escrow(&admin, &shipment_id, &5_000_000_i128);
    /// ```
    pub fn deposit_escrow(
        env: Env,
        from: Address,
        shipment_id: u64,
        amount: i128,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        from.require_auth();
        require_role(&env, &from, Role::Company)?;

        with_reentrancy_lock(&env, || {
            validation::validate_amount(amount)?;

            let mut shipment =
                storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

            // Refunds are always sent to the shipment sender, so only that
            // address may fund its escrow.
            if from != shipment.sender {
                return Err(NavinError::Unauthorized);
            }

            require_not_finalized(&shipment)?;

            if shipment.status != ShipmentStatus::Created {
                return Err(NavinError::InvalidStatus);
            }

            if shipment.escrow_amount > 0 {
                return Err(NavinError::EscrowLocked);
            }

            if is_shipment_expired(&env, &shipment) {
                return Err(NavinError::InvalidShipmentDeadline);
            }

            // Get token contract address
            let token_contract =
                storage::get_token_contract(&env).ok_or(NavinError::NotInitialized)?;

            // Validate that the token uses 7 decimal places (Stellar standard).
            // This prevents silent amount mismatches for non-standard tokens.
            validate_token_decimals(&env, &token_contract)?;

            // Create settlement record in Pending state
            let contract_address = env.current_contract_address();
            let settlement_id = create_settlement(
                &env,
                shipment_id,
                SettlementOperation::Deposit,
                amount,
                &from,
                &contract_address,
            )?;

            // Transfer tokens from user to this contract
            let transfer_result =
                invoke_token_transfer(&env, &token_contract, &from, &contract_address, amount);

            match transfer_result {
                Ok(()) => {
                    complete_settlement(&env, settlement_id, shipment_id, false)?;

                    let mut net_amount = amount;
                    if let Some(fee_config) = storage::get_fee_config(&env) {
                        if fee_config.fee_bps > 0 {
                            let fee_amount =
                                checked_mul_div_i128(amount, fee_config.fee_bps as i128, 10000)?;
                            if fee_amount > 0 {
                                // Transfer fee from this contract to treasury
                                invoke_token_transfer(
                                    &env,
                                    &token_contract,
                                    &contract_address,
                                    &fee_config.treasury,
                                    fee_amount,
                                )?;
                                net_amount = checked_sub_i128(amount, fee_amount)?;
                                events::emit_platform_fee_collected(
                                    &env,
                                    shipment_id,
                                    &fee_config.treasury,
                                    fee_amount,
                                );
                            }
                        }
                    }

                    shipment.escrow_amount = net_amount;
                    shipment.total_escrow = net_amount;
                    shipment.updated_at = env.ledger().timestamp();
                    shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);
                    persist_shipment(&env, &shipment)?;
                    storage::add_total_escrow_volume(&env, net_amount)?;
                    extend_shipment_ttl(&env, shipment_id);

                    events::emit_escrow_deposited(
                        &env,
                        shipment_id,
                        &from,
                        net_amount,
                        &shipment.status,
                    );
                }
                Err(e) => {
                    fail_settlement(&env, settlement_id, shipment_id, e as u32)?;
                    return Err(e);
                }
            }

            Ok(())
        })
    }

    /// Update shipment status with transition validation.
    /// Only the carrier or admin can update the status.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Carrier or admin address making the update.
    /// * `shipment_id` - Current shipment identifier.
    /// * `new_status` - The destination transitional status.
    /// * `data_hash` - The off-chain data hash tracking context for update.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on valid transition.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment doesn't exist (or a prerequisite
    ///   cannot be found when transitioning from `Created` to `InTransit`).
    /// * `NavinError::Unauthorized` - If caller is neither the carrier nor admin.
    /// * `NavinError::InvalidHash` - If data_hash is all zeros.
    /// * `NavinError::CarrierSuspended` - If the assigned carrier is suspended.
    /// * `NavinError::RateLimitExceeded` - If status was updated too recently (unless Admin).
    /// * `NavinError::InvalidStatus` - If transitioning to an improperly sequenced state.
    /// * `NavinError::DependenciesNotMet` - If transitioning from `Created` to `InTransit`
    ///   while any prerequisite shipment is not yet `Delivered`. Later returns to
    ///   `InTransit` (such as `AtCheckpoint` -> `InTransit`) do not re-check prerequisites.
    ///
    /// # Examples
    /// ```rust
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address, BytesN, Vec, Symbol};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient, ShipmentStatus};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// # let admin = Address::generate(&env);
    /// # let token = Address::generate(&env);
    /// # client.initialize(&admin, &token);
    /// # client.add_company(&admin, &admin);
    /// # let carrier = Address::generate(&env);
    /// # client.add_carrier(&admin, &carrier);
    /// # let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    /// # let milestones: Vec<(Symbol, u32)> = Vec::new(&env);
    /// # let deadline = env.ledger().timestamp() + 86_400;
    /// # let receiver = Address::generate(&env);
    /// # let shipment_id = client.create_shipment(&admin, &receiver, &carrier, &data_hash, &milestones, &deadline);
    /// let transit_hash = BytesN::from_array(&env, &[2u8; 32]);
    ///
    /// // Carrier moves shipment from Created -> InTransit.
    /// client.update_status(&carrier, &shipment_id, &ShipmentStatus::InTransit, &transit_hash);
    /// ```
    pub fn update_status(
        env: Env,
        caller: Address,
        shipment_id: u64,
        new_status: ShipmentStatus,
        data_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        // Validate hash before storage
        validation::validate_hash(&data_hash)?;

        let admin = storage::get_admin(&env);
        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        if caller != shipment.carrier && caller != admin {
            return Err(NavinError::Unauthorized);
        }
        require_not_finalized(&shipment)?;
        if caller == shipment.carrier {
            require_active_carrier(&env, &caller)?;
        }

        // Guard: reject transitions out of Disputed status.
        // Disputes must be resolved via resolve_dispute (admin-only).
        if shipment.status == ShipmentStatus::Disputed {
            return Err(NavinError::InvalidStatus);
        }

        // Guard: update_status may only transition to intermediate statuses.
        // Terminal and settlement statuses must use dedicated entrypoints:
        // - Delivered: use confirm_delivery or confirm_partial_delivery
        // - Cancelled: use cancel_shipment or force_cancel_shipment
        // - PartiallyRefunded: only result of resolve_dispute
        // - PartiallyDelivered: only result of confirm_partial_delivery
        match new_status {
            ShipmentStatus::InTransit | ShipmentStatus::AtCheckpoint | ShipmentStatus::Disputed => {
                // These are allowed for update_status
            }
            _ => {
                // Delivered, Cancelled, PartiallyRefunded, PartiallyDelivered not allowed here
                return Err(NavinError::InvalidStatus);
            }
        }

        // Idempotency: reject duplicate (shipment_id, new_status, data_hash) within the window.
        let mut payload = soroban_sdk::Bytes::new(&env);
        payload.append(&soroban_sdk::Bytes::from_array(
            &env,
            &shipment_id.to_be_bytes(),
        ));
        payload.append(&new_status.clone().to_xdr(&env));
        payload.append(&data_hash.clone().into());
        check_idempotency(&env, payload)?;

        // Rate-limit check: admin bypasses; all other callers must wait the minimum interval.
        if caller != admin {
            if let Some(last) = storage::get_last_status_update(&env, shipment_id) {
                let now = env.ledger().timestamp();
                let config = config::get_config(&env);
                if now.saturating_sub(last) < config.min_status_update_interval {
                    return Err(NavinError::RateLimitExceeded);
                }
            }
        }

        crate::validate_shipment_transition(&shipment.status, &new_status)?;

        // Prerequisite shipments (added via `add_shipment_dependency`) must all
        // be Delivered before this shipment may advance to InTransit.
        if new_status == ShipmentStatus::InTransit {
            let prereqs = storage::get_shipment_prerequisites(&env, shipment_id);
            for i in 0..prereqs.len() {
                let prereq_id = prereqs.get(i).unwrap();
                match storage::get_shipment(&env, prereq_id) {
                    Some(prereq_shipment) => {
                        if prereq_shipment.status == ShipmentStatus::Delivered {
                            continue;
                        }
                        if prereq_shipment.status == ShipmentStatus::Cancelled
                            || prereq_shipment.status == ShipmentStatus::PartiallyRefunded
                        {
                            return Err(NavinError::DependencyNotDelivered);
                        }
                        return Err(NavinError::DependenciesNotMet);
                    }
                    None => {
                        // Archived delivered shipments may have their temporary record
                        // expire; the delivered marker keeps them resolvable.
                        if storage::has_shipment_delivered_marker(&env, prereq_id) {
                            continue;
                        }
                        return Err(NavinError::ShipmentNotFound);
                    }
                }
            }
        }

        let old_status = shipment.status.clone();

        // Special handling for transition to Disputed status
        if new_status == ShipmentStatus::Disputed {
            // Use the centralized open_dispute helper which handles validation,
            // persist, freeze reason, and all events
            shipment.status = old_status.clone(); // Reset status before calling open_dispute
            shipment.data_hash = data_hash.clone();
            storage::decrement_status_count(&env, &old_status);
            storage::increment_status_count(&env, &new_status);
            finalize_if_settled(&env, &mut shipment);

            open_dispute(&env, shipment.clone(), &caller, &data_hash)?;

            storage::set_last_status_update(&env, shipment_id, env.ledger().timestamp());
            storage::append_status_hash(&env, shipment_id, &new_status, &data_hash, &caller);
            events::emit_status_updated(&env, shipment_id, &new_status, &data_hash, &caller);
            events::emit_notification(
                &env,
                &shipment.sender,
                NotificationType::StatusChanged,
                shipment_id,
                &data_hash,
            );
            events::emit_notification(
                &env,
                &shipment.receiver,
                NotificationType::StatusChanged,
                shipment_id,
                &data_hash,
            );
            events::emit_notification(
                &env,
                &shipment.carrier,
                NotificationType::StatusChanged,
                shipment_id,
                &data_hash,
            );
            return Ok(());
        }

        // General status update path (non-Disputed)
        shipment.status = new_status.clone();
        shipment.data_hash = data_hash.clone();
        shipment.updated_at = env.ledger().timestamp();
        shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);

        storage::decrement_status_count(&env, &old_status);
        storage::increment_status_count(&env, &shipment.status);

        if (new_status == ShipmentStatus::Delivered || new_status == ShipmentStatus::Cancelled)
            && old_status != ShipmentStatus::Delivered
            && old_status != ShipmentStatus::Cancelled
        {
            storage::decrement_active_shipment_count(&env, &shipment.sender);
        }

        finalize_if_settled(&env, &mut shipment);
        persist_shipment(&env, &shipment)?;

        storage::set_last_status_update(&env, shipment_id, env.ledger().timestamp());
        extend_shipment_ttl(&env, shipment_id);

        // Record this visit's IoT data hash in the per-visit status-hash log.
        // Keyed by a monotonic sequence rather than by status, so a shipment
        // cycling InTransit -> AtCheckpoint -> InTransit keeps the first
        // InTransit hash instead of overwriting it.
        storage::append_status_hash(&env, shipment_id, &new_status, &data_hash, &caller);

        events::emit_status_updated(&env, shipment_id, &new_status, &data_hash, &caller);
        events::emit_notification(
            &env,
            &shipment.sender,
            NotificationType::StatusChanged,
            shipment_id,
            &data_hash,
        );
        events::emit_notification(
            &env,
            &shipment.receiver,
            NotificationType::StatusChanged,
            shipment_id,
            &data_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::StatusChanged,
            shipment_id,
            &data_hash,
        );

        Ok(())
    }

    /// Read back the IoT data hash recorded for one visit to a status.
    ///
    /// Status is *not* unique per shipment: a shipment may enter
    /// `InTransit`, reach `AtCheckpoint`, then re-enter `InTransit`. Each of
    /// those visits recorded its own hash, and this call addresses them
    /// individually by the per-status `visit_index` (`0` for the first visit to
    /// that status).
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The shipment to query.
    /// * `status` - The status that was visited.
    /// * `visit_index` - Zero-based visit number within `status`.
    ///
    /// # Returns
    /// * `Result<StatusHashRecord, NavinError>` - The recorded hash plus its
    ///   position in the log, who recorded it and when.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If the shipment doesn't exist.
    /// * `NavinError::StatusHashNotFound` - If that visit was never recorded, or
    ///   has been evicted because the bounded log wrapped.
    ///
    /// # Examples
    /// ```rust,no_run
    /// # use soroban_sdk::Env;
    /// # use shipment::{NavinShipment, NavinShipmentClient, ShipmentStatus};
    /// # let env = Env::default();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// let first_leg = client.get_status_hash(&7, &ShipmentStatus::InTransit, &0);
    /// // The InTransit visit after the checkpoint is a different record.
    /// let second_leg = client.get_status_hash(&7, &ShipmentStatus::InTransit, &1);
    /// ```
    pub fn get_status_hash(
        env: Env,
        shipment_id: u64,
        status: ShipmentStatus,
        visit_index: u32,
    ) -> Result<StatusHashRecord, NavinError> {
        status_hash_record(&env, shipment_id, &status, visit_index)
    }

    /// Read the retained IoT data-hash log for a shipment, oldest visit first.
    ///
    /// Entries are appended by [`Self::update_status`],
    /// [`Self::confirm_delivery`], and [`Self::confirm_partial_delivery`], so a
    /// shipment that ping-pongs `InTransit <-> AtCheckpoint` or confirms
    /// multiple partial-delivery slices yields one entry per visit rather than
    /// one entry per status. Transitions that are not IoT/delivery updates —
    /// initial creation (`Created`, stored on `Shipment::data_hash`),
    /// cancellations/expiries (`cancel_shipment`, `force_cancel_shipment`,
    /// `expire_shipment`), direct dispute calls (`raise_dispute`,
    /// `resolve_dispute`), and multisig force-settlements — are intentionally
    /// omitted from this log; their hashes remain available in their respective
    /// events and shipment fields.
    ///
    /// The log is bounded to [`MAX_STATUS_HASHES_PER_SHIPMENT`] entries. Once
    /// full, older `PartiallyDelivered` entries (whose proofs also live in the
    /// dedicated partial-delivery proof log) are evicted first so many partial
    /// slices do not push out earlier transit/checkpoint entries; otherwise the
    /// oldest entry is dropped while each visit's hash remains permanently
    /// available in its emitted event.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The shipment to query.
    ///
    /// # Returns
    /// * `Result<Vec<StatusHashRecord>, NavinError>` - Retained visits, oldest
    ///   first.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If the shipment doesn't exist.
    pub fn get_status_hash_history(
        env: Env,
        shipment_id: u64,
    ) -> Result<Vec<StatusHashRecord>, NavinError> {
        require_initialized(&env)?;
        require_shipment_exists(&env, shipment_id)?;
        Ok(storage::status_hash_history(&env, shipment_id))
    }

    /// Check whether a visit's recorded data hash equals `expected_hash`.
    ///
    /// Unlike `assert_data_hash` this reports a mismatch as `Ok(false)`. A visit
    /// that was never recorded is still an error, because "no hash to compare"
    /// is a different failure from "the hash disagrees".
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The shipment to query.
    /// * `status` - The status that was visited.
    /// * `visit_index` - Zero-based visit number within `status`.
    /// * `expected_hash` - The hash to compare against.
    ///
    /// # Returns
    /// * `Result<bool, NavinError>` - `true` when the recorded hash matches.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If the shipment doesn't exist.
    /// * `NavinError::StatusHashNotFound` - If that visit was never recorded.
    pub fn verify_data_hash(
        env: Env,
        shipment_id: u64,
        status: ShipmentStatus,
        visit_index: u32,
        expected_hash: BytesN<32>,
    ) -> Result<bool, NavinError> {
        let record = status_hash_record(&env, shipment_id, &status, visit_index)?;
        Ok(record.data_hash == expected_hash)
    }

    /// Assert a visit's recorded data hash equals `expected_hash`.
    ///
    /// The panicking-on-nothing form of [`verify_data_hash`]: usable as a guard
    /// by callers that must reject a shipment whose telemetry hash does not match
    /// what they observed.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The shipment to check.
    /// * `status` - The status that was visited.
    /// * `visit_index` - Zero-based visit number within `status`.
    /// * `expected_hash` - The hash the visit must have recorded.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok when the recorded hash matches.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If the shipment doesn't exist.
    /// * `NavinError::StatusHashNotFound` - If that visit was never recorded.
    /// * `NavinError::DataHashMismatch` - If the recorded hash differs.
    pub fn assert_data_hash(
        env: Env,
        shipment_id: u64,
        status: ShipmentStatus,
        visit_index: u32,
        expected_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        let record = status_hash_record(&env, shipment_id, &status, visit_index)?;
        if record.data_hash == expected_hash {
            Ok(())
        } else {
            Err(NavinError::DataHashMismatch)
        }
    }

    /// Returns the current escrowed amount for a specific shipment.
    /// Returns 0 if no escrow has been deposited.
    /// Returns ShipmentNotFound if the shipment does not exist.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<i128, NavinError>` - Amount stored in escrow.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    ///
    /// # Examples
    /// ```rust
    /// // let balance = contract.get_escrow_balance(&env, 1);
    /// ```
    pub fn get_escrow_balance(env: Env, shipment_id: u64) -> Result<i128, NavinError> {
        require_initialized(&env)?;
        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }
        Ok(storage::get_escrow_balance(&env, shipment_id))
    }

    /// Get the latest structured escrow freeze reason for a shipment, if present.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<Option<EscrowFreezeReason>, NavinError>` - Latest freeze reason code.
    pub fn get_escrow_freeze_reason(
        env: Env,
        shipment_id: u64,
    ) -> Result<Option<EscrowFreezeReason>, NavinError> {
        require_initialized(&env)?;
        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }
        Ok(storage::get_escrow_freeze_reason(&env, shipment_id))
    }

    /// Get a settlement record by ID.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `settlement_id` - The ID of the settlement.
    ///
    /// # Returns
    /// * `Result<SettlementRecord, NavinError>` - The settlement record.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::SettlementNotFound` - If settlement doesn't exist.
    ///
    /// # Examples
    /// ```rust
    /// // let settlement = contract.get_settlement(&env, 1);
    /// ```
    pub fn get_settlement(env: Env, settlement_id: u64) -> Result<SettlementRecord, NavinError> {
        require_initialized(&env)?;
        storage::get_settlement(&env, settlement_id).ok_or(NavinError::SettlementNotFound)
    }

    /// Get the active settlement ID for a shipment.
    ///
    /// Returns `None` between transactions: every settlement is created
    /// (`Pending`) and cleared (`Completed`) inside a single transaction, and
    /// any failed token transfer rolls back the entire Soroban transaction.
    /// External callers therefore always observe `None` once a transaction
    /// settles; use [`Self::get_shipment_settlements`] to inspect a shipment's
    /// completed settlement history, or [`Self::get_settlement`] when you
    /// already hold a settlement ID.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The ID of the shipment.
    ///
    /// # Returns
    /// * `Result<Option<u64>, NavinError>` - The in-flight settlement ID if one
    ///   is currently active, or `None` between transactions.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let active_id = contract.get_active_settlement(&env, 1);
    /// ```
    pub fn get_active_settlement(env: Env, shipment_id: u64) -> Result<Option<u64>, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_active_settlement(&env, shipment_id))
    }

    /// Retrieve paginated settlement history for a shipment, oldest first.
    ///
    /// `limit` is capped at the contract's batch query limit
    /// (`MAX_BATCH_QUERY_SIZE`). Returns an empty list if the shipment has no
    /// settlement records or if `offset` is at or past the end of the history.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The ID of the shipment.
    /// * `offset` - Zero-based index of the first record to return.
    /// * `limit` - Maximum number of records to return (capped at the batch query limit).
    ///
    /// # Returns
    /// * `Result<Vec<SettlementRecord>, NavinError>` - Settlement records for
    ///   the shipment in chronological (oldest-first) order.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If no shipment exists with `shipment_id`.
    ///
    /// # Examples
    /// ```rust
    /// // let records = contract.get_shipment_settlements(&env, 1, 0, 10);
    /// ```
    pub fn get_shipment_settlements(
        env: Env,
        shipment_id: u64,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<SettlementRecord>, NavinError> {
        require_initialized(&env)?;
        require_shipment_exists(&env, shipment_id)?;

        let ids = storage::get_shipment_settlement_ids(&env, shipment_id);
        let total = ids.len();
        let capped_limit = limit.min(effective_batch_query_limit(&env));

        let mut records = Vec::new(&env);
        if offset >= total || capped_limit == 0 {
            return Ok(records);
        }

        let end = offset.saturating_add(capped_limit).min(total);
        for idx in offset..end {
            if let Some(settlement_id) = ids.get(idx) {
                if let Some(record) = storage::get_settlement(&env, settlement_id) {
                    records.push_back(record);
                }
            }
        }

        Ok(records)
    }

    /// Get the total number of settlements created.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `u64` - The total settlement count.
    ///
    /// # Examples
    /// ```rust
    /// // let count = contract.get_settlement_count(&env);
    /// ```
    pub fn get_settlement_count(env: Env) -> u64 {
        storage::get_settlement_counter(&env)
    }

    /// Returns the total number of shipments created on the platform.
    /// Returns 0 if the contract has not been initialized.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `u64` - Overall total shipments registered.
    ///
    /// # Examples
    /// ```rust
    /// // let total = contract.get_shipment_count(&env);
    /// ```
    pub fn get_shipment_count(env: Env) -> u64 {
        storage::get_shipment_counter(&env)
    }

    /// Fetch multiple shipments in one call while preserving input order.
    ///
    /// Returns `None` for unknown IDs instead of failing the entire request.
    pub fn get_shipments_batch(
        env: Env,
        shipment_ids: Vec<u64>,
    ) -> Result<Vec<Option<Shipment>>, NavinError> {
        require_initialized(&env)?;

        let max_batch = effective_batch_query_limit(&env);
        if shipment_ids.len() > max_batch {
            return Err(NavinError::BatchTooLarge);
        }

        let mut results = Vec::new(&env);
        for shipment_id in shipment_ids.iter() {
            results.push_back(get_shipment_for_read(&env, shipment_id).ok());
        }

        Ok(results)
    }

    /// Get the event count for a shipment.
    /// Returns the number of events emitted for this shipment.
    /// Returns 0 for brand-new shipments or shipments with no events yet.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    ///
    /// # Returns
    /// * `Result<u32, NavinError>` - The number of events emitted for this shipment.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    ///
    /// # Examples
    /// ```rust
    /// // let event_count = contract.get_event_count(&env, 1);
    /// ```
    pub fn get_event_count(env: Env, shipment_id: u64) -> Result<u32, NavinError> {
        require_initialized(&env)?;
        // Verify shipment exists
        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }
        Ok(storage::get_event_count(&env, shipment_id))
    }

    /// Confirm delivery of a shipment.
    /// Only the designated receiver can call this function.
    /// Shipment must be in InTransit or AtCheckpoint status.
    /// Stores the confirmation_hash (hash of proof-of-delivery data) and
    /// transitions the shipment status to Delivered.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `receiver` - Receiver address confirming the delivery.
    /// * `shipment_id` - Identifier of delivered shipment.
    /// * `confirmation_hash` - The proof-of-delivery hash.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful confirmation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    /// * `NavinError::Unauthorized` - If called by an address other than the shipment receiver.
    /// * `NavinError::InvalidHash` - If confirmation_hash is all zeros.
    /// * `NavinError::InvalidStatus` - If shipment is not in a transitable status to Delivered.
    ///
    /// An open dispute must be resolved by an admin or guardian before the
    /// receiver can confirm delivery.
    ///
    /// # Examples
    /// ```rust
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address, BytesN, Vec, Symbol};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient, ShipmentStatus};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// # let admin = Address::generate(&env);
    /// # let token = Address::generate(&env);
    /// # client.initialize(&admin, &token);
    /// # client.add_company(&admin, &admin);
    /// # let carrier = Address::generate(&env);
    /// # client.add_carrier(&admin, &carrier);
    /// # let receiver = Address::generate(&env);
    /// # let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    /// # let milestones: Vec<(Symbol, u32)> = Vec::new(&env);
    /// # let deadline = env.ledger().timestamp() + 86_400;
    /// # let shipment_id = client.create_shipment(&admin, &receiver, &carrier, &data_hash, &milestones, &deadline);
    /// # client.update_status(&carrier, &shipment_id, &ShipmentStatus::InTransit, &BytesN::from_array(&env, &[2u8; 32]));
    /// let pod_hash = BytesN::from_array(&env, &[3u8; 32]); // SHA-256 of proof-of-delivery doc
    ///
    /// // Receiver confirms delivery; escrow is automatically released to the carrier.
    /// client.confirm_delivery(&receiver, &shipment_id, &pod_hash);
    /// ```
    pub fn confirm_delivery(
        env: Env,
        receiver: Address,
        shipment_id: u64,
        confirmation_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        receiver.require_auth();

        // Validate hash before storage
        validation::validate_hash(&confirmation_hash)?;

        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        // Only the designated receiver can confirm delivery
        if shipment.receiver != receiver {
            return Err(NavinError::Unauthorized);
        }
        require_not_finalized(&shipment)?;

        // Receiver confirmation is not a dispute-resolution path.
        if shipment.status != ShipmentStatus::InTransit
            && shipment.status != ShipmentStatus::AtCheckpoint
            && shipment.status != ShipmentStatus::PartiallyDelivered
        {
            return Err(NavinError::InvalidStatus);
        }

        // Validate transition to Delivered
        crate::validate_shipment_transition(&shipment.status, &ShipmentStatus::Delivered)?;

        let now = env.ledger().timestamp();
        let old_status = shipment.status.clone();
        shipment.status = ShipmentStatus::Delivered;
        shipment.updated_at = now;

        storage::decrement_status_count(&env, &old_status);
        storage::increment_status_count(&env, &ShipmentStatus::Delivered);
        storage::set_confirmation_hash(&env, shipment_id, &confirmation_hash);
        storage::decrement_active_shipment_count(&env, &shipment.sender);
        extend_shipment_ttl(&env, shipment_id);

        let remaining_escrow = shipment.escrow_amount;
        if remaining_escrow > 0 {
            // `internal_release_escrow` increments `integration_nonce` once for this call.
            internal_release_escrow(&env, &mut shipment, remaining_escrow)?;
        } else {
            // Increment once per call even when no escrow remains to release (#1356).
            shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);
        }

        finalize_if_settled(&env, &mut shipment);
        persist_shipment(&env, &shipment)?;
        storage::append_status_hash(
            &env,
            shipment_id,
            &ShipmentStatus::Delivered,
            &confirmation_hash,
            &receiver,
        );

        events::emit_delivery_confirmed(&env, shipment_id, &receiver, &confirmation_hash);

        // Reputation: record successful delivery for the carrier
        events::emit_delivery_success(&env, &shipment.carrier, shipment_id, now);

        let total_milestones = shipment.payment_milestones.len();
        let milestones_hit = shipment.paid_milestones.len();
        events::emit_carrier_milestone_rate(
            &env,
            &shipment.carrier,
            shipment_id,
            milestones_hit,
            total_milestones,
        );

        if now > shipment.deadline {
            events::emit_carrier_late_delivery(
                &env,
                &shipment.carrier,
                shipment_id,
                shipment.deadline,
                now,
            );
        } else {
            events::emit_carrier_on_time_delivery(&env, &shipment.carrier, shipment_id);
        }

        events::emit_notification(
            &env,
            &shipment.sender,
            NotificationType::DeliveryConfirmed,
            shipment_id,
            &confirmation_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::DeliveryConfirmed,
            shipment_id,
            &confirmation_hash,
        );

        Ok(())
    }

    /// Confirm a partial delivery and release a bounded escrow percentage.
    ///
    /// The receiver can repeatedly confirm partial delivery slices while the
    /// shipment is in transit/checkpoint/partial states. Each call releases
    /// `release_percent` of `total_escrow`, and cumulative releases are bounded
    /// so they never exceed the escrow initially deposited.
    ///
    /// Each slice's `confirmation_hash` is appended to the shipment's
    /// partial-delivery proof log, so every slice stays verifiable through
    /// [`Self::verify_partial_delivery_proof`]. `DataKey::ConfirmationHash`
    /// is also set to the latest slice's hash, which is what
    /// [`Self::verify_delivery_proof`] checks.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `receiver` - Receiver address confirming the partial delivery.
    /// * `shipment_id` - Identifier of the shipment.
    /// * `confirmation_hash` - The proof-of-delivery hash for this partial confirmation.
    /// * `release_percent` - Percentage of total escrow to release (1-100).
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful partial confirmation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If confirmation_hash is all zeros.
    /// * `NavinError::InvalidAmount` - If release_percent is 0, > 100, would push
    ///   cumulative released percentage (including prior milestones) above 100%,
    ///   or yields a non-positive release amount.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    /// * `NavinError::Unauthorized` - If called by an address other than the shipment receiver.
    /// * `NavinError::InvalidStatus` - If shipment is not in a valid state for partial delivery.
    ///
    /// # Examples
    /// ```rust
    /// // contract.confirm_partial_delivery(&env, &receiver, 1, &hash, 50);
    /// ```
    pub fn confirm_partial_delivery(
        env: Env,
        receiver: Address,
        shipment_id: u64,
        confirmation_hash: BytesN<32>,
        release_percent: u32,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        receiver.require_auth();

        // Validate hash before storage
        validation::validate_hash(&confirmation_hash)?;

        if release_percent == 0 || release_percent > 100 {
            return Err(NavinError::InvalidAmount);
        }

        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;
        if shipment.receiver != receiver {
            return Err(NavinError::Unauthorized);
        }
        require_not_finalized(&shipment)?;

        if shipment.status != ShipmentStatus::InTransit
            && shipment.status != ShipmentStatus::AtCheckpoint
            && shipment.status != ShipmentStatus::PartiallyDelivered
        {
            return Err(NavinError::InvalidStatus);
        }

        // Account for any escrow percentage already released through payment
        // milestones before partial deliveries began.
        let mut milestone_pct_paid: u32 = 0;
        for (m_sym, m_pct) in shipment.payment_milestones.iter() {
            if shipment.paid_milestones.iter().any(|p| p == m_sym) {
                milestone_pct_paid = milestone_pct_paid
                    .checked_add(m_pct)
                    .ok_or(NavinError::ArithmeticError)?;
            }
        }

        let prior_partial_pct = storage::get_partial_delivery_percent(&env, shipment_id);
        let new_partial_pct = prior_partial_pct
            .checked_add(release_percent)
            .ok_or(NavinError::InvalidAmount)?;
        let new_total_pct = milestone_pct_paid
            .checked_add(new_partial_pct)
            .ok_or(NavinError::InvalidAmount)?;
        if new_total_pct > 100 {
            return Err(NavinError::InvalidAmount);
        }

        // When cumulative percentage reaches 100%, sweep all remaining escrow
        // so integer-division rounding dust cannot trap the shipment in
        // `PartiallyDelivered` (matching milestone settlement behavior).
        let release_amount = if new_total_pct == 100 {
            shipment.escrow_amount
        } else {
            checked_mul_div_i128(shipment.total_escrow, release_percent as i128, 100)?
        };
        if release_amount <= 0 || release_amount > shipment.escrow_amount {
            return Err(NavinError::InvalidAmount);
        }

        let old_status = shipment.status.clone();
        shipment.status = if new_total_pct == 100 {
            ShipmentStatus::Delivered
        } else {
            ShipmentStatus::PartiallyDelivered
        };
        shipment.updated_at = env.ledger().timestamp();

        storage::decrement_status_count(&env, &old_status);
        storage::increment_status_count(&env, &shipment.status);
        storage::set_confirmation_hash(&env, shipment_id, &confirmation_hash);
        storage::append_partial_delivery_proof(&env, shipment_id, &confirmation_hash)?;
        storage::set_partial_delivery_percent(&env, shipment_id, new_partial_pct);
        if shipment.status == ShipmentStatus::Delivered {
            storage::decrement_active_shipment_count(&env, &shipment.sender);
        }

        internal_release_escrow(&env, &mut shipment, release_amount)?;
        finalize_if_settled(&env, &mut shipment);
        persist_shipment(&env, &shipment)?;
        extend_shipment_ttl(&env, shipment_id);
        storage::append_status_hash(
            &env,
            shipment_id,
            &shipment.status,
            &confirmation_hash,
            &receiver,
        );

        events::emit_status_updated(
            &env,
            shipment_id,
            &shipment.status,
            &confirmation_hash,
            &receiver,
        );

        // A shipment completed by the final partial release is just as
        // delivered as one completed by `confirm_delivery`, and downstream
        // consumers cannot tell which path produced it. Emitting only
        // `StatusUpdated` here meant a carrier silently lost the reputation
        // credit — and the parties the notification — purely because the escrow
        // was drawn down in slices.
        if shipment.status == ShipmentStatus::Delivered {
            let now = shipment.updated_at;

            events::emit_delivery_confirmed(&env, shipment_id, &receiver, &confirmation_hash);
            events::emit_delivery_success(&env, &shipment.carrier, shipment_id, now);

            let total_milestones = shipment.payment_milestones.len();
            let milestones_hit = shipment.paid_milestones.len();
            events::emit_carrier_milestone_rate(
                &env,
                &shipment.carrier,
                shipment_id,
                milestones_hit,
                total_milestones,
            );

            if now > shipment.deadline {
                events::emit_carrier_late_delivery(
                    &env,
                    &shipment.carrier,
                    shipment_id,
                    shipment.deadline,
                    now,
                );
            } else {
                events::emit_carrier_on_time_delivery(&env, &shipment.carrier, shipment_id);
            }

            events::emit_notification(
                &env,
                &shipment.sender,
                NotificationType::DeliveryConfirmed,
                shipment_id,
                &confirmation_hash,
            );
            events::emit_notification(
                &env,
                &shipment.carrier,
                NotificationType::DeliveryConfirmed,
                shipment_id,
                &confirmation_hash,
            );
        }

        Ok(())
    }

    /// Report a geofence event for a shipment.
    /// Only registered carriers can report geofence events.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `carrier` - Carrier address reporting the event.
    /// * `shipment_id` - ID of the tracked shipment.
    /// * `zone_type` - Type of geofence event crossed.
    /// * `data_hash` - Encrypted off-chain location data representation.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful report tracking.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ContractPaused` - If the contract is paused.
    /// * `NavinError::Unauthorized` - If caller isn't the assigned Carrier.
    /// * `NavinError::CarrierSuspended` - If the assigned carrier is suspended.
    /// * `NavinError::InvalidHash` - If data_hash is all zeros.
    /// * `NavinError::ShipmentNotFound` - If tracking context specifies an invalid shipment.
    /// * `NavinError::ShipmentFinalized` - If the shipment is already finalized.
    /// * `NavinError::GeofenceLimitExceeded` - If the per-shipment geofence event cap
    ///   (`MAX_GEOFENCE_EVENTS_PER_SHIPMENT`) has been reached.
    ///
    /// # Examples
    /// ```rust
    /// // contract.report_geofence_event(&env, &carrier, 1, GeofenceEvent::ZoneEntry, &hash);
    /// ```
    pub fn report_geofence_event(
        env: Env,
        carrier: Address,
        shipment_id: u64,
        zone_type: GeofenceEvent,
        data_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        carrier.require_auth();
        require_role(&env, &carrier, Role::Carrier)?;
        require_active_carrier(&env, &carrier)?;

        // Verify shipment exists and carrier is assigned
        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        // Validate hash before storage
        validation::validate_hash(&data_hash)?;

        if shipment.carrier != carrier {
            return Err(NavinError::Unauthorized);
        }

        // Enforce per-shipment geofence event cap (#1354)
        let current_geofence_count = storage::get_geofence_event_count(&env, shipment_id);
        if current_geofence_count >= types::MAX_GEOFENCE_EVENTS_PER_SHIPMENT {
            return Err(NavinError::GeofenceLimitExceeded);
        }

        events::emit_geofence_event(&env, shipment_id, zone_type, &data_hash, &carrier);
        storage::increment_geofence_event_count(&env, shipment_id);

        Ok(())
    }

    /// Update ETA for a shipment.
    /// Only the designated registered carrier can update ETA.
    /// ETA must be strictly in the future.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `carrier` - Active assigned carrier modifying ETA.
    /// * `shipment_id` - Identifiable tracker mapping to shipment.
    /// * `eta_timestamp` - The estimated timestamp prediction in the future.
    /// * `data_hash` - The mapped hash associated with the update.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful ETA registry.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller isn't the assigned carrier.
    /// * `NavinError::InvalidHash` - If data_hash is all zeros.
    /// * `NavinError::ShipmentNotFound` - If shipment instance targets missing entry.
    /// * `NavinError::InvalidTimestamp` - If provided ETA is strictly in the past or present.
    ///
    /// # Examples
    /// ```rust
    /// // contract.update_eta(&env, &carrier, 1, new_eta, &hash);
    /// ```
    pub fn update_eta(
        env: Env,
        carrier: Address,
        shipment_id: u64,
        eta_timestamp: u64,
        data_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        carrier.require_auth();
        require_role(&env, &carrier, Role::Carrier)?;
        require_active_carrier(&env, &carrier)?;

        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        // Validate hash before storage
        validation::validate_hash(&data_hash)?;

        if shipment.carrier != carrier {
            return Err(NavinError::Unauthorized);
        }

        if eta_timestamp <= env.ledger().timestamp() {
            return Err(NavinError::InvalidTimestamp);
        }

        events::emit_eta_updated(
            &env,
            shipment_id,
            &shipment.status,
            eta_timestamp,
            &data_hash,
            &carrier,
        );

        Ok(())
    }

    /// Record a milestone for a shipment.
    /// Only registered carriers can record milestones.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `carrier` - Assigned carrier address triggering the recording.
    /// * `shipment_id` - ID of the tracked shipment.
    /// * `checkpoint` - Representation of progress milestone achieved.
    /// * `data_hash` - Integrity hash associated with offchain progress indicators.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful tracking record update.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If called by unassigned identity.
    /// * `NavinError::InvalidHash` - If data_hash is all zeros.
    /// * `NavinError::CarrierSuspended` - If the carrier is suspended.
    /// * `NavinError::ShipmentNotFound` - If shipment instance targets missing entry.
    /// * `NavinError::InvalidStatus` - If tracked instance is not `InTransit`.
    ///
    /// # Examples
    /// ```rust
    /// // contract.record_milestone(&env, &carrier, 1, Symbol::new(&env, "warehouse"), &hash);
    /// ```
    pub fn record_milestone(
        env: Env,
        carrier: Address,
        shipment_id: u64,
        checkpoint: Symbol,
        data_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        carrier.require_auth();
        require_role(&env, &carrier, Role::Carrier)?;
        require_active_carrier(&env, &carrier)?;

        // Verify shipment exists, carrier is assigned, and status
        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        // Validate checkpoint symbol
        validation::validate_checkpoint_symbol(&env, &checkpoint)?;

        // Validate hash before storage
        validation::validate_hash(&data_hash)?;

        if shipment.carrier != carrier {
            return Err(NavinError::Unauthorized);
        }

        if shipment.status != ShipmentStatus::InTransit {
            return Err(NavinError::InvalidStatus);
        }

        // Enforce milestone event payload size guard
        let config = config::get_config(&env);
        let current_milestone_count = storage::get_milestone_event_count(&env, shipment_id);
        if current_milestone_count >= config.max_milestones_per_shipment {
            return Err(NavinError::MilestoneLimitExceeded);
        }

        let timestamp = env.ledger().timestamp();

        let _milestone = Milestone {
            shipment_id,
            checkpoint: checkpoint.clone(),
            data_hash: data_hash.clone(),
            timestamp,
            reporter: carrier.clone(),
        };

        // Do NOT store the milestone on-chain
        // Emit the milestone_recorded event (Hash-and-Emit pattern). This also
        // increments the milestone event count used by the payload-size guard
        // above — do not increment it again here, or every milestone would
        // consume two units of the configured budget instead of one.
        events::emit_milestone_recorded(
            &env,
            shipment_id,
            &shipment.status,
            &checkpoint,
            &data_hash,
            &carrier,
        );

        // Mark this checkpoint as recorded so `release_milestone_payment` can
        // require a real checkpoint before a carrier may release its payment.
        env.storage().persistent().set(
            &MilestoneKey::CheckpointRecorded(shipment_id, checkpoint.clone()),
            &true,
        );

        // Check for milestone-based payments
        let mut mut_shipment = shipment;
        let mut found_index = None;
        for (i, milestone) in mut_shipment.payment_milestones.iter().enumerate() {
            if milestone.0 == checkpoint {
                found_index = Some(i);
                break;
            }
        }

        if let Some(idx) = found_index {
            // A milestone is done once it is completed, whether or not it
            // released tokens: an unfunded milestone is completed but never
            // paid (#1461), and must not be recorded a second time either.
            let already_done = mut_shipment.paid_milestones.iter().any(|p| p == checkpoint)
                || mut_shipment
                    .milestones_completed
                    .iter()
                    .any(|c| c == checkpoint);

            if already_done {
                return Err(NavinError::MilestoneAlreadyPaid);
            }

            // Enforce sequential ordering: every earlier payment milestone must
            // already be completed before this one can trigger a payout. This is
            // the same guard release_milestone_payment applies, so a carrier
            // cannot skip ahead through the record-milestone path either.
            if idx > 0 && (mut_shipment.milestones_completed.len() as usize) < idx {
                return Err(NavinError::InvalidStatus);
            }

            let milestone = mut_shipment.payment_milestones.get(idx as u32).unwrap();

            // Always mark the milestone completed: sequential ordering counts
            // `milestones_completed`, so later milestones on an unfunded
            // shipment can still be recorded in order (#1461).
            mut_shipment
                .milestones_completed
                .push_back(checkpoint.clone());

            // Calculate total percentage completed including this one
            let mut total_pct_paid = 0;
            for (m_sym, m_pct) in mut_shipment.payment_milestones.iter() {
                if mut_shipment.milestones_completed.iter().any(|p| p == m_sym) {
                    total_pct_paid += m_pct;
                }
            }

            let release_amount = if total_pct_paid == 100 {
                mut_shipment.escrow_amount
            } else {
                checked_mul_div_i128(mut_shipment.total_escrow, milestone.1 as i128, 100)?
            };

            // Only a milestone that actually releases tokens is "paid": it is
            // listed in `paid_milestones` and emits `milestone_payment_released`.
            // An unfunded milestone stays completed but unpaid (#1461).
            if release_amount > 0 {
                if !mut_shipment.paid_milestones.iter().any(|m| m == checkpoint) {
                    mut_shipment.paid_milestones.push_back(checkpoint.clone());
                }
                events::emit_milestone_payment_released(
                    &env,
                    shipment_id,
                    &checkpoint,
                    release_amount,
                    &mut_shipment.carrier,
                    &mut_shipment.status,
                );
                internal_release_escrow(&env, &mut mut_shipment, release_amount)?;
            }
        }

        finalize_if_settled(&env, &mut mut_shipment);
        persist_shipment(&env, &mut_shipment)?;
        extend_shipment_ttl(&env, shipment_id);

        Ok(())
    }

    /// Record multiple milestones for a shipment in a single atomic transaction.
    /// Allows a carrier to record multiple checkpoints at once, reducing gas costs.
    /// Limit: 10 milestones per batch.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `carrier` - Assigned carrier address triggering the recording.
    /// * `shipment_id` - ID of the tracked shipment.
    /// * `milestones` - Vector of (checkpoint, data_hash) tuples.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful batch recording.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If called by unassigned identity.
    /// * `NavinError::InvalidHash` - If any data_hash is all zeros.
    /// * `NavinError::CarrierSuspended` - If the carrier is suspended.
    /// * `NavinError::ShipmentNotFound` - If shipment instance targets missing entry.
    /// * `NavinError::InvalidStatus` - If tracked instance is not `InTransit`.
    /// * `NavinError::BatchTooLarge` - If more than 10 milestones are submitted.
    ///
    /// # Examples
    /// ```rust
    /// // let milestones = vec![
    /// //     (Symbol::new(&env, "warehouse"), hash1),
    /// //     (Symbol::new(&env, "port"), hash2),
    /// // ];
    /// // contract.record_milestones_batch(&env, &carrier, 1, milestones);
    /// ```
    pub fn record_milestones_batch(
        env: Env,
        carrier: Address,
        shipment_id: u64,
        milestones: Vec<(Symbol, BytesN<32>)>,
    ) -> Result<Vec<i128>, NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        carrier.require_auth();
        require_role(&env, &carrier, Role::Carrier)?;
        require_active_carrier(&env, &carrier)?;

        // Validate batch size
        let config = config::get_config(&env);
        if milestones.len() > config.batch_operation_limit {
            return Err(NavinError::BatchTooLarge);
        }

        // Validate all hashes in milestones
        for (_, hash) in &milestones {
            validation::validate_hash(&hash)?;
        }

        // Verify shipment exists, carrier is assigned, and status
        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        if shipment.carrier != carrier {
            return Err(NavinError::Unauthorized);
        }

        if shipment.status != ShipmentStatus::InTransit {
            return Err(NavinError::InvalidStatus);
        }

        // Validate all milestones before committing any (atomic operation)
        // This ensures that if any milestone is invalid, none are committed
        for milestone_tuple in milestones.iter() {
            let data_hash = &milestone_tuple.1;

            // Validate hash
            validation::validate_hash(data_hash)?;
        }

        // Reject already-paid checkpoints and payment checkpoints repeated in
        // this batch so duplicates fail atomically with MilestoneAlreadyPaid.
        let mut seen_payment_checkpoints: Vec<Symbol> = Vec::new(&env);
        for (checkpoint, _) in milestones.iter() {
            // Completed-but-unpaid (unfunded) milestones count as done too (#1461).
            let already_paid = shipment
                .paid_milestones
                .iter()
                .any(|paid| paid == checkpoint)
                || shipment
                    .milestones_completed
                    .iter()
                    .any(|done| done == checkpoint);
            if already_paid {
                return Err(NavinError::MilestoneAlreadyPaid);
            }

            let is_payment_checkpoint = shipment
                .payment_milestones
                .iter()
                .any(|(payment_checkpoint, _)| payment_checkpoint == checkpoint);
            if is_payment_checkpoint {
                if seen_payment_checkpoints
                    .iter()
                    .any(|seen| seen == checkpoint)
                {
                    return Err(NavinError::MilestoneAlreadyPaid);
                }
                seen_payment_checkpoints.push_back(checkpoint.clone());
            }
        }

        // Enforce milestone event payload size guard
        let config = config::get_config(&env);
        let current_milestone_count = storage::get_milestone_event_count(&env, shipment_id);
        let new_milestones = milestones.len();
        if current_milestone_count
            .checked_add(new_milestones)
            .ok_or(NavinError::ArithmeticError)?
            > config.max_milestones_per_shipment
        {
            return Err(NavinError::MilestoneLimitExceeded);
        }

        // All validations passed, now process each milestone
        let timestamp = env.ledger().timestamp();
        let mut mut_shipment = shipment;
        // #696 — per-milestone release amounts (0 for milestones that carry
        // no payment), mirroring the Vec<T> convention used by the other batch
        // entry points (e.g. create_shipments_batch).
        let mut release_amounts: Vec<i128> = Vec::new(&env);

        for milestone_tuple in milestones.iter() {
            let checkpoint = milestone_tuple.0.clone();
            let data_hash = milestone_tuple.1.clone();

            let _milestone = Milestone {
                shipment_id,
                checkpoint: checkpoint.clone(),
                data_hash: data_hash.clone(),
                timestamp,
                reporter: carrier.clone(),
            };

            // Emit one event per milestone (Hash-and-Emit pattern). This also
            // increments the milestone event count used by the payload-size
            // guard above — do not increment it again here.
            events::emit_milestone_recorded(
                &env,
                shipment_id,
                &mut_shipment.status,
                &checkpoint,
                &data_hash,
                &carrier,
            );

            // Check for milestone-based payments
            let mut found_index = None;
            for (i, payment_milestone) in mut_shipment.payment_milestones.iter().enumerate() {
                if payment_milestone.0 == checkpoint {
                    found_index = Some(i);
                    break;
                }
            }

            let mut released_this_milestone: i128 = 0;

            if let Some(idx) = found_index {
                // Enforce sequential ordering, matching release_milestone_payment
                // and record_milestone: payment milestone `idx` can only pay out
                // once all `idx` earlier payment milestones are completed. Within
                // a batch, earlier milestones processed in this same call count,
                // since each completed one is pushed to milestones_completed below.
                if idx > 0 && (mut_shipment.milestones_completed.len() as usize) < idx {
                    return Err(NavinError::InvalidStatus);
                }

                let payment_milestone = mut_shipment.payment_milestones.get(idx as u32).unwrap();

                // Always mark completed so sequential ordering keeps working on
                // unfunded shipments; only a real release marks it paid (#1461).
                mut_shipment
                    .milestones_completed
                    .push_back(checkpoint.clone());

                // #697 — recompute total percentage paid including this
                // milestone. When it reaches 100%, release whatever
                // escrow actually remains rather than the percentage-
                // computed share: integer division in the per-milestone
                // calculation below can leave 1-unit dust in escrow that
                // would otherwise never be swept, permanently blocking
                // finalize_if_settled's `escrow_amount == 0` check. This
                // matches the dust-sweep already done by the
                // single-milestone record_milestone path.
                let mut total_pct_paid: u32 = 0;
                for (m_sym, m_pct) in mut_shipment.payment_milestones.iter() {
                    if mut_shipment.milestones_completed.iter().any(|p| p == m_sym) {
                        total_pct_paid += m_pct;
                    }
                }

                let release_amount = if total_pct_paid == 100 {
                    mut_shipment.escrow_amount
                } else {
                    checked_mul_div_i128(
                        mut_shipment.total_escrow,
                        payment_milestone.1 as i128,
                        100,
                    )?
                };

                if release_amount > 0 {
                    if !mut_shipment.paid_milestones.iter().any(|m| m == checkpoint) {
                        mut_shipment.paid_milestones.push_back(checkpoint.clone());
                    }
                    events::emit_milestone_payment_released(
                        &env,
                        shipment_id,
                        &checkpoint,
                        release_amount,
                        &mut_shipment.carrier,
                        &mut_shipment.status,
                    );
                    internal_release_escrow(&env, &mut mut_shipment, release_amount)?;
                    released_this_milestone = release_amount;
                }
            }

            release_amounts.push_back(released_this_milestone);
        }

        finalize_if_settled(&env, &mut mut_shipment);
        persist_shipment(&env, &mut_shipment)?;
        extend_shipment_ttl(&env, shipment_id);

        Ok(release_amounts)
    }

    /// Explicitly release a partial escrow payment for a specific milestone.
    ///
    /// Only the assigned carrier or the admin can call this. The shipment
    /// must be `InTransit` or `Delivered` (payment release only makes sense
    /// while escrow is active and un-frozen; it is rejected on `Created`,
    /// `Disputed`, `Cancelled` and `PartiallyRefunded`). A carrier caller
    /// additionally must have actually recorded this milestone's checkpoint
    /// via `record_milestone` first; the admin may release without a
    /// recorded checkpoint, as a manual override.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Identity triggering the release (Carrier or Admin).
    /// * `shipment_id` - ID of the target shipment.
    /// * `milestone_name` - symbolic name of the milestone to pay.
    pub fn release_milestone_payment(
        env: Env,
        caller: Address,
        shipment_id: u64,
        milestone_name: Symbol,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;
        require_not_finalized(&shipment)?;

        let admin = storage::get_admin(&env);
        if caller != shipment.carrier && caller != admin {
            return Err(NavinError::Unauthorized);
        }

        // Only a shipment that is actively moving (or has arrived, with a
        // settlement still pending) can have a milestone payment released.
        // In particular this blocks Created (nothing happened yet) and
        // Disputed (escrow is explicitly frozen for arbitration).
        if !matches!(
            shipment.status,
            ShipmentStatus::InTransit | ShipmentStatus::Delivered
        ) {
            return Err(NavinError::InvalidStatus);
        }

        if caller == shipment.carrier {
            require_active_carrier(&env, &caller)?;

            // The carrier must have actually recorded this checkpoint via
            // `record_milestone` before it can be paid out; the admin may
            // override this requirement.
            let recorded: bool = env
                .storage()
                .persistent()
                .get(&MilestoneKey::CheckpointRecorded(
                    shipment_id,
                    milestone_name.clone(),
                ))
                .unwrap_or(false);
            if !recorded {
                return Err(NavinError::InvalidStatus);
            }
        }

        // Check if milestone exists in payment_milestones
        let mut milestone_idx = None;
        for (i, ms) in shipment.payment_milestones.iter().enumerate() {
            if ms.0 == milestone_name {
                milestone_idx = Some(i);
                break;
            }
        }

        let idx = milestone_idx.ok_or(NavinError::InvalidShipmentInput)?;

        // Check if already in milestones_completed
        let mut already_completed = false;
        for ms in shipment.milestones_completed.iter() {
            if ms == milestone_name {
                already_completed = true;
                break;
            }
        }

        if already_completed {
            return Err(NavinError::MilestoneAlreadyPaid);
        }

        // Enforce sequential ordering: all prior milestones must be paid first.
        if idx > 0 {
            let completed_count = shipment.milestones_completed.len() as usize;
            if completed_count < idx {
                return Err(NavinError::InvalidStatus);
            }
        }

        let ms_config = shipment.payment_milestones.get(idx as u32).unwrap();

        // Calculate total percentage paid including this one to handle rounding on last milestone
        let mut total_pct_paid = 0;
        for (m_sym, m_pct) in shipment.payment_milestones.iter() {
            if shipment.milestones_completed.iter().any(|p| p == m_sym) || m_sym == milestone_name {
                total_pct_paid += m_pct;
            }
        }

        let release_amount = if total_pct_paid == 100 {
            shipment.escrow_amount
        } else {
            checked_mul_div_i128(shipment.total_escrow, ms_config.1 as i128, 100)?
        };

        // Always mark the milestone completed so sequential ordering keeps
        // working on unfunded shipments; only a real release marks it paid
        // and emits `milestone_payment_released` (#1461).
        shipment
            .milestones_completed
            .push_back(milestone_name.clone());

        if release_amount > 0 {
            // Keep paid_milestones in sync for backward compatibility
            let mut in_paid = false;
            for ms in shipment.paid_milestones.iter() {
                if ms == milestone_name {
                    in_paid = true;
                    break;
                }
            }
            if !in_paid {
                shipment.paid_milestones.push_back(milestone_name.clone());
            }

            events::emit_milestone_payment_released(
                &env,
                shipment_id,
                &milestone_name,
                release_amount,
                &shipment.carrier,
                &shipment.status,
            );
            internal_release_escrow(&env, &mut shipment, release_amount)?;
        }

        finalize_if_settled(&env, &mut shipment);
        persist_shipment(&env, &shipment)?;
        extend_shipment_ttl(&env, shipment_id);

        Ok(())
    }

    /// Extend the TTL of a shipment's persistent storage entries.
    ///
    /// Permissionless: any caller may renew a live or archived shipment so
    /// operators can keep long-lived records from expiring.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - Shipment ID to renew TTL.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on success.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If no live or archived shipment exists for `shipment_id`.
    ///
    /// # Examples
    /// ```rust
    /// // contract.extend_shipment_ttl(env, 1);
    /// ```
    pub fn extend_shipment_ttl(env: Env, shipment_id: u64) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_shipment_exists(&env, shipment_id)?;
        extend_shipment_ttl(&env, shipment_id);
        Ok(())
    }

    /// Cancel a shipment before it is delivered.
    /// Only the Company (sender) or Admin can cancel.
    /// Shipment must not be Delivered or Disputed.
    /// If escrow exists, triggers automatic refund to the Company.
    /// Emits `shipment_cancelled` and a `StatusChanged` notification (carrying
    /// `reason_hash`) to the receiver and the carrier, with or without escrow.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Executing Company or Admin address.
    /// * `shipment_id` - ID specifying cancelled shipment instance.
    /// * `reason_hash` - The mapped hash associated to the cancellation context.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on cancellation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If reason_hash is all zeros.
    /// * `NavinError::ShipmentNotFound` - If tracking context is invalid list element.
    /// * `NavinError::Unauthorized` - If called by unauthorized accounts.
    /// * `NavinError::ShipmentAlreadyCompleted` - If tracking context specified reached terminal states.
    ///
    /// # Examples
    /// ```rust
    /// // contract.cancel_shipment(&env, &admin, 1, &hash);
    /// ```
    pub fn cancel_shipment(
        env: Env,
        caller: Address,
        shipment_id: u64,
        reason_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        // Validate hash before storage
        validation::validate_hash(&reason_hash)?;

        let admin = storage::get_admin(&env);
        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        if caller != shipment.sender && caller != admin {
            return Err(NavinError::Unauthorized);
        }

        // Check for suspension if caller is the sender (company)
        if caller == shipment.sender {
            require_active_company(&env, &caller)?;
        }

        match shipment.status {
            ShipmentStatus::Delivered | ShipmentStatus::Disputed => {
                return Err(NavinError::ShipmentAlreadyCompleted);
            }
            _ => {}
        }

        let escrow_amount = shipment.escrow_amount;

        if escrow_amount > 0 {
            let destination = shipment.sender.clone();
            settle_escrow(
                &env,
                &mut shipment,
                &destination,
                SettlementOperation::Refund,
                ShipmentStatus::Cancelled,
            )?;
        } else {
            apply_settlement_status(&env, &mut shipment, ShipmentStatus::Cancelled)?;
        }

        events::emit_shipment_cancelled(&env, shipment_id, &caller, &reason_hash);
        // Notify the parties who were not necessarily the canceller: the
        // receiver awaiting the goods and the carrier who may be en route.
        events::emit_notification(
            &env,
            &shipment.receiver,
            NotificationType::StatusChanged,
            shipment_id,
            &reason_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::StatusChanged,
            shipment_id,
            &reason_hash,
        );

        Ok(())
    }

    /// Emergency admin-only force-cancel for a shipment.
    ///
    /// This is a privileged override that bypasses the normal cancellation rules.
    /// It can cancel a shipment in **any non-terminal state** (including Disputed),
    /// and it requires a mandatory, non-zero `reason_hash` to ensure an immutable
    /// audit trail is always present.
    ///
    /// Escrow behaviour is deterministic:
    /// - If escrow is held, the full remaining balance is refunded to the company
    ///   via the token contract before the shipment is marked Cancelled.
    /// - If no escrow is held, the shipment is cancelled with no token transfer.
    ///
    /// Emits `shipment_cancelled`, `force_cancelled`, and a `StatusChanged`
    /// notification (carrying `reason_hash`) to the sender, receiver and carrier.
    ///
    /// Only the single admin or a multi-sig admin (via `propose_action` /
    /// `approve_action`) may call this function directly. Regular companies and
    /// carriers are rejected with `Unauthorized`.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Admin address executing the force-cancel.
    /// * `shipment_id` - ID of the shipment to force-cancel.
    /// * `reason_hash` - Mandatory SHA-256 hash of the off-chain reason document.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on success.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - Contract not initialized.
    /// * `NavinError::ContractPaused` - Contract is paused.
    /// * `NavinError::Unauthorized` - Caller is not the admin.
    /// * `NavinError::ForceCancelReasonHashMissing` - `reason_hash` is all zeros.
    /// * `NavinError::ShipmentNotFound` - Shipment does not exist.
    /// * `NavinError::ShipmentFinalized` - Shipment is already finalized.
    /// * `NavinError::ShipmentAlreadyCompleted` - Shipment is already Delivered or Cancelled.
    ///
    /// # Examples
    /// ```rust
    /// // contract.force_cancel_shipment(&env, &admin, 1, &reason_hash);
    /// ```
    pub fn force_cancel_shipment(
        env: Env,
        admin: Address,
        shipment_id: u64,
        reason_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        // Strict admin-only gate — no company/carrier bypass.
        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        // Reason hash is mandatory and must be non-zero.
        validation::validate_hash(&reason_hash)
            .map_err(|_| NavinError::ForceCancelReasonHashMissing)?;

        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        // Terminal states cannot be force-cancelled.
        match shipment.status {
            ShipmentStatus::Delivered | ShipmentStatus::Cancelled => {
                return Err(NavinError::ShipmentAlreadyCompleted);
            }
            _ => {}
        }

        let old_status = shipment.status.clone();
        let escrow_amount = shipment.escrow_amount;

        let destination = shipment.sender.clone();
        settle_escrow(
            &env,
            &mut shipment,
            &destination,
            SettlementOperation::Refund,
            ShipmentStatus::Cancelled,
        )?;

        // Emit shipment_cancelled for event-topic consistency (all Cancelled transitions).
        events::emit_shipment_cancelled(&env, shipment_id, &admin, &reason_hash);

        // Emit the dedicated force-cancel event — distinct from shipment_cancelled.
        events::emit_force_cancelled(&env, shipment_id, &admin, &reason_hash, escrow_amount);

        // The admin acted on behalf of the platform, so every party —
        // including the sender — is notified of the cancellation.
        events::emit_notification(
            &env,
            &shipment.sender,
            NotificationType::StatusChanged,
            shipment_id,
            &reason_hash,
        );
        events::emit_notification(
            &env,
            &shipment.receiver,
            NotificationType::StatusChanged,
            shipment_id,
            &reason_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::StatusChanged,
            shipment_id,
            &reason_hash,
        );

        let _ = old_status;
        Ok(())
    }

    /// Upgrade the contract to a new WASM implementation.
    /// Only the admin can trigger upgrades. State is preserved.
    ///
    /// Version transitions are sequential only: `target_version` must be
    /// exactly `current_version + 1`. Rollback and skip-version migrations
    /// are not supported.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the upgrade.
    /// * `new_wasm_hash` - Hash pointer to the new WASM instance loaded on network.
    /// * `target_version` - Next contract version; must equal current version + 1.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful deployment upgrade instance.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller isn't contract admin instance.
    /// * `NavinError::InvalidHash` - If new_wasm_hash is all zeros.
    /// * `NavinError::InvalidMigrationEdge` - If target_version is not current + 1.
    /// * `NavinError::CounterOverflow` - If total tracking version identifier pointer triggers overflow.
    ///
    /// # Examples
    /// ```rust
    /// // contract.upgrade(env, admin, new_wasm_hash);
    /// ```
    pub fn upgrade(
        env: Env,
        admin: Address,
        new_wasm_hash: BytesN<32>,
        target_version: u32,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        admin.require_auth();

        // Validate hash before storage
        validation::validate_hash(&new_wasm_hash)?;

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        let current_version = storage::get_version(&env);

        // Only sequential forward upgrades (current + 1) are permitted.
        if !is_allowed_migration(current_version, target_version) {
            return Err(NavinError::InvalidMigrationEdge);
        }

        let shipment_count = storage::get_shipment_counter(&env);

        let report = MigrationReport {
            current_version,
            target_version,
            affected_shipments: shipment_count,
        };

        storage::set_version(&env, target_version);
        events::emit_contract_upgraded(&env, &admin, &new_wasm_hash, target_version);
        events::emit_migration_report(&env, &report);

        env.deployer().update_current_contract_wasm(new_wasm_hash);

        Ok(())
    }

    /// Read-only dry-run for a proposed sequential upgrade (`target == current + 1`).
    ///
    /// Rollback and skip-version migrations are not supported and return
    /// `InvalidMigrationEdge`. There is no runtime-configurable exception list.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `target_version` - The version to simulate migrating to; must be current + 1.
    ///
    /// # Returns
    /// * `Result<MigrationReport, NavinError>` - Summary of the migration impact.
    pub fn dry_run_migration(env: Env, target_version: u32) -> Result<MigrationReport, NavinError> {
        require_initialized(&env)?;

        let current_version = storage::get_version(&env);

        if !is_allowed_migration(current_version, target_version) {
            return Err(NavinError::InvalidMigrationEdge);
        }

        let shipment_count = storage::get_shipment_counter(&env);

        Ok(MigrationReport {
            current_version,
            target_version,
            affected_shipments: shipment_count,
        })
    }

    /// Release escrowed funds to the carrier after delivery confirmation.
    /// Only the receiver or admin can trigger release.
    /// Shipment must be in Delivered status.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Originating user triggering escrow delivery (receiver/admin).
    /// * `shipment_id` - Tracking assignment associated with delivery payload instances.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful asset delivery.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If tracking context specifies an invalid shipment.
    /// * `NavinError::Unauthorized` - If caller isn't receiver or admin.
    /// * `NavinError::InvalidStatus` - If contract expects specific lifecycle constraint and differs.
    /// * `NavinError::InsufficientFunds` - If payload is fully released and balances are zeroed out.
    ///
    /// # Examples
    /// ```rust
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address, BytesN, Vec, Symbol};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient, ShipmentStatus};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// # let admin = Address::generate(&env);
    /// # let token = Address::generate(&env);
    /// # client.initialize(&admin, &token);
    /// # client.add_company(&admin, &admin);
    /// # let carrier = Address::generate(&env);
    /// # client.add_carrier(&admin, &carrier);
    /// # let receiver = Address::generate(&env);
    /// # let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    /// # let milestones: Vec<(Symbol, u32)> = Vec::new(&env);
    /// # let deadline = env.ledger().timestamp() + 86_400;
    /// # let shipment_id = client.create_shipment(&admin, &receiver, &carrier, &data_hash, &milestones, &deadline);
    /// # client.update_status(&carrier, &shipment_id, &ShipmentStatus::InTransit, &BytesN::from_array(&env, &[2u8; 32]));
    /// # client.confirm_delivery(&receiver, &shipment_id, &BytesN::from_array(&env, &[3u8; 32]));
    /// // Manually release any remaining escrow to the carrier after delivery is confirmed.
    /// client.release_escrow(&receiver, &shipment_id);
    /// ```
    pub fn release_escrow(env: Env, caller: Address, shipment_id: u64) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        with_reentrancy_lock(&env, || {
            let admin = storage::get_admin(&env);
            let mut shipment =
                storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

            require_not_finalized(&shipment)?;

            if caller != shipment.receiver && caller != admin {
                return Err(NavinError::Unauthorized);
            }

            if shipment.status != ShipmentStatus::Delivered {
                return Err(NavinError::InvalidStatus);
            }

            let escrow_amount = shipment.escrow_amount;
            if escrow_amount == 0 {
                return Err(NavinError::InsufficientFunds);
            }

            let destination = shipment.carrier.clone();
            settle_escrow(
                &env,
                &mut shipment,
                &destination,
                SettlementOperation::Release,
                ShipmentStatus::Delivered,
            )?;

            events::emit_notification(
                &env,
                &shipment.sender,
                NotificationType::EscrowReleased,
                shipment_id,
                &BytesN::from_array(&env, &[0u8; 32]),
            );
            events::emit_notification(
                &env,
                &shipment.carrier,
                NotificationType::EscrowReleased,
                shipment_id,
                &BytesN::from_array(&env, &[0u8; 32]),
            );

            Ok(())
        })
    }

    /// Refund escrowed funds to the company if shipment is cancelled.
    /// Only the sender (Company) or admin can trigger refund.
    /// Shipment must be in Created or Cancelled status.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Reference mapping handler execution triggers for scope access control checks.
    /// * `shipment_id` - Identification marker mapping.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful refund sequence generation.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If valid identifiers track undefined mappings instances.
    /// * `NavinError::Unauthorized` - If execution identity doesn't resolve matching configurations contexts mappings.
    /// * `NavinError::InvalidStatus` - If mapping resolves illegal flow mappings configuration combinations triggers.
    /// * `NavinError::InsufficientFunds` - If token escrow state points map uninitialized quantities values scope checks.
    ///
    /// # Examples
    /// ```rust
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address, BytesN, Vec, Symbol};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// # let admin = Address::generate(&env);
    /// # let token = Address::generate(&env);
    /// # client.initialize(&admin, &token);
    /// # client.add_company(&admin, &admin);
    /// # let carrier = Address::generate(&env);
    /// # client.add_carrier(&admin, &carrier);
    /// # let receiver = Address::generate(&env);
    /// # let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    /// # let milestones: Vec<(Symbol, u32)> = Vec::new(&env);
    /// # let deadline = env.ledger().timestamp() + 86_400;
    /// # let shipment_id = client.create_shipment(&admin, &receiver, &carrier, &data_hash, &milestones, &deadline);
    /// // Refund escrow back to the company when the shipment is in Created or Cancelled state.
    /// client.refund_escrow(&admin, &shipment_id);
    /// ```
    pub fn refund_escrow(env: Env, caller: Address, shipment_id: u64) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        with_reentrancy_lock(&env, || {
            let admin = storage::get_admin(&env);
            let mut shipment =
                storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

            if caller != shipment.sender && caller != admin {
                return Err(NavinError::Unauthorized);
            }

            require_not_finalized(&shipment)?;

            // Check for suspension if caller is the sender (company)
            if caller == shipment.sender {
                require_active_company(&env, &caller)?;
            }

            if shipment.status != ShipmentStatus::Created
                && shipment.status != ShipmentStatus::Cancelled
            {
                return Err(NavinError::InvalidStatus);
            }

            let escrow_amount = shipment.escrow_amount;
            if escrow_amount == 0 {
                return Err(NavinError::InsufficientFunds);
            }

            // #1373 — settle_escrow moves a Created shipment to Cancelled,
            // but only the status-transition emitters (cancel_shipment,
            // force_cancel_shipment, check_deadline, RefundToCompany) also
            // emit shipment_cancelled. Capture the pre-settlement status so
            // we emit it once here too, but only when this call is what
            // actually caused the Created -> Cancelled transition — not
            // when the shipment was already Cancelled and only its escrow
            // is being refunded.
            let was_already_cancelled = shipment.status == ShipmentStatus::Cancelled;

            let destination = shipment.sender.clone();
            settle_escrow(
                &env,
                &mut shipment,
                &destination,
                SettlementOperation::Refund,
                ShipmentStatus::Cancelled,
            )?;

            if !was_already_cancelled {
                let empty_reason_hash = BytesN::from_array(&env, &[0u8; 32]);
                events::emit_shipment_cancelled(
                    &env,
                    shipment_id,
                    &caller,
                    &empty_reason_hash,
                );
            }

            Ok(())
        })
    }

    /// Raise a dispute for a shipment.
    /// Only the sender, receiver, or carrier can raise a dispute.
    /// Shipment must not be Cancelled or already Disputed.
    ///
    /// # Arguments
    /// * `env` - Execution environment tracking context.
    /// * `caller` - Identity specifying resolution event raising instances configuration contexts.
    /// * `shipment_id` - Object tracker index identifying execution scope handlers.
    /// * `reason_hash` - Encoded offchain metadata representation parameter validation identifier limits strings pointers.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful dispute registry logging.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If reason_hash is all zeros.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    /// * `NavinError::Unauthorized` - If caller is not involved in the shipment.
    /// * `NavinError::ShipmentAlreadyCompleted` - If shipment is already completed.
    ///
    /// # Examples
    /// ```rust
    /// ```rust,no_run
    /// # use soroban_sdk::{Env, Address, BytesN, Vec, Symbol};
    /// # use soroban_sdk::testutils::Address as _;
    /// # use shipment::{NavinShipment, NavinShipmentClient, ShipmentStatus};
    /// # let env = Env::default();
    /// # env.mock_all_auths();
    /// # let contract_id = env.register(NavinShipment, ());
    /// # let client = NavinShipmentClient::new(&env, &contract_id);
    /// # let admin = Address::generate(&env);
    /// # let token = Address::generate(&env);
    /// # client.initialize(&admin, &token);
    /// # client.add_company(&admin, &admin);
    /// # let carrier = Address::generate(&env);
    /// # client.add_carrier(&admin, &carrier);
    /// # let receiver = Address::generate(&env);
    /// # let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    /// # let milestones: Vec<(Symbol, u32)> = Vec::new(&env);
    /// # let deadline = env.ledger().timestamp() + 86_400;
    /// # let shipment_id = client.create_shipment(&admin, &receiver, &carrier, &data_hash, &milestones, &deadline);
    /// # client.update_status(&carrier, &shipment_id, &ShipmentStatus::InTransit, &BytesN::from_array(&env, &[2u8; 32]));
    /// let reason_hash = BytesN::from_array(&env, &[4u8; 32]); // SHA-256 of dispute reason doc
    ///
    /// // Receiver raises a dispute; escrow is frozen until admin resolves it.
    /// client.raise_dispute(&receiver, &shipment_id, &reason_hash);
    /// ```
    ///
    /// Helper function that opens a dispute on a shipment.
    /// This encapsulates the common logic shared by raise_dispute, update_status,
    /// and the auto-dispute branch in report_condition_breach.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment` - The shipment to transition to Disputed status.
    /// * `caller` - Address that triggered the dispute (for event emission).
    /// * `reason_hash` - Hash of the dispute reason or breach data.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if the dispute was successfully opened.
    ///
    /// # Errors
    /// * `NavinError::InvalidStatus` - If the transition to Disputed is not valid.
    fn open_dispute(
        env: &Env,
        mut shipment: Shipment,
        caller: &Address,
        reason_hash: &BytesN<32>,
    ) -> Result<(), NavinError> {
        let old_status = shipment.status.clone();

        // Validate the transition to Disputed status
        validate_shipment_transition(&old_status, &ShipmentStatus::Disputed)?;

        shipment.status = ShipmentStatus::Disputed;
        shipment.updated_at = env.ledger().timestamp();
        shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);

        // Persist the shipment with validation
        persist_shipment(env, &shipment)?;

        // Update status counters
        storage::decrement_status_count(env, &old_status);
        storage::increment_status_count(env, &ShipmentStatus::Disputed);
        storage::increment_total_disputes(env);

        // Set escrow freeze reason
        storage::set_escrow_freeze_reason(
            env,
            shipment.id,
            &crate::types::EscrowFreezeReason::DisputeRaised,
        );

        extend_shipment_ttl(env, shipment.id);

        // Emit events
        events::emit_dispute_raised(env, shipment.id, caller, reason_hash);
        events::emit_escrow_frozen(
            env,
            shipment.id,
            crate::types::EscrowFreezeReason::DisputeRaised,
            caller,
        );

        // Notify all parties
        events::emit_notification(
            env,
            &shipment.sender,
            NotificationType::DisputeRaised,
            shipment.id,
            reason_hash,
        );
        events::emit_notification(
            env,
            &shipment.receiver,
            NotificationType::DisputeRaised,
            shipment.id,
            reason_hash,
        );
        events::emit_notification(
            env,
            &shipment.carrier,
            NotificationType::DisputeRaised,
            shipment.id,
            reason_hash,
        );

        Ok(())
    }

    /// Raise a dispute on a shipment. Callable by the sender, receiver, or carrier.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not sender, receiver, or carrier.
    /// * `NavinError::CompanySuspended` - If caller is the sender and the company is suspended.
    /// * `NavinError::CarrierSuspended` - If caller is the carrier and the carrier is suspended.
    /// * `NavinError::ShipmentAlreadyCompleted` - If shipment is already Cancelled or Disputed.
    pub fn raise_dispute(
        env: Env,
        caller: Address,
        shipment_id: u64,
        reason_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        caller.require_auth();

        // Validate hash before storage
        validation::validate_hash(&reason_hash)?;

        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        if caller != shipment.sender && caller != shipment.receiver && caller != shipment.carrier {
            return Err(NavinError::Unauthorized);
        }

        // Check for suspension if caller is the sender (company)
        if caller == shipment.sender {
            require_active_company(&env, &caller)?;
        }

        // #1366 — report_condition_breach already required an active carrier
        // precisely so a suspended carrier couldn't fabricate a breach to
        // auto-open a dispute and freeze escrow. raise_dispute let a
        // suspended carrier reach the exact same outcome directly, since it
        // only checked the sender's suspension state. Apply the same guard
        // here when the caller is the shipment's carrier.
        if caller == shipment.carrier {
            require_active_carrier(&env, &caller)?;
        }

        if shipment.status == ShipmentStatus::Cancelled
            || shipment.status == ShipmentStatus::Disputed
        {
            return Err(NavinError::ShipmentAlreadyCompleted);
        }

        // Use the centralized open_dispute helper
        Self::open_dispute(&env, shipment, &caller, &reason_hash)
    }

    /// Resolve a shipment dispute. Only the admin can call this.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin address.
    /// * `shipment_id` - ID of the shipment.
    /// * `resolution` - Target resolution (Release to Carrier or Refund to Company).
    /// * `reason_hash` - SHA-256 hash of the off-chain justification document.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully resolved.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If the shipment doesn't exist.
    /// * `NavinError::Unauthorized` - If called by a non-admin.
    /// * `NavinError::InvalidHash` - If reason_hash is all zeros.
    pub fn resolve_dispute(
        env: Env,
        admin: Address,
        shipment_id: u64,
        resolution: DisputeResolution,
        reason_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        require_admin_or_guardian(&env, &admin)?;

        // Reason hash is mandatory; use a specific error rather than the generic InvalidHash.
        if reason_hash.to_array().iter().all(|&b| b == 0) {
            return Err(NavinError::DisputeReasonHashMissing);
        }

        // Idempotency: reject duplicate (shipment_id, resolution, reason_hash) within the window.
        let mut payload = soroban_sdk::Bytes::new(&env);
        payload.append(&soroban_sdk::Bytes::from_array(
            &env,
            &shipment_id.to_be_bytes(),
        ));
        payload.append(&resolution.clone().to_xdr(&env));
        payload.append(&reason_hash.clone().into());
        check_idempotency(&env, payload)?;

        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        if shipment.status != ShipmentStatus::Disputed {
            return Err(NavinError::InvalidStatus);
        }

        // #695 — a dispute can legitimately be raised (and need resolving)
        // after escrow has already been fully released via milestone
        // payments, so zero escrow must not block resolution: the status
        // transition below still needs to happen, just with no token
        // transfer/settlement to perform.
        let escrow_amount = shipment.escrow_amount;
        let carrier_share = escrow_amount / 2;
        let company_share = escrow_amount - carrier_share;

        // Resolve recipient/status per resolution; PartialRefund produces PartiallyRefunded via split amounts / partial flag (issue #783)
        let next_status = match resolution {
            DisputeResolution::ReleaseToCarrier => ShipmentStatus::Delivered,
            DisputeResolution::RefundToCompany => ShipmentStatus::Cancelled,
            DisputeResolution::PartialRefund => ShipmentStatus::PartiallyRefunded,
        };

        // #695 — nothing to move on-chain when escrow is already zero (e.g.
        // fully released via milestone payments before the dispute was
        // raised); skip settlement/transfer entirely and just apply the
        // status transition below.
        if escrow_amount > 0 {
            match resolution {
                DisputeResolution::ReleaseToCarrier => {
                    let recipient = shipment.carrier.clone();
                    settle_escrow_amount(
                        &env,
                        &mut shipment,
                        &recipient,
                        SettlementOperation::Release,
                        escrow_amount,
                        &next_status,
                    )?;
                }
                DisputeResolution::RefundToCompany => {
                    let recipient = shipment.sender.clone();
                    settle_escrow_amount(
                        &env,
                        &mut shipment,
                        &recipient,
                        SettlementOperation::Refund,
                        escrow_amount,
                        &next_status,
                    )?;
                }
                DisputeResolution::PartialRefund => {
                    // Arbiter-provided partial flag: split escrow evenly between carrier and company.
                    // This creates two on-chain transfers and produces the previously-unreachable PartiallyRefunded status.
                    if carrier_share > 0 {
                        let recipient = shipment.carrier.clone();
                        settle_escrow_amount(
                            &env,
                            &mut shipment,
                            &recipient,
                            SettlementOperation::Release,
                            carrier_share,
                            &next_status,
                        )?;
                    }
                    if company_share > 0 {
                        let recipient = shipment.sender.clone();
                        settle_escrow_amount(
                            &env,
                            &mut shipment,
                            &recipient,
                            SettlementOperation::Refund,
                            company_share,
                            &next_status,
                        )?;
                    }
                }
            }
        }

        apply_settlement_status(&env, &mut shipment, next_status)?;

        // escrow_released / escrow_refunded are emitted by the settlement
        // primitive above with the resulting shipment status (#1226).
        match resolution {
            DisputeResolution::ReleaseToCarrier => {}
            DisputeResolution::RefundToCompany => {
                // Reputation: carrier lost this dispute
                events::emit_carrier_dispute_loss(&env, &shipment.carrier, shipment_id);
                events::emit_shipment_cancelled(&env, shipment_id, &admin, &reason_hash);
            }
            DisputeResolution::PartialRefund => {
                // Partial refund still penalizes carrier partially but we emit the loss event for indexing
                events::emit_carrier_dispute_loss(&env, &shipment.carrier, shipment_id);
            }
        }

        // Emit specialized resolution event with context
        events::emit_dispute_resolved(&env, shipment_id, &resolution, &reason_hash, &admin);

        events::emit_notification(
            &env,
            &shipment.sender,
            NotificationType::DisputeResolved,
            shipment_id,
            &reason_hash,
        );
        events::emit_notification(
            &env,
            &shipment.receiver,
            NotificationType::DisputeResolved,
            shipment_id,
            &reason_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::DisputeResolved,
            shipment_id,
            &reason_hash,
        );

        Ok(())
    }

    /// Handoff a shipment from current carrier to a new carrier.
    /// Only the current assigned carrier can initiate the handoff.
    /// New carrier must have Carrier role.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `current_carrier` - Current assigned carrier address.
    /// * `new_carrier` - New carrier address to assign.
    /// * `shipment_id` - ID of the shipment.
    /// * `handoff_hash` - Hash of the handoff documentation.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful handoff.
    ///
    /// The milestone-shaped event emitted here is informational only and does
    /// not increment `MilestoneEventCount`, so handoffs can never exhaust
    /// `max_milestones_per_shipment` or block `record_milestone` (issue #1285).
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If handoff_hash is all zeros.
    /// * `NavinError::Unauthorized` - If current_carrier is not the assigned carrier.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    /// * `NavinError::ShipmentAlreadyCompleted` - If shipment is Delivered, Disputed, or Cancelled.
    /// * `NavinError::InvalidShipmentParticipants` - If new_carrier is the shipment's sender,
    ///   receiver, or current carrier (handoffs must keep sender/receiver/carrier distinct).
    ///
    /// # Examples
    /// ```rust
    /// // contract.handoff_shipment(env, old, new_carrier, 1, hash);
    /// ```
    pub fn handoff_shipment(
        env: Env,
        current_carrier: Address,
        new_carrier: Address,
        shipment_id: u64,
        handoff_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        current_carrier.require_auth();
        require_role(&env, &current_carrier, Role::Carrier)?;
        require_role(&env, &new_carrier, Role::Carrier)?;

        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        // #694 — handoff only checked that new_carrier held the Carrier role
        // globally, not that this shipment's company had actually whitelisted
        // them (or that they weren't suspended) — a carrier could hand a
        // shipment off to any role-holder, bypassing the company's carrier
        // allowlist entirely. Enforce the same check used everywhere else a
        // carrier gets attached to a shipment (see is_company_carrier_allowed).
        if !storage::is_carrier_whitelisted(&env, &shipment.sender, &new_carrier) {
            return Err(NavinError::Unauthorized);
        }
        if storage::is_carrier_suspended(&env, &new_carrier) {
            return Err(NavinError::CarrierSuspended);
        }

        // #1367 — create_shipment requires sender, receiver and carrier to be
        // three distinct addresses, but handoff_shipment never re-checked
        // that invariant against the new carrier. A whitelisted carrier could
        // be handed a shipment it is also the sender or receiver of, then
        // confirm its own delivery and collect the escrow as carrier. A
        // handoff to the current carrier is also rejected: it changes
        // nothing but still bumps the nonce and emits events.
        if new_carrier == shipment.sender || new_carrier == shipment.receiver {
            return Err(NavinError::InvalidShipmentParticipants);
        }
        if new_carrier == shipment.carrier {
            return Err(NavinError::InvalidShipmentParticipants);
        }

        // Validate hash before storage
        validation::validate_hash(&handoff_hash)?;

        // Verify current carrier is the assigned carrier
        if shipment.carrier != current_carrier {
            return Err(NavinError::Unauthorized);
        }

        // Prevent handoff from completed or disputed shipments
        match shipment.status {
            ShipmentStatus::Delivered | ShipmentStatus::Disputed | ShipmentStatus::Cancelled => {
                return Err(NavinError::ShipmentAlreadyCompleted);
            }
            _ => {}
        }

        // Update carrier address on the shipment
        let old_carrier = shipment.carrier.clone();
        shipment.carrier = new_carrier.clone();
        shipment.updated_at = env.ledger().timestamp();
        shipment.integration_nonce = shipment.integration_nonce.saturating_add(1);

        persist_shipment(&env, &shipment)?;
        extend_shipment_ttl(&env, shipment_id);

        // Emit carrier_handoff event
        events::emit_carrier_handoff(&env, shipment_id, &old_carrier, &new_carrier, &handoff_hash);

        // Emit carrier_handoff_completed event
        events::emit_carrier_handoff_completed(&env, &old_carrier, &new_carrier, shipment_id);

        // Record a milestone-shaped event for the handoff, but do not spend
        // the shipment's milestone budget: handoff already has its own
        // carrier_handoff events and repeated handoffs must not block real
        // checkpoints (issue #1285).
        events::emit_handoff_milestone_recorded(
            &env,
            shipment_id,
            &shipment.status,
            &symbol_short!("handoff"),
            &handoff_hash,
            &current_carrier,
        );

        // Notify all parties affected by the ownership change.
        events::emit_notification(
            &env,
            &shipment.sender,
            NotificationType::CarrierHandoff,
            shipment_id,
            &handoff_hash,
        );
        events::emit_notification(
            &env,
            &shipment.receiver,
            NotificationType::CarrierHandoff,
            shipment_id,
            &handoff_hash,
        );
        events::emit_notification(
            &env,
            &old_carrier,
            NotificationType::CarrierHandoff,
            shipment_id,
            &handoff_hash,
        );
        events::emit_notification(
            &env,
            &new_carrier,
            NotificationType::CarrierHandoff,
            shipment_id,
            &handoff_hash,
        );

        Ok(())
    }

    /// Report a condition breach for a shipment (temperature, humidity, impact, tamper).
    ///
    /// Only the assigned carrier can report a breach. This is purely informational:
    /// shipment status is **not** changed. The full sensor payload stays off-chain;
    /// only its `data_hash` is emitted on-chain following the Hash-and-Emit pattern.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `carrier` - Carrier address reporting the breach.
    /// * `shipment_id` - ID of the shipment.
    /// * `breach_type` - Type of condition breach.
    /// * `severity` - Severity level of the breach.
    /// * `data_hash` - Hash of the breach data.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on successful breach report.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If data_hash is all zeros.
    /// * `NavinError::Unauthorized` - If caller is not the assigned carrier.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    ///
    /// # Examples
    /// ```rust
    /// // contract.report_condition_breach(&env, &carrier, 1, BreachType::TemperatureHigh, Severity::High, &hash);
    /// ```
    pub fn report_condition_breach(
        env: Env,
        carrier: Address,
        shipment_id: u64,
        breach_type: BreachType,
        severity: Severity,
        data_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        carrier.require_auth();
        require_role(&env, &carrier, Role::Carrier)?;
        // A suspended carrier must not be able to report a breach: with
        // `auto_dispute_breach` enabled, a fabricated Critical breach would
        // otherwise open a dispute and freeze escrow.
        require_active_carrier(&env, &carrier)?;

        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        require_not_finalized(&shipment)?;

        // Validate hash before storage
        validation::validate_hash(&data_hash)?;

        // Only the assigned carrier for this shipment may report
        if shipment.carrier != carrier {
            return Err(NavinError::Unauthorized);
        }

        // Enforce breach payload size guard
        let config = config::get_config(&env);
        let current_breach_count = storage::get_breach_event_count(&env, shipment_id);
        if current_breach_count >= config.max_breaches_per_shipment {
            return Err(NavinError::BreachLimitExceeded);
        }

        events::emit_condition_breach(
            &env,
            shipment_id,
            &carrier,
            &breach_type,
            &severity,
            &data_hash,
        );

        // Reputation: record breach against carrier
        events::emit_carrier_breach(&env, &carrier, shipment_id, &breach_type, &severity);

        // Increment breach event count
        storage::increment_breach_event_count(&env, shipment_id);

        // Auto-open dispute on Critical breaches when the config toggle is enabled.
        // Skips silently if the shipment is already Disputed or Cancelled.
        let cfg = config::get_config(&env);
        if cfg.auto_dispute_breach
            && severity == Severity::Critical
            && shipment.status != ShipmentStatus::Cancelled
            && shipment.status != ShipmentStatus::Disputed
        {
            // Use the centralized open_dispute helper, which validates the transition,
            // uses persist_shipment, sets the freeze reason, and emits all required events.
            // If the transition is invalid (e.g., Delivered -> Disputed), open_dispute
            // will return an error and the breach will be recorded but not trigger a dispute.
            let _ = Self::open_dispute(&env, shipment, &carrier, &data_hash);
            // Silently ignore validation errors (e.g., invalid transition from Delivered)
            // as per the original design: the breach is recorded regardless.
        }

        Ok(())
    }

    /// Verify a proof-of-delivery hash against the stored confirmation hash.
    ///
    /// Returns `true` if `proof_hash` matches the hash stored during delivery confirmation
    /// and `false` if the shipment was delivered but the hashes differ. Returns
    /// `Err(StatusHashNotFound)` when no confirmation hash has been stored, so an
    /// undelivered shipment is distinguishable from a mismatched proof.
    ///
    /// Only one hash is checked: `DataKey::ConfirmationHash`, the hash from the
    /// most recent `confirm_delivery` or `confirm_partial_delivery` call. Use
    /// [`Self::verify_partial_delivery_proof`] to check an earlier partial
    /// slice.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    /// * `proof_hash` - Hash to verify against stored confirmation hash.
    ///
    /// # Returns
    /// * `Result<bool, NavinError>` - True if hashes match, false otherwise.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If proof_hash is all zeros.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    /// * `NavinError::StatusHashNotFound` - If no confirmation hash was recorded.
    ///
    /// # Examples
    /// ```rust
    /// // let is_valid = contract.verify_delivery_proof(&env, 1, hash);
    /// ```
    pub fn verify_delivery_proof(
        env: Env,
        shipment_id: u64,
        proof_hash: BytesN<32>,
    ) -> Result<bool, NavinError> {
        require_initialized(&env)?;

        // Validate hash
        validation::validate_hash(&proof_hash)?;

        // Ensure the shipment exists
        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }

        Ok(confirmation_hash(&env, shipment_id)? == proof_hash)
    }

    /// Verify a hash against one partial-delivery slice's recorded proof.
    ///
    /// `index` is zero-based: the first `confirm_partial_delivery` call for a
    /// shipment is index `0`, the second index `1`, and so on. Unlike
    /// [`Self::verify_delivery_proof`], earlier slices are not overwritten by
    /// later ones.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the shipment.
    /// * `index` - Zero-based index of the partial confirmation.
    /// * `proof_hash` - Hash to verify against the recorded slice hash.
    ///
    /// # Returns
    /// * `Result<bool, NavinError>` - True if the slice at `index` exists and its
    ///   hash matches, false otherwise.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If proof_hash is all zeros.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    ///
    /// # Examples
    /// ```rust
    /// // let is_valid = contract.verify_partial_delivery_proof(&env, 1, 0, hash);
    /// ```
    pub fn verify_partial_delivery_proof(
        env: Env,
        shipment_id: u64,
        index: u32,
        proof_hash: BytesN<32>,
    ) -> Result<bool, NavinError> {
        require_initialized(&env)?;
        validation::validate_hash(&proof_hash)?;

        // #1377 — read live or archived, like `verify_delivery_proof`, so an
        // archived shipment's partial-delivery proofs stay verifiable too.
        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }

        let stored = storage::get_partial_delivery_proof(&env, shipment_id, index);
        Ok(stored == Some(proof_hash))
    }

    /// Number of partial-delivery proofs recorded for a shipment.
    ///
    /// Valid indices for [`Self::verify_partial_delivery_proof`] are
    /// `0..get_partial_delivery_proof_count(shipment_id)`.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ShipmentNotFound` - If shipment does not exist.
    pub fn get_partial_delivery_proof_count(env: Env, shipment_id: u64) -> Result<u32, NavinError> {
        require_initialized(&env)?;

        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }

        Ok(storage::get_partial_delivery_proofs(&env, shipment_id).len())
    }

    /// Propose a new admin for the contract. Only the current admin can call this.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Current administrator address.
    /// * `new_admin` - Address proposed as the new administrator.
    pub fn transfer_admin(env: Env, admin: Address, new_admin: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        // #1371 — proposing the current admin as the new admin is a no-op
        // that would still let anyone "accept" a transfer that changes
        // nothing; reject it outright.
        if new_admin == admin {
            return Err(NavinError::InvalidConfig);
        }

        storage::set_proposed_admin(&env, &new_admin);
        events::emit_admin_proposed(&env, &admin, &new_admin);

        Ok(())
    }

    /// Read the currently pending proposed admin, if any.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Ok(Some(address))` - If a transfer is pending.
    /// * `Ok(None)` - If no transfer is pending (never proposed, already
    ///   accepted, or cancelled).
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_proposed_admin(env: Env) -> Result<Option<Address>, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_proposed_admin(&env))
    }

    /// Cancel a pending admin role transfer. Only the current admin can call
    /// this. Intended for withdrawing a transfer proposed to the wrong
    /// address, or one whose proposed address may have been compromised
    /// before it was accepted.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Current administrator address.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not the current admin.
    /// * `NavinError::Unauthorized` - If no transfer is currently pending.
    pub fn cancel_admin_transfer(env: Env, admin: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        let proposed = storage::get_proposed_admin(&env).ok_or(NavinError::Unauthorized)?;

        storage::clear_proposed_admin(&env);
        events::emit_admin_transfer_cancelled(&env, &admin, &proposed);

        Ok(())
    }

    /// Accept the admin role transfer. Only the proposed admin can call this.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `new_admin` - The proposed administrator address accepting the role.
    pub fn accept_admin_transfer(env: Env, new_admin: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        new_admin.require_auth();

        let proposed = storage::get_proposed_admin(&env).ok_or(NavinError::Unauthorized)?;

        if proposed != new_admin {
            return Err(NavinError::Unauthorized);
        }

        let old_admin = storage::get_admin(&env);

        storage::set_admin(&env, &new_admin);
        storage::clear_proposed_admin(&env);

        // Also update the role for the new admin if it's not already set
        storage::set_company_role(&env, &new_admin);
        swap_admin_in_multisig_list(&env, &old_admin, &new_admin);

        events::emit_admin_transferred(&env, &old_admin, &new_admin);
        // Logged here (not in `transfer_admin`) because the transfer only
        // takes effect once the proposed admin accepts it — logging at
        // proposal time would record transfers that never complete.
        audit::complete_admin_transfer(&env, &new_admin)?;

        Ok(())
    }

    /// Initialize multi-signature configuration for critical admin actions.
    /// Only the current admin can call this. Must be called after contract initialization.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Current administrator address.
    /// * `admins` - List of admin addresses for multi-sig (2-10 addresses).
    /// * `threshold` - Number of approvals required (must be <= admin count).
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if multi-sig is configured.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not the admin.
    /// * `NavinError::InvalidMultiSigConfig` - If config is invalid.
    ///
    /// # Examples
    /// ```rust
    /// // let admins = vec![&env, admin1, admin2, admin3];
    /// // contract.init_multisig(&env, &admin, &admins, 2);
    /// ```
    pub fn init_multisig(
        env: Env,
        admin: Address,
        admins: soroban_sdk::Vec<Address>,
        threshold: u32,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        // Validate configuration
        let config = config::get_config(&env);
        let admin_count = admins.len();
        if admin_count < config.multisig_min_admins || admin_count > config.multisig_max_admins {
            return Err(NavinError::InvalidMultiSigConfig);
        }

        // Validate uniqueness of admin list
        let mut seen = soroban_sdk::Vec::new(&env);
        for admin_addr in admins.iter() {
            if seen.contains(&admin_addr) {
                return Err(NavinError::InvalidConfig);
            }
            seen.push_back(admin_addr);
        }

        if threshold == 0 {
            return Err(NavinError::InvalidMultiSigConfig);
        }
        if threshold > admin_count {
            return Err(NavinError::InvalidConfig);
        }

        // Re-initialisation is allowed — an admin set does need to change — but
        // only while nothing is in flight. Resetting the counter underneath a
        // live proposal would hand its id to a different action, so the next
        // `propose_action` would overwrite a proposal that admins had already
        // approved, with their approvals still attached.
        let already_initialized = storage::get_multisig_threshold(&env).is_some();
        if already_initialized {
            let now = env.ledger().timestamp();
            let mut open_ids = match storage::get_open_proposal_ids(&env) {
                Some(ids) => ids,
                None => {
                    // Migration for contracts upgraded with proposals already in flight:
                    // seed the bounded tracking list once from existing proposals.
                    let mut seeded = soroban_sdk::Vec::new(&env);
                    let counter = storage::get_proposal_counter(&env);
                    let mut id: u64 = 1;
                    while id <= counter {
                        if let Some(proposal) = storage::get_proposal(&env, id) {
                            if !proposal.executed && now <= proposal.expires_at {
                                seeded.push_back(id);
                            }
                        }
                        id = id.saturating_add(1);
                    }
                    seeded
                }
            };

            let mut remaining = soroban_sdk::Vec::new(&env);
            let mut has_pending = false;
            for id in open_ids.iter() {
                if let Some(proposal) = storage::get_proposal(&env, id) {
                    // Match approve_action boundary: executable when now == expires_at.
                    if !proposal.executed && now <= proposal.expires_at {
                        has_pending = true;
                        remaining.push_back(id);
                    }
                    // executed/expired proposals are pruned
                }
                // missing proposals are pruned
            }
            storage::set_open_proposal_ids(&env, &remaining);

            if has_pending {
                return Err(NavinError::MultiSigProposalPending);
            }
        }

        storage::set_admin_list(&env, &admins);
        storage::set_multisig_threshold(&env, threshold);
        // Only start the counter on a first initialisation. Carrying it forward
        // keeps proposal ids monotonic for anything indexing them off-chain.
        if !already_initialized {
            storage::set_proposal_counter(&env, 0);
        }

        events::emit_multisig_initialized(&env, admin_count, threshold);

        Ok(())
    }

    /// Propose a critical admin action that requires multi-sig approval.
    /// Only admins in the admin list can propose actions.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `proposer` - Admin address creating the proposal.
    /// * `action` - The action to be executed after approval.
    ///
    /// # Returns
    /// * `Result<u64, NavinError>` - The proposal ID.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::NotAnAdmin` - If caller is not in the admin list.
    ///
    /// # Examples
    /// ```rust
    /// // let action = AdminAction::Upgrade(new_wasm_hash);
    /// // let proposal_id = contract.propose_action(&env, &admin, &action);
    /// ```
    pub fn propose_action(
        env: Env,
        proposer: Address,
        action: crate::types::AdminAction,
    ) -> Result<u64, NavinError> {
        proposals::propose_action_inner(&env, &proposer, &action, None)
    }

    /// Return the id of the most recently created proposal, or 0 if none
    /// has ever been created. Lets a client walk every proposal id from 1
    /// without needing an off-chain index.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    pub fn get_proposal_count(env: Env) -> Result<u64, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_proposal_counter(&env))
    }

    pub fn add_shipment_dependency(
        env: Env,
        company: Address,
        dependent_id: u64,
        prereq_id: u64,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        company.require_auth();

        // Issue #751 — `require_auth` only proves the caller controls the
        // address they named; it says nothing about that address being
        // entitled to touch these shipments. Without the checks below, any
        // authenticated account could chain another company's shipment to a
        // prerequisite that never delivers, pinning it out of `InTransit`
        // permanently: a cross-tenant denial of service with no recovery.
        require_role(&env, &company, Role::Company)?;

        if dependent_id == prereq_id {
            return Err(NavinError::CircularDependency);
        }

        let dependent =
            storage::get_shipment(&env, dependent_id).ok_or(NavinError::ShipmentNotFound)?;
        let prereq = storage::get_shipment(&env, prereq_id).ok_or(NavinError::ShipmentNotFound)?;

        // Both sides must belong to the caller. Checking only the dependent
        // would still allow chaining your own shipment behind a stranger's,
        // which leaks their delivery state through your shipment's liveness.
        if dependent.sender != company || prereq.sender != company {
            return Err(NavinError::Unauthorized);
        }

        // Dependencies are only meaningful while the shipment is still being prepared.
        if dependent.status != ShipmentStatus::Created {
            return Err(NavinError::InvalidStatus);
        }

        if would_create_cycle(&env, dependent_id, prereq_id) {
            return Err(NavinError::CircularDependency);
        }

        storage::set_shipment_dependency(&env, dependent_id, prereq_id)?;
        Ok(())
    }

    /// Remove a prerequisite dependency from a dependent shipment.
    /// Only the owning company may remove it.
    pub fn remove_shipment_dependency(
        env: Env,
        company: Address,
        dependent_id: u64,
        prereq_id: u64,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        company.require_auth();
        require_role(&env, &company, Role::Company)?;

        let dependent =
            storage::get_shipment(&env, dependent_id).ok_or(NavinError::ShipmentNotFound)?;
        if dependent.sender != company {
            return Err(NavinError::Unauthorized);
        }

        if !storage::remove_shipment_dependency(&env, dependent_id, prereq_id) {
            return Err(NavinError::ShipmentNotFound);
        }

        events::emit_shipment_dependency_removed(&env, dependent_id, prereq_id, &company);
        Ok(())
    }

    /// Propose an action with a one-time salt.
    /// Same as `propose_action` but accepts an explicit salt value.
    ///
    /// # Salt semantics
    /// * The salt is an opaque 32-byte nonce chosen by the proposer. Each salt
    ///   can back one proposal; reusing it is rejected with `ProposalSaltReused`.
    /// * It is bound to the proposal's digest:
    ///   `sha256(proposal_id_be_u64 || action_xdr || salt)`. A salted proposal
    ///   therefore never shares a digest with an unsalted (or differently
    ///   salted) proposal for the same action, and signers can verify the digest
    ///   only if they know the salt.
    /// * The used-salt marker is kept in persistent storage (salt -> proposal
    ///   id), not instance storage, so salted proposals do not add to the cost
    ///   of every contract call. Its TTL follows `proposal_expiry_seconds`: once
    ///   the proposal can no longer be executed, the salt may be reused.
    /// * A salt does not deduplicate actions: the same action proposed again
    ///   with a fresh salt is a separate proposal with its own digest.
    ///
    /// # Errors
    /// Same as `propose_action`, plus `NavinError::ProposalSaltReused` if the
    /// salt is already in use.
    pub fn propose_action_with_salt(
        env: Env,
        proposer: Address,
        action: crate::types::AdminAction,
        salt: BytesN<32>,
    ) -> Result<u64, NavinError> {
        // The shared body performs the proposer's require_auth(). Do not also
        // require_auth() here — the host rejects a second require_auth() for
        // the same identity within one invocation as "frame is already
        // authorized".
        proposals::propose_action_inner(&env, &proposer, &action, Some(salt))
    }

    /// Approve a pending proposal. Only admins in the admin list can approve.
    /// Same admin cannot approve twice.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `approver` - Admin address approving the proposal.
    /// * `proposal_id` - ID of the proposal to approve.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if approved successfully.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ContractPaused` - If contract is paused.
    /// * `NavinError::NotAnAdmin` - If caller is not in the admin list.
    /// * `NavinError::ProposalNotFound` - If proposal doesn't exist.
    /// * `NavinError::ProposalCancelled` - If proposal has been cancelled.
    /// * `NavinError::ProposalExpired` - If proposal has expired.
    /// * `NavinError::ProposalAlreadyExecuted` - If proposal was already executed.
    /// * `NavinError::AlreadyApproved` - If admin already approved this proposal.
    ///
    /// # Examples
    /// ```rust
    /// // contract.approve_action(&env, &admin2, 1);
    /// ```
    pub fn approve_action(env: Env, approver: Address, proposal_id: u64) -> Result<(), NavinError> {
        proposals::approve_action_internal(&env, &approver, proposal_id)
    }

    /// Cancel a pending multi-sig proposal.
    ///
    /// A proposer may cancel their own proposal immediately, and the contract
    /// admin may cancel any pending proposal immediately so a hostile signer
    /// cannot block admin-set rotation via `init_multisig`. Any other
    /// multi-sig admin may also vote to cancel; once cancellation votes reach
    /// the multi-sig threshold, the proposal is cancelled.
    ///
    /// Emits `proposal_cancelled` when cancellation takes effect. Cancelled
    /// proposals can no longer be approved or executed and are ignored by the
    /// `init_multisig` pending-proposal check.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `caller` - Proposer, contract admin, or multi-sig admin requesting cancellation.
    /// * `proposal_id` - ID of the proposal to cancel.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if cancelled or if the cancellation vote was recorded.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ContractPaused` - If contract is paused.
    /// * `NavinError::ProposalNotFound` - If proposal doesn't exist.
    /// * `NavinError::ProposalCancelled` - If proposal is already cancelled.
    /// * `NavinError::ProposalAlreadyExecuted` - If proposal was already executed.
    /// * `NavinError::ProposalExpired` - If proposal has already expired.
    /// * `NavinError::Unauthorized` - If caller is not the proposer, contract admin, or a multi-sig admin.
    /// * `NavinError::AlreadyApproved` - If a multi-sig admin has already voted to cancel this proposal.
    ///
    /// # Examples
    /// ```rust
    /// // contract.cancel_proposal(&env, &proposer, 1);
    /// ```
    pub fn cancel_proposal(env: Env, caller: Address, proposal_id: u64) -> Result<(), NavinError> {
        proposals::cancel_proposal_internal(&env, &caller, proposal_id)
    }

    /// Check whether a multi-sig proposal has been cancelled.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `proposal_id` - ID of the proposal.
    ///
    /// # Returns
    /// * `Result<bool, NavinError>` - `true` if the proposal has been cancelled.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ProposalNotFound` - If proposal doesn't exist.
    pub fn is_proposal_cancelled(env: Env, proposal_id: u64) -> Result<bool, NavinError> {
        require_initialized(&env)?;
        if storage::get_proposal(&env, proposal_id).is_none() {
            return Err(NavinError::ProposalNotFound);
        }
        Ok(storage::is_proposal_cancelled(&env, proposal_id))
    }

    /// Execute a proposal that has met the approval threshold.
    /// Can be called by anyone once threshold is met.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `proposal_id` - ID of the proposal to execute.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if executed successfully.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ContractPaused` - If contract is paused.
    /// * `NavinError::ProposalNotFound` - If proposal doesn't exist.
    /// * `NavinError::ProposalCancelled` - If proposal has been cancelled.
    /// * `NavinError::ProposalExpired` - If proposal has expired.
    /// * `NavinError::ProposalAlreadyExecuted` - If proposal was already executed.
    /// * `NavinError::InsufficientApprovals` - If not enough approvals.
    ///
    /// # Examples
    /// ```rust
    /// // contract.execute_proposal(&env, 1);
    /// ```
    pub fn execute_proposal(env: Env, proposal_id: u64) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        Self::execute_proposal_internal(env, proposal_id)
    }

    /// Internal function to execute a proposal.
    fn execute_proposal_internal(env: Env, proposal_id: u64) -> Result<(), NavinError> {
        let mut proposal =
            storage::get_proposal(&env, proposal_id).ok_or(NavinError::ProposalNotFound)?;

        // Check if proposal has expired
        let now = env.ledger().timestamp();
        if now > proposal.expires_at {
            return Err(NavinError::ProposalExpired);
        }

        // Check if already executed
        if proposal.executed {
            return Err(NavinError::ProposalAlreadyExecuted);
        }

        // Check if threshold is met
        let threshold = storage::get_multisig_threshold(&env).unwrap_or(2);
        if proposal.approvals.len() < threshold {
            return Err(NavinError::InsufficientApprovals);
        }

        // Mark as executed
        proposal.executed = true;
        storage::set_proposal(&env, &proposal);

        // Execute the action (clone action before matching to avoid move issues)
        let action = proposal.action.clone();
        match action {
            crate::types::AdminAction::Upgrade(wasm_hash) => {
                let new_version = storage::get_version(&env)
                    .checked_add(1)
                    .ok_or(NavinError::CounterOverflow)?;

                storage::set_version(&env, new_version);
                events::emit_contract_upgraded(&env, &proposal.proposer, &wasm_hash, new_version);
                env.deployer().update_current_contract_wasm(wasm_hash);
            }
            crate::types::AdminAction::TransferAdmin(new_admin) => {
                let old_admin = storage::get_admin(&env);
                storage::set_admin(&env, &new_admin);
                storage::set_company_role(&env, &new_admin);
                swap_admin_in_multisig_list(&env, &old_admin, &new_admin);
                events::emit_admin_transferred(&env, &old_admin, &new_admin);
            }
            crate::types::AdminAction::ForceRelease(shipment_id, reason_hash) => {
                // Reason hash is mandatory and must be non-zero for audit trail.
                validation::validate_hash(&reason_hash)?;

                let mut shipment =
                    storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

                // Terminal shipments have already had their status/counters settled.
                if shipment.status == ShipmentStatus::Delivered
                    || shipment.status == ShipmentStatus::Cancelled
                {
                    return Err(NavinError::ShipmentAlreadyCompleted);
                }

                let escrow_amount = shipment.escrow_amount;
                if escrow_amount > 0 {
                    let destination = shipment.carrier.clone();
                    settle_escrow(
                        &env,
                        &mut shipment,
                        &destination,
                        SettlementOperation::Release,
                        ShipmentStatus::Delivered,
                    )?;
                } else {
                    apply_settlement_status(&env, &mut shipment, ShipmentStatus::Delivered)?;
                }

                // Emit the dedicated force-release event with reason hash for audit trail
                events::emit_force_released(
                    &env,
                    shipment_id,
                    &proposal.proposer,
                    &reason_hash,
                    escrow_amount,
                );
            }
            crate::types::AdminAction::ForceRefund(shipment_id, reason_hash) => {
                // Reason hash is mandatory and must be non-zero for audit trail.
                validation::validate_hash(&reason_hash)?;

                let mut shipment =
                    storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

                // Terminal shipments have already had their status/counters settled.
                if shipment.status == ShipmentStatus::Delivered
                    || shipment.status == ShipmentStatus::Cancelled
                {
                    return Err(NavinError::ShipmentAlreadyCompleted);
                }

                let escrow_amount = shipment.escrow_amount;
                if escrow_amount > 0 {
                    let destination = shipment.sender.clone();
                    settle_escrow(
                        &env,
                        &mut shipment,
                        &destination,
                        SettlementOperation::Refund,
                        ShipmentStatus::Cancelled,
                    )?;
                } else {
                    apply_settlement_status(&env, &mut shipment, ShipmentStatus::Cancelled)?;
                }

                // Emit the dedicated force-refund event with reason hash for audit trail
                events::emit_force_refunded(
                    &env,
                    shipment_id,
                    &proposal.proposer,
                    &reason_hash,
                    escrow_amount,
                );
            }
        }

        events::emit_proposal_executed(&env, proposal_id, &proposal.action);

        Ok(())
    }

    /// Get a proposal by ID.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `proposal_id` - ID of the proposal.
    ///
    /// # Returns
    /// * `Result<Proposal, NavinError>` - The proposal data.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ProposalNotFound` - If proposal doesn't exist.
    ///
    /// # Examples
    /// ```rust
    /// // let proposal = contract.get_proposal(&env, 1);
    /// ```
    pub fn get_proposal(env: Env, proposal_id: u64) -> Result<crate::types::Proposal, NavinError> {
        require_initialized(&env)?;
        storage::get_proposal(&env, proposal_id).ok_or(NavinError::ProposalNotFound)
    }

    /// Get the multi-sig configuration.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<(Vec<Address>, u32), NavinError>` - Tuple of (admin list, threshold).
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let (admins, threshold) = contract.get_multisig_config(&env);
    /// ```
    pub fn get_multisig_config(env: Env) -> Result<(soroban_sdk::Vec<Address>, u32), NavinError> {
        require_initialized(&env)?;
        let admins = storage::get_admin_list(&env).unwrap_or(soroban_sdk::Vec::new(&env));
        let threshold = storage::get_multisig_threshold(&env).unwrap_or(0);
        Ok((admins, threshold))
    }

    /// Update the contract configuration.
    /// Only the admin can update the configuration.
    /// Emits a `config_updated` event on success.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin address.
    /// * `new_config` - The new configuration to apply.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully updated.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not the admin.
    /// * `NavinError::InvalidConfig` - If the configuration is invalid, or if
    ///   `settlement_nft_contract_id` is set to this contract's own address.
    /// * `NavinError::NftConfigurationFailed` - If `settlement_nft_contract_id`
    ///   changes to an address that does not expose `get_admin` or whose admin
    ///   is not this shipment contract. Nothing is stored in that case. An
    ///   unchanged address is not re-checked, and `None` disables minting.
    ///
    /// # Examples
    /// ```rust
    /// // let mut config = ContractConfig::default();
    /// // config.batch_operation_limit = 20;
    /// // contract.update_config(&env, &admin, config);
    /// ```
    pub fn update_config(
        env: Env,
        admin: Address,
        new_config: ContractConfig,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();

        if storage::get_admin(&env) != admin {
            return Err(NavinError::Unauthorized);
        }

        // Validate the new configuration
        config::validate_config(&new_config).map_err(|_| NavinError::InvalidConfig)?;

        // The threshold must leave room for the extension, and the extension
        // can never exceed what the network allows an entry to live for,
        // otherwise every TTL-bumping entrypoint (require_initialized,
        // extend_shipment_ttl, archive_shipment, set_status_hash_log) would
        // trap on `extend_ttl`.
        if new_config.shipment_ttl_threshold > new_config.shipment_ttl_extension {
            return Err(NavinError::InvalidConfig);
        }
        if new_config.shipment_ttl_extension > env.storage().max_ttl() {
            return Err(NavinError::InvalidConfig);
        }

        // Apply the same NFT checks as `configure_settlement_nft` when the
        // settlement NFT address changes to a new `Some` value (#1462). An
        // unchanged address skips the external call, and `None` disables
        // minting without any check.
        if let Some(nft_contract) = &new_config.settlement_nft_contract_id {
            let current = config::get_config(&env).settlement_nft_contract_id;
            if current.as_ref() != Some(nft_contract) {
                verify_settlement_nft(&env, nft_contract)?;
            }
        }

        // Store the new configuration (validates checksum isn't zero)
        config::set_config(&env, &new_config)?;
        // Config is the source of truth for shipment limit; drop legacy override key.
        storage::clear_legacy_shipment_limit(&env);

        // Emit config_updated event
        events::emit_config_updated(&env, &admin, &new_config);

        Ok(())
    }

    /// Configure settlement proof minting for an NFT deployed with this
    /// shipment contract as its admin.
    ///
    /// Only the shipment admin may call this method. `name` and `nft_symbol`
    /// are retained for interface compatibility and are ignored; collection
    /// metadata must be supplied to the NFT constructor at deployment.
    ///
    /// Returns `NftConfigurationFailed` (#78) if the address does not expose
    /// `get_admin` or its admin is not this shipment contract.
    pub fn configure_settlement_nft(
        env: Env,
        admin: Address,
        nft_contract: Address,
        name: Symbol,
        nft_symbol: Symbol,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();
        require_admin(&env, &admin)?;

        let _ = (name, nft_symbol);
        verify_settlement_nft(&env, &nft_contract)?;

        let mut new_config = config::get_config(&env);
        new_config.settlement_nft_contract_id = Some(nft_contract);
        config::set_config(&env, &new_config)?;
        events::emit_config_updated(&env, &admin, &new_config);
        Ok(())
    }

    /// Update the platform fee configuration. Only Admin can execute.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin executing the configuration.
    /// * `fee_bps` - Fee in basis points (capped at 1000).
    /// * `treasury` - Address where fees will be collected.
    ///
    /// # Errors
    /// * `NavinError::InvalidAmount` - If `fee_bps` exceeds 1000.
    /// * `NavinError::InvalidAddress` - If `treasury` is the zero address,
    ///   this contract's own address, or the configured token contract.
    ///   Fees sent to any of those three are unrecoverable: this contract
    ///   has no withdrawal entrypoint, and the token contract's balance
    ///   isn't tracked as anyone's escrow.
    pub fn set_platform_fee(
        env: Env,
        admin: Address,
        fee_bps: u32,
        treasury: Address,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();
        require_admin(&env, &admin)?;

        if fee_bps > 1000 {
            return Err(NavinError::InvalidAmount);
        }

        if is_zero_address(&env, &treasury)
            || treasury == env.current_contract_address()
            || storage::get_token_contract(&env) == Some(treasury.clone())
        {
            return Err(NavinError::InvalidAddress);
        }

        let config = FeeConfig {
            fee_bps,
            treasury: treasury.clone(),
        };

        storage::set_fee_config(&env, &config);

        events::emit_fee_config_updated(&env, &admin, fee_bps, &treasury);

        Ok(())
    }

    /// Return the active platform fee configuration.
    ///
    /// Returns the `FeeConfig` last written by `set_platform_fee`, containing
    /// the fee rate in basis points and the treasury address that collects fees.
    /// Returns `None` if `set_platform_fee` has never been called.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Ok(Some(FeeConfig))` if a fee config has been set.
    /// * `Ok(None)` if no fee config has been set yet.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_platform_fee_config(env: Env) -> Result<Option<FeeConfig>, NavinError> {
        require_initialized(&env)?;
        Ok(storage::get_fee_config(&env))
    }

    /// Add a new carrier to the contract.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<ContractConfig, NavinError>` - The current configuration.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let config = contract.get_config(&env);
    /// ```
    pub fn get_contract_config(env: Env) -> Result<ContractConfig, NavinError> {
        require_initialized(&env)?;
        Ok(config::get_config(&env))
    }

    /// Emit the one-time deadline warning when a shipment enters its warning window.
    /// This is permissionless so an indexer or scheduled crank can call it.
    ///
    /// The warning window is `deadline_warning_seconds` from contract configuration.
    /// Calls outside that window are harmless no-ops; repeated calls after the first
    /// warning are also no-ops. Finalized/terminal shipments are skipped, and the
    /// call is rejected while the contract is paused because it writes storage.
    ///
    /// The `data_hash` argument is retained for API compatibility but ignored:
    /// the notification always uses the shipment's own validated data hash so a
    /// permissionless caller cannot attach arbitrary hashes to official notices.
    pub fn check_deadline_warning(
        env: Env,
        shipment_id: u64,
        data_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        let _ = data_hash; // caller-supplied hash is intentionally ignored
        require_initialized(&env)?;
        require_not_paused(&env)?;
        let shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;
        if shipment.finalized
            || matches!(
                shipment.status,
                ShipmentStatus::Delivered
                    | ShipmentStatus::Cancelled
                    | ShipmentStatus::PartiallyRefunded
            )
        {
            return Ok(());
        }
        let data_hash = shipment.data_hash.clone();
        validation::validate_hash(&data_hash)?;
        if env
            .storage()
            .persistent()
            .get(&DataKey::DeadlineWarningEmitted(shipment_id))
            .unwrap_or(false)
        {
            return Ok(());
        }

        let now = env.ledger().timestamp();
        let warning_window = config::get_config(&env).deadline_warning_seconds;
        if now >= shipment.deadline || now.saturating_add(warning_window) < shipment.deadline {
            return Ok(());
        }

        env.storage()
            .persistent()
            .set(&DataKey::DeadlineWarningEmitted(shipment_id), &true);
        events::emit_notification(
            &env,
            &shipment.sender,
            NotificationType::DeadlineApproaching,
            shipment_id,
            &data_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::DeadlineApproaching,
            shipment_id,
            &data_hash,
        );
        Ok(())
    }

    /// Cancel a shipment and auto-refund escrow if its delivery deadline has passed.
    /// Permissionless design — can be triggered by any caller (e.g., automated cron/crank).
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - ID of the target shipment.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully cancelled and escrow refunded.
    ///
    /// # Errors
    /// * `NavinError::NotExpired` - If the current ledger time hasn't passed the deadline.
    /// * `NavinError::ShipmentAlreadyCompleted` - If the shipment is already in a terminal state.
    /// * `NavinError::ContractPaused` - If the contract is paused. Like other
    ///   fund-moving paths, expiry refunds are gated by `require_not_paused`
    ///   before any state mutation or token transfer.
    pub fn check_deadline(env: Env, shipment_id: u64) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;

        let mut shipment =
            storage::get_shipment(&env, shipment_id).ok_or(NavinError::ShipmentNotFound)?;

        if !is_shipment_expired(&env, &shipment) {
            return Err(NavinError::NotExpired);
        }

        if shipment.status.is_terminal() || shipment.status == ShipmentStatus::Disputed {
            return Err(NavinError::ShipmentAlreadyCompleted);
        }

        let escrow_amount = shipment.escrow_amount;
        if escrow_amount > 0 {
            let destination = shipment.sender.clone();
            settle_escrow(
                &env,
                &mut shipment,
                &destination,
                SettlementOperation::Refund,
                ShipmentStatus::Cancelled,
            )?;
        } else {
            apply_settlement_status(&env, &mut shipment, ShipmentStatus::Cancelled)?;
        }

        let empty_reason_hash = BytesN::from_array(&env, &[0u8; 32]);
        let contract_address = env.current_contract_address();
        events::emit_shipment_cancelled(&env, shipment_id, &contract_address, &empty_reason_hash);
        events::emit_shipment_expired(&env, shipment_id, &contract_address);
        events::emit_notification(
            &env,
            &shipment.sender,
            NotificationType::StatusChanged,
            shipment_id,
            &empty_reason_hash,
        );
        events::emit_notification(
            &env,
            &shipment.carrier,
            NotificationType::StatusChanged,
            shipment_id,
            &empty_reason_hash,
        );

        Ok(())
    }

    /// Generate a deterministic shipment reference string for cross-system interoperability.
    /// The reference is derived from: SHA-256(NetworkIdentifier | ContractAddress | ShipmentID).
    pub fn get_shipment_reference(
        env: Env,
        shipment_id: u64,
    ) -> Result<soroban_sdk::String, NavinError> {
        require_initialized(&env)?;
        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }

        let network_id = env.ledger().network_id();
        let contract_address = env.current_contract_address();

        let mut payload = soroban_sdk::Bytes::new(&env);
        payload.append(&network_id.into());
        payload.append(&contract_address.to_xdr(&env));
        payload.append(&soroban_sdk::Bytes::from_array(
            &env,
            &shipment_id.to_be_bytes(),
        ));

        let hash_array = env.crypto().sha256(&payload).to_array();
        let mut hex_chars = [0u8; 64];
        let alphabet = b"0123456789abcdef";
        for i in 0..32 {
            hex_chars[i * 2] = alphabet[(hash_array[i] >> 4) as usize];
            hex_chars[i * 2 + 1] = alphabet[(hash_array[i] & 0x0f) as usize];
        }

        Ok(soroban_sdk::String::from_str(&env, unsafe {
            core::str::from_utf8_unchecked(&hex_chars)
        }))
    }

    /// Pause the contract, disabling all state-changing operations.
    /// Only the admin can pause the contract. Read-only queries still work.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - The admin address pausing the contract.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully paused.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not the admin.
    ///
    /// # Examples
    /// ```rust
    /// // contract.pause(&env, &admin);
    /// ```
    pub fn pause(env: Env, admin: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        admin.require_auth();

        require_admin_or_guardian(&env, &admin)?;

        storage::set_paused(&env, true);
        events::emit_contract_paused(&env, &admin);

        Ok(())
    }

    /// Unpause the contract, re-enabling state-changing operations.
    /// Only the admin can unpause the contract.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - The admin address unpausing the contract.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok if successfully unpaused.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not the admin.
    ///
    /// # Examples
    /// ```rust
    /// // contract.unpause(&env, &admin);
    /// ```
    pub fn unpause(env: Env, admin: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        admin.require_auth();

        require_admin_or_guardian(&env, &admin)?;

        storage::set_paused(&env, false);
        events::emit_contract_unpaused(&env, &admin);

        Ok(())
    }

    /// Check if the contract is currently paused.
    /// Read-only function, no authentication required.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `Result<bool, NavinError>` - True if paused, false otherwise.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    ///
    /// # Examples
    /// ```rust
    /// // let paused = contract.is_paused(&env)?;
    /// ```
    pub fn is_paused(env: Env) -> Result<bool, NavinError> {
        require_initialized(&env)?;
        Ok(storage::is_paused(&env))
    }

    /// Return a TTL health summary for a window of shipment ids.
    ///
    /// `start_id` is the first id to inspect and `limit` caps the window size
    /// (capped by `effective_batch_query_limit`). Callers can page through a
    /// large shipment set to obtain health data for recent ids instead of
    /// always sampling the oldest ones. `sampled_start_id`/`sampled_end_id`
    /// report the actual inclusive range inspected (empty when no ids match).
    ///
    /// This is a read-only query; no auth is required.
    pub fn get_ttl_health_summary(
        env: Env,
        start_id: u64,
        limit: u32,
    ) -> Result<TtlHealthSummary, NavinError> {
        require_initialized(&env)?;

        let config = config::get_config(&env);
        let total = storage::get_shipment_count(&env);

        let start_id = start_id.max(1);
        let cap = effective_batch_query_limit(&env) as u64;
        let window = (limit as u64).min(cap).max(1);
        let requested_end = start_id.saturating_add(window - 1);
        let sampled_end_id = requested_end.min(total);
        let sampled_count = if sampled_end_id >= start_id {
            sampled_end_id - start_id + 1
        } else {
            0
        };
        let sampled_start_id = if sampled_count == 0 { 0 } else { start_id };
        let sampled_end_id = if sampled_count == 0 {
            0
        } else {
            sampled_end_id
        };

        let mut persistent_count: u64 = 0;
        if sampled_count > 0 {
            for id in sampled_start_id..=sampled_end_id {
                if storage::has_persistent_shipment(&env, id) {
                    persistent_count += 1;
                }
            }
        }
        let missing_or_archived_count = sampled_count.saturating_sub(persistent_count);
        let persistent_percentage = (persistent_count * 100)
            .checked_div(sampled_count)
            .unwrap_or(0) as u32;

        Ok(TtlHealthSummary {
            total_shipment_count: total,
            sampled_start_id,
            sampled_end_id,
            sampled_count,
            persistent_count,
            missing_or_archived_count,
            persistent_percentage,
            ttl_threshold: config.shipment_ttl_threshold,
            ttl_extension: config.shipment_ttl_extension,
            current_ledger: env.ledger().sequence(),
            query_timestamp: env.ledger().timestamp(),
        })
    }

    /// Manually reset the circuit breaker after resolving a token contract issue.
    ///
    /// Only callable by the admin. Use after confirming the token contract is healthy
    /// following a run of consecutive transfer failures.
    pub fn reset_circuit_breaker(env: Env, admin: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        circuit_breaker::manual_reset(&env, &admin)
    }

    /// Manually trip the circuit breaker open (admin-only).
    ///
    /// Real token-transfer failures cannot durably increment the breaker's
    /// failure counter through the public entrypoints: Soroban rolls back
    /// all storage writes of an invocation that returns `Err`, which is what
    /// every settlement entrypoint does on a transfer failure. The breaker
    /// is therefore admin-driven only. Operators who observe repeated
    /// transfer failures (via monitoring or emitted events) should call this
    /// to halt further settlement attempts, then `reset_circuit_breaker`
    /// once the token contract issue is resolved.
    pub fn trip_circuit_breaker(env: Env, admin: Address) -> Result<(), NavinError> {
        require_initialized(&env)?;
        admin.require_auth();
        let is_single_admin = env
            .storage()
            .instance()
            .get::<_, Address>(&DataKey::Admin)
            .is_some_and(|a| a == admin);
        if !is_single_admin && !storage::is_admin(&env, &admin) {
            return Err(NavinError::Unauthorized);
        }
        circuit_breaker::manual_trip(&env, &admin);
        Ok(())
    }

    /// Query the current circuit breaker status without modifying state.
    ///
    /// Returns the breaker state, accumulated failure count, and the number of
    /// seconds remaining before the breaker transitions from Open to HalfOpen
    /// (0 when the breaker is Closed or already in HalfOpen).
    ///
    /// Operators should call this before deciding whether to invoke
    /// `reset_circuit_breaker`, to confirm the breaker is actually open and
    /// how long until automatic recovery would occur.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    ///
    /// # Returns
    /// * `(CircuitBreakerState, u32, u64)` — `(state, failure_count, recovery_time_remaining_secs)`.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_circuit_breaker_status(
        env: Env,
    ) -> Result<(CircuitBreakerState, u32, u64), NavinError> {
        require_initialized(&env)?;
        let config = circuit_breaker::get_config(&env);
        Ok(circuit_breaker::get_breaker_status(&env, &config))
    }

    /// Set the circuit breaker configuration used for token transfers.
    ///
    /// Admin-only. Lets an operator tune `failure_threshold` /
    /// `recovery_timeout` in response to a flaky token contract without
    /// redeploying. Until this is called the built-in default applies, so
    /// existing deployments are unaffected.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Caller, must be the contract admin.
    /// * `preset` - A named preset, or `Custom(failure_threshold,
    ///   recovery_timeout, half_open_max_requests)`.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If `admin` is not the contract admin.
    /// * `NavinError::InvalidConfig` - If `Custom` values are out of range
    ///   (a zero threshold would open the breaker permanently).
    pub fn set_circuit_breaker_config(
        env: Env,
        admin: Address,
        preset: circuit_breaker::CircuitBreakerPreset,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();
        require_admin(&env, &admin)?;

        let config = preset.resolve()?;
        circuit_breaker::set_config(&env, &config);

        events::emit_circuit_breaker_config_updated(
            &env,
            &admin,
            config.failure_threshold,
            config.recovery_timeout,
            config.half_open_max_requests,
        );

        Ok(())
    }

    /// Read the active circuit breaker configuration.
    ///
    /// Returns the built-in default when an admin has not set one.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_circuit_breaker_config(
        env: Env,
    ) -> Result<circuit_breaker::CircuitBreakerConfig, NavinError> {
        require_initialized(&env)?;
        Ok(circuit_breaker::get_config(&env))
    }

    // =========================================================================
    // Company/Carrier Relationship Query APIs
    // =========================================================================

    /// Check whether a carrier is allowed (whitelisted and not suspended) for a company.
    ///
    /// Semantic alias for `is_carrier_whitelisted` that also checks suspension
    /// state, making it the single authoritative query for frontend consumers.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `company` - The company address.
    /// * `carrier` - The carrier address to check.
    ///
    /// # Returns
    /// * `Result<bool, NavinError>` - `true` if whitelisted and neither party suspended.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn is_company_carrier_allowed(
        env: Env,
        company: Address,
        carrier: Address,
    ) -> Result<bool, NavinError> {
        require_initialized(&env)?;
        if !storage::is_carrier_whitelisted(&env, &company, &carrier) {
            return Ok(false);
        }
        if storage::is_company_suspended_v2(&env, &company) {
            return Ok(false);
        }
        if storage::is_carrier_suspended(&env, &carrier) {
            return Ok(false);
        }
        Ok(true)
    }

    /// Paginated listing of carriers whitelisted by a company.
    ///
    /// Iterates over a caller-supplied `candidates` list and returns only those
    /// that are whitelisted. The caller provides the candidate set (e.g. from an
    /// off-chain index); this keeps the query deterministic. Each call inspects
    /// at most `MAX_CARRIER_SCAN` candidates and returns a `next_cursor` when
    /// more remain, so the work per call is bounded.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `company` - The company whose whitelist is queried.
    /// * `candidates` - Ordered list of carrier addresses to check.
    /// * `cursor` - Index into `candidates` to start from (0 for first page).
    /// * `page_size` - Maximum whitelisted carriers to return (1–50).
    ///
    /// # Returns
    /// * `Result<CarrierRelationshipPage, NavinError>` - Page of whitelisted carriers.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidConfig` - If `page_size` is 0 or > 50, or if
    ///   `cursor` is outside the candidate list.
    pub fn list_company_carriers(
        env: Env,
        company: Address,
        candidates: Vec<Address>,
        cursor: u32,
        page_size: u32,
    ) -> Result<CarrierRelationshipPage, NavinError> {
        require_initialized(&env)?;

        if page_size == 0 || page_size > 50 {
            return Err(NavinError::InvalidConfig);
        }

        let total = candidates.len();
        if cursor >= total {
            return Err(NavinError::InvalidConfig);
        }

        let mut result = Vec::new(&env);
        let mut scanned: u32 = 0;
        let mut idx = cursor;

        while idx < total && scanned < MAX_CARRIER_SCAN {
            let candidate = candidates.get(idx).unwrap();
            scanned = scanned.saturating_add(1);
            idx = idx.saturating_add(1);

            if storage::is_carrier_whitelisted(&env, &company, &candidate) {
                result.push_back(candidate);
                if result.len() == page_size {
                    break;
                }
            }
        }

        let next_cursor = if idx < total { Some(idx) } else { None };

        Ok(CarrierRelationshipPage {
            carriers: result,
            next_cursor,
            total_scanned: scanned,
        })
    }

    // =========================================================================
    // Shipment Creation Quota Window
    // =========================================================================

    /// Configure the per-company shipment creation quota.
    ///
    /// Sets `creation_quota_max` (max shipments per window) and
    /// `creation_quota_window_seconds` (window duration). Set `max` to 0 to
    /// disable the quota entirely (default).
    ///
    /// Only the admin can call this.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `admin` - Contract admin address.
    /// * `max_per_window` - Max shipments a company may create per window (0 = disabled).
    /// * `window_seconds` - Duration of the quota window in seconds.
    ///
    /// # Returns
    /// * `Result<(), NavinError>` - Ok on success.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::Unauthorized` - If caller is not the admin.
    /// * `NavinError::InvalidConfig` - If `window_seconds` is 0 when `max > 0`.
    pub fn set_creation_quota(
        env: Env,
        admin: Address,
        max_per_window: u32,
        window_seconds: u64,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        require_not_paused(&env)?;
        admin.require_auth();
        require_admin(&env, &admin)?;

        let mut cfg = config::get_config(&env);
        cfg.creation_quota_max = max_per_window;
        if max_per_window == 0 {
            // Keep the previous valid window when disabling the quota so we do
            // not persist a config that validate_config would reject.
        } else {
            cfg.creation_quota_window_seconds = window_seconds;
        }
        config::validate_config(&cfg).map_err(|_| NavinError::InvalidConfig)?;
        config::set_config(&env, &cfg).map_err(|_| NavinError::InvalidConfig)?;

        events::emit_quota_set(&env, &admin, max_per_window, cfg.creation_quota_window_seconds);

        Ok(())
    }

    /// Query the current creation quota status for a company.
    ///
    /// Returns `(used, remaining)` for the current window. When the quota is
    /// disabled (`max == 0`), returns `(0, u32::MAX)`.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `company` - The company address to query.
    ///
    /// # Returns
    /// * `Result<(u32, u32), NavinError>` - `(used, remaining)` in the current window.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    pub fn get_creation_quota_status(env: Env, company: Address) -> Result<(u32, u32), NavinError> {
        require_initialized(&env)?;
        let cfg = config::get_config(&env);

        if cfg.creation_quota_max == 0 {
            return Ok((0, u32::MAX));
        }

        let now = env.ledger().timestamp();
        match storage::get_creation_quota(&env, &company) {
            None => Ok((0, cfg.creation_quota_max)),
            Some(t) => {
                if now >= t.window_start.saturating_add(cfg.creation_quota_window_seconds) {
                    Ok((0, cfg.creation_quota_max))
                } else {
                    let used = t.count;
                    let remaining = cfg.creation_quota_max.saturating_sub(used);
                    Ok((used, remaining))
                }
            }
        }
    }

    // =========================================================================
    // Multi-sig Proposal Action Hash and Digest Query
    // =========================================================================

    /// Retrieve the stored action digest for a proposal.
    ///
    /// The digest is computed and stored when the proposal is created.
    /// Off-chain signers can recompute it to verify the exact payload before
    /// approving. The formula depends on how the proposal was made, which
    /// `Proposal::salted` records:
    /// * `propose_action` (unsalted):
    ///   `sha256(proposal_id_be_u64 || action_xdr)` — reproduce it with
    ///   `compute_proposal_digest`.
    /// * `propose_action_with_salt` (salted):
    ///   `sha256(proposal_id_be_u64 || action_xdr || salt)` — reproduce it
    ///   with `compute_proposal_digest_with_salt`, given the proposer's salt.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `proposal_id` - The proposal whose digest to retrieve.
    ///
    /// # Returns
    /// * `Result<ProposalActionDigest, NavinError>` - The stored digest record.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::ProposalNotFound` - If the proposal or its digest does not exist.
    pub fn get_proposal_action_digest(
        env: Env,
        proposal_id: u64,
    ) -> Result<ProposalActionDigest, NavinError> {
        require_initialized(&env)?;
        storage::get_proposal_digest(&env, proposal_id).ok_or(NavinError::ProposalNotFound)
    }

    /// Compute the action digest for an `AdminAction` without storing it.
    ///
    /// Pure helper for off-chain tooling: returns the same digest that
    /// `propose_action` would store, `sha256(proposal_id_be_u64 || action_xdr)`,
    /// so callers can verify before submitting.
    ///
    /// This covers unsalted proposals only. For a proposal created with
    /// `propose_action_with_salt` (`Proposal::salted == true`), use
    /// `compute_proposal_digest_with_salt` instead.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `proposal_id` - The proposal ID to bind into the digest.
    /// * `action` - The action to hash.
    ///
    /// # Returns
    /// * `BytesN<32>` - The SHA-256 digest.
    pub fn compute_proposal_digest(
        env: Env,
        proposal_id: u64,
        action: crate::types::AdminAction,
    ) -> BytesN<32> {
        proposals::compute_action_digest(&env, proposal_id, &action, None)
    }

    /// Compute the action digest of a salted proposal without storing it.
    ///
    /// Pure helper for off-chain tooling: returns the same digest that
    /// `propose_action_with_salt` would store,
    /// `sha256(proposal_id_be_u64 || action_xdr || salt)`. A different salt
    /// gives a different digest.
    ///
    /// For an unsalted proposal (`Proposal::salted == false`), use
    /// `compute_proposal_digest` instead.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `proposal_id` - The proposal ID to bind into the digest.
    /// * `action` - The action to hash.
    /// * `salt` - The 32-byte salt the proposer passed to `propose_action_with_salt`.
    ///
    /// # Returns
    /// * `BytesN<32>` - The SHA-256 digest.
    pub fn compute_proposal_digest_with_salt(
        env: Env,
        proposal_id: u64,
        action: crate::types::AdminAction,
        salt: BytesN<32>,
    ) -> BytesN<32> {
        proposals::compute_action_digest(&env, proposal_id, &action, Some(&salt))
    }

    /// Compute a deterministic SHA-256 hash of an ordered list of values.
    ///
    /// Each element is XDR-serialized in order and the concatenated bytes are
    /// hashed. Useful for off-chain verification of on-chain data payloads.
    pub fn get_canonical_hash(env: Env, fields: soroban_sdk::Vec<soroban_sdk::Val>) -> BytesN<32> {
        use soroban_sdk::xdr::ToXdr;
        let xdr_bytes = fields.to_xdr(&env);
        env.crypto().sha256(&xdr_bytes).into()
    }

    /// Strictly assert that a proof-of-delivery hash matches the on-chain confirmation hash.
    ///
    /// Unlike `verify_delivery_proof` (which returns a boolean), this function returns
    /// `Err(DataHashMismatch)` when the provided hash does not match the stored value,
    /// making it suitable for use in flows that must fail-fast on hash discrepancies.
    ///
    /// # Arguments
    /// * `env` - Execution environment.
    /// * `shipment_id` - The ID of the shipment to verify.
    /// * `proof_hash` - The hash to assert against the stored confirmation hash.
    ///
    /// # Returns
    /// * `Ok(())` if the hash matches the stored confirmation hash.
    ///
    /// # Errors
    /// * `NavinError::NotInitialized` - If contract is not initialized.
    /// * `NavinError::InvalidHash` - If proof_hash is all zeros.
    /// * `NavinError::ShipmentNotFound` - If the shipment does not exist.
    /// * `NavinError::StatusHashNotFound` - If no confirmation hash was recorded.
    /// * `NavinError::DataHashMismatch` - If proof_hash does not match the stored hash.
    pub fn assert_delivery_hash(
        env: Env,
        shipment_id: u64,
        proof_hash: BytesN<32>,
    ) -> Result<(), NavinError> {
        require_initialized(&env)?;
        validation::validate_hash(&proof_hash)?;

        if get_shipment_for_read(&env, shipment_id).is_err() {
            return Err(NavinError::ShipmentNotFound);
        }

        let stored = confirmation_hash(&env, shipment_id)?;

        if stored != proof_hash {
            return Err(NavinError::DataHashMismatch);
        }

        Ok(())
    }
}

/// Validates whether a version transition is permitted.
///
/// Only sequential forward upgrades are allowed (`target == current + 1`).
/// Rollback and skip-version migrations are not supported; there is no
/// runtime-configurable allow-list of extra edges.
fn is_allowed_migration(current: u32, target: u32) -> bool {
    target == current + 1
}

/// Enforce the per-company creation quota window.
///
/// Returns `CreationQuotaExceeded` if the company has exhausted their quota
/// for the current window. Rolls the window forward automatically when expired.
/// No-ops when `creation_quota_max == 0` (quota disabled).
fn check_and_update_creation_quota(env: &Env, company: &Address) -> Result<(), NavinError> {
    check_and_update_creation_quota_by(env, company, 1)
}

/// Reserve `requested` shipment creations against the company's quota window.
///
/// The single source of truth for window rollover and quota enforcement, shared
/// by `create_shipment` (`requested == 1`) and `create_shipments_batch`
/// (`requested == batch length`). Batch reservation is all-or-nothing: if the
/// whole batch does not fit in the remaining quota, nothing is consumed.
///
/// No-ops when `creation_quota_max == 0` (quota disabled) or `requested == 0`.
fn check_and_update_creation_quota_by(
    env: &Env,
    company: &Address,
    requested: u32,
) -> Result<(), NavinError> {
    let cfg = config::get_config(env);
    if cfg.creation_quota_max == 0 || requested == 0 {
        return Ok(());
    }

    let now = env.ledger().timestamp();
    let mut tracker =
        storage::get_creation_quota(env, company).unwrap_or(crate::types::CreationQuotaTracker {
            count: 0,
            window_start: now,
        });

    // Roll window if expired.
    if now >= tracker.window_start.saturating_add(cfg.creation_quota_window_seconds) {
        tracker.window_start = now;
        tracker.count = 0;
    }

    // For `requested == 1` this is exactly the previous `count >= max` test,
    // so single-shipment behaviour at the boundary is unchanged.
    let new_count = tracker
        .count
        .checked_add(requested)
        .ok_or(NavinError::CounterOverflow)?;
    if new_count > cfg.creation_quota_max {
        return Err(NavinError::CreationQuotaExceeded);
    }

    tracker.count = new_count;
    storage::set_creation_quota(env, company, &tracker);
    Ok(())
}
