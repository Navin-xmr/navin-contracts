extern crate std;
use std::println;

use soroban_sdk::{
    testutils::{Address as _, Events as _},
    Address, BytesN, Symbol, TryIntoVal, Vec,
};
/// assert_delivery_hash returns DataHashMismatch (#45) when the supplied hash
/// differs from the confirmation hash stored during confirm_delivery.
#[test]
fn test_assert_delivery_hash_wrong_hash_returns_data_hash_mismatch() {
    use crate::NavinError;
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86400;

    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    let shipment_id = client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &Vec::new(&env),
        &deadline,
    );

    crate::test_utils::advance_past_rate_limit(&env);
    let transit_hash = BytesN::from_array(&env, &[2u8; 32]);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &transit_hash,
    );

    let confirmation_hash = BytesN::from_array(&env, &[3u8; 32]);
    client.confirm_delivery(&receiver, &shipment_id, &confirmation_hash);

    // A different hash must produce DataHashMismatch.
    let wrong_hash = BytesN::from_array(&env, &[0xFFu8; 32]);
    let result = client.try_assert_delivery_hash(&shipment_id, &wrong_hash);
    assert_eq!(
        result,
        Err(Ok(NavinError::DataHashMismatch)),
        "assert_delivery_hash with wrong hash must return DataHashMismatch (#45)"
    );
}

/// assert_delivery_hash returns Ok(()) when the correct confirmation hash is supplied.
#[test]
fn test_assert_delivery_hash_correct_hash_returns_ok() {
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86400;

    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    let shipment_id = client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &Vec::new(&env),
        &deadline,
    );

    crate::test_utils::advance_past_rate_limit(&env);
    let transit_hash = BytesN::from_array(&env, &[2u8; 32]);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &transit_hash,
    );

    let confirmation_hash = BytesN::from_array(&env, &[3u8; 32]);
    client.confirm_delivery(&receiver, &shipment_id, &confirmation_hash);

    // Correct hash must return Ok.
    let result = client.try_assert_delivery_hash(&shipment_id, &confirmation_hash);
    assert_eq!(
        result,
        Ok(Ok(())),
        "assert_delivery_hash with correct hash must return Ok(())"
    );
}

/// assert_delivery_hash returns ShipmentNotFound for a non-existent shipment.
#[test]
fn test_assert_delivery_hash_nonexistent_shipment_returns_not_found() {
    use crate::NavinError;
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let hash = BytesN::from_array(&env, &[1u8; 32]);
    let result = client.try_assert_delivery_hash(&9999u64, &hash);
    assert_eq!(
        result,
        Err(Ok(NavinError::ShipmentNotFound)),
        "assert_delivery_hash on non-existent shipment must return ShipmentNotFound (#4)"
    );
}

/// assert_delivery_hash returns StatusHashNotFound when no confirmation hash
/// has been stored yet (delivery not yet confirmed).
#[test]
fn test_assert_delivery_hash_no_confirmation_returns_status_hash_not_found() {
    use crate::NavinError;
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86400;

    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    let shipment_id = client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &Vec::new(&env),
        &deadline,
    );

    // Delivery not confirmed — no confirmation hash stored yet.
    let probe = BytesN::from_array(&env, &[5u8; 32]);
    let result = client.try_assert_delivery_hash(&shipment_id, &probe);
    assert_eq!(
        result,
        Err(Ok(NavinError::StatusHashNotFound)),
        "assert_delivery_hash before delivery confirmation must return StatusHashNotFound (#44)"
    );
}

/// verify_delivery_proof returns StatusHashNotFound when no confirmation hash
/// has been stored, matching assert_delivery_hash for undelivered shipments.
#[test]
fn test_verify_delivery_proof_no_confirmation_returns_status_hash_not_found() {
    use crate::NavinError;
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86400;

    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    let shipment_id = client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &Vec::new(&env),
        &deadline,
    );

    let probe = BytesN::from_array(&env, &[5u8; 32]);
    let verify = client.try_verify_delivery_proof(&shipment_id, &probe);
    assert_eq!(
        verify,
        Err(Ok(NavinError::StatusHashNotFound)),
        "verify_delivery_proof before delivery confirmation must return StatusHashNotFound (#44)"
    );

    let assert = client.try_assert_delivery_hash(&shipment_id, &probe);
    assert_eq!(
        assert,
        Err(Ok(NavinError::StatusHashNotFound)),
        "assert_delivery_hash before delivery confirmation must return StatusHashNotFound (#44)"
    );
}

/// DataHashMismatch (#45) and StatusHashNotFound (#44) are distinct error codes.
#[test]
fn test_assert_delivery_hash_error_codes_distinct() {
    use crate::NavinError;
    assert_ne!(
        NavinError::DataHashMismatch as u32,
        NavinError::StatusHashNotFound as u32,
    );
    assert_eq!(NavinError::DataHashMismatch as u32, 45);
    assert_eq!(NavinError::StatusHashNotFound as u32, 44);
}

/// A hash that differs by a single byte still triggers DataHashMismatch —
/// no partial-match behaviour.
#[test]
fn test_assert_delivery_hash_single_byte_difference_returns_mismatch() {
    use crate::NavinError;
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86400;

    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    let shipment_id = client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &Vec::new(&env),
        &deadline,
    );

    crate::test_utils::advance_past_rate_limit(&env);
    let transit_hash = BytesN::from_array(&env, &[2u8; 32]);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &transit_hash,
    );

    let mut conf_bytes = [0x10u8; 32];
    client.confirm_delivery(
        &receiver,
        &shipment_id,
        &BytesN::from_array(&env, &conf_bytes),
    );

    // Flip a single byte.
    conf_bytes[31] ^= 0x01;
    let off_by_one = BytesN::from_array(&env, &conf_bytes);

    let result = client.try_assert_delivery_hash(&shipment_id, &off_by_one);
    assert_eq!(
        result,
        Err(Ok(NavinError::DataHashMismatch)),
        "single-byte difference must trigger DataHashMismatch"
    );
}

#[test]
fn test_frontend_verification_flow() {
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = 100000;
    let payment_milestones: Vec<(Symbol, u32)> = Vec::new(&env);

    // Register roles for sender and carrier using admin
    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &payment_milestones,
        &deadline,
    );

    // 1. Get events
    let events = env.events().all();

    // Filter for the shipment_created event
    let target_topic = Symbol::new(&env, "shipment_created");
    let shipment_created_event = events
        .iter()
        .find(|e| {
            let topic_0: Result<Symbol, _> = e.1.get(0).unwrap().try_into_val(&env);
            topic_0.is_ok() && topic_0.unwrap() == target_topic
        })
        .expect("shipment_created event should be emitted");

    // Print for trace collection
    println!("--- SAMPLE EVENT TRACE ---");
    println!("Contract ID: {:?}", shipment_created_event.0);
    println!("Topics: {:?}", shipment_created_event.1);
    println!("Data: {:?}", shipment_created_event.2);
    println!("---------------------------");

    // 2. Verification Step: Verify Contract ID
    assert_eq!(shipment_created_event.0, client.address);

    // 3. Verification Step: Verify Topics
    let topic_0: Symbol = shipment_created_event
        .1
        .get(0)
        .unwrap()
        .try_into_val(&env)
        .unwrap();
    assert_eq!(topic_0, target_topic);

    // 4. Verification Step: Verify Data Hash and Fields
    let event_data: Vec<soroban_sdk::Val> = shipment_created_event.2.try_into_val(&env).unwrap();

    let shipment_id: u64 = event_data.get(0).unwrap().try_into_val(&env).unwrap();
    let event_data_hash: BytesN<32> = event_data.get(2).unwrap().try_into_val(&env).unwrap();
    let event_actor: Address = event_data.get(4).unwrap().try_into_val(&env).unwrap();

    assert_eq!(shipment_id, 1);
    assert_eq!(event_data_hash, data_hash);
    assert_eq!(event_actor, sender);

    println!("Verification successful!");
}

/// Regression tests for issue #1377: delivery proofs must stay verifiable
/// after `archive_shipment`, both the main confirmation hash and the
/// partial-delivery proof log.
#[test]
fn test_verify_delivery_proof_still_works_after_archive() {
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86400;

    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    let shipment_id = client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &Vec::new(&env),
        &deadline,
    );

    crate::test_utils::advance_past_rate_limit(&env);
    let transit_hash = BytesN::from_array(&env, &[2u8; 32]);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &transit_hash,
    );

    let confirmation_hash = BytesN::from_array(&env, &[3u8; 32]);
    client.confirm_delivery(&receiver, &shipment_id, &confirmation_hash);

    client.archive_shipment(&admin, &shipment_id);

    // The correct proof still verifies true, a wrong one still false — the
    // delivery record is the thing an insurer or auditor asks for after a
    // shipment is closed, and it must not disappear just because the
    // shipment itself was archived to save rent.
    assert!(client.verify_delivery_proof(&shipment_id, &confirmation_hash));
    let wrong_hash = BytesN::from_array(&env, &[0xFFu8; 32]);
    assert!(!client.verify_delivery_proof(&shipment_id, &wrong_hash));
}

#[test]
fn test_verify_partial_delivery_proof_still_works_after_archive() {
    let (env, client, admin, _token_contract) = crate::test_helpers::setup_shipment_env();
    client.initialize(&admin, &_token_contract);

    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86400;

    client.add_company(&admin, &sender);
    client.add_carrier(&admin, &carrier);
    crate::test_utils::allow_carrier(&client, &sender, &carrier);

    let shipment_id = client.create_shipment(
        &sender,
        &receiver,
        &carrier,
        &data_hash,
        &Vec::new(&env),
        &deadline,
    );

    client.deposit_escrow(&sender, &shipment_id, &1_000);

    crate::test_utils::advance_past_rate_limit(&env);
    let transit_hash = BytesN::from_array(&env, &[2u8; 32]);
    client.update_status(
        &carrier,
        &shipment_id,
        &crate::ShipmentStatus::InTransit,
        &transit_hash,
    );

    // First partial slice releases half, leaving the shipment PartiallyDelivered.
    let partial_hash = BytesN::from_array(&env, &[4u8; 32]);
    client.confirm_partial_delivery(&receiver, &shipment_id, &partial_hash, &50u32);

    // Finish delivery so the shipment reaches a terminal status and can be archived.
    // `release_percent` is the incremental slice, not the cumulative total.
    let final_hash = BytesN::from_array(&env, &[5u8; 32]);
    client.confirm_partial_delivery(&receiver, &shipment_id, &final_hash, &50u32);

    assert_eq!(client.get_partial_delivery_proof_count(&shipment_id), 2);

    client.archive_shipment(&admin, &shipment_id);

    assert_eq!(client.get_partial_delivery_proof_count(&shipment_id), 2);
    assert!(client.verify_partial_delivery_proof(&shipment_id, &0, &partial_hash));
    assert!(client.verify_partial_delivery_proof(&shipment_id, &1, &final_hash));
    let wrong_hash = BytesN::from_array(&env, &[0xFFu8; 32]);
    assert!(!client.verify_partial_delivery_proof(&shipment_id, &0, &wrong_hash));
}
