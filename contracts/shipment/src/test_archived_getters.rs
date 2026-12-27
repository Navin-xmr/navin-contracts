//! Regression tests for issue #1288: read-only getters must keep working after
//! a shipment has been archived (moved from persistent to temporary storage).

#![cfg(test)]

use super::test_helpers::*;
use soroban_sdk::testutils::Ledger as _;

#[test]
fn test_all_getters_read_archived_shipment() {
    let (env, client, admin, _token) = setup_initialized_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let proof_hash = BytesN::from_array(&env, &[2u8; 32]);
    let deadline = env.ledger().timestamp() + 86_400;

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
    client.cancel_shipment(&company, &shipment_id, &proof_hash);

    let before = client.get_shipment(&shipment_id);
    let escrow_balance = client.get_escrow_balance(&shipment_id);
    let freeze_reason = client.get_escrow_freeze_reason(&shipment_id);
    let event_count = client.get_event_count(&shipment_id);
    let reference = client.get_shipment_reference(&shipment_id);

    client.archive_shipment(&admin, &shipment_id);

    // Explicit archived accessor and the normal getter must agree.
    assert_eq!(client.get_archived_shipment(&shipment_id), before);
    assert_eq!(client.get_shipment(&shipment_id), before);

    // Every per-field getter sees the same archived record.
    assert_eq!(client.get_shipment_creator(&shipment_id), company);
    assert_eq!(client.get_shipment_sender(&shipment_id), company);
    assert_eq!(client.get_shipment_receiver(&shipment_id), receiver);
    assert_eq!(client.get_shipment_carrier(&shipment_id), carrier);
    assert_eq!(
        client.get_shipment_status(&shipment_id),
        ShipmentStatus::Cancelled
    );
    assert_eq!(
        client.get_shipment_created_at(&shipment_id),
        before.created_at
    );
    assert_eq!(
        client.get_shipment_updated_at(&shipment_id),
        before.updated_at
    );
    assert_eq!(
        client.get_integration_nonce(&shipment_id),
        before.integration_nonce
    );

    // Other read-only views keyed by shipment ID behave the same way.
    assert_eq!(client.get_escrow_balance(&shipment_id), escrow_balance);
    assert_eq!(client.get_escrow_freeze_reason(&shipment_id), freeze_reason);
    assert_eq!(client.get_event_count(&shipment_id), event_count);
    assert_eq!(client.get_shipment_reference(&shipment_id), reference);
    assert!(client.get_status_hash_history(&shipment_id).is_empty());
    // A cancelled shipment never recorded a delivery proof (#1295); the
    // archived record must still resolve, so this is not ShipmentNotFound.
    assert_eq!(
        client.try_verify_delivery_proof(&shipment_id, &proof_hash),
        Err(Ok(crate::errors::NavinError::StatusHashNotFound))
    );

    let ids = soroban_sdk::Vec::from_array(&env, [shipment_id]);
    let batch = client.get_shipments_batch(&ids);
    assert_eq!(batch.len(), 1);
    assert_eq!(batch.get(0), Some(Some(before)));
}

#[test]
fn test_check_deadline_fails_for_archived_shipment_without_resurrection() {
    let (env, client, admin, _token) = setup_initialized_shipment_env();
    let company = Address::generate(&env);
    let receiver = Address::generate(&env);
    let carrier = Address::generate(&env);
    let data_hash = BytesN::from_array(&env, &[1u8; 32]);
    let reason_hash = BytesN::from_array(&env, &[9u8; 32]);
    let deadline = env.ledger().timestamp() + 100;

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
    client.archive_shipment(&admin, &shipment_id);

    env.ledger().with_mut(|l| {
        l.timestamp = deadline + 10;
    });

    let res = client.try_check_deadline(&shipment_id);
    assert_eq!(res, Err(Ok(crate::errors::NavinError::ShipmentNotFound)));

    let archived = client.get_archived_shipment(&shipment_id);
    assert_eq!(archived.status, ShipmentStatus::Cancelled);
    env.as_contract(&client.address, || {
        assert!(!crate::storage::has_persistent_shipment(&env, shipment_id));
    });
}
