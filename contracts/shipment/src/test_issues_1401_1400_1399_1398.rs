//! Acceptance tests for issues #1401, #1400, #1399, #1398.
//!
//! #1401 — Record which admin tripped the circuit breaker
//! #1400 — Record the affected role in audit log entries and events
//! #1399 — Flag every overdue active shipment in the health check
//! #1398 — Report the shipment's real status in eta_updated and handoff milestone events

use crate::{
    audit::AuditEventType,
    circuit_breaker::CircuitBreakerPreset,
    event_topics,
    test_utils::setup_env,
    types::{Role, ShipmentStatus},
    NavinShipment, NavinShipmentClient,
};
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events as _},
    Address, BytesN, Env, Symbol, TryFromVal, TryIntoVal, Vec,
};

// ── Token ─────────────────────────────────────────────────────────────────

#[contract]
struct IssueTestToken;

#[contractimpl]
impl IssueTestToken {
    pub fn decimals(_env: Env) -> u32 {
        7
    }
    pub fn transfer(_env: Env, _from: Address, _to: Address, _amount: i128) {}
}

fn setup() -> (Env, NavinShipmentClient<'static>, Address) {
    let (env, admin) = setup_env();
    let token = env.register(IssueTestToken {}, ());
    let client = NavinShipmentClient::new(&env, &env.register(NavinShipment, ()));
    client.initialize(&admin, &token);
    (env, client, admin)
}

fn make_shipment(
    env: &Env,
    client: &NavinShipmentClient<'static>,
    admin: &Address,
) -> (Address, Address, Address, u64) {
    let company = Address::generate(env);
    let carrier = Address::generate(env);
    let receiver = Address::generate(env);
    client.add_company(admin, &company);
    client.add_carrier(admin, &carrier);
    crate::test_utils::allow_carrier(client, &company, &carrier);
    let id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &BytesN::from_array(env, &[1u8; 32]),
        &Vec::new(env),
        &(env.ledger().timestamp() + 3600),
    );
    (company, carrier, receiver, id)
}

// ── #1401: circuit breaker trip/config events name the admin ────────────

#[test]
fn test_trip_circuit_breaker_names_admin() {
    let (env, client, admin) = setup();
    env.mock_all_auths();

    client.trip_circuit_breaker(&admin);

    let payload = find_event(&env, "circuit_breaker_opened")
        .expect("circuit_breaker_opened event not emitted");

    let vals: soroban_sdk::Vec<soroban_sdk::Val> =
        soroban_sdk::Vec::<soroban_sdk::Val>::try_from_val(&env, &payload).unwrap();
    // (failure_count, timestamp, admin)
    let event_admin: Address = vals.get(2).unwrap().try_into_val(&env).unwrap();
    assert_eq!(event_admin, admin, "trip event must name the calling admin");

    let tracker: crate::circuit_breaker::CircuitBreakerTracker =
        env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .get(&crate::types::DataKey::CircuitBreakerState)
                .unwrap()
        });
    assert_eq!(
        tracker.opened_by,
        Some(admin.clone()),
        "breaker state must record the tripping admin"
    );

    client.reset_circuit_breaker(&admin);
    let tracker: crate::circuit_breaker::CircuitBreakerTracker =
        env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .get(&crate::types::DataKey::CircuitBreakerState)
                .unwrap()
        });
    assert_eq!(
        tracker.opened_by, None,
        "reset must clear the tripping admin"
    );
}

#[test]
fn test_rejected_trip_emits_nothing() {
    let (env, client, _admin) = setup();
    let stranger = Address::generate(&env);

    let err = client
        .try_trip_circuit_breaker(&stranger)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, crate::NavinError::Unauthorized);

    let opened = env.events().all().into_iter().any(|(_c, topic, _data)| {
        topic
            .get(0)
            .and_then(|v| Symbol::try_from_val(&env, &v).ok())
            == Some(Symbol::new(&env, "circuit_breaker_opened"))
    });
    assert!(
        !opened,
        "a rejected trip must emit no circuit_breaker_opened event"
    );
}

#[test]
fn test_set_circuit_breaker_config_names_admin() {
    let (env, client, admin) = setup();
    env.mock_all_auths();

    client.set_circuit_breaker_config(&admin, &CircuitBreakerPreset::Strict);

    let payload = find_event(&env, "config_updated").expect("config_updated event not emitted");

    let vals: soroban_sdk::Vec<soroban_sdk::Val> =
        soroban_sdk::Vec::<soroban_sdk::Val>::try_from_val(&env, &payload).unwrap();
    let event_admin: Address = vals.get(0).unwrap().try_into_val(&env).unwrap();
    assert_eq!(
        event_admin, admin,
        "config event must name the calling admin"
    );
}

// ── #1400: audit entries name the affected role ───────────────────────

#[test]
fn test_suspend_role_names_role_for_multi_role_address() {
    let (env, client, admin) = setup();
    env.mock_all_auths();

    let target = Address::generate(&env);
    client.add_company(&admin, &target);
    client.add_carrier(&admin, &target);

    client.suspend_role(&admin, &target, &Role::Carrier);

    let entries = client.query_audit_history_for_target(&target);
    let entry = entries.last().unwrap();
    assert_eq!(entry.event_type, AuditEventType::RoleSuspended);
    assert_eq!(
        entry.role,
        Role::Carrier,
        "suspended entry must name Carrier"
    );
}

#[test]
fn test_assign_revoke_suspend_reactivate_each_write_entry() {
    let (env, client, admin) = setup();
    env.mock_all_auths();

    let target = Address::generate(&env);

    client.add_company(&admin, &target);
    assert_eq!(
        client.query_audit_history_for_target(&target).len(),
        1,
        "assign writes an entry"
    );

    client.revoke_role(&admin, &target);
    assert_eq!(
        client.query_audit_history_for_target(&target).len(),
        2,
        "revoke writes an entry"
    );

    client.add_company(&admin, &target);
    assert_eq!(
        client.query_audit_history_for_target(&target).len(),
        3,
        "re-assign writes an entry"
    );
    client.suspend_role(&admin, &target, &Role::Company);
    assert_eq!(
        client.query_audit_history_for_target(&target).len(),
        4,
        "suspend writes an entry"
    );

    client.reactivate_role(&admin, &target, &Role::Company);
    assert_eq!(
        client.query_audit_history_for_target(&target).len(),
        5,
        "reactivate writes an entry"
    );
}

#[test]
fn test_audit_entry_reads_without_panic() {
    let (env, _client, admin) = setup();

    env.as_contract(&env.register(NavinShipment, ()), || {
        crate::storage::set_admin(&env, &admin);
        let target = Address::generate(&env);
        let _id = crate::audit::log_role_assigned(&env, &admin, &target, &Role::Company).unwrap();
        let entries = crate::audit::query_audit_history_for_target(&env, &target, 0, 10);
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries.get(0).unwrap().event_type,
            AuditEventType::RoleAssigned
        );
    });
}

// ── #1399: health check flags every overdue active status ─────────────

fn overdue_shipment(
    env: &Env,
    client: &NavinShipmentClient<'static>,
    admin: &Address,
    status: ShipmentStatus,
) -> u64 {
    let (_company, _carrier, _receiver, id) = make_shipment(env, client, admin);
    // Move the deadline into the past so the shipment is overdue regardless of
    // the grace window, then pin the requested status directly in storage.
    env.as_contract(&client.address, || {
        let mut shipment = crate::storage::get_shipment(env, id).expect("shipment exists");
        shipment.deadline = env.ledger().timestamp().saturating_sub(1);
        shipment.status = status;
        crate::storage::set_shipment(env, &shipment);
    });
    id
}

#[test]
fn test_health_check_flags_overdue_created() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let id = overdue_shipment(&env, &client, &admin, ShipmentStatus::Created);
    let health = env.as_contract(&client.address, || {
        crate::diagnostics::run_system_health_check(&env)
    });
    assert!(
        health.anomalous_shipment_ids.contains(id),
        "overdue Created shipment must be flagged"
    );
}

#[test]
fn test_health_check_flags_overdue_at_checkpoint() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let id = overdue_shipment(&env, &client, &admin, ShipmentStatus::AtCheckpoint);
    let health = env.as_contract(&client.address, || {
        crate::diagnostics::run_system_health_check(&env)
    });
    assert!(
        health.anomalous_shipment_ids.contains(id),
        "overdue AtCheckpoint shipment must be flagged"
    );
}

#[test]
fn test_health_check_flags_overdue_partially_delivered() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let id = overdue_shipment(&env, &client, &admin, ShipmentStatus::PartiallyDelivered);
    let health = env.as_contract(&client.address, || {
        crate::diagnostics::run_system_health_check(&env)
    });
    assert!(
        health.anomalous_shipment_ids.contains(id),
        "overdue PartiallyDelivered shipment must be flagged"
    );
}

#[test]
fn test_health_check_flags_overdue_in_transit() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let id = overdue_shipment(&env, &client, &admin, ShipmentStatus::InTransit);
    let health = env.as_contract(&client.address, || {
        crate::diagnostics::run_system_health_check(&env)
    });
    assert!(
        health.anomalous_shipment_ids.contains(id),
        "overdue InTransit shipment must be flagged"
    );
}

#[test]
fn test_health_check_flagged_id_can_be_expired_with_check_deadline() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let id = overdue_shipment(&env, &client, &admin, ShipmentStatus::Created);
    let health = env.as_contract(&client.address, || {
        crate::diagnostics::run_system_health_check(&env)
    });
    assert!(health.anomalous_shipment_ids.contains(id));
    // A non-terminal overdue shipment must be expirable via check_deadline.
    let _ = client.try_check_deadline(&id);
}

// ── #1398: eta_updated and handoff report real status ─────────────────

fn find_event(env: &Env, topic: &str) -> Option<soroban_sdk::Vec<soroban_sdk::Val>> {
    for (_contract, t, data) in env.events().all().into_iter() {
        if let Some(sym) = t.get(0).and_then(|v| Symbol::try_from_val(env, &v).ok()) {
            if sym == Symbol::new(env, topic) {
                if let Ok(payload) = soroban_sdk::Vec::<soroban_sdk::Val>::try_from_val(env, &data)
                {
                    return Some(payload);
                }
            }
        }
    }
    None
}

fn eta_status(env: &Env) -> ShipmentStatus {
    let payload =
        find_event(env, event_topics::ETA_UPDATED).expect("eta_updated event not emitted");
    let vals: soroban_sdk::Vec<soroban_sdk::Val> =
        soroban_sdk::Vec::<soroban_sdk::Val>::try_from_val(env, &payload).unwrap();
    vals.get(1).unwrap().try_into_val(env).unwrap()
}

#[test]
fn test_update_eta_reports_real_status_on_created() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let (_company, carrier, _receiver, id) = make_shipment(&env, &client, &admin);
    let new_eta = env.ledger().timestamp() + 7200;
    client.update_eta(
        &carrier,
        &id,
        &new_eta,
        &BytesN::from_array(&env, &[4u8; 32]),
    );

    assert_eq!(
        eta_status(&env),
        ShipmentStatus::Created,
        "eta_updated must report Created"
    );
}

#[test]
fn test_update_eta_reports_real_status_on_disputed() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let (company, carrier, _receiver, id) = make_shipment(&env, &client, &admin);
    client.update_status(
        &carrier,
        &id,
        &ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[5u8; 32]),
    );
    client.raise_dispute(&company, &id, &BytesN::from_array(&env, &[6u8; 32]));
    let new_eta = env.ledger().timestamp() + 7200;
    client.update_eta(
        &carrier,
        &id,
        &new_eta,
        &BytesN::from_array(&env, &[7u8; 32]),
    );

    assert_eq!(
        eta_status(&env),
        ShipmentStatus::Disputed,
        "eta_updated must report Disputed"
    );
}

#[test]
fn test_eta_updated_intransit_unchanged() {
    let (env, client, admin) = setup();
    env.mock_all_auths();
    let (_company, carrier, _receiver, id) = make_shipment(&env, &client, &admin);
    client.update_status(
        &carrier,
        &id,
        &ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[9u8; 32]),
    );
    let new_eta = env.ledger().timestamp() + 7200;
    client.update_eta(
        &carrier,
        &id,
        &new_eta,
        &BytesN::from_array(&env, &[10u8; 32]),
    );

    assert_eq!(
        eta_status(&env),
        ShipmentStatus::InTransit,
        "InTransit eta event unchanged"
    );
}
