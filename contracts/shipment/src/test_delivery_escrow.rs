#![cfg(test)]

extern crate std;

use super::test_helpers::*;

#[test]
fn test_confirm_delivery_success_in_transit() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let confirmation_hash = BytesN::from_array(&env, &[99u8; 32]);

    let (receiver, _carrier, shipment_id) = setup_shipment_with_status(
        &env,
        &client,
        &admin,
        &token_contract,
        crate::ShipmentStatus::InTransit,
    );

    client.confirm_delivery(&receiver, &shipment_id, &confirmation_hash);

    let shipment = client.get_shipment(&shipment_id);
    assert_eq!(shipment.status, crate::ShipmentStatus::Delivered);

    // Verify confirmation hash was persisted on-chain
    let stored_hash = env.as_contract(&client.address, || {
        crate::storage::get_confirmation_hash(&env, shipment_id)
    });
    assert_eq!(stored_hash, Some(confirmation_hash));
}

#[test]
fn test_confirm_delivery_success_at_checkpoint() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let confirmation_hash = BytesN::from_array(&env, &[88u8; 32]);

    let (receiver, _carrier, shipment_id) = setup_shipment_with_status(
        &env,
        &client,
        &admin,
        &token_contract,
        crate::ShipmentStatus::AtCheckpoint,
    );

    client.confirm_delivery(&receiver, &shipment_id, &confirmation_hash);

    let shipment = client.get_shipment(&shipment_id);
    assert_eq!(shipment.status, crate::ShipmentStatus::Delivered);
}

#[test]
fn test_confirm_delivery_decrements_active_count_once() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[31u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.deposit_escrow(&company, &shipment_id, &5_000);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[32u8; 32]),
    );

    crate::test_utils::advance_past_rate_limit(&env);
    client.confirm_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[33u8; 32]),
    );

    // confirm_delivery released the escrow and finalized the shipment, so a
    // follow-up release is rejected and must not touch the active count again.
    assert_eq!(client.get_active_shipment_count(&company), 0);
    assert_eq!(client.get_escrow_balance(&shipment_id), 0);
    assert_eq!(
        client.try_release_escrow(&receiver, &shipment_id),
        Err(Ok(crate::NavinError::ShipmentFinalized))
    );
    assert_eq!(client.get_active_shipment_count(&company), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_confirm_delivery_wrong_receiver() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let confirmation_hash = BytesN::from_array(&env, &[77u8; 32]);
    let imposter = Address::generate(&env);

    let (_receiver, _carrier, shipment_id) = setup_shipment_with_status(
        &env,
        &client,
        &admin,
        &token_contract,
        crate::ShipmentStatus::InTransit,
    );

    // imposter is NOT the designated receiver — must fail with Unauthorized (error code 3)
    client.confirm_delivery(&imposter, &shipment_id, &confirmation_hash);
}

#[test]
#[should_panic(expected = "Error(Contract, #5)")]
fn test_confirm_delivery_wrong_status() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let confirmation_hash = BytesN::from_array(&env, &[66u8; 32]);

    // Shipment starts in Created status, which is invalid for confirmation
    let (receiver, _carrier, shipment_id) = setup_shipment_with_status(
        &env,
        &client,
        &admin,
        &token_contract,
        crate::ShipmentStatus::Created,
    );

    // Must fail with InvalidStatus (error code 8)
    client.confirm_delivery(&receiver, &shipment_id, &confirmation_hash);
}

// Release Escrow Tests

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_release_escrow_unauthorized() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let unauthorized = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    let escrow_amount: i128 = 5000;

    client.deposit_escrow(&company, &shipment_id, &escrow_amount);

    env.as_contract(&client.address, || {
        let mut shipment = crate::storage::get_shipment(&env, shipment_id).unwrap();
        shipment.status = crate::ShipmentStatus::Delivered;
        crate::storage::set_shipment(&env, &shipment);
    });

    client.release_escrow(&unauthorized, &shipment_id);
}

// Refund Escrow Tests

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_refund_escrow_unauthorized() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let unauthorized = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    let escrow_amount: i128 = 3000;

    client.deposit_escrow(&company, &shipment_id, &escrow_amount);

    client.refund_escrow(&unauthorized, &shipment_id);
}

// Dispute Tests

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_raise_dispute_unauthorized() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let outsider = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[96u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    client.raise_dispute(&outsider, &shipment_id, &reason_hash);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_resolve_dispute_unauthorized() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let outsider = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[92u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    let escrow_amount: i128 = 5000;

    client.deposit_escrow(&company, &shipment_id, &escrow_amount);
    client.raise_dispute(&company, &shipment_id, &reason_hash);

    client.resolve_dispute(
        &outsider,
        &shipment_id,
        &crate::DisputeResolution::ReleaseToCarrier,
        &reason_hash,
    );
}

#[test]
fn test_resolve_dispute_partial_refund() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[92u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    let escrow_amount: i128 = 5000;

    client.deposit_escrow(&company, &shipment_id, &escrow_amount);
    client.raise_dispute(&company, &shipment_id, &reason_hash);

    client.resolve_dispute(
        &admin,
        &shipment_id,
        &crate::DisputeResolution::PartialRefund,
        &reason_hash,
    );

    let shipment = client.get_shipment(&shipment_id);
    assert_eq!(shipment.status, crate::ShipmentStatus::PartiallyRefunded);
    assert!(shipment.finalized);
    assert_eq!(shipment.escrow_amount, 0);
}

// Milestone Event Tests

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_record_milestone_unauthorized() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[12u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    let outsider = Address::generate(&env);
    let checkpoint = soroban_sdk::Symbol::new(&env, "port_arrival");

    env.as_contract(&client.address, || {
        let mut shipment = crate::storage::get_shipment(&env, shipment_id).unwrap();
        shipment.status = crate::types::ShipmentStatus::InTransit;
        crate::storage::set_shipment(&env, &shipment);
    });

    // Attempt to record with outsider should fail with CarrierNotAuthorized = 7
    client.record_milestone(&outsider, &shipment_id, &checkpoint, &data_hash);
}

// Batch Milestone Recording Tests

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_record_milestones_batch_unauthorized() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );

    // Set shipment to InTransit status
    env.as_contract(&client.address, || {
        let mut shipment = crate::storage::get_shipment(&env, shipment_id).unwrap();
        shipment.status = crate::types::ShipmentStatus::InTransit;
        crate::storage::set_shipment(&env, &shipment);
    });

    let outsider = Address::generate(&env);
    let mut milestones = soroban_sdk::Vec::new(&env);
    milestones.push_back((
        Symbol::new(&env, "warehouse"),
        BytesN::from_array(&env, &[10u8; 32]),
    ));

    // Should fail with Unauthorized error (code 3)
    client.record_milestones_batch(&outsider, &shipment_id, &milestones);
}

// TTL Extension Tests

// Cancel Shipment Tests

#[test]
fn test_cancel_shipment_without_escrow() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[2u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[88u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.cancel_shipment(&company, &shipment_id, &reason_hash);

    let shipment = client.get_shipment(&shipment_id);
    assert_eq!(shipment.status, crate::ShipmentStatus::Cancelled);
    assert_eq!(shipment.escrow_amount, 0);
    assert!(shipment.finalized);
    assert_eq!(client.get_escrow_balance(&shipment_id), 0);

    let events = env.events().all();
    let emitted_refund = events.iter().any(|(_contract, topics, _data)| {
        topics
            .iter()
            .any(|v| Symbol::from_val(&env, &v) == Symbol::new(&env, "escrow_refunded"))
    });
    assert!(
        !emitted_refund,
        "cancel_shipment must not refund escrow when none is held"
    );
}

#[test]
fn test_cancel_shipment_by_admin() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[3u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[66u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.cancel_shipment(&admin, &shipment_id, &reason_hash);

    let shipment = client.get_shipment(&shipment_id);
    assert_eq!(shipment.status, crate::ShipmentStatus::Cancelled);
    assert_eq!(shipment.escrow_amount, 0);
    assert!(shipment.finalized);
    assert_eq!(client.get_escrow_balance(&shipment_id), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #9)")]
fn test_cancel_shipment_delivered_should_fail() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let reason_hash = BytesN::from_array(&env, &[77u8; 32]);

    let (_receiver, _carrier, shipment_id) = setup_shipment_with_status(
        &env,
        &client,
        &admin,
        &token_contract,
        crate::ShipmentStatus::Delivered,
    );

    let shipment = client.get_shipment(&shipment_id);
    let company = shipment.sender;

    client.cancel_shipment(&company, &shipment_id, &reason_hash);
}

#[test]
#[should_panic(expected = "Error(Contract, #9)")]
fn test_cancel_shipment_disputed_should_fail() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let reason_hash = BytesN::from_array(&env, &[55u8; 32]);

    let (_receiver, _carrier, shipment_id) = setup_shipment_with_status(
        &env,
        &client,
        &admin,
        &token_contract,
        crate::ShipmentStatus::Disputed,
    );

    let shipment = client.get_shipment(&shipment_id);
    let company = shipment.sender;

    client.cancel_shipment(&company, &shipment_id, &reason_hash);
}

// Escrow Lifecycle Integration Tests

#[test]
fn test_escrow_cancel_path_create_deposit_cancel_refund() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[4u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[44u8; 32]);
    let escrow_amount: i128 = 5_000;
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.deposit_escrow(&company, &shipment_id, &escrow_amount);

    client.cancel_shipment(&company, &shipment_id, &reason_hash);

    let shipment = client.get_shipment(&shipment_id);
    assert_eq!(shipment.status, crate::ShipmentStatus::Cancelled);
    assert_eq!(shipment.escrow_amount, 0);
    assert!(shipment.finalized);
    assert_eq!(client.get_escrow_balance(&shipment_id), 0);
    env.as_contract(&client.address, || {
        assert!(
            !crate::storage::has_escrow_entry(&env, shipment_id),
            "escrow storage must be cleaned up exactly once on the cancel-refund path"
        );
    });
}

#[test]
#[should_panic(expected = "Error(Contract, #18)")]
fn test_milestone_payment_invalid_sum_fails() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);

    let mut milestones = soroban_sdk::Vec::new(&env);
    milestones.push_back((Symbol::new(&env, "m1"), 50));
    milestones.push_back((Symbol::new(&env, "m2"), 60)); // Total 110%

    client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &milestones,
        &deadline,
    );
}

// Contract Upgrade Tests

// Partial-delivery proof log (issue #1268)

#[test]
fn test_every_partial_delivery_proof_stays_verifiable() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.deposit_escrow(&company, &shipment_id, &10_000);

    env.as_contract(&client.address, || {
        let mut shipment = crate::storage::get_shipment(&env, shipment_id).unwrap();
        shipment.status = crate::ShipmentStatus::InTransit;
        crate::storage::set_shipment(&env, &shipment);
    });

    let first_hash = BytesN::from_array(&env, &[11u8; 32]);
    let second_hash = BytesN::from_array(&env, &[22u8; 32]);
    client.confirm_partial_delivery(&receiver, &shipment_id, &first_hash, &30);
    client.confirm_partial_delivery(&receiver, &shipment_id, &second_hash, &30);

    assert_eq!(client.get_partial_delivery_proof_count(&shipment_id), 2);
    assert!(client.verify_partial_delivery_proof(&shipment_id, &0, &first_hash));
    assert!(client.verify_partial_delivery_proof(&shipment_id, &1, &second_hash));

    // Indices are not interchangeable and out-of-range indices never verify.
    assert!(!client.verify_partial_delivery_proof(&shipment_id, &0, &second_hash));
    assert!(!client.verify_partial_delivery_proof(&shipment_id, &2, &second_hash));

    // `verify_delivery_proof` still checks only the latest confirmation hash.
    assert!(client.verify_delivery_proof(&shipment_id, &second_hash));
    assert!(!client.verify_delivery_proof(&shipment_id, &first_hash));
}

// Partial-delivery 100% completion and dust sweep (issue #1358)

fn count_events_by_topic(env: &Env, topic: &str) -> usize {
    let target = Symbol::new(env, topic);
    env.events()
        .all()
        .iter()
        .filter(|(_contract, topics, _data)| {
            topics.iter().any(|v| Symbol::from_val(env, &v) == target)
        })
        .count()
}

#[test]
fn test_partial_delivery_33_33_34_completes_and_sweeps_remainder() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.deposit_escrow(&company, &shipment_id, &1_000_001);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[2u8; 32]),
    );

    let h1 = BytesN::from_array(&env, &[11u8; 32]);
    let h2 = BytesN::from_array(&env, &[22u8; 32]);
    let h3 = BytesN::from_array(&env, &[33u8; 32]);

    // Slice 1: 33% releases 330,000, leaving 670,001.
    client.confirm_partial_delivery(&receiver, &shipment_id, &h1, &33);
    assert_eq!(count_events_by_topic(&env, "delivery_confirmed"), 0);
    assert_eq!(count_events_by_topic(&env, "delivery_success"), 0);
    let s1 = client.get_shipment(&shipment_id);
    assert_eq!(s1.status, crate::ShipmentStatus::PartiallyDelivered);
    assert_eq!(s1.escrow_amount, 670_001);
    assert!(!s1.finalized);

    // Slice 2: 33% releases 330,000, leaving 340,001.
    client.confirm_partial_delivery(&receiver, &shipment_id, &h2, &33);
    assert_eq!(count_events_by_topic(&env, "delivery_confirmed"), 0);
    assert_eq!(count_events_by_topic(&env, "delivery_success"), 0);
    let s2 = client.get_shipment(&shipment_id);
    assert_eq!(s2.status, crate::ShipmentStatus::PartiallyDelivered);
    assert_eq!(s2.escrow_amount, 340_001);
    assert!(!s2.finalized);

    // Slice 3: 34% reaches 100%, sweeps remaining 340,001 (including 1-unit dust),
    // transitions to Delivered, and emits delivery + reputation events once.
    client.confirm_partial_delivery(&receiver, &shipment_id, &h3, &34);
    // Delivery and reputation events are emitted once, on the last slice.
    assert_eq!(count_events_by_topic(&env, "delivery_confirmed"), 1);
    assert_eq!(count_events_by_topic(&env, "delivery_success"), 1);
    assert_eq!(count_events_by_topic(&env, "carrier_milestone_rate"), 1);
    assert_eq!(count_events_by_topic(&env, "carrier_on_time_delivery"), 1);

    let s3 = client.get_shipment(&shipment_id);
    assert_eq!(s3.status, crate::ShipmentStatus::Delivered);
    assert_eq!(s3.escrow_amount, 0);
    assert!(s3.finalized);
    assert_eq!(client.get_escrow_balance(&shipment_id), 0);
    assert_eq!(client.get_active_shipment_count(&company), 0);
}

#[test]
fn test_partial_delivery_slice_exceeding_100_percent_returns_invalid_amount() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &soroban_sdk::Vec::new(&env),
        &deadline,
    );
    client.deposit_escrow(&company, &shipment_id, &1_000_001);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[2u8; 32]),
    );

    client.confirm_partial_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[11u8; 32]),
        &60,
    );

    // 60 + 41 = 101% must fail with InvalidAmount.
    let err = client.try_confirm_partial_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[22u8; 32]),
        &41,
    );
    assert_eq!(err, Err(Ok(crate::NavinError::InvalidAmount)));

    // State is unchanged and the exact remaining 40% completes delivery.
    client.confirm_partial_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[33u8; 32]),
        &40,
    );
    let final_shipment = client.get_shipment(&shipment_id);
    assert_eq!(final_shipment.status, crate::ShipmentStatus::Delivered);
    assert_eq!(final_shipment.escrow_amount, 0);
    assert!(final_shipment.finalized);
}

#[test]
fn test_partial_delivery_accounts_for_prior_milestone_releases() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let mut milestones = soroban_sdk::Vec::new(&env);
    milestones.push_back((Symbol::new(&env, "warehouse"), 33u32));
    milestones.push_back((Symbol::new(&env, "port"), 67u32));

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &milestones,
        &deadline,
    );
    client.deposit_escrow(&company, &shipment_id, &1_000_001);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[2u8; 32]),
    );

    // Carrier hits the first milestone (33%), releasing 330,000 and leaving 670,001.
    client.record_milestone(
        &carrier,
        &shipment_id,
        &Symbol::new(&env, "warehouse"),
        &BytesN::from_array(&env, &[3u8; 32]),
    );
    assert_eq!(client.get_escrow_balance(&shipment_id), 670_001);

    // Receiver confirms 33% partial slice (cumulative 66%).
    client.confirm_partial_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[11u8; 32]),
        &33,
    );
    assert_eq!(
        client.get_shipment(&shipment_id).status,
        crate::ShipmentStatus::PartiallyDelivered
    );
    assert_eq!(client.get_escrow_balance(&shipment_id), 340_001);

    // 33% milestone + 33% partial + 35% partial = 101% -> InvalidAmount.
    assert_eq!(
        client.try_confirm_partial_delivery(
            &receiver,
            &shipment_id,
            &BytesN::from_array(&env, &[12u8; 32]),
            &35,
        ),
        Err(Ok(crate::NavinError::InvalidAmount))
    );

    // Final 34% brings total (milestone + partial) to 100%, sweeping the remainder.
    client.confirm_partial_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[22u8; 32]),
        &34,
    );
    assert_eq!(count_events_by_topic(&env, "delivery_confirmed"), 1);
    assert_eq!(count_events_by_topic(&env, "delivery_success"), 1);

    let delivered = client.get_shipment(&shipment_id);
    assert_eq!(delivered.status, crate::ShipmentStatus::Delivered);
    assert_eq!(delivered.escrow_amount, 0);
    assert!(delivered.finalized);
}

// Integration nonce consistency tests (issue #1356)

#[test]
fn test_confirm_delivery_without_escrow_increments_integration_nonce() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let confirmation_hash = BytesN::from_array(&env, &[41u8; 32]);

    let (receiver, _carrier, shipment_id) = setup_shipment_with_status(
        &env,
        &client,
        &admin,
        &token_contract,
        crate::ShipmentStatus::InTransit,
    );

    assert_eq!(client.get_escrow_balance(&shipment_id), 0);
    let nonce_before = client.get_integration_nonce(&shipment_id);

    client.confirm_delivery(&receiver, &shipment_id, &confirmation_hash);

    assert_eq!(
        client.get_integration_nonce(&shipment_id),
        nonce_before + 1,
        "confirm_delivery must increment integration_nonce even with zero escrow"
    );
}

#[test]
fn test_confirm_delivery_after_milestones_exhaust_escrow_increments_integration_nonce() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[51u8; 32]);
    let deadline = env.ledger().timestamp() + 3600;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let mut milestones = soroban_sdk::Vec::new(&env);
    milestones.push_back((Symbol::new(&env, "warehouse"), 40u32));
    milestones.push_back((Symbol::new(&env, "port"), 60u32));

    let shipment_id = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &data_hash,
        &milestones,
        &deadline,
    );
    client.deposit_escrow(&company, &shipment_id, &10_000);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[52u8; 32]),
    );

    // Exhaust 100% of escrow through milestone releases.
    client.record_milestone(
        &carrier,
        &shipment_id,
        &Symbol::new(&env, "warehouse"),
        &BytesN::from_array(&env, &[53u8; 32]),
    );
    client.record_milestone(
        &carrier,
        &shipment_id,
        &Symbol::new(&env, "port"),
        &BytesN::from_array(&env, &[54u8; 32]),
    );
    assert_eq!(client.get_escrow_balance(&shipment_id), 0);

    let nonce_before = client.get_integration_nonce(&shipment_id);
    client.confirm_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &[55u8; 32]),
    );

    assert_eq!(
        client.get_integration_nonce(&shipment_id),
        nonce_before + 1,
        "confirm_delivery must increment integration_nonce after milestones paid all escrow"
    );
}

#[test]
fn test_every_status_changing_entrypoint_increments_integration_nonce() {
    let (env, client, admin, token_contract) = setup_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let deadline = env.ledger().timestamp() + 86_400;

    client.initialize(&admin, &token_contract);
    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let new_shipment = |seed: u8| {
        client.create_shipment(
            &company,
            &receiver,
            &carrier,
            &BytesN::from_array(&env, &[seed; 32]),
            &soroban_sdk::Vec::new(&env),
            &deadline,
        )
    };

    // 1. update_status (InTransit, AtCheckpoint) + confirm_delivery (with escrow)
    let s1 = new_shipment(1);
    client.deposit_escrow(&company, &s1, &5_000);
    let n = client.get_integration_nonce(&s1);
    client.update_status(
        &carrier,
        &s1,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[11u8; 32]),
    );
    assert_eq!(client.get_integration_nonce(&s1), n + 1);
    crate::test_utils::advance_past_rate_limit(&env);
    client.update_status(
        &carrier,
        &s1,
        &crate::ShipmentStatus::AtCheckpoint,
        &BytesN::from_array(&env, &[12u8; 32]),
    );
    assert_eq!(client.get_integration_nonce(&s1), n + 2);
    // confirm_delivery with remaining escrow also increments by exactly 1.
    client.confirm_delivery(&receiver, &s1, &BytesN::from_array(&env, &[13u8; 32]));
    assert_eq!(client.get_integration_nonce(&s1), n + 3);

    // 2. confirm_partial_delivery (PartiallyDelivered -> Delivered)
    let s2 = new_shipment(2);
    client.deposit_escrow(&company, &s2, &5_000);
    client.update_status(
        &carrier,
        &s2,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[21u8; 32]),
    );
    let n = client.get_integration_nonce(&s2);
    client.confirm_partial_delivery(&receiver, &s2, &BytesN::from_array(&env, &[22u8; 32]), &40);
    assert_eq!(client.get_integration_nonce(&s2), n + 1);
    client.confirm_partial_delivery(&receiver, &s2, &BytesN::from_array(&env, &[23u8; 32]), &60);
    assert_eq!(client.get_integration_nonce(&s2), n + 2);

    // 3. cancel_shipment (without escrow)
    let s3 = new_shipment(3);
    let n = client.get_integration_nonce(&s3);
    client.cancel_shipment(&company, &s3, &BytesN::from_array(&env, &[31u8; 32]));
    assert_eq!(client.get_integration_nonce(&s3), n + 1);

    // 4. force_cancel_shipment
    let s4 = new_shipment(4);
    client.deposit_escrow(&company, &s4, &2_000);
    let n = client.get_integration_nonce(&s4);
    client.force_cancel_shipment(&admin, &s4, &BytesN::from_array(&env, &[41u8; 32]));
    assert_eq!(client.get_integration_nonce(&s4), n + 1);

    // 5. raise_dispute + resolve_dispute
    let s5 = new_shipment(5);
    client.deposit_escrow(&company, &s5, &2_000);
    let n = client.get_integration_nonce(&s5);
    client.raise_dispute(&company, &s5, &BytesN::from_array(&env, &[51u8; 32]));
    assert_eq!(client.get_integration_nonce(&s5), n + 1);
    client.resolve_dispute(
        &admin,
        &s5,
        &crate::DisputeResolution::PartialRefund,
        &BytesN::from_array(&env, &[52u8; 32]),
    );
    assert_eq!(client.get_integration_nonce(&s5), n + 2);

    // 6. update_status -> Disputed
    let s6 = new_shipment(6);
    client.update_status(
        &carrier,
        &s6,
        &crate::ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[61u8; 32]),
    );
    crate::test_utils::advance_past_rate_limit(&env);
    let n = client.get_integration_nonce(&s6);
    client.update_status(
        &carrier,
        &s6,
        &crate::ShipmentStatus::Disputed,
        &BytesN::from_array(&env, &[62u8; 32]),
    );
    assert_eq!(client.get_integration_nonce(&s6), n + 1);

    // 7. refund_escrow (moves Created -> Cancelled)
    let s7 = new_shipment(7);
    client.deposit_escrow(&company, &s7, &3_000);
    let n = client.get_integration_nonce(&s7);
    client.refund_escrow(&company, &s7);
    assert_eq!(client.get_integration_nonce(&s7), n + 1);

    // 8. check_deadline (moves expired Created -> Cancelled)
    let s8 = new_shipment(8);
    let n = client.get_integration_nonce(&s8);
    crate::test_utils::set_ledger_time(&env, deadline + 1);
    client.check_deadline(&s8);
    assert_eq!(client.get_integration_nonce(&s8), n + 1);
}
