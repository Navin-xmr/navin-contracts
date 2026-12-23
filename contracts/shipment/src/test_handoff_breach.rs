#![cfg(test)]

extern crate std;

use super::test_helpers::*;

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_handoff_unauthorized() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let current_carrier = Address::generate(&env);
    let unauthorized_carrier = Address::generate(&env);
    let new_carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &current_carrier);
    client.add_carrier(&admin, &new_carrier);
    // Note: unauthorized_carrier is NOT added as a carrier

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &current_carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    client.update_status(
        &current_carrier,
        &shipment_id,
        &ShipmentStatus::InTransit,
        &data_hash,
    );

    // Try to handoff from unauthorized carrier
    client.handoff_shipment(
        &unauthorized_carrier,
        &new_carrier,
        &shipment_id,
        &handoff_hash,
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_handoff_wrong_current_carrier() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let current_carrier = Address::generate(&env);
    let wrong_carrier = Address::generate(&env);
    let new_carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &current_carrier);
    client.add_carrier(&admin, &wrong_carrier);
    client.add_carrier(&admin, &new_carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &current_carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    client.update_status(
        &current_carrier,
        &shipment_id,
        &ShipmentStatus::InTransit,
        &data_hash,
    );

    // Try to handoff from wrong carrier (not the assigned one)
    client.handoff_shipment(&wrong_carrier, &new_carrier, &shipment_id, &handoff_hash);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_handoff_invalid_new_carrier() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let current_carrier = Address::generate(&env);
    let invalid_carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &current_carrier);
    // Note: invalid_carrier is NOT added as a carrier

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &current_carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    client.update_status(
        &current_carrier,
        &shipment_id,
        &ShipmentStatus::InTransit,
        &data_hash,
    );

    // Try to handoff to invalid carrier (doesn't have Carrier role)
    client.handoff_shipment(
        &current_carrier,
        &invalid_carrier,
        &shipment_id,
        &handoff_hash,
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_handoff_nonexistent_shipment() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let current_carrier = Address::generate(&env);
    let new_carrier = Address::generate(&env);
    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    let nonexistent_shipment_id = 999u64;

    client.initialize(&admin, &token_contract);
    client.add_carrier(&admin, &current_carrier);
    client.add_carrier(&admin, &new_carrier);

    // Try to handoff a non-existent shipment
    client.handoff_shipment(
        &current_carrier,
        &new_carrier,
        &nonexistent_shipment_id,
        &handoff_hash,
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_create_shipment_fails_before_initialization() {
    let (env, client, _admin, _token_contract) = setup_shipment_env();
    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    // Contract not initialized — should panic with NotInitialized (#2)
    client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
}

#[test]
fn test_disputed_shipment_cannot_be_handed_off() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let current_carrier = Address::generate(&env);
    let new_carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[2u8; 32]);
    let handoff_hash = BytesN::from_array(&env, &[3u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &current_carrier);
    client.add_carrier(&admin, &new_carrier);
    client.add_carrier_to_whitelist(&company, &current_carrier);
    client.add_carrier_to_whitelist(&company, &new_carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &current_carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    client.raise_dispute(&receiver, &shipment_id, &reason_hash);

    assert_eq!(
        client.get_shipment(&shipment_id).status,
        ShipmentStatus::Disputed
    );
    assert_eq!(
        client.try_handoff_shipment(&current_carrier, &new_carrier, &shipment_id, &handoff_hash,),
        Err(Ok(NavinError::ShipmentAlreadyCompleted))
    );
    assert_eq!(client.get_shipment(&shipment_id).carrier, current_carrier);
}

// Issue #1367: handoff_shipment must keep the sender/receiver/carrier
// distinctness invariant create_shipment enforces.

fn setup_for_handoff() -> (
    Env,
    NavinShipmentClient<'static>,
    Address,
    Address,
    Address,
    Address,
    BytesN<32>,
    u64,
) {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let current_carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &current_carrier);
    client.add_carrier_to_whitelist(&company, &current_carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &current_carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    (
        env,
        client,
        admin,
        company,
        receiver,
        current_carrier,
        data_hash,
        shipment_id,
    )
}

#[test]
fn test_handoff_to_receiver_rejected() {
    let (env, client, admin, company, receiver, current_carrier, _data_hash, shipment_id) =
        setup_for_handoff();
    client.add_carrier(&admin, &receiver);
    client.add_carrier_to_whitelist(&company, &receiver);

    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    assert_eq!(
        client.try_handoff_shipment(&current_carrier, &receiver, &shipment_id, &handoff_hash),
        Err(Ok(NavinError::InvalidShipmentParticipants))
    );
    assert_eq!(client.get_shipment(&shipment_id).carrier, current_carrier);
}

#[test]
fn test_handoff_to_sender_rejected() {
    let (env, client, admin, company, _receiver, current_carrier, _data_hash, shipment_id) =
        setup_for_handoff();
    client.add_carrier(&admin, &company);
    client.add_carrier_to_whitelist(&company, &company);

    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    assert_eq!(
        client.try_handoff_shipment(&current_carrier, &company, &shipment_id, &handoff_hash),
        Err(Ok(NavinError::InvalidShipmentParticipants))
    );
    assert_eq!(client.get_shipment(&shipment_id).carrier, current_carrier);
}

#[test]
fn test_handoff_to_current_carrier_rejected() {
    let (env, client, _admin, _company, _receiver, current_carrier, _data_hash, shipment_id) =
        setup_for_handoff();

    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    assert_eq!(
        client.try_handoff_shipment(
            &current_carrier,
            &current_carrier,
            &shipment_id,
            &handoff_hash
        ),
        Err(Ok(NavinError::InvalidShipmentParticipants))
    );
    assert_eq!(client.get_shipment(&shipment_id).carrier, current_carrier);
}

#[test]
fn test_handoff_between_distinct_whitelisted_carriers_still_works() {
    let (env, client, admin, company, _receiver, current_carrier, handoff_hash, shipment_id) =
        setup_for_handoff();
    let new_carrier = Address::generate(&env);
    client.add_carrier(&admin, &new_carrier);
    client.add_carrier_to_whitelist(&company, &new_carrier);

    client.handoff_shipment(&current_carrier, &new_carrier, &shipment_id, &handoff_hash);
    assert_eq!(client.get_shipment(&shipment_id).carrier, new_carrier);
}

// Issue #1: report_condition_breach

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_report_condition_breach_unauthorized_non_carrier() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let rogue = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let breach_hash = BytesN::from_array(&env, &[2u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    // Non-carrier address cannot report a breach
    client.report_condition_breach(
        &rogue,
        &shipment_id,
        &BreachType::Impact,
        &Severity::Medium,
        &breach_hash,
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_report_condition_breach_wrong_carrier() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let other_carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let breach_hash = BytesN::from_array(&env, &[2u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier(&admin, &other_carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    // A registered carrier that is NOT assigned to this shipment cannot report
    client.report_condition_breach(
        &other_carrier,
        &shipment_id,
        &BreachType::TamperDetected,
        &Severity::Critical,
        &breach_hash,
    );
}

// Issue #2: verify_delivery_proof

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_verify_delivery_proof_nonexistent_shipment() {
    let (_env, client, admin, token_contract) = setup_shipment_env();

    client.initialize(&admin, &token_contract);

    client.verify_delivery_proof(&999u64, &BytesN::from_array(&_env, &[1u8; 32]));
}

// Issue #3: Rate limiting

// RBAC and Access Control Tests

/// Handoffs must not spend the `max_milestones_per_shipment` budget (issue #1285).
#[test]
fn test_handoffs_do_not_consume_milestone_budget() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier_a = Address::generate(&env);
    let carrier_b = Address::generate(&env);
    let carrier_c = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let handoff_hash = BytesN::from_array(&env, &[2u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    for carrier in [&carrier_a, &carrier_b, &carrier_c] {
        client.add_carrier(&admin, carrier);
        client.add_carrier_to_whitelist(&company, carrier);
    }

    // A single real milestone fits in the budget; handoffs must not use it up.
    let mut cfg = client.get_contract_config();
    cfg.max_milestones_per_shipment = 1;
    client.update_config(&admin, &cfg);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier_a,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.update_status(
        &carrier_a,
        &shipment_id,
        &ShipmentStatus::InTransit,
        &data_hash,
    );

    for (from, to) in [
        (&carrier_a, &carrier_b),
        (&carrier_b, &carrier_c),
        (&carrier_c, &carrier_a),
    ] {
        client.handoff_shipment(from, to, &shipment_id, &handoff_hash);
    }

    let milestone_count = env.as_contract(&client.address, || {
        crate::storage::get_milestone_event_count(&env, shipment_id)
    });
    assert_eq!(
        milestone_count, 0,
        "handoff milestone events must not increment the milestone counter"
    );

    // The real checkpoint still fits in the configured budget.
    client.record_milestone(
        &carrier_a,
        &shipment_id,
        &soroban_sdk::symbol_short!("checkpt"),
        &data_hash,
    );
    let milestone_count = env.as_contract(&client.address, || {
        crate::storage::get_milestone_event_count(&env, shipment_id)
    });
    assert_eq!(milestone_count, 1);
}
