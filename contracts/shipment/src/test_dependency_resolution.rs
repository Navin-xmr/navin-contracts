#![cfg(test)]

use super::test_helpers::*;
use crate::errors::NavinError;
use crate::types::{DataKey, ShipmentStatus};
use soroban_sdk::{Address, BytesN, Vec};

#[test]
fn test_dependent_starts_after_delivered_prereq_archive_expired() {
    let (env, client, admin, _token) = setup_initialized_shipment_env();
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    let receiver = Address::generate(&env);
    let hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86_400;

    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let prereq = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &hash,
        &Vec::new(&env),
        &deadline,
    );
    // create_shipment rejects a repeated (sender, data_hash) inside the
    // idempotency window, so the dependent needs its own hash.
    let dependent = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &BytesN::from_array(&env, &[7u8; 32]),
        &Vec::new(&env),
        &deadline,
    );
    client.add_shipment_dependency(&company, &dependent, &prereq);

    client.update_status(
        &carrier,
        &prereq,
        &ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[2u8; 32]),
    );
    // Delivered is only reachable through receiver confirmation (#1456).
    client.confirm_delivery(&receiver, &prereq, &BytesN::from_array(&env, &[3u8; 32]));
    client.archive_shipment(&admin, &prereq);

    // Simulate archived temporary record expiry.
    env.as_contract(&client.address, || {
        env.storage()
            .temporary()
            .remove(&DataKey::ArchivedShipment(prereq));
    });

    client.update_status(
        &carrier,
        &dependent,
        &ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[4u8; 32]),
    );
    assert_eq!(
        client.get_shipment_status(&dependent),
        ShipmentStatus::InTransit
    );
}

#[test]
fn test_cancelled_prereq_returns_distinct_error_and_can_be_removed() {
    let (env, client, admin, _token) = setup_initialized_shipment_env();
    let company = Address::generate(&env);
    let carrier = Address::generate(&env);
    let receiver = Address::generate(&env);
    let hash = BytesN::from_array(&env, &[1u8; 32]);
    let deadline = env.ledger().timestamp() + 86_400;

    client.add_company(&admin, &company);
    client.add_carrier(&admin, &carrier);
    client.add_carrier_to_whitelist(&company, &carrier);

    let prereq = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &hash,
        &Vec::new(&env),
        &deadline,
    );
    // create_shipment rejects a repeated (sender, data_hash) inside the
    // idempotency window, so the dependent needs its own hash.
    let dependent = client.create_shipment(
        &company,
        &receiver,
        &carrier,
        &BytesN::from_array(&env, &[7u8; 32]),
        &Vec::new(&env),
        &deadline,
    );
    client.add_shipment_dependency(&company, &dependent, &prereq);

    client.cancel_shipment(&company, &prereq, &BytesN::from_array(&env, &[9u8; 32]));

    let err = client
        .try_update_status(
            &carrier,
            &dependent,
            &ShipmentStatus::InTransit,
            &BytesN::from_array(&env, &[4u8; 32]),
        )
        .unwrap_err()
        .unwrap();
    assert_eq!(err, NavinError::DependencyNotDelivered);

    client.remove_shipment_dependency(&company, &dependent, &prereq);
    client.update_status(
        &carrier,
        &dependent,
        &ShipmentStatus::InTransit,
        &BytesN::from_array(&env, &[5u8; 32]),
    );
    assert_eq!(
        client.get_shipment_status(&dependent),
        ShipmentStatus::InTransit
    );
}
