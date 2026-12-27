//! Tests for the automatic breach-triggered dispute opening feature (issue #177).
//!
//! Covers:
//! - Toggle enabled: Critical breach auto-opens a dispute.
//! - Toggle disabled (default): Critical breach leaves status unchanged.
//! - Non-critical breach with toggle enabled: no auto-dispute.
//! - Shipment already Disputed: no double-open.
//! - Shipment Cancelled: auto-dispute is skipped.

extern crate std;

use crate::{BreachType, NavinError, NavinShipment, NavinShipmentClient, Severity, ShipmentStatus};
use soroban_sdk::{
    contract, contractimpl, testutils::Events as _, Address, BytesN, Env, IntoVal, Symbol,
    TryFromVal,
};

// ── Minimal mock token ────────────────────────────────────────────────────────

#[contract]
struct MockToken;

#[contractimpl]
impl MockToken {
    pub fn decimals(_env: soroban_sdk::Env) -> u32 {
        7
    }

    pub fn transfer(_env: Env, _from: Address, _to: Address, _amount: i128) {}
    pub fn mint(_env: Env, _admin: Address, _to: Address, _amount: i128) {}
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn setup() -> (Env, NavinShipmentClient<'static>, Address, Address) {
    let (env, admin) = super::test_utils::setup_env();
    let token = env.register(MockToken {}, ());
    let client = NavinShipmentClient::new(&env, &env.register(NavinShipment, ()));
    (env, client, admin, token)
}

/// Enable `auto_dispute_breach` by calling `update_config`.
fn enable_auto_dispute(client: &NavinShipmentClient, admin: &Address) {
    let mut cfg = client.get_contract_config();
    cfg.auto_dispute_breach = true;
    client.update_config(admin, &cfg);
}

/// Create a shipment and return its ID. Carrier is registered as a carrier role.
// Consolidated to test_utils::create_test_shipment (#1099)
use crate::test_utils::create_test_shipment;

// ── Tests ─────────────────────────────────────────────────────────────────────

/// Critical breach with toggle enabled must transition the shipment to Disputed.
#[test]
fn test_auto_dispute_opens_on_critical_breach_when_enabled() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    let breach_hash = BytesN::from_array(&env, &[42u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    let shipment = client.get_shipment(&id);
    assert_eq!(shipment.status, ShipmentStatus::Disputed);
}

/// Critical breach with toggle DISABLED (default) must NOT change the status.
#[test]
fn test_auto_dispute_disabled_critical_breach_leaves_status_unchanged() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    // toggle is false by default — no update_config call

    let breach_hash = BytesN::from_array(&env, &[43u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TemperatureHigh,
        &Severity::Critical,
        &breach_hash,
    );

    let shipment = client.get_shipment(&id);
    assert_eq!(
        shipment.status,
        ShipmentStatus::Created,
        "Status must remain Created when toggle is disabled"
    );
}

/// Non-Critical breach with toggle enabled must NOT open a dispute.
#[test]
fn test_auto_dispute_ignores_non_critical_breach() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    let breach_hash = BytesN::from_array(&env, &[44u8; 32]);

    // High severity — below the Critical threshold
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::Impact,
        &Severity::High,
        &breach_hash,
    );
    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Created);

    // Medium severity
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::HumidityHigh,
        &Severity::Medium,
        &breach_hash,
    );
    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Created);

    // Low severity
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TemperatureLow,
        &Severity::Low,
        &breach_hash,
    );
    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Created);
}

/// If the shipment is already Disputed, a Critical breach must not raise a
/// duplicate dispute (status stays Disputed, counters must not double-increment).
#[test]
fn test_auto_dispute_skips_already_disputed_shipment() {
    let (env, client, admin, token) = setup();
    let (id, company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    // Manually raise a dispute first
    let reason_hash = BytesN::from_array(&env, &[50u8; 32]);
    client.raise_dispute(&company, &id, &reason_hash);
    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Disputed);

    let disputes_before = client.get_analytics().total_disputes;

    // Report a Critical breach — should be a no-op for dispute state
    let breach_hash = BytesN::from_array(&env, &[51u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Disputed);
    assert_eq!(
        client.get_analytics().total_disputes,
        disputes_before,
        "total_disputes must not be incremented for an already-disputed shipment"
    );
}

/// Cancelled (non-finalized) shipments must not be auto-disputed on Critical breaches.
///
/// We force the shipment into `Cancelled` state via direct storage manipulation
/// while keeping `finalized = false` so that `report_condition_breach` is still
/// callable. This isolates the auto-dispute guard from the finalization check.
#[test]
fn test_auto_dispute_skips_cancelled_shipment() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    // Force shipment to Cancelled without going through cancel_shipment
    // (which would finalize the shipment and block breach reporting entirely)
    env.as_contract(&client.address, || {
        let mut shipment = crate::storage::get_shipment(&env, id).unwrap();
        let old_status = shipment.status.clone();
        shipment.status = crate::ShipmentStatus::Cancelled;
        shipment.finalized = false; // keep non-finalized so breach reporting still works
        crate::storage::set_shipment(&env, &shipment);
        crate::storage::decrement_status_count(&env, &old_status);
        crate::storage::increment_status_count(&env, &crate::ShipmentStatus::Cancelled);
    });
    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Cancelled);

    // A Critical breach on a Cancelled shipment must NOT trigger auto-dispute
    let breach_hash = BytesN::from_array(&env, &[61u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TemperatureHigh,
        &Severity::Critical,
        &breach_hash,
    );

    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Cancelled);
}

/// Verify the auto-dispute toggle is stored/retrieved correctly via get_contract_config.
#[test]
fn test_auto_dispute_toggle_persisted_in_config() {
    let (_env, client, admin, token) = setup();
    client.initialize(&admin, &token);

    // Default: disabled
    assert!(
        !client.get_contract_config().auto_dispute_breach,
        "Toggle must be false by default"
    );

    // Enable
    let mut cfg = client.get_contract_config();
    cfg.auto_dispute_breach = true;
    client.update_config(&admin, &cfg);
    assert!(
        client.get_contract_config().auto_dispute_breach,
        "Toggle must be true after enabling"
    );

    // Disable again
    let mut cfg = client.get_contract_config();
    cfg.auto_dispute_breach = false;
    client.update_config(&admin, &cfg);
    assert!(
        !client.get_contract_config().auto_dispute_breach,
        "Toggle must be false after disabling"
    );
}

/// Enabling then disabling the toggle must not regress normal breach reporting.
#[test]
fn test_no_regression_when_toggle_re_disabled() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);

    // Enable then immediately disable
    enable_auto_dispute(&client, &admin);
    let mut cfg = client.get_contract_config();
    cfg.auto_dispute_breach = false;
    client.update_config(&admin, &cfg);

    let breach_hash = BytesN::from_array(&env, &[70u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    assert_eq!(
        client.get_shipment(&id).status,
        ShipmentStatus::Created,
        "Status must stay Created after toggle is re-disabled"
    );
}

/// Auto-dispute increments the analytics total_disputes counter exactly once.
#[test]
fn test_auto_dispute_increments_total_disputes() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    let before = client.get_analytics().total_disputes;
    let breach_hash = BytesN::from_array(&env, &[80u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::Impact,
        &Severity::Critical,
        &breach_hash,
    );

    assert_eq!(
        client.get_analytics().total_disputes,
        before + 1,
        "total_disputes must be incremented by exactly 1"
    );
}

/// Milestone recording on a cancelled shipment must return InvalidStatus.
///
/// We force the shipment into `Cancelled` state via direct storage manipulation
/// while keeping `finalized = false` so that `record_milestone` is still
/// callable. This isolates the status guard from the finalization check.
#[test]
fn test_record_milestone_blocked_on_cancelled_shipment() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);

    // Force shipment to Cancelled without going through cancel_shipment
    // (which would finalize the shipment and block milestone recording entirely)
    env.as_contract(&client.address, || {
        let mut shipment = crate::storage::get_shipment(&env, id).unwrap();
        let old_status = shipment.status.clone();
        shipment.status = crate::ShipmentStatus::Cancelled;
        shipment.finalized = false; // keep non-finalized so record_milestone still works
        crate::storage::set_shipment(&env, &shipment);
        crate::storage::decrement_status_count(&env, &old_status);
        crate::storage::increment_status_count(&env, &crate::ShipmentStatus::Cancelled);
    });
    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Cancelled);

    let checkpoint = Symbol::new(&env, "warehouse");
    let data_hash = BytesN::from_array(&env, &[70u8; 32]);
    let result = client.try_record_milestone(&carrier, &id, &checkpoint, &data_hash);

    assert!(
        result.is_err(),
        "record_milestone on a Cancelled shipment must fail"
    );
    assert_eq!(
        result,
        Err(Ok(crate::NavinError::InvalidStatus)),
        "Expected InvalidStatus for milestone on cancelled shipment"
    );
}

// ── issue #676: suspended carriers cannot report breaches ────────────────────

/// A suspended carrier must not be able to report a breach at all. With
/// `auto_dispute_breach` enabled this is the higher-severity case: a fabricated
/// Critical breach would otherwise open a dispute and freeze escrow.
#[test]
fn test_suspended_carrier_cannot_trigger_auto_dispute() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    client.suspend_carrier(&admin, &carrier);

    let breach_hash = BytesN::from_array(&env, &[44u8; 32]);
    let result = client.try_report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    assert_eq!(
        result,
        Err(Ok(crate::NavinError::CarrierSuspended)),
        "a suspended carrier must not be able to report a condition breach"
    );

    let shipment = client.get_shipment(&id);
    assert_eq!(
        shipment.status,
        ShipmentStatus::Created,
        "no auto-dispute may be opened by a suspended carrier"
    );
}

/// The suspension check must apply regardless of the auto-dispute toggle.
#[test]
fn test_suspended_carrier_breach_rejected_with_auto_dispute_disabled() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);

    client.suspend_carrier(&admin, &carrier);

    let breach_hash = BytesN::from_array(&env, &[45u8; 32]);
    let result = client.try_report_condition_breach(
        &carrier,
        &id,
        &BreachType::TemperatureHigh,
        &Severity::Low,
        &breach_hash,
    );

    assert_eq!(result, Err(Ok(crate::NavinError::CarrierSuspended)));
}

/// Active carriers must be entirely unaffected by the new check.
#[test]
fn test_active_carrier_breach_reporting_unaffected() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    let breach_hash = BytesN::from_array(&env, &[46u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Disputed);
}

/// A carrier reinstated after suspension can report breaches again.
#[test]
fn test_reactivated_carrier_can_report_breach_again() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    client.suspend_carrier(&admin, &carrier);
    client.reactivate_carrier(&admin, &carrier);

    let breach_hash = BytesN::from_array(&env, &[47u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    assert_eq!(client.get_shipment(&id).status, ShipmentStatus::Disputed);
}

/// Transitioning to Disputed via update_status must set escrow_freeze_reason and align with raise_dispute (#683).
#[test]
fn test_update_status_disputed_aligns_with_raise_dispute() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);

    let dispute_hash = BytesN::from_array(&env, &[99u8; 32]);
    client.update_status(&carrier, &id, &ShipmentStatus::Disputed, &dispute_hash);

    let shipment = client.get_shipment(&id);
    assert_eq!(shipment.status, ShipmentStatus::Disputed);

    let freeze_reason = client.get_escrow_freeze_reason(&id);
    assert_eq!(
        freeze_reason,
        Some(crate::types::EscrowFreezeReason::DisputeRaised),
        "update_status to Disputed must set escrow_freeze_reason to DisputeRaised"
    );
}

/// Critical breach with auto_dispute_breach enabled must set the freeze reason
/// and emit escrow_frozen event (#1248).
#[test]
fn test_auto_dispute_sets_freeze_reason_and_emits_escrow_frozen() {
    let (env, client, admin, token) = setup();
    let (id, _company, _receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    let breach_hash = BytesN::from_array(&env, &[100u8; 32]);
    client.report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    // `env.events().all()` only holds the latest invocation's events, so read
    // them before any getter call replaces them.
    let escrow_frozen = Symbol::new(&env, crate::event_topics::ESCROW_FROZEN);
    let frozen_payloads: std::vec::Vec<(u64, crate::types::EscrowFreezeReason, Address, u64)> = env
        .events()
        .all()
        .iter()
        .filter(|(contract, topics, _)| {
            *contract == client.address
                && topics
                    .get(0)
                    .and_then(|topic| Symbol::try_from_val(&env, &topic).ok())
                    == Some(escrow_frozen.clone())
        })
        .map(|(_, _, data)| data.into_val(&env))
        .collect();
    assert_eq!(
        frozen_payloads,
        std::vec![(
            id,
            crate::types::EscrowFreezeReason::DisputeRaised,
            carrier.clone(),
            env.ledger().timestamp(),
        )],
        "Auto-dispute must emit exactly one escrow_frozen event"
    );

    let shipment = client.get_shipment(&id);
    assert_eq!(
        shipment.status,
        ShipmentStatus::Disputed,
        "Critical breach with auto_dispute enabled must transition to Disputed"
    );

    let freeze_reason = client.get_escrow_freeze_reason(&id);
    assert_eq!(
        freeze_reason,
        Some(crate::types::EscrowFreezeReason::DisputeRaised),
        "Auto-dispute must set escrow_freeze_reason to DisputeRaised"
    );
}

/// Auto-dispute on a Delivered shipment must not change status because the
/// state machine forbids Delivered -> Disputed transitions (#1248).
#[test]
fn test_auto_dispute_on_delivered_shipment_does_not_change_status() {
    let (env, client, admin, token) = setup();
    let (id, _company, receiver, carrier) = create_test_shipment(&env, &client, &admin, &token);
    enable_auto_dispute(&client, &admin);

    // Advance the shipment to Delivered status
    let transit_hash = BytesN::from_array(&env, &[1u8; 32]);
    client.update_status(&carrier, &id, &ShipmentStatus::InTransit, &transit_hash);

    let delivery_hash = BytesN::from_array(&env, &[2u8; 32]);
    client.confirm_delivery(&receiver, &id, &delivery_hash);

    assert_eq!(
        client.get_shipment(&id).status,
        ShipmentStatus::Delivered,
        "Shipment must be in Delivered status before the breach"
    );

    // Report a critical breach on the Delivered shipment
    // Note: Delivered shipments are finalized, so report_condition_breach must fail
    let breach_hash = BytesN::from_array(&env, &[101u8; 32]);
    let result = client.try_report_condition_breach(
        &carrier,
        &id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );

    // The shipment is finalized, so the call must fail with ShipmentFinalized (error 38)
    assert_eq!(
        result,
        Err(Ok(NavinError::ShipmentFinalized)),
        "report_condition_breach must fail on finalized (Delivered) shipment"
    );

    // The status must remain Delivered
    let shipment = client.get_shipment(&id);
    assert_eq!(
        shipment.status,
        ShipmentStatus::Delivered,
        "Status must remain Delivered after failed breach report"
    );
}
